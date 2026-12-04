//! Opt-in frame timing. The browser build always enables it. Native builds enable
//! it with `OPEN_STRIKE_FRAME_STATS=1` and otherwise add no systems.
use crate::game::{level::level::LoadingStatus, GameState};
use bevy::prelude::*;
#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;
#[cfg(target_arch = "wasm32")]
use web_time::Instant;

const WARMUP_FRAMES: u32 = 15;
const SAMPLE_FRAMES: usize = 60;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameSummary {
    pub frames: usize,
    pub avg_ms: f32,
    pub p95_ms: f32,
}

/// Average and nearest-rank 95th percentile. Empty input has no summary.
pub fn summarize_frame_times(samples_ms: &[f32]) -> Option<FrameSummary> {
    if samples_ms.is_empty() {
        return None;
    }
    let mut ordered = samples_ms.to_vec();
    ordered.sort_by(|left, right| left.total_cmp(right));
    let avg_ms = ordered.iter().sum::<f32>() / ordered.len() as f32;
    let rank = ((ordered.len() as f32) * 0.95).ceil() as usize;
    let index = rank.saturating_sub(1).min(ordered.len() - 1);
    Some(FrameSummary {
        frames: ordered.len(),
        avg_ms,
        p95_ms: ordered[index],
    })
}

#[derive(Resource, Clone, Default)]
struct GpuBackend {
    name: String,
    backend: String,
    device_type: String,
}

#[derive(Resource)]
struct Probe {
    started: Instant,
    samples: Vec<f32>,
    playing_frames: u32,
    summary: Option<FrameSummary>,
    logged_summary: bool,
    load_ms: Option<f64>,
    input_to_frame_end_ms: Option<f64>,
    backend: GpuBackend,
}

impl Default for Probe {
    fn default() -> Self {
        Self {
            started: Instant::now(),
            samples: Vec::new(),
            playing_frames: 0,
            summary: None,
            logged_summary: false,
            load_ms: None,
            input_to_frame_end_ms: None,
            backend: GpuBackend::default(),
        }
    }
}

pub struct ProbePlugin;

impl Plugin for ProbePlugin {
    fn build(&self, app: &mut App) {
        let enabled = cfg!(feature = "web") || std::env::var_os("OPEN_STRIKE_FRAME_STATS").is_some();
        if !enabled {
            return;
        }
        app.init_resource::<Probe>()
            .add_systems(Update, sample_frames)
            .add_systems(Last, note_input);
        if let Some(render_app) = app.get_sub_app_mut(bevy::render::RenderApp) {
            render_app.add_systems(bevy::render::ExtractSchedule, copy_backend);
        }
    }
}

fn copy_backend(
    info: Option<Res<bevy::render::renderer::RenderAdapterInfo>>,
    mut main: ResMut<bevy::render::MainWorld>,
) {
    let Some(info) = info else {
        return;
    };
    if main
        .get_resource::<GpuBackend>()
        .is_some_and(|backend| !backend.name.is_empty())
    {
        return;
    }
    main.insert_resource(GpuBackend {
        name: info.name.clone(),
        backend: format!("{:?}", info.backend),
        device_type: format!("{:?}", info.device_type),
    });
}

fn sample_frames(
    time: Res<Time<Real>>,
    state: Res<State<GameState>>,
    status: Res<LoadingStatus>,
    backend: Option<Res<GpuBackend>>,
    mut probe: ResMut<Probe>,
) {
    if let Some(backend) = backend {
        probe.backend = backend.clone();
    }
    if *state.get() == GameState::Playing {
        if probe.load_ms.is_none() {
            probe.load_ms = Some(now_ms(probe.started));
            info!("load to playing: {:.0} ms", probe.load_ms.unwrap_or(0.0));
        }
        probe.playing_frames += 1;
        if probe.playing_frames > WARMUP_FRAMES {
            probe.samples.push(time.delta_secs() * 1000.0);
            if probe.samples.len() > SAMPLE_FRAMES {
                probe.samples.remove(0);
            }
            if probe.samples.len() == SAMPLE_FRAMES {
                probe.summary = summarize_frame_times(&probe.samples);
            }
        }
    }
    if !probe.logged_summary {
        if let Some(summary) = probe.summary {
            probe.logged_summary = true;
            info!(
                "frame ms avg {:.2} p95 {:.2} over {} frames backend {} {} ({})",
                summary.avg_ms,
                summary.p95_ms,
                summary.frames,
                probe.backend.backend,
                probe.backend.name,
                probe.backend.device_type
            );
        }
    }
    publish(&probe, state.get(), &status.message);
}

fn note_input(keys: Res<ButtonInput<KeyCode>>, mut probe: ResMut<Probe>) {
    if !keys.just_pressed(KeyCode::Space) {
        return;
    }
    let Some(stamp) = input_stamp_ms() else {
        return;
    };
    probe.input_to_frame_end_ms = Some((now_ms(probe.started) - stamp).max(0.0));
    info!(
        "input to frame end: {:.1} ms",
        probe.input_to_frame_end_ms.unwrap_or(0.0)
    );
}

fn now_ms(started: Instant) -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = started;
        web_sys::window()
            .and_then(|window| window.performance())
            .map(|performance| performance.now())
            .unwrap_or(0.0)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        started.elapsed().as_secs_f64() * 1000.0
    }
}

fn input_stamp_ms() -> Option<f64> {
    #[cfg(target_arch = "wasm32")]
    {
        let window = web_sys::window()?;
        let value = js_sys::Reflect::get(window.as_ref(), &"__openStrikeInputAt".into()).ok()?;
        value.as_f64()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        None
    }
}

/// Sum of `decodedBodySize` for resource-timing entries. Same-origin file bytes,
/// without response headers. The buffer is raised here so a long asset list is kept.
#[cfg(target_arch = "wasm32")]
fn downloaded_bytes() -> (f64, f64) {
    use wasm_bindgen::JsCast;
    let Some(performance) = web_sys::window().and_then(|window| window.performance()) else {
        return (0.0, 0.0);
    };
    performance.set_resource_timing_buffer_size(4096);
    let entries = performance.get_entries_by_type("resource");
    let mut bytes = 0.0;
    for entry in entries.iter() {
        let Ok(timing) = entry.dyn_into::<web_sys::PerformanceResourceTiming>() else {
            continue;
        };
        bytes += timing.decoded_body_size();
    }
    (bytes, f64::from(entries.length()))
}

fn publish(probe: &Probe, state: &GameState, message: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsValue;
        let Some(window) = web_sys::window() else {
            return;
        };
        let report = js_sys::Object::new();
        let set = |key: &str, value: JsValue| {
            let _ = js_sys::Reflect::set(&report, &JsValue::from_str(key), &value);
        };
        set("state", JsValue::from_str(&format!("{state:?}")));
        set("message", JsValue::from_str(message));
        set("frames", JsValue::from_f64(probe.playing_frames as f64));
        if let Some(summary) = probe.summary {
            set("avgMs", JsValue::from_f64(summary.avg_ms as f64));
            set("p95Ms", JsValue::from_f64(summary.p95_ms as f64));
            set("sampleFrames", JsValue::from_f64(summary.frames as f64));
        }
        if let Some(load_ms) = probe.load_ms {
            set("loadMs", JsValue::from_f64(load_ms));
        }
        if let Some(input_ms) = probe.input_to_frame_end_ms {
            set("inputToFrameEndMs", JsValue::from_f64(input_ms));
        }
        set("backend", JsValue::from_str(&probe.backend.backend));
        set("device", JsValue::from_str(&probe.backend.name));
        set("deviceType", JsValue::from_str(&probe.backend.device_type));
        let (bytes, resources) = downloaded_bytes();
        set("bytes", JsValue::from_f64(bytes));
        set("resourceCount", JsValue::from_f64(resources));
        let _ = js_sys::Reflect::set(window.as_ref(), &JsValue::from_str("__openStrike"), &report);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (probe, state, message);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentile_uses_nearest_rank() {
        let samples: Vec<f32> = (1..=100).map(|n| n as f32).collect();
        let summary = summarize_frame_times(&samples).unwrap();
        assert_eq!(summary.frames, 100);
        assert!((summary.avg_ms - 50.5).abs() < 0.01);
        assert_eq!(summary.p95_ms, 95.0);
    }

    #[test]
    fn empty_samples_have_no_summary() {
        assert!(summarize_frame_times(&[]).is_none());
    }
}

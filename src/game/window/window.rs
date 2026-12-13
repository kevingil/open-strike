use bevy::prelude::*;
#[cfg(not(feature = "web"))]
use bevy::window::{MonitorSelection, PrimaryWindow, WindowMode, WindowResolution};

use crate::game::cursor::*;
pub struct WindowSettingsPlugin;
impl Plugin for WindowSettingsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(cursor::CursorPlugin);
        #[cfg(not(feature = "web"))]
        app.add_systems(PreStartup, init_window);
    }
}

#[cfg(not(feature = "web"))]
fn init_window(mut window_query: Query<&mut Window, With<PrimaryWindow>>) {
    if let Ok(mut window) = window_query.single_mut() {
        window.title = "Open Strike".into();
        window.resolution = WindowResolution::new(1920., 1080.);
        window.mode = WindowMode::BorderlessFullscreen(MonitorSelection::Current);
        #[cfg(any(debug_assertions, feature = "dev-tools"))]
        if (std::env::var_os("CSRS_CAPTURE").is_some()
            || std::env::var_os("CSRS_POSE_SHEET").is_some()
            || std::env::var_os("CSRS_WINDOWED").is_some())
            && std::env::var_os("CSRS_FULLSCREEN").is_none()
        {
            window.mode = WindowMode::Windowed;
            let width = std::env::var("CSRS_WIDTH")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(1280.);
            let height = std::env::var("CSRS_HEIGHT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(720.);
            window.resolution =
                WindowResolution::new(width, height).with_scale_factor_override(1.0);
            let window_x = std::env::var("CSRS_WINDOW_X")
                .ok()
                .and_then(|v| v.parse().ok());
            let window_y = std::env::var("CSRS_WINDOW_Y")
                .ok()
                .and_then(|v| v.parse().ok());
            if let (Some(x), Some(y)) = (window_x, window_y) {
                window.position = bevy::window::WindowPosition::At(IVec2::new(x, y));
            }
        }
        #[cfg(any(debug_assertions, feature = "dev-tools"))]
        if let Ok(title) = std::env::var("CSRS_WINDOW_TITLE") {
            if !title.is_empty() {
                window.title = title;
            }
        }
    }
}

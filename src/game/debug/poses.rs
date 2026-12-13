use super::{GameState, Screenshot};
use bevy::{prelude::*, render::view::screenshot::ScreenshotCaptured, time::TimeUpdateStrategy};
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};

pub(super) fn install(app: &mut App) {
    if let Some(path) = std::env::var_os("CSRS_POSE_SHEET") {
        if let Err(err) = std::fs::create_dir_all(&path) {
            error!("Cannot create pose directory {path:?} — {err}");
            return;
        }
        app.insert_resource(PoseSheet {
            directory: path.into(),
            ..default()
        })
        .add_systems(
            FixedUpdate,
            pose_sequence
                .in_set(crate::game::game::SimulationSet::Intent)
                .run_if(in_state(GameState::Playing)),
        )
        .add_systems(Update, pose_frame.run_if(in_state(GameState::Playing)));
    }
}
// Native-only catalogue dailies. Drive normal local inputs and record frames
// relative to each clip, so long and short actions are sampled consistently.
#[derive(Resource, Default)]
struct PoseSheet {
    directory: std::path::PathBuf,
    pending: Arc<AtomicUsize>,
    index: usize,
    elapsed: f32,
    frame: usize,
}

fn pose_sequence(
    mut sheet: ResMut<PoseSheet>,
    role: Res<crate::game::net::NetRole>,
    config: Res<crate::game::config::GameConfig>,
    mut clock: ResMut<TimeUpdateStrategy>,
    time: Res<Time<Fixed>>,
    mut actor: Query<
        (
            &mut crate::game::weapons::WeaponState,
            &mut crate::game::matchplay::ActorIntent,
            &mut bevy_fps_controller::controller::FpsControllerInput,
        ),
        With<crate::game::player::player::LocalPlayer>,
    >,
) {
    use crate::game::{
        config::{MapId, WeaponId},
        weapons::WeaponState,
    };
    if role.online() || config.map != MapId::Warehouse {
        return;
    }
    let Ok((mut weapon, mut intent, mut input)) = actor.single_mut() else {
        return;
    };
    let Some(&id) = WeaponId::ALL.get(sheet.index) else {
        return;
    };
    if sheet.elapsed == 0. {
        let blade = if id.is_knife() {
            id
        } else {
            WeaponId::DefaultKnife
        };
        let mut next = WeaponState::armed(if id.is_knife() { WeaponId::AK47 } else { id }, blade);
        next.active = id;
        next.equip_remaining = 0.35;
        next.equips = weapon.equips + 1;
        next.shots = weapon.shots;
        next.slashes = weapon.slashes;
        *weapon = next;
        if sheet.index == 0 {
            *clock =
                TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f64(1. / 16.));
        }
    }
    let t = sheet.elapsed;
    input.pitch = 0.;
    input.yaw = 0.;
    input.crouch = (1.03..1.34).contains(&t);
    input.jump = (1.53..1.58).contains(&t);
    input.movement = Vec3::X
        * (if sheet.index % 2 == 0 { 1. } else { -1. })
        * if (0.84..1.32).contains(&t) { 1. } else { 0. };
    intent.fire = (0.68..0.74).contains(&t);
    intent.reload = (1.95..2.05).contains(&t);
    sheet.elapsed += time.delta_secs();
}

fn pose_frame(
    mut sheet: ResMut<PoseSheet>,
    mut commands: Commands,
    mut exit: EventWriter<AppExit>,
    time: Res<Time>,
    actor: Query<
        &crate::game::weapons::WeaponState,
        With<crate::game::player::player::LocalPlayer>,
    >,
) {
    use crate::game::config::WeaponId;
    let Some(&id) = WeaponId::ALL.get(sheet.index) else {
        sheet.elapsed += time.delta_secs();
        if sheet.elapsed > 0.6 && sheet.pending.load(Ordering::Relaxed) == 0 {
            exit.write(AppExit::Success);
        }
        return;
    };
    let Ok(weapon) = actor.single() else { return };
    if sheet.elapsed <= 0. || weapon.active != id {
        return;
    }
    let length = if id.is_knife() {
        0.
    } else {
        id.stats().reload_seconds
    };
    let shots = [
        (0.19, "draw"),
        (0.55, "idle"),
        (0.71, "action"),
        (0.98, "step"),
        (1.27, "crouch"),
        (1.77, "jump"),
        (1.95 + length * 0.2, "early"),
        (1.95 + length * 0.52, "middle"),
        (1.95 + length * 0.83, "late"),
        (2.15 + length, "return"),
    ];
    if sheet.frame >= if id.is_knife() { 6 } else { shots.len() } {
        if sheet.elapsed > length + 2.27 {
            sheet.index += 1;
            sheet.frame = 0;
            sheet.elapsed = 0.;
        }
        return;
    }
    let (at, label) = shots[sheet.frame];
    if sheet.elapsed >= at {
        let path = sheet
            .directory
            .join(format!("{:02}-{}-{label}.png", sheet.index, id.key()));
        info!(
            "Pose {} {} t={:.3} reload={:.3} shots={} slashes={}",
            id.key(),
            label,
            sheet.elapsed,
            weapon.reload_remaining,
            weapon.shots,
            weapon.slashes
        );
        let pending = sheet.pending.clone();
        pending.fetch_add(1, Ordering::Relaxed);
        commands.spawn(Screenshot::primary_window()).observe(
            move |trigger: Trigger<ScreenshotCaptured>| {
                let image = trigger.event().0.clone();
                let path = path.clone();
                let pending = pending.clone();
                bevy::tasks::AsyncComputeTaskPool::get()
                    .spawn(async move {
                        if let Ok(frame) = image.try_into_dynamic() {
                            if let Err(err) = frame.to_rgb8().save(&path) {
                                error!("{} {err}", path.display());
                            }
                        } else {
                            error!("Could not convert pose image");
                        }
                        pending.fetch_sub(1, Ordering::Relaxed);
                    })
                    .detach();
            },
        );
        sheet.frame += 1;
    }
}

//! Client-side scenery for Inferno. No collision or match state depends on the props.
use super::level::LevelEntity;
use crate::game::{
    config::{GameConfig, MapId, PlayerSettings},
    matchplay::Combatant,
    player::player::{LocalPlayer, WorldCamera},
    GameState,
};
use bevy::{audio::Volume, prelude::*};

pub(crate) struct VillagePlugin;
impl Plugin for VillagePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(GameState::Playing),
            setup
                .run_if(in_village)
                .run_if(|q: Query<(), With<Village>>| q.is_empty()),
        )
        .add_systems(
            Update,
            (wander, bells)
                .run_if(in_state(GameState::Playing))
                .run_if(in_village),
        )
        .add_systems(
            PostUpdate,
            chalkboard
                .after(TransformSystem::TransformPropagate)
                .run_if(in_state(GameState::Playing))
                .run_if(in_village),
        );
    }
}
fn in_village(config: Res<GameConfig>) -> bool {
    config.map == MapId::Inferno
}

#[derive(Component, Default)]
struct Village {
    near_church: bool,
    chalk: [i8; 9],
}
#[derive(Component)]
struct Hen {
    center: Vec3,
    phase: f32,
}

fn setup(mut commands: Commands, server: Res<AssetServer>) {
    commands.spawn((Village::default(), LevelEntity));
    let hen = server.load("maps/inferno/hen.glb#Scene0");
    for (x, z, phase) in [(-40.6, 17.7, 0.), (-4.2, -24.3, 2.), (33., 24.4, 4.)] {
        let center = Vec3::new(x, 0., z);
        commands.spawn((
            LevelEntity,
            Hen { center, phase },
            Transform::from_translation(center),
            SceneRoot(hen.clone()),
        ));
    }
}

fn wander(time: Res<Time>, mut hens: Query<(&mut Hen, &mut Transform)>) {
    for (mut hen, mut pose) in &mut hens {
        hen.phase = (hen.phase + 0.58 * time.delta_secs()) % std::f32::consts::TAU;
        let t = hen.phase;
        let walk = t + 0.47 * (2. * t).sin();
        let peck = (-(2. * t).cos()).max(0.).powi(5);
        let stride = (18. * walk).sin();
        pose.translation =
            hen.center + Vec3::new(1.2 * walk.sin(), 0.012 * stride.abs(), 0.65 * walk.cos());
        pose.rotation = Quat::from_rotation_y((1.2 * walk.cos()).atan2(-0.65 * walk.sin()))
            * Quat::from_rotation_x(peck * 0.60)
            * Quat::from_rotation_z(0.08 * stride);
    }
}

fn bells(
    mut commands: Commands,
    server: Res<AssetServer>,
    settings: Res<PlayerSettings>,
    mut village: Query<&mut Village>,
    player: Query<&Transform, With<LocalPlayer>>,
) {
    let (Ok(mut state), Ok(body)) = (village.single_mut(), player.single()) else {
        return;
    };
    let distance = body.translation.xz().distance(Vec2::new(-5., -33.));
    if distance > 12. {
        state.near_church = false;
    } else if distance < 6. && !state.near_church {
        state.near_church = true;
        commands.spawn((
            LevelEntity,
            AudioPlayer(server.load::<AudioSource>("maps/inferno/bells.wav")),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.24 * settings.master_volume)),
        ));
    }
}

// A pass-and-play board on the cafe kiosk. Local to each client, even in multiplayer.
fn chalkboard(
    keys: Res<ButtonInput<KeyCode>>,
    mut village: Query<&mut Village>,
    camera: Query<&GlobalTransform, With<WorldCamera>>,
    player: Query<&Combatant, With<LocalPlayer>>,
    mut gizmos: Gizmos,
) {
    let (Ok(mut state), Ok(view)) = (village.single_mut(), camera.single()) else {
        return;
    };
    let center = Vec3::new(-40.0, 1.45, 15.24);
    let eye = view.translation() - center;
    if eye.z < 0. || eye.length() > 12. {
        return;
    }
    let direction = view.forward();
    let board = &mut state.chalk;
    let win = |marks: &[i8; 9]| {
        [
            [0, 1, 2],
            [3, 4, 5],
            [6, 7, 8],
            [0, 3, 6],
            [1, 4, 7],
            [2, 5, 8],
            [0, 4, 8],
            [2, 4, 6],
        ]
        .into_iter()
        .find(|&[a, b, c]| marks[a] != 0 && marks[a] == marks[b] && marks[b] == marks[c])
    };
    let cell = |i: usize| center + Vec3::new((i % 3) as f32 - 1., 1. - (i / 3) as f32, 0.) * 0.36;
    if direction.z < -0.01 && eye.length() < 3.6 && player.single().is_ok_and(|p| p.alive()) {
        let point = eye - *direction * (eye.z / direction.z);
        if point.x.abs() < 0.54 && point.y.abs() < 0.54 {
            let index = ((point.x + 0.54) / 0.36).floor().min(2.) as usize
                + 3 * ((0.54 - point.y) / 0.36).floor().min(2.) as usize;
            gizmos.rect(
                Isometry3d::from_translation(cell(index)),
                Vec2::splat(0.32),
                Color::WHITE,
            );
            if keys.just_pressed(KeyCode::KeyE) {
                if win(board).is_some() || !board.contains(&0) {
                    *board = [0; 9];
                } else if board[index] == 0 {
                    board[index] = if board.iter().sum::<i8>() == 0 { 1 } else { -1 };
                }
            }
        }
    }
    for (i, &mark) in board.iter().enumerate() {
        let p = cell(i);
        if mark == 1 {
            for side in [-1., 1.] {
                let d = Vec3::new(side, 1., 0.) * 0.108;
                gizmos.line(p - d, p + d, Color::srgb(1., 0.34, 0.2));
            }
        } else if mark == -1 {
            gizmos.circle(
                Isometry3d::from_translation(p),
                0.12,
                Color::srgb(0.3, 1., 0.92),
            );
        }
    }
    if let Some([a, _, b]) = win(board) {
        gizmos.line(cell(a), cell(b), Color::WHITE);
    }
}

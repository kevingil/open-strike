#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;
#[cfg(target_arch = "wasm32")]
use web_time::Instant;

use bevy::{
    core_pipeline::bloom::Bloom,
    pbr::{DistanceFog, FogFalloff},
    prelude::*,
    render::camera::Exposure,
};

use super::scene_definition::{menu_scene, MENU_VERTICAL_FOV};
use crate::game::config::GameConfig;
use crate::game::map::spawn_lighting;
use crate::game::player::animation::{CharacterRig, PlayerAnimationController, ShowcaseAnimation};
use crate::game::player::skins::SkinRegistry;
use crate::game::ui::menu::PlayerLoadout;
use crate::game::GameState;

pub struct HomeScenePlugin;

impl Plugin for HomeScenePlugin {
    fn build(&self, app: &mut App) {
        #[cfg(any(debug_assertions, feature = "dev-tools"))]
        debug::install(app);
        app.add_systems(
            Update,
            (
                update_showcase_skin,
                showcase_visibility,
                asset_status,
                fit_camera,
                portrait_motion,
            )
                .run_if(in_state(GameState::MainMenu)),
        )
        .add_systems(
            Update,
            setup_home_scene
                .run_if(in_state(GameState::MainMenu))
                .run_if(|cameras: Query<(), With<HomeSceneCamera>>| cameras.is_empty()),
        )
        .add_systems(OnExit(GameState::MainMenu), cleanup_home_scene);
    }
}

/// Marker for home scene entities (cleaned up when leaving menu)
#[derive(Component, Clone)]
pub struct HomeSceneEntity;

/// Marker for the home scene 3D camera (separate from game camera)
#[derive(Component)]
pub struct HomeSceneCamera;

/// Marker for the rotating player model
#[derive(Component)]
struct HomePlayerModel;

/// Standalone menu background
#[derive(Component)]
struct MenuBackground;
#[derive(Component)]
struct BackgroundLoad {
    started: Instant,
    reported: bool,
}

#[cfg(any(debug_assertions, feature = "dev-tools"))]
mod debug;

fn background_pose(config: &GameConfig) -> Transform {
    match config.map {
        crate::game::config::MapId::Inferno => Transform::from_xyz(0.9, 0., 22.8),
        _ => Transform::default(),
    }
}

fn setup_home_scene(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    loadout: Res<PlayerLoadout>,
    skins: Res<SkinRegistry>,
    config: Res<GameConfig>,
) {
    let definition = menu_scene(&config.map);
    commands.insert_resource(ClearColor(Color::srgb(0.60, 0.72, 0.80)));
    commands.spawn((
        HomeSceneEntity,
        HomeSceneCamera,
        super::glass::MenuGlassSettings::default(),
        Camera3d::default(),
        #[cfg(not(target_arch = "wasm32"))]
        Msaa::Off,
        Projection::Perspective(PerspectiveProjection {
            fov: MENU_VERTICAL_FOV.to_radians(),
            near: 0.1,
            far: 150.,
            ..default()
        }),
        Camera {
            order: 0,
            hdr: true,
            ..default()
        },
        definition.camera,
        #[cfg(not(target_arch = "wasm32"))]
        bevy::core_pipeline::dof::DepthOfField {
            focal_distance: 1.20,
            aperture_f_stops: 1.6,
            max_circle_of_confusion_diameter: 14.,
            ..default()
        },
        Exposure { ev100: 13.0 },
        Bloom {
            intensity: 0.015,
            ..default()
        },
        bevy::core_pipeline::tonemapping::Tonemapping::TonyMcMapface,
        DistanceFog {
            color: Color::srgb(0.73, 0.73, 0.65),
            falloff: FogFalloff::Exponential { density: 0.006 },
            ..default()
        },
    ));
    let path = if crate::game::dev_flag("CSRS_MENU_MISSING") {
        "generated/menu/missing.glb#Scene0"
    } else {
        definition.scene
    };
    commands.spawn((
        HomeSceneEntity,
        MenuBackground,
        BackgroundLoad {
            started: Instant::now(),
            reported: false,
        },
        SceneRoot(asset_server.load(path)),
        background_pose(&config),
    ));
    if config.map == crate::game::config::MapId::Mirage {
        // Same source anchor and yaw as the cropped A courtyard.
        let rotation = Quat::from_rotation_y(-0.4);
        commands.spawn((
            HomeSceneEntity,
            SceneRoot(asset_server.load("maps/de_mirage/details.glb#Scene0")),
            Transform::from_translation(rotation * Vec3::new(11.7, 4.5, -55.5))
                .with_rotation(rotation),
        ));
    }
    commands.spawn((
        HomeSceneEntity,
        HomePlayerModel,
        CharacterRig(loadout.selected_skin),
        ShowcaseAnimation,
        PlayerAnimationController::default(),
        SceneRoot(asset_server.load(skins.get(loadout.selected_skin).unwrap().model_path)),
        definition.character,
    ));
    spawn_lighting(&mut commands, &definition.lighting, HomeSceneEntity);
    for (position, color, intensity) in [
        ((0.33, 1.62, 1.13), Color::srgb(1., 0.88, 0.77), 95_000.),
        ((0.72, 1.96, -0.6), Color::srgb(1., 0.30, 0.13), 165_000.),
        ((-0.94, 1.86, 0.42), Color::srgb(0.59, 0.80, 1.), 72_000.),
    ] {
        commands.spawn((
            HomeSceneEntity,
            PointLight {
                color,
                intensity,
                range: 2.6,
                radius: 0.22,
                ..default()
            },
            Transform::from_xyz(position.0, position.1, position.2),
        ));
    }
    commands.spawn((
        HomeSceneEntity,
        MenuAssetStatus,
        super::style::label("", 13., super::style::WHITE),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(20.),
            bottom: Val::Px(18.),
            ..default()
        },
        GlobalZIndex(190),
    ));
}
#[derive(Component)]
struct MenuAssetStatus;
fn asset_status(
    server: Res<AssetServer>,
    mut backgrounds: Query<(&SceneRoot, &mut BackgroundLoad), With<MenuBackground>>,
    mut labels: Query<&mut Text, With<MenuAssetStatus>>,
) {
    for (scene, mut load) in &mut backgrounds {
        if !load.reported && server.is_loaded_with_dependencies(scene.0.id()) {
            info!(
                "Menu background ready in {:.3}s",
                load.started.elapsed().as_secs_f32()
            );
            load.reported = true;
        }
    }
    let message = if backgrounds.iter().any(|(h, _)| {
        matches!(
            server.get_load_state(h.0.id()),
            Some(bevy::asset::LoadState::Failed(_))
        )
    }) {
        "Menu scenery unavailable · Play is still available"
    } else {
        ""
    };
    for mut text in &mut labels {
        if text.0 != message {
            **text = message.into();
        }
    }
}
// Ease the portrait toward the pointer without moving the menu hit targets.
fn portrait_motion(
    windows: Query<&Window>,
    time: Res<Time>,
    mut cameras: Query<&mut Transform, With<HomeSceneCamera>>,
) {
    if crate::game::dev_flag("CSRS_DEBUG") {
        return;
    }
    let Ok(window) = windows.single() else { return };
    let size = window.size().max(Vec2::ONE);
    let pointer = window
        .cursor_position()
        .map(|p| p / size - 0.5)
        .unwrap_or_default();
    let pivot = -0.175 * (size.x / size.y).clamp(1.1, 2.4);
    let sway = 0.012 * (time.elapsed_secs() * 0.58).sin();
    let target = Vec3::new(
        pivot + pointer.x * 0.085 + sway,
        1.38 - pointer.y * 0.045,
        1.28,
    );
    for mut camera in &mut cameras {
        camera.translation = camera
            .translation
            .lerp(target, 1. - (-5. * time.delta_secs()).exp());
        camera.look_at(Vec3::new(pivot, 1.36, 0.), Vec3::Y);
    }
}

fn fit_camera(windows: Query<&Window>, mut cameras: Query<&mut Projection, With<HomeSceneCamera>>) {
    let Ok(window) = windows.single() else {
        return;
    };
    // Vertical framing is stable; narrow windows widen FOV to preserve body width.
    let ratio = window.width() / window.height().max(1.);
    for mut projection in &mut cameras {
        if let Projection::Perspective(p) = &mut *projection {
            p.fov = MENU_VERTICAL_FOV
                .to_radians()
                .max(2. * (0.36 / ratio).atan());
        }
    }
}
fn cleanup_home_scene(mut commands: Commands, query: Query<Entity, With<HomeSceneEntity>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}
fn showcase_visibility(
    tab: Res<State<super::MenuTab>>,
    mut models: Query<&mut Visibility, With<HomePlayerModel>>,
) {
    for mut visibility in &mut models {
        *visibility = if matches!(*tab.get(), super::MenuTab::Play | super::MenuTab::LoadOut) {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }
}
fn update_showcase_skin(
    mut commands: Commands,
    loadout: Res<PlayerLoadout>,
    skins: Res<SkinRegistry>,
    server: Res<AssetServer>,
    models: Query<(Entity, &Transform, &CharacterRig), With<HomePlayerModel>>,
) {
    if !loadout.is_changed() {
        return;
    }
    for (entity, transform, rig) in &models {
        if rig.0 != loadout.selected_skin {
            commands.entity(entity).despawn();
            commands.spawn((
                HomeSceneEntity,
                HomePlayerModel,
                CharacterRig(loadout.selected_skin),
                ShowcaseAnimation,
                PlayerAnimationController::default(),
                SceneRoot(server.load(skins.get(loadout.selected_skin).unwrap().model_path)),
                *transform,
            ));
        }
    }
}

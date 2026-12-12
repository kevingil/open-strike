use super::level::{LevelEntity, LoadedGameplayMapConfig};
use crate::game::{
    config::{GameConfig, GameMode},
    game::SimulationSet,
    matchplay::MatchSession,
    net::NetRole,
    player::{player::LocalPlayer, player_shooting::Shootable},
    weapons::{ShotFired, WeaponState},
    GameState,
};
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use rand::seq::SliceRandom;

pub struct TargetsPlugin;
impl Plugin for TargetsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(GameState::Playing),
            spawn_range
                .run_if(practicing)
                .run_if(|existing: Query<(), With<Target>>| existing.is_empty()),
        )
        .add_systems(
            FixedUpdate,
            update_targets
                .in_set(SimulationSet::Match)
                .run_if(in_state(GameState::Playing))
                .run_if(practicing),
        );
    }
}

fn practicing(config: Res<GameConfig>, role: Res<NetRole>) -> bool {
    config.mode == GameMode::Freemode && *role == NetRole::Local
}

#[derive(Component)]
pub struct Target(usize);

#[derive(Component)]
pub struct DeadTarget;

const COLUMNS: usize = 7;
const CELLS: usize = COLUMNS * 3;
const RADIUS: f32 = 0.21;

// The target bank follows the warehouse starting pad and fits under its catwalk.
#[derive(Resource)]
struct Range(Transform);

impl Range {
    fn position(&self, cell: usize) -> Vec3 {
        self.0.transform_point(Vec3::new(
            (cell % COLUMNS) as f32 * 0.8 - 2.4,
            0.55 + (cell / COLUMNS) as f32 * 0.7,
            -6.0,
        ))
    }
}

fn spawn_range(
    mut commands: Commands,
    map: Res<LoadedGameplayMapConfig>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let map = map.config.as_ref().expect("Loaded practice range");
    let pad = &map.spawn_points[0];
    let range = Range(
        Transform::from_translation(
            map.transform
                .to_transform()
                .transform_point(pad.position.to_vec3()),
        )
        .with_rotation(Quat::from_rotation_y(pad.rotation.to_radians())),
    );
    let material = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.16, 0.09),
        emissive: LinearRgba::rgb(3.0, 0.09, 0.03),
        perceptual_roughness: 0.34,
        ..default()
    });
    let mesh = meshes.add(Sphere::new(RADIUS));
    let cells: Vec<_> = (0..CELLS).collect();
    for &cell in cells.choose_multiple(&mut rand::thread_rng(), 5) {
        commands.spawn((
            LevelEntity,
            Collider::ball(RADIUS),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(range.position(cell)),
            Target(cell),
            Shootable,
        ));
    }
    commands.insert_resource(range);
}

fn update_targets(
    range: Res<Range>,
    mut commands: Commands,
    mut session: ResMut<MatchSession>,
    mut shots: EventReader<ShotFired>,
    mut player: Query<&mut WeaponState, With<LocalPlayer>>,
    mut targets: Query<(Entity, &mut Target, &mut Transform, Has<DeadTarget>)>,
) {
    // Preserve regular reloads, but never exhaust the practice reserve.
    if let Ok(mut weapon) = player.single_mut() {
        weapon.reserve = weapon.gun.stats().reserve;
    }

    let fired = shots.read().count() > 0;
    if !targets.iter().any(|(_, _, _, hit)| hit) {
        if fired {
            session.practice_streak = 0;
        }
        return;
    }

    // Exclude every previous cell, including the ones that just scored.
    let mut available: Vec<_> = (0..CELLS).collect();
    for (_, target, _, _) in &targets {
        available.retain(|cell| *cell != target.0);
    }
    available.shuffle(&mut rand::thread_rng());
    for (entity, mut target, mut transform, hit) in &mut targets {
        if hit {
            session.practice_hits += 1;
            session.practice_streak += 1;
            session.practice_best = session.practice_best.max(session.practice_streak);
            target.0 = available.pop().expect("More than two cells per target");
            transform.translation = range.position(target.0);
            commands.entity(entity).remove::<DeadTarget>();
        }
    }
}

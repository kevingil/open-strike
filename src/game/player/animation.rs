use super::{player_model::PlayerModel, skins::SkinId};
use crate::game::{
    assets::GameAssets,
    matchplay::Combatant,
    weapons::{WeaponState, KNIFE},
    GameState,
};
use bevy::prelude::*;
use bevy_fps_controller::controller::{FpsController, FpsControllerInput};
use bevy_rapier3d::prelude::Velocity;

pub const CLIP_NAMES: &[&str] = &[
    "idle_rifle",
    "walk_forward",
    "walk_backward",
    "run_forward",
    "strafe_left",
    "strafe_right",
    "fire_rifle",
    "reload_rifle",
    "jump",
    "crouch_idle",
    "crouch_walk",
    "death",
];
#[derive(Component)]
pub struct CharacterRig(pub SkinId);
/// Full-body menu playback, excluded from gameplay masking.
#[derive(Component)]
pub struct ShowcaseAnimation;
#[derive(Resource, Default)]
pub struct SharedAnimations {
    pub graph: Handle<AnimationGraph>,
    pub nodes: Vec<AnimationNodeIndex>,
    pub count: usize,
    profiles: Vec<Handle<AnimationGraph>>,
    showcase: Vec<(Handle<AnimationGraph>, AnimationNodeIndex)>,
    lower: Vec<AnimationNodeIndex>,
    upper: Vec<AnimationNodeIndex>,
}
impl SharedAnimations {
    #[cfg(any(debug_assertions, feature = "dev-tools"))]
    pub(crate) fn preview(
        &self,
        skin: SkinId,
        index: usize,
    ) -> Option<(Handle<AnimationGraph>, AnimationNodeIndex)> {
        let profile = usize::from(skin == SkinId::Police);
        if index == 0 {
            self.showcase.get(profile).cloned()
        } else {
            Some((
                self.profiles.get(profile)?.clone(),
                *self.nodes.get(index - 1)?,
            ))
        }
    }

    pub fn get_by_index(&self, index: usize) -> AnimationNodeIndex {
        self.nodes
            .get(index)
            .copied()
            .unwrap_or(AnimationNodeIndex::new(0))
    }
}
// Discriminants address the lower and upper mask tables in prepare_graphs.
#[derive(Clone, Copy, Default, PartialEq)]
enum Gait {
    #[default]
    Idle = 0,
    Forward = 1,
    Backward = 2,
    Run = 3,
    Left = 4,
    Right = 5,
    Jump = 8,
    Crouch = 9,
    CrouchWalk = 10,
}

#[derive(Clone, Copy, Default, PartialEq)]
enum Action {
    Fire,
    Reload,
    #[default]
    Hold,
    Knife,
    Slash,
    Draw,
}

#[derive(Component, Default)]
pub struct PlayerAnimationController {
    pub animation_player_entity: Option<Entity>,
    gait: Gait,
    stride_rate: f32,
    action: Action,
    action_rate: f32,
    last_shot: u64,
    last_slash: u64,
    fire_remaining: f32,
    restart_action: bool,
    dead: bool,
    unarmed: bool,
}

impl PlayerAnimationController {
    pub(crate) fn follow_escort(&mut self, speed: f32, waiting: bool) {
        self.unarmed = true;
        self.gait = if waiting {
            Gait::Crouch
        } else if speed < 0.25 {
            Gait::Idle
        } else if speed < 3.8 {
            Gait::Forward
        } else {
            Gait::Run
        };
        self.stride_rate = match self.gait {
            Gait::Forward => (speed / 2.6).clamp(0.6, 1.4),
            Gait::Run => (speed / 5.2).clamp(0.75, 1.4),
            _ => 1.0,
        };
    }
}

pub fn load_shared_animations(mut commands: Commands) {
    commands.init_resource::<SharedAnimations>();
}
pub fn prepare_graphs(
    assets: Option<Res<GameAssets>>,
    gltfs: Res<Assets<Gltf>>,
    scenes: Res<Assets<Scene>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut shared: ResMut<SharedAnimations>,
) {
    if shared.count > 0 {
        return;
    }
    let Some(assets) = assets else {
        return;
    };
    let mut profiles = Vec::new();
    let mut showcase = Vec::new();
    let mut nodes = Vec::new();
    let mut lower = Vec::new();
    let mut upper = Vec::new();
    for (profile_index, handle) in assets.skins.iter().enumerate() {
        let Some(gltf) = gltfs.get(handle) else {
            return;
        };
        let Some(clips) = CLIP_NAMES
            .iter()
            .map(|name| gltf.named_animations.get(*name).cloned())
            .collect::<Option<Vec<_>>>()
        else {
            return;
        };
        let Some(scene) = scenes.get(&gltf.scenes[0]) else {
            return;
        };
        let (mut graph, indices) = AnimationGraph::from_clips(clips.clone());
        nodes = indices;
        for entity in scene.world.iter_entities() {
            let Some(target) = entity.get::<bevy::animation::AnimationTarget>() else {
                continue;
            };
            let mut current = entity.id();
            let mut is_upper = false;
            loop {
                if scene
                    .world
                    .get::<Name>(current)
                    .is_some_and(|n| n.as_str() == "mixamorig:Spine")
                {
                    is_upper = true;
                    break;
                }
                let Some(parent) = scene.world.get::<ChildOf>(current) else {
                    break;
                };
                current = parent.parent();
            }
            graph.add_target_to_mask_group(target.id, if is_upper { 0 } else { 1 });
        }
        lower = clips
            .iter()
            .map(|clip| graph.add_clip_with_mask(clip.clone(), 1, 1.0, graph.root))
            .collect();
        upper = [6, 7, 0]
            .iter()
            .map(|index| graph.add_clip_with_mask(clips[*index].clone(), 2, 1.0, graph.root))
            .collect();
        let Some(knife) = gltfs.get(&assets.knife_poses[profile_index]) else {
            return;
        };
        for name in ["idle_knife", "slash_knife", "draw_knife"] {
            let Some(clip) = knife.named_animations.get(name) else {
                return;
            };
            upper.push(graph.add_clip_with_mask(clip.clone(), 2, 1.0, graph.root));
        }
        let clip = gltf
            .named_animations
            .get("menu_hold_rifle")
            .cloned()
            .unwrap_or_else(|| {
                warn!("Missing menu_hold_rifle: showcase using rifle idle fallback");
                clips[0].clone()
            });
        let (menu_graph, menu_node) = AnimationGraph::from_clip(clip);
        showcase.push((graphs.add(menu_graph), menu_node));
        profiles.push(graphs.add(graph));
    }
    shared.graph = profiles[0].clone();
    shared.nodes = nodes;
    shared.count = CLIP_NAMES.len();
    shared.profiles = profiles;
    shared.showcase = showcase;
    shared.lower = lower;
    shared.upper = upper;
}

pub fn setup_animation_player(
    mut commands: Commands,
    shared: Res<SharedAnimations>,
    parents: Query<&ChildOf>,
    mut animations: Query<(Entity, &mut AnimationPlayer)>,
    mut roots: Query<(
        Entity,
        &CharacterRig,
        &mut PlayerAnimationController,
        Option<&ShowcaseAnimation>,
    )>,
) {
    if shared.count == 0 {
        return;
    }
    for (root, rig, mut controller, showcase) in &mut roots {
        if controller.animation_player_entity.is_some() {
            continue;
        }
        for (entity, mut player) in &mut animations {
            let mut current = entity;
            while let Ok(parent) = parents.get(current) {
                current = parent.parent();
                if current == root {
                    let profile = if rig.0 == SkinId::Soldier { 0 } else { 1 };
                    commands
                        .entity(entity)
                        .insert(AnimationGraphHandle(if showcase.is_some() {
                            shared.showcase[profile].0.clone()
                        } else {
                            shared.profiles[profile].clone()
                        }));
                    if showcase.is_some() {
                        player.stop_all();
                        player.play(shared.showcase[profile].1).repeat();
                    }
                    controller.animation_player_entity = Some(entity);
                    break;
                }
            }
            if controller.animation_player_entity.is_some() {
                break;
            }
        }
    }
}

pub fn detect_animation_state(
    time: Res<Time>,
    state: Res<State<GameState>>,
    mut models: Query<(&mut PlayerAnimationController, &PlayerModel)>,
    actors: Query<(
        &Combatant,
        &Velocity,
        &FpsController,
        &FpsControllerInput,
        &WeaponState,
    )>,
) {
    if *state.get() != GameState::Playing {
        return;
    }
    for (mut animation, model) in &mut models {
        let Ok((actor, velocity, controller, input, weapon)) = actors.get(model.logical_entity)
        else {
            continue;
        };
        animation.dead = !actor.alive();
        // Mirrored players send velocity even when their input has no direction.
        let local = Quat::from_rotation_y(-controller.yaw) * velocity.linvel;
        let speed = local.xz().length();
        let (gait, nominal_speed) = if controller.ground_tick == 0
            && (local.y.abs() > 0.7 || (animation.gait == Gait::Jump && local.y != 0.0))
        {
            (Gait::Jump, None)
        } else if speed < 0.3 {
            (
                if input.crouch {
                    Gait::Crouch
                } else {
                    Gait::Idle
                },
                None,
            )
        } else if input.crouch {
            (Gait::CrouchWalk, Some(controller.crouched_speed))
        } else if local.x.abs() > local.z.abs() {
            (
                if local.x < 0.0 {
                    Gait::Left
                } else {
                    Gait::Right
                },
                Some(controller.walk_speed),
            )
        } else if local.z > 0.0 {
            (Gait::Backward, Some(controller.walk_speed))
        } else if speed > controller.walk_speed + 0.2 {
            (Gait::Run, Some(controller.run_speed))
        } else {
            (Gait::Forward, Some(controller.walk_speed))
        };
        animation.gait = gait;
        animation.stride_rate =
            nominal_speed.map_or(1.0, |reference| (speed / reference).clamp(0.55, 1.45));

        // The flash is shorter than a fire clip and can fall between snapshots.
        let fired = weapon.shots > animation.last_shot;
        animation.fire_remaining = if weapon.active.is_knife()
            || animation.dead
            || weapon.shots < animation.last_shot
            || weapon.equip_remaining > 0.0
        {
            0.0
        } else if fired {
            8.0 / 30.0
        } else {
            (animation.fire_remaining - time.delta_secs()).max(0.0)
        };
        let (action, rate) = if weapon.active.is_knife() {
            if weapon.equip_remaining > 0.0 {
                (Action::Draw, (11.0 / 30.0) / KNIFE.equip_seconds)
            } else if weapon.knife_remaining > 0.0 {
                (
                    Action::Slash,
                    (17.0 / 30.0) / (KNIFE.windup + KNIFE.recovery),
                )
            } else {
                (Action::Knife, 1.0)
            }
        } else if weapon.reload_remaining > 0.0 {
            (Action::Reload, 3.3 / weapon.active.stats().reload_seconds)
        } else if animation.fire_remaining > 0.0 {
            (Action::Fire, 1.0)
        } else {
            (Action::Hold, 1.0)
        };
        animation.restart_action = action != animation.action
            || (action == Action::Fire && fired)
            || (action == Action::Slash && weapon.slashes != animation.last_slash);
        animation.last_shot = weapon.shots;
        animation.last_slash = weapon.slashes;
        animation.action = action;
        animation.action_rate = rate;
    }
}

// Bevy's AnimationTransitions has one main clip. The two masked layers must
// fade independently so changing direction never restarts an arm action.
fn blend_layer(
    player: &mut AnimationPlayer,
    layer: &[AnimationNodeIndex],
    next: usize,
    blend: f32,
    rate: f32,
    looping: bool,
    restart: bool,
) {
    let mut outgoing = 0.0;
    for &node in layer {
        if node == layer[next] {
            continue;
        }
        if let Some(active) = player.animation_mut(node) {
            let weight = active.weight() * (1.0 - blend);
            if weight < 0.005 {
                player.stop(node);
            } else {
                active.set_weight(weight);
                outgoing += weight;
            }
        }
    }
    let active = player.play(layer[next]);
    if restart {
        active.replay();
    }
    if looping {
        active.repeat();
    }
    active
        .set_speed(rate)
        .set_weight((1.0 - outgoing).clamp(0.0, 1.0));
}

pub fn update_player_animations(
    time: Res<Time>,
    state: Res<State<GameState>>,
    shared: Res<SharedAnimations>,
    controllers: Query<&PlayerAnimationController, Without<ShowcaseAnimation>>,
    mut players: Query<&mut AnimationPlayer>,
) {
    if shared.count == 0 || *state.get() != GameState::Playing {
        return;
    }
    for controller in &controllers {
        let Some(entity) = controller.animation_player_entity else {
            continue;
        };
        let Ok(mut player) = players.get_mut(entity) else {
            continue;
        };
        if controller.unarmed {
            blend_layer(
                &mut player,
                &shared.nodes,
                controller.gait as usize,
                1.0 - (-14.0 * time.delta_secs()).exp(),
                controller.stride_rate,
                true,
                false,
            );
            continue;
        }
        let death = shared.nodes[11];
        if controller.dead {
            if !player.is_playing_animation(death) {
                player.stop_all().start(death);
            }
            continue;
        }
        player.stop(death);
        let dt = time.delta_secs();
        blend_layer(
            &mut player,
            &shared.lower,
            controller.gait as usize,
            1.0 - (-20.0 * dt).exp(),
            controller.stride_rate,
            controller.gait != Gait::Jump,
            false,
        );
        let response = if controller.action == Action::Fire {
            65.0
        } else {
            28.0
        };
        blend_layer(
            &mut player,
            &shared.upper,
            controller.action as usize,
            1.0 - (-response * dt).exp(),
            controller.action_rate,
            matches!(controller.action, Action::Hold | Action::Knife),
            controller.restart_action,
        );
    }
}

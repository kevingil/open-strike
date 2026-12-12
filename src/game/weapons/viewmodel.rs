mod catalog;
mod dual;
mod motion;
mod support;
pub use dual::animate as animate_dual;
pub use support::align_support_arm;

use super::{WeaponState, KNIFE};
use crate::game::{
    assets::GameAssets,
    config::WeaponId,
    matchplay::Combatant,
    player::{player::PlayerEntity, player_model::PlayerModel, skins::SkinId},
};
use bevy::{
    asset::RenderAssetUsages,
    color::ColorToPacked,
    core_pipeline::tonemapping::Tonemapping,
    prelude::*,
    render::{
        camera::{ClearColorConfig, Exposure},
        render_resource::{
            Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
        },
        view::RenderLayers,
    },
};
use bevy_fps_controller::controller::{FpsController, FpsControllerInput, RenderPlayer};
use bevy_rapier3d::prelude::Velocity;
use catalog::RigPart;
use motion::ViewMotion;

// Stretch the native 1.33-second holding loop to four seconds.
const KNIFE_IDLE_SPEED: f32 = 1.0 / 3.0;

#[derive(Component)]
pub struct ViewModel {
    actor: Entity,
    weapon_id: WeaponId,
    skin_index: usize,
    dual_side: Option<u64>,
    last_action: u64,
    equipped: Option<(WeaponId, u64, u32)>,
    first_person: bool,
    player: Option<Entity>,
    last_reload: bool,
    last_shot: u64,
    nodes: Vec<AnimationNodeIndex>,
    reload_duration: f32,
    slash_duration: f32,
}

impl ViewModel {
    fn new(actor: Entity, weapon_id: WeaponId, skin: Option<usize>) -> Self {
        Self {
            actor,
            weapon_id,
            skin_index: skin.unwrap_or(0),
            first_person: skin.is_some(),
            player: None,
            dual_side: None,
            last_action: 0,
            equipped: None,
            last_reload: false,
            last_shot: 0,
            nodes: Vec::new(),
            reload_duration: 0.0,
            slash_duration: 0.0,
        }
    }
}

#[derive(Component)]
pub struct LayersBound;
#[derive(Component)]
pub struct WorldWeapon;
#[derive(Component)]
pub struct FlashBound;
#[derive(Component)]
pub struct MuzzleFlash {
    dual_side: Option<u64>,
    actor: Entity,
    weapon_id: WeaponId,
    last_shot: u64,
}

// Three feathered fans keep the brief glow visible from both cameras.
// Zero alpha at the rim lets the scene show through between the streaks.
fn flash_sprite() -> Mesh {
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut colors = Vec::new();
    for (u, v) in [(Vec3::X, Vec3::Y), (Vec3::Y, Vec3::Z), (Vec3::Z, Vec3::X)] {
        let edge = |i: usize| {
            let angle = (i % 32) as f32 * std::f32::consts::TAU / 32.;
            let radius = if i % 4 == 0 {
                0.048
            } else {
                0.017 + 0.006 * angle.sin()
            };
            (u * angle.cos() + v * angle.sin()) * radius
        };
        for i in 0..32 {
            for point in [Vec3::ZERO, edge(i), edge(i + 1)] {
                positions.push(point.to_array());
                normals.push(u.cross(v).to_array());
                colors.push(if point == Vec3::ZERO {
                    [2.8_f32, 1.85, 0.69, 0.92]
                } else {
                    [0.93, 0.14, 0.012, 0.]
                });
            }
        }
    }
    Mesh::new(
        bevy::render::render_resource::PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

pub fn bind_muzzles(
    mut commands: Commands,
    models: Query<(Entity, &ViewModel), (With<LayersBound>, Without<FlashBound>)>,
    children: Query<&Children>,
    names: Query<&Name>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut shared: Local<Option<(Handle<Mesh>, Handle<StandardMaterial>)>>,
) {
    let (mesh, material) = shared
        .get_or_insert_with(|| {
            (
                meshes.add(flash_sprite()),
                materials.add(StandardMaterial {
                    alpha_mode: AlphaMode::Add,
                    cull_mode: None,
                    unlit: true,
                    ..default()
                }),
            )
        })
        .clone();
    for (root, model) in &models {
        if model.weapon_id.is_knife() {
            commands.entity(root).insert(FlashBound);
            continue;
        }
        if let Some(socket) = children
            .iter_descendants(root)
            .find(|e| names.get(*e).is_ok_and(|n| n.as_str() == "Muzzle"))
        {
            commands.entity(socket).with_child((
                bevy::pbr::NotShadowCaster,
                MuzzleFlash {
                    dual_side: model.dual_side,
                    actor: model.actor,
                    weapon_id: model.weapon_id,
                    last_shot: 0,
                },
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(catalog::flash_offset(model.weapon_id))
                    .with_scale(Vec3::new(1.0, 1.0, 2.5)),
                Visibility::Hidden,
                RenderLayers::layer(if model.first_person { 1 } else { 0 }),
                bevy::render::view::NoFrustumCulling,
            ));
            commands.entity(root).insert(FlashBound);
        }
    }
}
pub fn animate_flashes(
    weapons: Query<(&WeaponState, &Combatant)>,
    mut flashes: Query<(&mut MuzzleFlash, &mut Visibility, &mut Transform)>,
) {
    for (mut flash, mut visibility, mut pose) in &mut flashes {
        *visibility = if weapons.get(flash.actor).is_ok_and(|(w, a)| {
            if !a.alive() || w.active != flash.weapon_id {
                return false;
            }
            // A long display frame can cover the entire bright interval.
            // Still present one pulse if the event is fresh.
            let fresh = w.shots > flash.last_shot && w.flash_remaining > 0.0;
            if w.shots != flash.last_shot {
                flash.last_shot = w.shots;
                pose.rotation = Quat::from_rotation_z((w.shots % 19) as f32 * 2.4);
            }
            (fresh || w.flash_remaining > 0.035)
                && flash.dual_side.is_none_or(|side| side == w.shots % 2)
        }) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

/// Framing is independent of world FOV and hit-query origins.
fn profile(id: WeaponId) -> Transform {
    if id.is_knife() {
        // Native reference centimetres, viewed from (0, 10, 32) in Blender.
        let tilt = Quat::from_rotation_x((13.0_f32 / 40.0).atan());
        let mut translation = tilt * Vec3::new(0.0, -0.32, -0.10) + Vec3::Y * 0.075;
        if id == WeaponId::Karambit {
            // Lower both arms together by 20% of the existing downward offset.
            translation.y *= 1.20;
        }
        Transform {
            translation,
            rotation: tilt * Quat::from_rotation_y(std::f32::consts::PI),
            scale: Vec3::splat(0.01),
        }
    } else {
        // The AKM reference rig is authored in source units around its camera.
        Transform::from_xyz(-0.005, -0.05, 0.0)
            .with_rotation(
                Quat::from_rotation_x(2_f32.to_radians())
                    * Quat::from_rotation_y(std::f32::consts::PI),
            )
            .with_scale(Vec3::splat(0.025))
    }
}

pub fn spawn(
    commands: &mut Commands,
    assets: &GameAssets,
    gltfs: &Assets<Gltf>,
    actor: Entity,
    world_camera: Entity,
    skin: SkinId,
) {
    let skin_index = match skin {
        SkinId::Soldier => 0,
        SkinId::Police => 1,
    };
    let mut roots = Vec::new();
    commands.entity(actor).insert(ViewMotion::default());
    for weapon_id in WeaponId::ALL.into_iter().filter(|id| id.has_viewmodel()) {
        let handle = assets.view(weapon_id, skin_index);
        let framing = profile(weapon_id);
        roots.push(
            commands
                .spawn((
                    SceneRoot(gltfs.get(handle).unwrap().scenes[0].clone()),
                    framing,
                    ViewModel::new(actor, weapon_id, Some(skin_index)),
                    Visibility::Hidden,
                ))
                .id(),
        );
    }
    let light = commands
        .spawn((
            PointLight {
                intensity: 1000.0,
                range: 4.0,
                shadows_enabled: false,
                ..default()
            },
            ViewModelLight(actor),
            Transform::from_xyz(-0.3, 0.5, -0.2),
            RenderLayers::layer(1),
        ))
        .id();
    commands
        .spawn((
            PlayerEntity,
            ViewModelCamera {
                actor,
                world_camera,
            },
            Camera3d::default(),
            #[cfg(not(target_arch = "wasm32"))]
            Msaa::Off,
            Camera {
                order: 1,
                is_active: !crate::game::dev_flag("CSRS_OBSERVER"),
                clear_color: ClearColorConfig::None,
                hdr: true,
                ..default()
            },
            Projection::Perspective(PerspectiveProjection {
                fov: 75_f32.to_radians(),
                near: 0.01,
                far: 10.0,
                ..default()
            }),
            Exposure::default(),
            AmbientLight::default(),
            RenderPlayer {
                logical_entity: actor,
            },
            RenderLayers::layer(1),
        ))
        .add_children(&roots)
        .add_child(light);
}
pub fn bind_scenes(
    mut commands: Commands,
    assets: Res<GameAssets>,
    gltfs: Res<Assets<Gltf>>,
    nodes: Res<Assets<bevy::gltf::GltfNode>>,
    meshes: Res<Assets<bevy::gltf::GltfMesh>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    clips_store: Res<Assets<AnimationClip>>,
    descendants: Query<&Children>,
    mut players: Query<&mut AnimationPlayer>,
    names: Query<&Name>,
    mut models: Query<(Entity, &mut ViewModel), Without<LayersBound>>,
    characters: Query<
        (
            Entity,
            Option<&PlayerModel>,
            Option<&crate::game::player::animation::ShowcaseAnimation>,
        ),
        (
            With<crate::game::player::animation::CharacterRig>,
            Without<WorldWeapon>,
        ),
    >,
) {
    let Some(_) = gltfs.get(&assets.gun) else {
        return;
    };
    for (character, model, showcase) in &characters {
        // Noncombatant rigs use the same animation graph without equipment.
        if model.is_none() && showcase.is_none() {
            continue;
        }
        let socket = if showcase.is_some() {
            "MenuWeaponSocket"
        } else {
            "mixamorig:RightHand"
        };
        for entity in descendants.iter_descendants(character) {
            if names.get(entity).is_ok_and(|n| n.as_str() == socket) {
                // The menu pose is authored for the AK. Other catalog assets
                // must not delay or prevent its attachment.
                let wanted: Vec<WeaponId> = if cfg!(feature = "web") {
                    let mut ids: Vec<WeaponId> = assets.worlds.keys().copied().collect();
                    if showcase.is_some() {
                        ids.retain(|weapon_id| *weapon_id == WeaponId::AK47);
                    }
                    ids
                } else {
                    WeaponId::ALL
                        .into_iter()
                        .filter(|weapon_id| showcase.is_none() || *weapon_id == WeaponId::AK47)
                        .collect()
                };
                if wanted
                    .iter()
                    .copied()
                    .any(|weapon_id| gltfs.get(assets.world(weapon_id)).is_none())
                {
                    break;
                }
                if let (Some(model), Some(gun)) = (model, gltfs.get(&assets.gun)) {
                    let socket = catalog::grip(WeaponId::AK47, gun, &nodes);
                    support::bind(
                        &mut commands,
                        character,
                        model.logical_entity,
                        entity,
                        Some(socket.rotation),
                        &descendants,
                        &names,
                    );
                }
                for weapon_id in wanted {
                    let handle = assets.world(weapon_id);
                    let Some(asset) = gltfs.get(handle) else {
                        continue;
                    };
                    if weapon_id == WeaponId::DualBerettas {
                        if let Some(model) = model {
                            dual::attach(
                                &mut commands,
                                character,
                                model.logical_entity,
                                None,
                                asset,
                                &meshes,
                                &descendants,
                                &names,
                            );
                        }
                        continue;
                    }
                    commands.entity(entity).with_child((
                        SceneRoot(asset.scenes[0].clone()),
                        catalog::world_pose(
                            weapon_id,
                            asset,
                            &assets,
                            &gltfs,
                            &nodes,
                            showcase.is_some(),
                        ),
                        ViewModel::new(
                            model.map(|m| m.logical_entity).unwrap_or(character),
                            weapon_id,
                            None,
                        ),
                        if showcase.is_some() {
                            Visibility::Inherited
                        } else {
                            Visibility::Hidden
                        },
                    ));
                }
                commands.entity(character).insert(WorldWeapon);
                break;
            }
        }
    }
    for (root, mut model) in &mut models {
        // SceneRoot children arrive asynchronously. Never mark an empty
        // hierarchy bound or its future meshes stay on the world layer.
        if descendants.get(root).is_err() {
            continue;
        }
        for entity in descendants.iter_descendants(root) {
            // The catalog camera accessory blocks the eye camera and clips
            // through the character's head during third-person reloads.
            if model.weapon_id == WeaponId::G3sg1
                && names.get(entity).is_ok_and(|n| n.as_str() == "Object_4")
            {
                commands.entity(entity).insert(Visibility::Hidden);
            }
            commands
                .entity(entity)
                .insert(RenderLayers::layer(if model.first_person { 1 } else { 0 }));
        }
        if !model.weapon_id.has_viewmodel() || (model.weapon_id.is_knife() && !model.first_person) {
            commands.entity(root).insert((
                RenderLayers::layer(if model.first_person { 1 } else { 0 }),
                LayersBound,
            ));
            continue;
        }
        let handle = if model.first_person {
            assets.view(model.weapon_id, model.skin_index)
        } else {
            assets.world(model.weapon_id)
        };
        let Some(gltf) = gltfs.get(handle) else {
            continue;
        };
        let clip_names = if model.weapon_id == WeaponId::AK47 {
            ["idle_rifle", "fire_rifle", "reload_rifle"]
        } else {
            ["idle_knife", "slash_knife", "draw_knife"]
        };
        let Some(clips) = clip_names
            .iter()
            .map(|name| gltf.named_animations.get(*name).cloned())
            .collect::<Option<Vec<_>>>()
        else {
            continue;
        };
        let Some(player) = descendants
            .iter_descendants(root)
            .find(|e| players.contains(*e))
        else {
            continue;
        };
        if model.first_person {
            if model.weapon_id == WeaponId::AK47 {
                if let Some(pair) = assets
                    .worlds
                    .get(&WeaponId::DualBerettas)
                    .and_then(|handle| gltfs.get(handle))
                {
                    dual::attach(
                        &mut commands,
                        root,
                        model.actor,
                        Some(model.skin_index),
                        pair,
                        &meshes,
                        &descendants,
                        &names,
                    );
                }
            }
            catalog::attach(
                &mut commands,
                root,
                &model,
                &assets,
                &gltfs,
                &nodes,
                &descendants,
                &names,
            );
        } else if model.weapon_id == WeaponId::AK47 {
            let find = |name: &str| {
                descendants
                    .iter_descendants(root)
                    .find(|e| names.get(*e).is_ok_and(|n| n.as_str() == name))
            };
            if let (Some(socket), Some(prop)) = (find("WeaponGrip"), find("Magazine")) {
                commands
                    .entity(model.actor)
                    .insert(support::ReloadProp { socket, prop });
            }
        }
        model.slash_duration = clips_store
            .get(&clips[1])
            .map(AnimationClip::duration)
            .unwrap_or(0.0);
        model.reload_duration = clips_store
            .get(&clips[2])
            .map(AnimationClip::duration)
            .unwrap_or(0.0);
        let (graph, nodes) = AnimationGraph::from_clips(clips);
        let mut transitions = AnimationTransitions::new();
        if let Ok(mut animation) = players.get_mut(player) {
            // Register idle with the transition owner; starting it directly
            // leaves an untracked loop blending over every fire/reload action.
            transitions
                .play(&mut animation, nodes[0], std::time::Duration::ZERO)
                .set_speed(if model.weapon_id.is_knife() {
                    KNIFE_IDLE_SPEED
                } else {
                    1.0
                })
                .repeat();
        }
        commands
            .entity(player)
            .insert((AnimationGraphHandle(graphs.add(graph)), transitions));
        for entity in descendants.iter_descendants(root) {
            commands
                .entity(entity)
                .insert(RenderLayers::layer(if model.first_person { 1 } else { 0 }));
            if model.first_person {
                commands
                    .entity(entity)
                    .insert(bevy::render::view::NoFrustumCulling);
            }
        }
        commands.entity(root).insert((
            RenderLayers::layer(if model.first_person { 1 } else { 0 }),
            LayersBound,
        ));
        model.player = Some(player);
        model.nodes = nodes;
    }
}
pub fn animate_viewmodel(
    time: Res<Time>,
    mut motion: Query<(
        &mut ViewMotion,
        &FpsController,
        &FpsControllerInput,
        &Velocity,
    )>,
    mut parts: Query<(&RigPart, &mut Visibility), Without<ViewModel>>,
    mut models: Query<(
        &mut ViewModel,
        &mut Visibility,
        &mut Transform,
        Option<&LayersBound>,
    )>,
    weapons: Query<(&WeaponState, &Combatant)>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
) {
    for (part, mut visibility) in &mut parts {
        *visibility = if part.visible(&weapons) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    for (mut model, mut visibility, mut transform, bound) in &mut models {
        if bound.is_none() {
            *visibility = Visibility::Hidden;
            continue;
        }
        let Ok((weapon, actor)) = weapons.get(model.actor) else {
            continue;
        };
        let rig = model.first_person && model.weapon_id.has_viewmodel();
        let visible = actor.alive()
            && model.weapon_id
                == if rig {
                    catalog::rig(weapon.active)
                } else {
                    weapon.active
                };
        if visible && rig {
            if let Ok((mut movement, controller, input, velocity)) = motion.get_mut(model.actor) {
                *transform = movement.pose(
                    model.weapon_id,
                    actor,
                    weapon,
                    controller,
                    input,
                    velocity.linvel,
                    time.delta_secs(),
                );
            }
        }
        *visibility = if visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        let Some(entity) = model.player else {
            continue;
        };
        let Ok((mut player, mut transitions)) = players.get_mut(entity) else {
            continue;
        };
        if !visible {
            if model.equipped.take().is_some() || !player.all_finished() {
                player.stop_all();
            }
            continue;
        }
        // Loadout replacements can reuse an equip count and the same armature.
        // Discard outgoing clips and their pending fades together.
        let identity = (weapon.active, weapon.equips, actor.respawn_seq);
        let changed = model.equipped != Some(identity);
        if changed {
            model.equipped = Some(identity);
            model.last_reload = false;
            model.last_shot = weapon.shots;
            player.stop_all();
            *transitions = AnimationTransitions::new();
        }
        if model.weapon_id.is_knife() {
            if changed {
                transitions
                    .play(&mut player, model.nodes[2], std::time::Duration::ZERO)
                    .set_speed(model.reload_duration / KNIFE.equip_seconds)
                    .replay();
            } else if model.last_action != weapon.slashes {
                transitions
                    .play(&mut player, model.nodes[1], std::time::Duration::ZERO)
                    .set_speed(model.slash_duration / (KNIFE.windup + KNIFE.recovery))
                    .replay();
            } else if player.all_finished() {
                transitions
                    .play(
                        &mut player,
                        model.nodes[0],
                        std::time::Duration::from_secs_f32(0.08),
                    )
                    .set_speed(KNIFE_IDLE_SPEED)
                    .repeat();
            }
            model.last_action = weapon.slashes;
            continue;
        }
        if changed {
            transitions
                .play(&mut player, model.nodes[0], std::time::Duration::ZERO)
                .repeat();
        }
        // The paired pose animates each wrist separately after the idle clip.
        if weapon.active == WeaponId::DualBerettas {
            model.last_shot = weapon.shots;
            continue;
        }
        let reloading = weapon.reload_remaining > 0.0;
        if reloading && !model.last_reload {
            let active = transitions.play(
                &mut player,
                model.nodes[2],
                std::time::Duration::from_secs_f32(0.08),
            );
            let duration = weapon.active.stats().reload_seconds;
            let elapsed = (duration - weapon.reload_remaining - time.delta_secs()).max(0.0);
            let rate = model.reload_duration / duration;
            active.set_speed(rate).set_seek_time(elapsed * rate);
        } else if !reloading && model.last_shot < weapon.shots {
            transitions
                .play(&mut player, model.nodes[1], std::time::Duration::ZERO)
                .replay();
        } else if !reloading
            && (model.last_reload || weapon.shots < model.last_shot || player.all_finished())
        {
            transitions
                .play(
                    &mut player,
                    model.nodes[0],
                    std::time::Duration::from_secs_f32(0.1),
                )
                .repeat();
        }
        model.last_reload = reloading;
        model.last_shot = weapon.shots;
    }
}

#[derive(Component)]
pub struct ViewModelCamera {
    actor: Entity,
    world_camera: Entity,
}

#[derive(Component)]
pub struct ViewModelLight(Entity);

pub fn frame_camera(
    weapons: Query<&WeaponState>,
    ambient: Res<AmbientLight>,
    world_cameras: Query<(&Exposure, &Tonemapping), Without<ViewModelCamera>>,
    mut cameras: Query<(
        &ViewModelCamera,
        &mut Projection,
        &mut AmbientLight,
        &mut Exposure,
        &mut Tonemapping,
    )>,
    mut lights: Query<(&ViewModelLight, &mut PointLight)>,
) {
    for (owner, mut light) in &mut lights {
        if let Ok(weapon) = weapons.get(owner.0) {
            // The rifle's glove seams and receiver need a camera-local key;
            // world sunlight belongs to layer 0 and cannot light these meshes.
            light.intensity = if weapon.active.is_knife() {
                1000.0
            } else {
                70_000.0
            };
            light.radius = if !weapon.active.is_knife() { 0.25 } else { 0.0 };
        }
    }
    for (camera, mut projection, mut lighting, mut exposure, mut tonemapping) in &mut cameras {
        // Composite the arms with the same exposure and color response as the world.
        if let Ok((world_exposure, world_tonemapping)) = world_cameras.get(camera.world_camera) {
            *exposure = *world_exposure;
            *tonemapping = *world_tonemapping;
        }
        *lighting = ambient.clone();
        if let (Ok(weapon), Projection::Perspective(p)) =
            (weapons.get(camera.actor), &mut *projection)
        {
            p.fov = if weapon.active.is_knife() {
                // Keep both hands framed on narrower windows as well as 16:9.
                let vertical = 55_f32.to_radians();
                vertical.max(2.0 * ((vertical * 0.5).tan() * (16.0 / 9.0) / p.aspect_ratio).atan())
            } else {
                // Hold the same lens throughout the authored reload.
                55_f32.to_radians()
            };
        }
    }
}

/// Karambit sky brightness relative to the map's ambient light.
const KARAMBIT_SKY_GAIN: f32 = 5.0;

/// Ambient light alone renders the karambit's satin steel flat gray, so it
/// reflects a soft sky locked to the view camera and shaped around its held pose.
pub fn reflect_karambit_steel(
    mut commands: Commands,
    weapons: Query<&WeaponState>,
    ambient: Res<AmbientLight>,
    mut cameras: Query<(Entity, &ViewModelCamera, Option<&mut EnvironmentMapLight>)>,
    mut images: ResMut<Assets<Image>>,
    mut sky: Local<Option<EnvironmentMapLight>>,
) {
    for (entity, camera, reflection) in &mut cameras {
        let intensity = ambient.brightness
            * match weapons.get(camera.actor) {
                Ok(weapon) if weapon.active == WeaponId::Karambit => KARAMBIT_SKY_GAIN,
                Ok(weapon) if !weapon.active.has_viewmodel() => 0.55,
                _ => 0.0,
            };
        match reflection {
            Some(mut reflection) => reflection.intensity = intensity,
            None => {
                let sky = sky.get_or_insert_with(|| karambit_sky(&mut images)).clone();
                commands
                    .entity(entity)
                    .insert(EnvironmentMapLight { intensity, ..sky });
            }
        }
    }
}

fn karambit_sky(images: &mut Assets<Image>) -> EnvironmentMapLight {
    const SIZE: u32 = 32;
    let mut cube = |size: u32, data: Vec<u8>| {
        let mut image = Image::new(
            Extent3d {
                width: size,
                height: size,
                depth_or_array_layers: 6,
            },
            TextureDimension::D2,
            data,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        image.texture_view_descriptor = Some(TextureViewDescriptor {
            dimension: Some(TextureViewDimension::Cube),
            ..default()
        });
        images.add(image)
    };
    let mut data = Vec::with_capacity((SIZE * SIZE * 6 * 4) as usize);
    for face in 0..6 {
        for row in 0..SIZE {
            for column in 0..SIZE {
                let s = (column as f32 + 0.5) / SIZE as f32 * 2.0 - 1.0;
                let t = (row as f32 + 0.5) / SIZE as f32 * 2.0 - 1.0;
                // Cubemap face axes, with z flipped the way Bevy samples them.
                let direction = match face {
                    0 => Vec3::new(1.0, -t, s),
                    1 => Vec3::new(-1.0, -t, -s),
                    2 => Vec3::new(s, 1.0, -t),
                    3 => Vec3::new(s, -1.0, t),
                    4 => Vec3::new(s, -t, -1.0),
                    _ => Vec3::new(-s, -t, 1.0),
                }
                .normalize();
                data.extend_from_slice(&Srgba::from(sky_radiance(direction)).to_u8_array());
            }
        }
    }
    let specular_map = cube(SIZE, data);
    let diffuse_map = cube(1, [0, 0, 0, 255].repeat(6));
    EnvironmentMapLight {
        diffuse_map,
        specular_map,
        ..default()
    }
}

fn sky_radiance(direction: Vec3) -> LinearRgba {
    // The held blade's flat reflects up and to the right while the backs of
    // the gloves reflect up and to the left, so a soft panel there over a dim
    // surround brightens the steel without lifting the gloves.
    let panel = Vec3::new(0.8, 1.0, 0.0).normalize();
    let t = ((direction.dot(panel) - 0.7) / 0.22).clamp(0.0, 1.0);
    let surround = 0.05 + 0.04 * direction.y.max(0.0);
    let level = surround + (1.0 - surround) * t * t * (3.0 - 2.0 * t);
    LinearRgba::rgb(0.97 * level, 0.99 * level, level)
}

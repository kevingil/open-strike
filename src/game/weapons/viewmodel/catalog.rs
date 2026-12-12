//! Share one animated armature per pose and mount the selected cosmetic on it.
//! The character's hand and the first-person armatures use distinct bind spaces.
use super::{GameAssets, ViewModel, WeaponId};
use crate::game::config::BuyCategory;
use bevy::{gltf::GltfNode, prelude::*};

pub(super) fn rig(id: WeaponId) -> WeaponId {
    if id.has_viewmodel() {
        id
    } else if id.is_knife() {
        WeaponId::DefaultKnife
    } else {
        WeaponId::AK47
    }
}

pub(super) fn grip(id: WeaponId, scene: &Gltf, nodes: &Assets<GltfNode>) -> Transform {
    let name = if id.is_knife() {
        "KnifeGrip"
    } else {
        "WeaponGrip"
    };
    scene
        .named_nodes
        .get(name)
        .and_then(|handle| nodes.get(handle))
        .map(|node| node.transform)
        .unwrap_or_default()
}

// Hand height, hand depth and flash height in the GLB's local units.
// Catalog flash nodes all sit on the export centerline. The native and
// paired rigs already have authored attachment points.
fn anchors(id: WeaponId) -> (f32, f32, f32) {
    use WeaponId::*;
    match id {
        Glock18 => (-0.041, 0.038, 0.061),
        Usps => (-0.036, 0.045, 0.073),
        P2000 => (-0.038, 0.041, 0.056),
        P250 => (-0.030, 0.058, 0.036),
        Tec9 => (-0.044, 0.054, 0.065),
        FiveSeven => (-0.033, 0.044, 0.053),
        Cz75 => (-0.031, 0.052, 0.053),
        Deagle => (-0.027, 0.040, 0.042),
        R8 => (-0.029, 0.074, 0.032),
        Mac10 => (-0.044, -0.049, 0.106),
        Mp9 => (-0.038, -0.094, 0.085),
        Mp7 => (-0.041, 0.035, 0.080),
        Mp5sd => (-0.014, 0.055, 0.049),
        Ump45 => (-0.014, 0.015, 0.073),
        P90 => (0.025, -0.080, -0.005),
        Bizon => (-0.014, 0.059, 0.033),
        Nova => (-0.031, 0.149, 0.035),
        Xm1014 => (0.024, 0.153, -0.023),
        SawedOff => (-0.016, 0.175, 0.049),
        M249 => (0.004, 0.108, 0.028),
        Negev => (-0.002, 0.070, 0.045),
        Galil => (-0.017, 0.180, 0.067),
        Famas => (-0.009, 0.023, 0.040),
        M4a4 => (-0.025, 0.090, 0.061),
        M4a1s => (-0.020, 0.140, 0.067),
        Sg553 => (-0.032, 0.050, 0.095),
        Aug => (-0.017, -0.015, 0.087),
        Ssg08 => (0.044, 0.244, 0.045),
        Awp => (0.028, 0.292, 0.023),
        G3sg1 => (0.069, 0.200, -0.038),
        Scar20 => (0.019, 0.280, 0.050),
        AK47 | DualBerettas => (0.0, 0.0, 0.0),
        _ => unreachable!("knife models have separate attachment points"),
    }
}

pub(super) fn flash_offset(id: WeaponId) -> Vec3 {
    let (_, _, height) = anchors(id);
    Vec3::Y * height
}

// Remove the catalog export's root rotation before aligning its centered mesh
// with the hand. Stained and Forest are already in the default knife's space.
fn mount(id: WeaponId, scene: &Gltf, nodes: &Assets<GltfNode>) -> Transform {
    use WeaponId::*;
    let inverse = grip(id, scene, nodes).rotation.inverse();
    if id.is_knife() {
        // The T export's long axis runs diagonally across all three axes.
        // Rebase its handle in the same space as DefaultKnifeGeometry.
        let (center, rotation, scale) = match id {
            DefaultKnifeT => {
                let axis = Vec3::new(0.75914, -0.28444, 0.58550).normalize();
                let normal = Vec3::new(-0.39219, -0.91775, 0.06266).normalize();
                let basis = Mat3::from_cols(normal.cross(axis).normalize(), normal, axis);
                (
                    Vec3::new(0.119, -0.036, 0.086),
                    Quat::from_mat3(&basis).inverse(),
                    0.78,
                )
            }
            DefaultKnifeCt => (
                Vec3::Z * 0.085,
                Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2),
                1.0,
            ),
            Karambit => (
                Vec3::new(0.0, 0.045, 0.060),
                Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2),
                1.0,
            ),
            _ => (Vec3::ZERO, Quat::IDENTITY, 1.0),
        };
        return Transform::from_translation(rotation * -center * scale)
            .with_rotation(rotation * inverse)
            .with_scale(Vec3::splat(scale));
    }
    let (height, depth, _) = anchors(id);
    // Several unrelated silhouettes were exported at a uniform 0.55 length.
    // Fit them to the glove proportions in both render passes.
    let scale = match id {
        P250 => 1.25,
        R8 => 1.18,
        Mac10 => 0.77,
        Mp7 => 0.80,
        Mp5sd | Bizon => 1.16,
        Nova => 1.54,
        Xm1014 | M249 | Negev => 1.40,
        Famas | Aug => 0.90,
        _ => 1.0,
    };
    let pitch = match id {
        Xm1014 => -0.11,
        Nova => -0.06,
        _ => 0.0,
    };
    Transform::from_xyz(0.0, height, depth)
        .with_rotation(
            Quat::from_rotation_x(pitch) * Quat::from_rotation_y(std::f32::consts::PI) * inverse,
        )
        .with_scale(Vec3::splat(scale))
}

pub(super) fn world_palms() -> Transform {
    Transform::from_xyz(0.024, 0.046, 0.114)
        .with_rotation(Quat::from_rotation_y(-0.145) * Quat::from_rotation_x(0.055))
}

pub(super) fn world_pose(
    id: WeaponId,
    scene: &Gltf,
    assets: &GameAssets,
    gltfs: &Assets<Gltf>,
    nodes: &Assets<GltfNode>,
    showcase: bool,
) -> Transform {
    // Both character skeletons use centimetres. All catalog meshes use metres.
    let units = Transform::from_scale(Vec3::splat(100.0));
    if showcase || matches!(id, WeaponId::DefaultKnife | WeaponId::ReferenceKnife) {
        return units;
    }
    let base = if id.is_knife() {
        WeaponId::DefaultKnife
    } else {
        WeaponId::AK47
    };
    let Some(reference) = gltfs.get(assets.world(base)) else {
        return units;
    };
    let socket = grip(base, reference, nodes);
    if id.is_knife() {
        return units
            .mul_transform(socket)
            .mul_transform(mount(id, scene, nodes));
    }
    // The full-body socket is the wrist. Map the view rig's palm center
    // (-0.025 in depth) to the curled fingers, with the front tilted into
    // the opposite palm. Preserve the menu's dedicated socket above.
    let palms = world_palms();
    if id == WeaponId::AK47 {
        let native = Transform::from_xyz(0.024, 0.005, 0.114).with_rotation(palms.rotation);
        return units
            .mul_transform(socket)
            .mul_transform(native)
            .mul_transform(Transform::from_rotation(socket.rotation.inverse()));
    }
    units
        .mul_transform(socket)
        .mul_transform(palms)
        .mul_transform(mount(id, scene, nodes))
}

#[derive(Component)]
pub struct RigPart {
    actor: Entity,
    part: Part,
}

enum Part {
    Native(WeaponId),
    SupportArm,
}

impl RigPart {
    pub(super) fn visible(
        &self,
        weapons: &Query<(&super::WeaponState, &super::Combatant)>,
    ) -> bool {
        weapons
            .get(self.actor)
            .is_ok_and(|(weapon, _)| match self.part {
                Part::Native(id) => weapon.active == id,
                Part::SupportArm => {
                    weapon.active == WeaponId::DualBerettas
                        || weapon.active.buy_category() != Some(BuyCategory::Pistols)
                }
            })
    }
}

pub(super) fn attach(
    commands: &mut Commands,
    root: Entity,
    model: &ViewModel,
    assets: &GameAssets,
    gltfs: &Assets<Gltf>,
    nodes: &Assets<GltfNode>,
    descendants: &Query<&Children>,
    names: &Query<&Name>,
) {
    let socket_name = match model.weapon_id {
        WeaponId::AK47 => "WeaponGrip",
        WeaponId::DefaultKnife => "DefaultKnifeGeometry",
        _ => return,
    };
    let mut socket = None;
    for entity in descendants.iter_descendants(root) {
        let Ok(name) = names.get(entity) else {
            continue;
        };
        // The rifle scene exports the skinned rifle and support sleeve on
        // Object_18 and Object_20 respectively in both team variants.
        let part = match name.as_str() {
            name if name == socket_name => {
                socket = Some(entity);
                continue;
            }
            "Object_18" | "KnifeBlade" | "KnifeGuard" | "KnifeHandle" | "KnifePommel" => {
                Part::Native(model.weapon_id)
            }
            "Object_20" => Part::SupportArm,
            _ => continue,
        };
        commands.entity(entity).insert(RigPart {
            actor: model.actor,
            part,
        });
    }
    let Some(socket) = socket else {
        warn!("Missing first person socket {socket_name}");
        return;
    };
    if model.weapon_id == WeaponId::AK47 {
        super::support::bind(
            commands,
            root,
            model.actor,
            socket,
            None,
            descendants,
            names,
        );
    }
    for (&id, handle) in &assets.worlds {
        if id == WeaponId::DualBerettas || id.has_viewmodel() || rig(id) != model.weapon_id {
            continue;
        }
        let Some(scene) = gltfs.get(handle) else {
            continue;
        };
        let mut pose = mount(id, scene, nodes);
        if !id.is_knife() {
            // The animated rifle socket's world scale is 0.745 metres per unit.
            pose = Transform::from_scale(Vec3::splat(1.0 / 0.745)).mul_transform(pose);
        }
        commands.entity(socket).with_child((
            SceneRoot(scene.scenes[0].clone()),
            pose,
            ViewModel::new(model.actor, id, Some(model.skin_index)),
            Visibility::Hidden,
        ));
    }
}

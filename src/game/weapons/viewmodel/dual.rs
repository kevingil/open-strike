//! The paired export interleaves two copies of each mesh. Keep the shared
//! materials and parent each copy directly to its animated wrist.
use super::{Combatant, LayersBound, ViewModel, WeaponId, WeaponState};
use bevy::{gltf::GltfMesh, prelude::*, render::view::RenderLayers};

#[derive(Component)]
pub struct DualPose {
    actor: Entity,
    wrists: [Entity; 2],
    axes: [Quat; 2],
    pairs: Vec<[Entity; 2]>,
    first_person: bool,
}

pub(super) fn mirror(q: Quat) -> Quat {
    Quat::from_xyzw(q.x, -q.y, -q.z, q.w)
}

pub(super) fn attach(
    commands: &mut Commands,
    root: Entity,
    actor: Entity,
    skin: Option<usize>,
    model: &Gltf,
    meshes: &Assets<GltfMesh>,
    descendants: &Query<&Children>,
    names: &Query<&Name>,
) {
    let first_person = skin.is_some();
    let labels = if first_person {
        ["R_Hand_032", "L_Hand_011"]
    } else {
        ["mixamorig:RightHand", "mixamorig:LeftHand"]
    };
    let find = |label: &str| {
        descendants
            .iter_descendants(root)
            .find(|e| names.get(*e).is_ok_and(|n| n.as_str() == label))
    };
    let [Some(right), Some(left)] = labels.map(find) else {
        return;
    };
    let wrists = [right, left];
    // Wrist-local transforms sampled from the right hand's idle pose. The
    // view and full-body armatures use different units and joint orientations.
    let palm = if first_person {
        Transform::from_xyz(0.00679, 0.13004, -0.07581)
            .with_rotation(Quat::from_xyzw(0.71454, -0.20091, -0.05402, -0.66794).normalize())
            .with_scale(Vec3::splat(1.25))
    } else {
        Transform::from_rotation(Quat::from_xyzw(-0.47873, -0.57105, -0.41608, 0.52115).normalize())
            .with_scale(Vec3::splat(100.0))
            .mul_transform(Transform::from_xyz(0.024, 0.046, 0.114))
    };
    let right_pose = palm.mul_transform(
        Transform::from_xyz(0.0, -0.028, 0.043)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
    );
    let mut left_pose = right_pose;
    left_pose.translation.x *= -1.0;
    left_pose.rotation = mirror(right_pose.rotation);
    let layer = RenderLayers::layer(usize::from(first_person));
    for (side, pose) in [right_pose, left_pose].into_iter().enumerate() {
        let center = if side == 0 {
            Vec3::new(-0.04, 0.0, 0.0)
        } else {
            Vec3::new(0.04, -0.04, 0.035)
        };
        let mut view = ViewModel::new(actor, WeaponId::DualBerettas, skin);
        view.dual_side = Some(side as u64);
        let mut half = commands.spawn((
            ChildOf(wrists[side]),
            pose,
            Visibility::Hidden,
            view,
            LayersBound,
            layer.clone(),
        ));
        half.with_child((
            Name::new("Muzzle"),
            Transform::from_xyz(0.0, 0.058, -0.11),
            Visibility::Inherited,
        ));
        for handle in model.meshes.iter().skip(side).step_by(2) {
            let Some(mesh) = meshes.get(handle) else {
                continue;
            };
            for primitive in &mesh.primitives {
                let Some(material) = &primitive.material else {
                    continue;
                };
                half.with_child((
                    Mesh3d(primitive.mesh.clone()),
                    MeshMaterial3d(material.clone()),
                    Transform::from_translation(-center),
                    layer.clone(),
                ));
            }
        }
    }
    let mut pairs = Vec::new();
    // Both rigs store five finger chains in matching child order. The menu
    // socket follows those chains and must never receive a finger pose.
    if let (Ok(a), Ok(b)) = (descendants.get(right), descendants.get(left)) {
        for index in 0..5 {
            let (Some(&r), Some(&l)) = (a.get(index), b.get(index)) else {
                break;
            };
            let mut pair = [r, l];
            for _ in 0..3 {
                pairs.push(pair);
                let [Some(r), Some(l)] = pair.map(|e| descendants.get(e).ok()?.first().copied())
                else {
                    break;
                };
                pair = [r, l];
            }
        }
    }
    if first_person {
        for (r, l) in [
            ("R_Upperarm_030", "L_Upperarm_09"),
            ("R_Forearm_031", "L_Forearm_010"),
            ("R_Foretwist1_047", "L_Foretwist1_027"),
            ("R_Foretwist2_048", "L_Foretwist2_028"),
            ("R_Foretwist3_049", "L_Foretwist3_029"),
        ] {
            if let (Some(r), Some(l)) = (find(r), find(l)) {
                pairs.push([r, l]);
            }
        }
        pairs.push(wrists);
    }
    commands.entity(root).insert(DualPose {
        actor,
        wrists,
        axes: [right_pose.rotation, left_pose.rotation],
        pairs,
        first_person,
    });
}

pub fn animate(
    poses: Query<&DualPose>,
    actors: Query<(&Combatant, &WeaponState)>,
    mut transforms: Query<&mut Transform>,
) {
    for pose in &poses {
        let Ok((actor, weapon)) = actors.get(pose.actor) else {
            continue;
        };
        if !actor.alive() || weapon.active != WeaponId::DualBerettas {
            continue;
        }
        for &pair in &pose.pairs {
            if let Ok([right, mut left]) = transforms.get_many_mut(pair) {
                left.rotation = mirror(right.rotation);
                if pose.first_person {
                    left.translation = right.translation * Vec3::new(-1.0, 1.0, 1.0);
                }
            }
        }
        let stats = weapon.active.stats();
        let kick = (weapon.cooldown / stats.interval).clamp(0.0, 1.0).powi(3);
        let reload = 1.0 - weapon.reload_remaining / stats.reload_seconds;
        for (i, &wrist) in pose.wrists.iter().enumerate() {
            let Ok(mut hand) = transforms.get_mut(wrist) else {
                continue;
            };
            let side = if i == 0 { 1.0 } else { -1.0 };
            let pulse = if weapon.reload_remaining == 0.0 && weapon.shots % 2 == i as u64 {
                kick
            } else {
                0.0
            };
            let t = (reload * 1.75 - 0.75 * i as f32).clamp(0.0, 1.0);
            let dip = (std::f32::consts::PI * t).sin().powi(2);
            // Apply the gesture in prop coordinates, keeping both wrists
            // moving up on their respective beats despite opposite joint axes.
            let axes = pose.axes[i];
            hand.rotation *= axes
                * Quat::from_rotation_x(pulse * 0.16 - dip * 0.45)
                * Quat::from_rotation_z(side * dip * 0.6)
                * axes.inverse();
        }
    }
}

//! The rescue objective borrows a character skeleton without a combat body or hit zones.
use super::{Combatant, FpsController, RoundState};
use crate::game::{
    assets::GameAssets,
    player::{
        animation::{CharacterRig, PlayerAnimationController},
        player::PlayerEntity,
        skins::SkinId,
    },
};
use bevy::prelude::*;
use std::collections::VecDeque;

#[derive(Component)]
pub(crate) struct Crew {
    trail: VecDeque<Vec3>,
    stride: f32,
    pace: f32,
    ready: bool,
}

pub(super) fn present(
    mut commands: Commands,
    time: Res<Time>,
    round: Res<RoundState>,
    assets: Res<GameAssets>,
    gltfs: Res<Assets<Gltf>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    children: Query<&Children>,
    mut surfaces: Query<&mut MeshMaterial3d<StandardMaterial>>,
    actors: Query<(&Transform, &FpsController), With<Combatant>>,
    mut crew: Query<
        (
            Entity,
            &mut Crew,
            &mut Transform,
            &mut Visibility,
            &mut PlayerAnimationController,
        ),
        Without<Combatant>,
    >,
) {
    if !round.rescue || round.sites.is_empty() {
        return;
    }
    let start = round.sites[0].center;
    let Ok((root, mut member, mut pose, mut visible, mut animation)) = crew.single_mut() else {
        let Some(model) = gltfs.get(&assets.skins[0]) else {
            return;
        };
        commands.spawn((
            PlayerEntity,
            Crew {
                trail: default(),
                stride: 0.,
                pace: 0.,
                ready: false,
            },
            CharacterRig(SkinId::Soldier),
            PlayerAnimationController::default(),
            SceneRoot(model.scenes[0].clone()),
            Transform::from_translation(start),
            Visibility::Hidden,
        ));
        return;
    };
    if !member.ready {
        for part in children.iter_descendants(root) {
            if let Ok(mut surface) = surfaces.get_mut(part) {
                // Clone the instance's material so the squad keeps its normal colors.
                let Some(mut fabric) = materials.get(&surface.0).cloned() else {
                    continue;
                };
                fabric.base_color = Color::srgb(0.24, 1.0, 0.92);
                fabric.emissive = LinearRgba::rgb(0.0, 0.035, 0.025);
                surface.0 = materials.add(fabric);
                member.ready = true;
            }
        }
    }
    *visible = if member.ready && round.break_time <= 0.0 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    let Some((body, controller)) = round.escort.and_then(|id| actors.get(id).ok()) else {
        member.trail.clear();
        member.pace = 0.;
        pose.translation = start;
        animation.follow_escort(0., true);
        return;
    };

    // Sample feet along the escort's path so the crew rounds the same corners.
    let feet = body.translation - Vec3::Y * controller.height * 0.5;
    if member.trail.back().is_none_or(|p| p.distance(feet) > 0.14) {
        member.trail.push_back(feet);
    }
    let dt = time.delta_secs();
    let previous = pose.translation;
    // Ease into a one-metre gap. Use arc length so doubling back never
    // strands a follower on the wrong side of a corner.
    let mut last = previous;
    let mut length = 0.0;
    for &point in &member.trail {
        length += last.distance(point);
        last = point;
    }
    let mut distance = ((length - 1.0) * 6.0).clamp(0.0, 7.5) * dt;
    if distance > 0.0 {
        while let Some(&goal) = member.trail.front() {
            let step = pose.translation.distance(goal);
            pose.translation = pose.translation.move_towards(goal, distance);
            if step > distance {
                break;
            }
            member.trail.pop_front();
            distance -= step;
        }
    }
    let delta = pose.translation - previous;
    if delta.xz().length_squared() > 0.000001 {
        let facing = Quat::from_rotation_y(delta.x.atan2(delta.z));
        pose.rotation = pose.rotation.slerp(facing, 1.0 - (-15.0 * dt).exp());
    }
    member.stride += delta.xz().length() * 3.4;
    let speed = delta.xz().length() / dt.max(0.001);
    member.pace += (speed - member.pace) * (1.0 - (-12.0 * dt).exp());
    animation.follow_escort(member.pace, false);
}

// This rig's source clips keep both hands raised to a fixed grip. Retain the
// spine and leg tracks but relax the arms and swing them with distance travelled.
pub(super) fn pose_arms(
    round: Res<RoundState>,
    roots: Query<(Entity, &Crew)>,
    children: Query<&Children>,
    mut joints: Query<(&Name, &mut Transform)>,
) {
    let Ok((root, crew)) = roots.single() else {
        return;
    };
    let waiting = round.escort.is_none();
    let swing = crew.stride.sin() * (crew.pace / 5.0).min(1.0) * 0.6;
    for id in children.iter_descendants(root) {
        let Ok((name, mut joint)) = joints.get_mut(id) else {
            continue;
        };
        let (side, bone) = if let Some(bone) = name.strip_prefix("mixamorig:Left") {
            (1., bone)
        } else if let Some(bone) = name.strip_prefix("mixamorig:Right") {
            (-1., bone)
        } else {
            continue;
        };
        joint.rotation = match bone {
            "Shoulder" => Quat::from_xyzw(0.547, side * 0.446, -side * 0.559, 0.436).normalize(),
            "Arm" => {
                Quat::from_rotation_x(1.18)
                    * Quat::from_rotation_z(if waiting {
                        0.1 * side
                    } else {
                        swing - 0.18 * side
                    })
            }
            "ForeArm" => {
                Quat::from_rotation_x(if waiting { 0.38 } else { 0.08 })
                    * Quat::from_rotation_z(if waiting { 1.25 * side } else { 0.54 * side })
            }
            "Hand" => Quat::IDENTITY,
            _ => continue,
        };
    }
}

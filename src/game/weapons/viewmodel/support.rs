//! Keep the support wrist on the selected prop after sampling the authored pose.
use super::{Combatant, WeaponId, WeaponState};
use crate::game::config::BuyCategory;
use bevy::prelude::*;

#[derive(Component)]
pub struct SupportArm {
    actor: Entity,
    joints: [Entity; 3],
    reference: Entity,
    mount: Option<Quat>,
    palm: Option<Entity>,
}

#[derive(Component)]
pub struct ReloadProp {
    pub(super) socket: Entity,
    pub(super) prop: Entity,
}

pub(super) fn bind(
    commands: &mut Commands,
    root: Entity,
    actor: Entity,
    reference: Entity,
    mount: Option<Quat>,
    descendants: &Query<&Children>,
    names: &Query<&Name>,
) {
    let labels = if mount.is_none() {
        ["L_Upperarm_09", "L_Forearm_010", "L_Hand_011"]
    } else {
        [
            "mixamorig:LeftArm",
            "mixamorig:LeftForeArm",
            "mixamorig:LeftHand",
        ]
    };
    let [Some(shoulder), Some(elbow), Some(wrist)] = labels.map(|label| {
        descendants
            .iter_descendants(root)
            .find(|e| names.get(*e).is_ok_and(|n| n.as_str() == label))
    }) else {
        return;
    };
    let palm = descendants.iter_descendants(wrist).find(|e| {
        names
            .get(*e)
            .is_ok_and(|n| n.as_str() == "mixamorig:LeftHandMiddle1")
    });
    commands.entity(root).insert(SupportArm {
        actor,
        joints: [shoulder, elbow, wrist],
        reference,
        mount,
        palm,
    });
}

// Palm contacts in view-rig coordinates, measured from the shared socket.
// Each skeleton has a different wrist-to-palm offset.
fn contact(id: WeaponId) -> Vec3 {
    use WeaponId::*;
    let (height, depth) = match id {
        Mac10 => (0.009, 0.078),
        Mp9 => (-0.019, 0.116),
        Mp7 => (-0.014, 0.155),
        P90 => (0.006, 0.104),
        Bizon => (-0.003, 0.196),
        Mp5sd | Ump45 => (0.019, 0.170),
        M249 | Negev => (0.005, 0.235),
        Nova => (-0.004, 0.268),
        Xm1014 => (0.014, 0.251),
        Aug => (-0.008, 0.169),
        Famas => (0.024, 0.222),
        _ => (0.021, 0.280),
    };
    Vec3::new(0.0, height, depth)
}

pub fn align_support_arm(
    arms: Query<(Entity, &SupportArm)>,
    actors: Query<(&Combatant, &WeaponState, Option<&ReloadProp>)>,
    mut transforms: ParamSet<(TransformHelper, Query<&mut Transform>)>,
) {
    for (root, arm) in &arms {
        let Ok((actor, weapon, prop)) = actors.get(arm.actor) else {
            continue;
        };
        let paired = weapon.active == WeaponId::DualBerettas;
        if !actor.alive() || weapon.active.is_knife() {
            continue;
        }
        let pistol = weapon.active.buy_category() == Some(BuyCategory::Pistols);
        let center = contact(weapon.active);
        let native = contact(WeaponId::AK47);
        if arm.mount.is_none() && (pistol || center == native) {
            continue;
        }
        // The world clip stores the loose prop path relative to the old
        // socket. Follow the actual animated palm during the transfer.
        if arm.mount.is_some() && weapon.active == WeaponId::AK47 && weapon.reload_remaining == 0.0
        {
            // An interrupted transfer may never sample its final keyframe.
            if let Some(prop) = prop {
                if let Ok(mut piece) = transforms.p1().get_mut(prop.prop) {
                    piece.translation = Vec3::ZERO;
                }
            }
        } else if arm.mount.is_some() && weapon.active == WeaponId::AK47 {
            if let (Some(palm), Some(prop)) = (arm.palm, prop) {
                let helper = transforms.p0();
                if let (Ok(grip), Ok(hand)) = (
                    helper.compute_global_transform(prop.socket),
                    helper.compute_global_transform(palm),
                ) {
                    let phase =
                        1.0 - weapon.reload_remaining / weapon.active.stats().reload_seconds;
                    let mix = ((phase - 0.08) / 0.07)
                        .min((0.70 - phase) / 0.07)
                        .clamp(0.0, 1.0);
                    let target = grip.affine().inverse().transform_point3(hand.translation());
                    let pivot = Vec3::new(0.0, -0.022, 0.121);
                    if let Ok(mut piece) = transforms.p1().get_mut(prop.prop) {
                        piece.translation = (target - pivot) * (mix * mix * (3.0 - 2.0 * mix));
                    }
                }
            }
        }
        // Release the wrist onto the animated path, then catch it again as
        // the authored hand settles back into the holding pose.
        let weight = if !pistol && weapon.reload_remaining > 0.0 {
            let remaining = weapon.reload_remaining / weapon.active.stats().reload_seconds;
            let release = (remaining - 0.92) / 0.08;
            let catch = (0.26 - remaining) / 0.12;
            let weight = release.max(catch).clamp(0.0, 1.0);
            if weight == 0.0 {
                continue;
            }
            weight * weight * (3.0 - 2.0 * weight)
        } else {
            1.0
        };
        let helper = transforms.p0();
        let [Ok(upper), Ok(lower), Ok(hand)] =
            arm.joints.map(|e| helper.compute_global_transform(e))
        else {
            continue;
        };
        let Ok(reference) = helper.compute_global_transform(arm.reference) else {
            continue;
        };
        let a = upper.translation();
        let b = lower.translation();
        let c = hand.translation();
        let axis_rotation = reference.rotation() * arm.mount.unwrap_or(Quat::IDENTITY);
        let (goal, orientation) = if paired {
            let Ok(body) = helper.compute_global_transform(root) else {
                continue;
            };
            let body_rotation = body.rotation();
            let right = body_rotation.inverse() * (reference.translation() - body.translation());
            let goal =
                body.translation() + body_rotation * Vec3::new(-right.x, right.y, right.z + 0.19);
            let orientation =
                body_rotation * super::dual::mirror(body_rotation.inverse() * reference.rotation());
            (goal, orientation)
        } else if arm.mount.is_some() {
            // Locomotion and action clips move the two shoulders differently.
            // Keep the target relative to the carrying wrist through the blend.
            let offset = if pistol {
                let phase = weapon.reload_remaining / weapon.active.stats().reload_seconds;
                let dip = (phase * std::f32::consts::PI).sin().powi(2);
                Vec3::new(0.083, -0.044 - dip * 0.065, 0.034)
            } else {
                super::catalog::world_palms().transform_point(center)
                    + Vec3::new(0.049, -0.035, -0.087)
            };
            let target = reference.translation() + axis_rotation * offset;
            let idle = axis_rotation * Quat::from_xyzw(0.25, -0.70, -0.65, -0.19).normalize();
            (c.lerp(target, weight), hand.rotation().slerp(idle, weight))
        } else {
            (
                c + axis_rotation * (center - native) * weight,
                hand.rotation(),
            )
        };
        // Preserve the forearm length and the clip's elbow bend plane.
        let axis = (goal - a).normalize_or_zero();
        let bend = ((b - a) - axis * axis.dot(b - a)).normalize_or_zero();
        if axis == Vec3::ZERO || bend == Vec3::ZERO {
            continue;
        }
        let u = a.distance(b);
        let v = b.distance(c);
        if u.min(v) < 0.001 {
            continue;
        }
        let reach = a
            .distance(goal)
            .clamp((u - v).abs() + 0.0001, u + v - 0.0001);
        let along = (u * u - v * v + reach * reach) / (2.0 * reach);
        let elbow = a + along * axis + (u * u - along * along).max(0.0).sqrt() * bend;
        let shoulder_delta = Quat::from_rotation_arc((b - a).normalize(), (elbow - a).normalize());
        let elbow_delta =
            Quat::from_rotation_arc((c - b).normalize(), (a + axis * reach - elbow).normalize());
        let mut joints = transforms.p1();
        let Ok([mut shoulder, mut forearm, mut wrist]) = joints.get_many_mut(arm.joints) else {
            continue;
        };
        shoulder.rotation *= upper.rotation().inverse() * shoulder_delta * upper.rotation();
        forearm.rotation *=
            lower.rotation().inverse() * shoulder_delta.inverse() * elbow_delta * lower.rotation();
        wrist.rotation *= hand.rotation().inverse() * elbow_delta.inverse() * orientation;
    }
}

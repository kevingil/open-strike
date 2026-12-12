use super::{profile, Combatant, WeaponId, WeaponState, KNIFE};
use crate::game::config::BuyCategory;
use bevy::prelude::*;
use bevy_fps_controller::controller::{FpsController, FpsControllerInput};

/// One continuous gait per camera, even when changing the visible rig.
#[derive(Component, Default)]
pub struct ViewMotion {
    life: Option<u32>,
    active: Option<WeaponId>,
    look: Vec2,
    lag: Vec2,
    stride: f32,
    pace: f32,
    lean: f32,
    vertical: f32,
    fall_speed: f32,
    landing: f32,
    kick: f32,
    shots: u64,
    breath: f32,
}

impl ViewMotion {
    pub(super) fn pose(
        &mut self,
        rig: WeaponId,
        actor: &Combatant,
        weapon: &WeaponState,
        controller: &FpsController,
        input: &FpsControllerInput,
        velocity: Vec3,
        dt: f32,
    ) -> Transform {
        let look = Vec2::new(input.yaw, input.pitch);
        if self.life != Some(actor.respawn_seq) {
            *self = Self {
                life: Some(actor.respawn_seq),
                look,
                shots: weapon.shots,
                ..default()
            };
        }
        let local = Quat::from_rotation_y(-input.yaw) * velocity;
        let grounded = controller.ground_tick > 0;
        let speed = if grounded { local.xz().length() } else { 0.0 };
        let pace = (speed / controller.run_speed).min(1.0);
        let response = 1.0 - (-13.0 * dt).exp();
        self.pace += (pace - self.pace) * response;
        self.lean += ((local.x / controller.run_speed).clamp(-1.0, 1.0) - self.lean) * response;
        self.vertical +=
            ((local.y / controller.jump_speed).clamp(-1.0, 1.0) - self.vertical) * response;
        self.stride = (self.stride + speed * dt * 2.15) % std::f32::consts::TAU;
        self.breath = (self.breath + dt * 1.72) % std::f32::consts::TAU;

        self.landing *= (-17.0 * dt).exp();
        if grounded {
            self.landing = self
                .landing
                .max((self.fall_speed / controller.jump_speed).min(1.0));
            self.fall_speed = 0.0;
        } else {
            self.fall_speed = (-local.y).max(0.0);
        }
        let delta = look - self.look;
        self.look = look;
        self.lag = (self.lag * (-16.0 * dt).exp() + delta).clamp_length_max(0.12);
        self.kick *= (-23.0 * dt).exp();
        if self.active.replace(weapon.active) != Some(weapon.active)
            || weapon.equip_remaining > 0.0
            || weapon.active.is_knife()
            || weapon.active == WeaponId::DualBerettas
        {
            self.kick = 0.0;
        } else if weapon.shots > self.shots {
            self.kick = (self.kick + weapon.active.stats().recoil * 42.0).min(1.0);
        }
        self.shots = weapon.shots;

        let mut pose = profile(rig);
        let pistol = weapon.active.buy_category() == Some(BuyCategory::Pistols);
        let bob = self.pace
            * if weapon.reload_remaining > 0.0 {
                0.30
            } else {
                1.0
            };
        let step = self.stride.sin() * bob;
        let breathe = self.breath.sin() * (1.0 - self.pace);
        // Knives already have a full draw clip. Only guns need the raise.
        let draw = if rig.is_knife() {
            0.0
        } else {
            let remaining = (weapon.equip_remaining / KNIFE.equip_seconds).clamp(0.0, 1.0);
            remaining * remaining * (3.0 - 2.0 * remaining)
        };
        if weapon.active == WeaponId::DualBerettas {
            pose.translation += Vec3::new(0.005, 0.05, -0.17);
        } else if matches!(
            weapon.active,
            WeaponId::G3sg1
                | WeaponId::Famas
                | WeaponId::Aug
                | WeaponId::Scar20
                | WeaponId::Ssg08
                | WeaponId::P90
        ) {
            pose.translation += Vec3::new(0.0, -0.025, -0.15);
        } else if pistol {
            pose.translation += Vec3::new(0.016, 0.050, -0.16);
        } else if matches!(
            weapon.active,
            WeaponId::Mac10 | WeaponId::Mp9 | WeaponId::Mp7
        ) {
            // Keep the entire compact pose in frame, including the elbow.
            pose.translation += Vec3::new(0.0, 0.012, -0.10);
        }
        pose.translation += Vec3::new(
            0.009 * step + 0.09 * self.lag.x - 0.008 * self.lean,
            0.002 * breathe
                - 0.006 * (self.stride * 2.0).cos() * bob
                - 0.10 * self.lag.y
                - 0.014 * self.vertical
                - 0.026 * self.landing
                - 0.22 * draw
                + 0.006 * self.kick,
            0.005 * bob + 0.018 * self.kick + 0.04 * draw,
        );
        let lift = if pistol { 0.085 } else { 0.03 };
        pose.rotation = Quat::from_euler(
            EulerRot::YXZ,
            -0.17 * self.lag.x + 0.007 * step,
            -0.20 * self.lag.y + lift * self.kick - 0.20 * draw - 0.035 * self.landing,
            0.025 * self.lean + 0.012 * step - 0.36 * draw,
        ) * pose.rotation;
        pose
    }
}

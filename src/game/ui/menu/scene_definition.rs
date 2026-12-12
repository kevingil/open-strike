//! Visual previews only. Original maps share the mesh with gameplay, without physics or navigation.
use crate::game::{
    config::MapId,
    map::config::{ColorRgb, DirectionalLightConfig, LightingConfig, Vec3Config},
};
use bevy::prelude::*;
pub struct MenuSceneDefinition {
    pub scene: &'static str,
    pub thumbnail: &'static str,
    pub camera: Transform,
    pub character: Transform,
    pub lighting: LightingConfig,
}
pub const MENU_VERTICAL_FOV: f32 = 50.0;
pub fn menu_scene(map: &MapId) -> MenuSceneDefinition {
    match map {
        MapId::Mirage => mirage(),
        MapId::Inferno => MenuSceneDefinition {
            scene: "maps/inferno/inferno.glb#Scene0",
            thumbnail: "maps/inferno/card.png",
            ..dust2()
        },
        MapId::Solstice => MenuSceneDefinition {
            scene: "maps/solstice/solstice.glb#Scene0",
            thumbnail: "maps/solstice/card.png",
            ..mirage()
        },
        MapId::Dust2 | MapId::Warehouse => dust2(),
    }
}
fn mirage() -> MenuSceneDefinition {
    MenuSceneDefinition {
        scene: "generated/menu/mirage.glb#Scene0",
        thumbnail: "generated/menu/mirage-card.png",
        camera: Transform::from_xyz(-0.36, 1.38, 1.28)
            .looking_at(Vec3::new(-0.36, 1.36, 0.), Vec3::Y),
        character: Transform::from_rotation(Quat::from_rotation_y(-0.32)),
        lighting: LightingConfig {
            ambient_color: ColorRgb {
                r: 0.86,
                g: 0.84,
                b: 0.78,
            },
            ambient_brightness: 5000.,
            point_lights: vec![],
            directional_lights: vec![DirectionalLightConfig {
                direction: Vec3Config {
                    x: -0.35,
                    y: 1.,
                    z: 0.55,
                },
                color: ColorRgb {
                    r: 1.,
                    g: 0.93,
                    b: 0.78,
                },
                illuminance: 70000.,
                shadows: true,
            }],
        },
    }
}
fn dust2() -> MenuSceneDefinition {
    MenuSceneDefinition {
        scene: "generated/menu/dust2.glb#Scene0",
        thumbnail: "generated/menu/dust2-card.png",
        // Offset portrait leaves room for the title and actions.
        camera: Transform::from_xyz(-0.36, 1.38, 1.28)
            .looking_at(Vec3::new(-0.36, 1.36, 0.), Vec3::Y),
        character: Transform::from_rotation(Quat::from_rotation_y(-0.32)),
        lighting: LightingConfig {
            ambient_color: ColorRgb {
                r: 0.82,
                g: 0.88,
                b: 1.,
            },
            ambient_brightness: 5000.,
            point_lights: vec![],
            directional_lights: vec![DirectionalLightConfig {
                direction: Vec3Config {
                    x: -0.5,
                    y: 1.,
                    z: 0.6,
                },
                color: ColorRgb {
                    r: 1.,
                    g: 0.94,
                    b: 0.80,
                },
                illuminance: 65000.,
                shadows: true,
            }],
        },
    }
}

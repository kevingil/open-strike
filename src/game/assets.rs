use crate::game::config::WeaponId;
use bevy::prelude::*;
use std::collections::HashMap;

#[derive(Resource)]
pub struct GameAssets {
    pub skins: [Handle<Gltf>; 2],
    pub gun: Handle<Gltf>,
    pub arms: [Handle<Gltf>; 2],
    pub knife_view: [Handle<Gltf>; 2],
    pub knife_world: Handle<Gltf>,
    pub reference_knife_view: [Handle<Gltf>; 2],
    pub karambit_view: [Handle<Gltf>; 2],
    pub reference_knife_world: Handle<Gltf>,
    pub knife_poses: [Handle<Gltf>; 2],
    pub worlds: HashMap<WeaponId, Handle<Gltf>>,
}
/// The dedicated server keeps meshes for colliders and animations for validation but
/// never uploads anything to a GPU, so materials and textures are skipped entirely.
pub fn load_gltf(
    server: &AssetServer,
    role: crate::game::net::NetRole,
    path: &str,
) -> Handle<Gltf> {
    if role.is_server() {
        server.load_with_settings(
            path.to_string(),
            |settings: &mut bevy::gltf::GltfLoaderSettings| {
                settings.load_meshes = bevy::asset::RenderAssetUsages::MAIN_WORLD;
                settings.load_materials = bevy::asset::RenderAssetUsages::empty();
            },
        )
    } else {
        server.load(path.to_string())
    }
}
/// World meshes fetched before the first match. The browser build keeps the
/// Arms Race roster (including both starting rifles) and the knives the loadout can select. The rest
/// of the catalog stays on disk until a later download step.
pub fn startup_world_weapons(reduced: bool) -> Vec<WeaponId> {
    if reduced {
        crate::game::matchplay::ARMS_RACE
            .into_iter()
            .chain([WeaponId::DefaultKnife, WeaponId::ReferenceKnife])
            .collect()
    } else {
        WeaponId::ALL.to_vec()
    }
}

pub fn load_assets(
    mut commands: Commands,
    server: Res<AssetServer>,
    role: Option<Res<crate::game::net::NetRole>>,
) {
    let role = role.map(|r| *r).unwrap_or_default();
    let load = |path: &str| load_gltf(&server, role, path);
    let worlds = startup_world_weapons(cfg!(feature = "web"))
        .into_iter()
        .map(|weapon| (weapon, load(weapon.world_path())))
        .collect();
    commands.insert_resource(GameAssets {
        skins: [
            load("generated/attacker.glb"),
            load("generated/defender.glb"),
        ],
        gun: load("generated/ak_world.glb"),
        knife_view: [
            load("generated/knife_view_soldier.glb"),
            load("generated/knife_view_police.glb"),
        ],
        knife_world: load("generated/knife_world.glb"),
        reference_knife_view: [
            load("generated/reference_knife_view_soldier.glb"),
            load("generated/reference_knife_view_police.glb"),
        ],
        reference_knife_world: load("generated/reference_knife_world.glb"),
        karambit_view: [
            load("generated/karambit_view_soldier.glb"),
            load("generated/karambit_view_police.glb"),
        ],
        knife_poses: [
            load("generated/knife_pose_attacker.glb"),
            load("generated/knife_pose_defender.glb"),
        ],
        arms: [
            load(if crate::game::dev_flag("CSRS_INVALID_ASSET") {
                "generated/intentionally_missing.glb"
            } else {
                "generated/ak_view_soldier.glb"
            }),
            load("generated/ak_view_police.glb"),
        ],
        worlds,
    });
}
impl GameAssets {
    pub fn view(&self, id: WeaponId, skin_index: usize) -> &Handle<Gltf> {
        match id {
            WeaponId::AK47 => &self.arms[skin_index],
            WeaponId::DefaultKnife => &self.knife_view[skin_index],
            WeaponId::ReferenceKnife => &self.reference_knife_view[skin_index],
            WeaponId::Karambit => &self.karambit_view[skin_index],
            other => self.world(other),
        }
    }

    pub fn world(&self, id: WeaponId) -> &Handle<Gltf> {
        self.worlds.get(&id).unwrap_or(&self.gun)
    }

    pub fn ready(&self, server: &AssetServer) -> bool {
        self.skins
            .iter()
            .chain(self.arms.iter())
            .chain(self.knife_view.iter())
            .chain(self.reference_knife_view.iter())
            .chain(self.karambit_view.iter())
            .chain([&self.gun, &self.knife_world, &self.reference_knife_world])
            .chain(self.knife_poses.iter())
            .chain(self.worlds.values())
            .all(|h| server.is_loaded_with_dependencies(h.id()))
    }
    pub fn failure(&self, server: &AssetServer) -> Option<String> {
        self.skins
            .iter()
            .chain(self.arms.iter())
            .chain(self.knife_view.iter())
            .chain(self.reference_knife_view.iter())
            .chain(self.karambit_view.iter())
            .chain([&self.gun, &self.knife_world, &self.reference_knife_world])
            .chain(self.knife_poses.iter())
            .chain(self.worlds.values())
            .find_map(|h| {
                if let bevy::asset::LoadState::Failed(e) = server.load_state(h.id()) {
                    Some(e.to_string())
                } else {
                    None
                }
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reduced_startup_keeps_spawn_rifles_and_drops_the_catalog() {
        let full = startup_world_weapons(false);
        let reduced = startup_world_weapons(true);
        assert_eq!(full.len(), WeaponId::ALL.len());
        assert!(reduced.len() * 2 < full.len());
        for weapon in [WeaponId::AK47, WeaponId::M4a4, WeaponId::DefaultKnife] {
            assert!(reduced.contains(&weapon), "{weapon:?}");
        }
        assert!(!reduced.contains(&WeaponId::Awp));
        assert!(!reduced.contains(&WeaponId::Negev));
    }
}

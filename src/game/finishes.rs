//! Original surface detail for the client. Fill vacant material slots as each
//! character or equipment scene loads, before it is instanced across players.
use super::assets::GameAssets;
#[cfg(not(target_arch = "wasm32"))]
use super::config::MapId;
use bevy::{
    asset::RenderAssetUsages,
    gltf::GltfMesh,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use std::collections::HashSet;

#[cfg(not(target_arch = "wasm32"))]
mod mirage;
pub struct FinishesPlugin;

impl Plugin for FinishesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, prepare_finishes)
            .add_systems(Update, finish_loaded_models);
        #[cfg(not(target_arch = "wasm32"))]
        app.add_systems(
            Update,
            (
                filter_map_surfaces,
                scene_lighting,
                reflective_surfaces,
                mirage::finish,
                deferred_actors.after(finish_loaded_models),
            ),
        );
    }
}

#[derive(Resource)]
struct Finishes {
    weave: Handle<Image>,
    brushed: Handle<Image>,
}

fn prepare_finishes(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    commands.insert_resource(Finishes {
        weave: images.add(detail_tile(|x, y| {
            // The thread facing the light alternates at each crossing.
            let thread = if (x / 4 + y / 4) % 2 == 0 { x } else { y };
            let valley = [0.7, 0.1, 0.0, 0.45][thread % 4];
            valley * 0.8 + grain(x, y) * 0.2
        })),
        brushed: images.add(detail_tile(|x, y| {
            // A continuous horizontal grain with shorter overlapping scuffs.
            let u = x + (y * 17) % 32;
            let t = (u % 32) as f32 / 32.0;
            let streak = grain(u / 32 % 16, y) * (1.0 - t) + grain((u / 32 + 1) % 16, y) * t;
            0.35 * grain(x, y) + 0.65 * streak
        })),
    });
}

fn grain(x: usize, y: usize) -> f32 {
    let mut bits = (x as u32).wrapping_mul(0x9e3779b9) ^ (y as u32).wrapping_mul(0x85ebca6b);
    bits = (bits ^ (bits >> 16)).wrapping_mul(0x7feb352d);
    (bits >> 24) as f32 / 255.0
}

// StandardMaterial uses linear red for occlusion, green for roughness and
// blue for metallic. A value of 255 preserves the source metal factor.
fn detail_tile(sample: impl Fn(usize, usize) -> f32) -> Image {
    const SIZE: usize = 512;
    let mut data = Vec::with_capacity(SIZE * SIZE * 4 * 4 / 3);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let grain = sample(x, y);
            data.extend_from_slice(&[
                (255.0 - 24.0 * grain) as u8,
                (255.0 - 47.0 * (1.0 - grain)) as u8,
                255,
                255,
            ]);
        }
    }
    repeating_tile(data, SIZE)
}

fn repeating_tile(mut data: Vec<u8>, size: usize) -> Image {
    append_mips(&mut data, size);
    let mut tile = Image::new_uninit(
        Extent3d {
            width: size as u32,
            height: size as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    tile.data = Some(data);
    tile.texture_descriptor.mip_level_count = size.ilog2() + 1;
    tile.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::linear()
    });
    tile
}

#[cfg(not(target_arch = "wasm32"))]
fn ripples() -> Image {
    use bevy::color::ColorToPacked;

    const SIZE: usize = 128;
    let mut data = Vec::with_capacity(SIZE * SIZE * 4 * 4 / 3);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let u = Vec2::new(x as f32, y as f32) * std::f32::consts::TAU / SIZE as f32;
            // Integer wave vectors keep both height derivatives periodic at tile edges.
            let mut slope = Vec2::ZERO;
            for wave in [Vec2::new(4., 9.), Vec2::new(-13., 5.), Vec2::new(8., -19.)] {
                slope += wave.normalize() * (u.dot(wave).cos() * 0.045);
            }
            let normal = slope.extend(1.).normalize() * 0.5 + Vec3::splat(0.5);
            data.extend_from_slice(&LinearRgba::rgb(normal.x, normal.y, normal.z).to_u8_array());
        }
    }
    repeating_tile(data, SIZE)
}

// Deferred geometry and the forward pass must not share the same depth
// prepass on the character layer. Keep a per-scene material copy for props
// that are also used by the independent first-person camera.
#[cfg(not(target_arch = "wasm32"))]
fn deferred_actors(
    config: Res<super::GameConfig>,
    device: Res<bevy::render::renderer::RenderDevice>,
    actors: Query<(), With<super::player::animation::CharacterRig>>,
    parents: Query<&ChildOf>,
    mut meshes: Query<
        (Entity, &mut MeshMaterial3d<StandardMaterial>),
        Added<MeshMaterial3d<StandardMaterial>>,
    >,
    mut copies: Local<
        std::collections::HashMap<AssetId<StandardMaterial>, Handle<StandardMaterial>>,
    >,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !matches!(config.map, MapId::Inferno | MapId::Mirage) || !supports_reflections(&device) {
        copies.clear();
        return;
    }
    for (entity, mut handle) in &mut meshes {
        if !parents
            .iter_ancestors(entity)
            .any(|parent| actors.contains(parent))
        {
            continue;
        }
        if let Some(existing) = copies.get(&handle.0.id()) {
            handle.0 = existing.clone();
            continue;
        }
        let Some(source) = materials.get(&handle.0) else {
            continue;
        };
        if !matches!(source.alpha_mode, AlphaMode::Opaque | AlphaMode::Mask(_)) {
            continue;
        }
        let mut copy = source.clone();
        copy.opaque_render_method = bevy::pbr::OpaqueRendererMethod::Deferred;
        let deferred = materials.add(copy);
        copies.insert(handle.0.id(), deferred.clone());
        handle.0 = deferred;
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn supports_reflections(device: &bevy::render::renderer::RenderDevice) -> bool {
    // The deferred prepass uses additional texture slots beyond the
    // baseline 16. Smaller adapters still receive the baked courtyard.
    device.limits().max_sampled_textures_per_shader_stage > 16
}

#[cfg(not(target_arch = "wasm32"))]
fn reflective_surfaces(
    device: Res<bevy::render::renderer::RenderDevice>,
    time: Res<Time>,
    state: Res<State<super::GameState>>,
    sources: Query<
        (
            &bevy::gltf::GltfMaterialName,
            &MeshMaterial3d<StandardMaterial>,
        ),
        Added<bevy::gltf::GltfMaterialName>,
    >,
    mut active: Local<Option<AssetId<StandardMaterial>>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (name, source) in &sources {
        let Some(path) = source.0.path().map(|asset| asset.path()) else {
            continue;
        };
        let village = path.ends_with("maps/inferno/inferno.glb");
        if !village
            && !path.ends_with("maps/de_mirage/details.glb")
            && !path.ends_with("generated/mirage.glb")
            && !path.ends_with("generated/menu/mirage.glb")
        {
            continue;
        }
        if supports_reflections(&device) {
            if let Some(material) = materials.get_mut(&source.0) {
                if matches!(material.alpha_mode, AlphaMode::Opaque | AlphaMode::Mask(_)) {
                    material.opaque_render_method = bevy::pbr::OpaqueRendererMethod::Deferred;
                }
            }
        }
        if village && name.0 == "water" {
            *active = Some(source.0.id());
        }
    }
    if !matches!(
        state.get(),
        super::GameState::Playing | super::GameState::MainMenu
    ) {
        return;
    }
    let Some(id) = *active else { return };
    let Some(material) = materials.get_mut(id) else {
        *active = None;
        return;
    };
    material
        .normal_map_texture
        .get_or_insert_with(|| images.add(ripples()));
    material.uv_transform.translation = (material.uv_transform.translation
        + Vec2::new(0.036, -0.108) * time.delta_secs())
    .rem_euclid(Vec2::ONE);
}

fn finish_loaded_models(
    mut events: EventReader<AssetEvent<Gltf>>,
    assets: Res<GameAssets>,
    finishes: Res<Finishes>,
    scenes: Res<Assets<Gltf>>,
    parts: Res<Assets<GltfMesh>>,
    meshes: Res<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for event in events.read() {
        let AssetEvent::LoadedWithDependencies { id } = *event else {
            continue;
        };
        let character = assets.skins.iter().any(|skin| skin.id() == id);
        if !character
            && !assets
                .worlds
                .values()
                .chain(&assets.arms)
                .chain(&assets.knife_view)
                .chain(&assets.reference_knife_view)
                .chain(&assets.karambit_view)
                .any(|model| model.id() == id)
        {
            continue;
        }
        let Some(scene) = scenes.get(id) else {
            continue;
        };
        if assets
            .worlds
            .get(&super::config::WeaponId::M4a1s)
            .is_some_and(|asset| asset.id() == id)
        {
            for (name, handle) in &scene.named_materials {
                let (tone, roughness) = match name.as_ref() {
                    "Black_Metal" => (0.088, 0.36),
                    "Grey_Metal" => (0.147, 0.4),
                    "Grey_Plastic" => (0.075, 0.62),
                    "Black_Plastic" => (0.045, 0.59),
                    _ => continue,
                };
                if let Some(m) = materials.get_mut(handle) {
                    m.base_color = Color::linear_rgb(tone * 0.87, tone, tone * 1.12);
                    m.perceptual_roughness = roughness;
                }
            }
        }
        // These solid exports use texture alpha for surface data. Blending
        // the shell sorts its back faces over the front and hides the glove.
        use super::config::WeaponId;
        if [WeaponId::P90, WeaponId::Aug, WeaponId::Usps]
            .iter()
            .any(|key| assets.worlds.get(key).is_some_and(|model| model.id() == id))
        {
            for handle in &scene.materials {
                if let Some(material) = materials.get_mut(handle) {
                    if material.alpha_mode == AlphaMode::Blend {
                        material.alpha_mode = AlphaMode::Opaque;
                    }
                }
            }
        }
        // Several primitives can share a material. Leave it untouched if
        // even one of those primitives lacks texture coordinates.
        let mut without_uv = HashSet::new();
        let mut woven = HashSet::new();
        for part in scene.meshes.iter().filter_map(|handle| parts.get(handle)) {
            for primitive in &part.primitives {
                let Some(handle) = &primitive.material else {
                    continue;
                };
                if !meshes
                    .get(&primitive.mesh)
                    .is_some_and(|mesh| mesh.contains_attribute(Mesh::ATTRIBUTE_UV_0))
                {
                    without_uv.insert(handle.id());
                }
                if character
                    || matches!(
                        part.name.as_str(),
                        "L_Arm_Arms_0" | "R_Arm_Arms_0" | "armmesh_arms_0"
                    )
                {
                    woven.insert(handle.id());
                }
            }
        }
        for handle in &scene.materials {
            if without_uv.contains(&handle.id()) {
                continue;
            }
            let Some(material) = materials.get(handle) else {
                continue;
            };
            if material.unlit
                || material.alpha_mode != AlphaMode::Opaque
                || (material.metallic_roughness_texture.is_some()
                    && material.occlusion_texture.is_some())
            {
                continue;
            }
            let tile = if woven.contains(&handle.id()) {
                &finishes.weave
            } else {
                &finishes.brushed
            };
            if let Some(material) = materials.get_mut(handle) {
                material
                    .metallic_roughness_texture
                    .get_or_insert_with(|| tile.clone());
                material
                    .occlusion_texture
                    .get_or_insert_with(|| tile.clone());
            }
        }
    }
}

fn append_mips(data: &mut Vec<u8>, size: usize) {
    // Pack all levels once so fine strands don't shimmer at a distance.
    let mut side = size;
    let mut offset = 0;
    while side > 1 {
        for y in (0..side).step_by(2) {
            for x in (0..side).step_by(2) {
                let a = offset + 4 * (y * side + x);
                let b = a + side * 4;
                for channel in 0..4 {
                    let sum = u16::from(data[a + channel])
                        + u16::from(data[a + 4 + channel])
                        + u16::from(data[b + channel])
                        + u16::from(data[b + 4 + channel]);
                    data.push(((sum + 2) / 4) as u8);
                }
            }
        }
        offset += side * side * 4;
        side /= 2;
    }
}

// Embedded map PNGs have no mip levels. Filter them once on load, keeping
// the GPU's default sampler address modes for imported atlases.
#[cfg(not(target_arch = "wasm32"))]
fn filter_map_surfaces(
    mut events: EventReader<AssetEvent<Image>>,
    server: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
) {
    for event in events.read() {
        let AssetEvent::Added { id } = *event else {
            continue;
        };
        let Some(path) = server.get_path(id) else {
            continue;
        };
        let path = path.path();
        if !(path.starts_with("maps")
            || path.starts_with("generated/menu")
            || path.ends_with("generated/dust2.glb")
            || path.ends_with("generated/mirage.glb"))
            || path.extension().is_none_or(|ext| ext != "glb")
        {
            continue;
        }
        let Some(image) = images.get_mut(id) else {
            continue;
        };
        let size = image.width();
        if !size.is_power_of_two()
            || size != image.height()
            || size > 2048
            || image.texture_descriptor.mip_level_count != 1
            || !matches!(
                image.texture_descriptor.format,
                TextureFormat::Rgba8Unorm | TextureFormat::Rgba8UnormSrgb
            )
        {
            continue;
        }
        let Some(data) = image.data.as_mut() else {
            continue;
        };
        if data.len() != size as usize * size as usize * 4 {
            continue;
        }
        append_mips(data, size as usize);
        image.texture_descriptor.mip_level_count = size.ilog2() + 1;
        let sampler = image.sampler.get_or_init_descriptor();
        sampler.min_filter = bevy::image::ImageFilterMode::Linear;
        sampler.mag_filter = bevy::image::ImageFilterMode::Linear;
        sampler.mipmap_filter = bevy::image::ImageFilterMode::Linear;
        sampler.anisotropy_clamp = 4;
    }
}

// Keep the HUD and the separate first-person compositing camera untouched.
#[cfg(not(target_arch = "wasm32"))]
fn scene_lighting(
    device: Res<bevy::render::renderer::RenderDevice>,
    mut commands: Commands,
    config: Res<super::GameConfig>,
    server: Res<AssetServer>,
    cameras: Query<
        (Entity, Has<super::ui::menu::home_scene::HomeSceneCamera>),
        Or<(
            Added<super::player::player::WorldCamera>,
            Added<super::ui::menu::home_scene::HomeSceneCamera>,
        )>,
    >,
) {
    use bevy::{
        core_pipeline::fxaa::Fxaa,
        pbr::{Atmosphere, ScreenSpaceAmbientOcclusion, ScreenSpaceAmbientOcclusionQualityLevel},
    };
    for (entity, menu) in &cameras {
        let mut camera = commands.entity(entity);
        camera.insert((
            Fxaa::default(),
            ScreenSpaceAmbientOcclusion {
                quality_level: ScreenSpaceAmbientOcclusionQualityLevel::Medium,
                ..default()
            },
        ));
        if config.map == MapId::Mirage {
            // The streets are below Y=0. Bevy's planetary atmosphere puts
            // these cameras below ground, so use the baked daylight sky.
            camera.insert(bevy::core_pipeline::Skybox {
                image: server.load("maps/de_mirage/sky.ktx2"),
                brightness: if menu { 8_500. } else { 15_500. },
                rotation: Quat::from_rotation_y(if menu { -0.4 } else { 0. }),
            });
        } else if config.map != MapId::Warehouse {
            camera.insert(Atmosphere::EARTH);
        }
        // The cropped Mirage menu rotates the full map by -0.4 radians
        // around its A Site anchor. It also runs one EV brighter than gameplay.
        let (folder, intensity, yaw, threshold) = match config.map {
            MapId::Inferno => ("inferno", 28_000.0, 0.0, 0.17),
            MapId::Mirage if menu => ("de_mirage", 18_000.0, -0.4, 0.23),
            MapId::Mirage => ("de_mirage", 32_000.0, 0.0, 0.23),
            _ => continue,
        };
        if supports_reflections(&device) {
            camera.insert(bevy::pbr::ScreenSpaceReflections {
                perceptual_roughness_threshold: threshold,
                ..default()
            });
        }
        // The baked scene supplies reflections outside the screen and on
        // adapters without the deferred pass. Rough surfaces sample lower mips.
        camera.insert(EnvironmentMapLight {
            diffuse_map: server.load(format!("maps/{folder}/diffuse.ktx2")),
            specular_map: server.load(format!("maps/{folder}/specular.ktx2")),
            intensity,
            rotation: Quat::from_rotation_y(yaw),
            ..default()
        });
    }
}

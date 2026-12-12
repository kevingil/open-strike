//! Restore physical materials on the supplied color-only Mirage export.
//! The menu vignette uses the same named surfaces and a smaller texture set.
use super::{grain, repeating_tile};
use bevy::{gltf::GltfMaterialName, prelude::*, render::render_resource::TextureFormat};

#[derive(Clone, Copy)]
enum Surface {
    Stucco,
    Stone,
    Tile,
    Timber,
    Brass,
    Steel,
    Window,
    Cloth,
    Lamp,
}

impl Surface {
    fn named(name: &str) -> Option<Self> {
        // The duplicate Blender slots in the full scene are split by batch.
        let name = name.split('.').next()?;
        Some(match name {
            "4carz1024_glass"
            | "glasswindow048a"
            | "window_illum_backing"
            | "window_2x6_arch"
            | "window_4x6_arch"
            | "window_4x6_square"
            | "window_4x8_arch"
            | "window_4x8_arch_flat"
            | "window_4x8_square"
            | "window_4x8_square_flat"
            | "window_6x10_arch"
            | "window_6x10_arch_flat"
            | "window_a_diffuse" => Self::Window,
            "tilefloor01"
            | "tilefloor02"
            | "de_mirage_ground_tilec_blend_diffuse_"
            | "de_mirage_ground_tileh_blend_diffuse_"
            | "de_mirage_tilef_diffuse"
            | "de_mirage_tile_ver4_blend"
            | "de_mirage_tile_ver4_diffuse"
            | "marble_01"
            | "tile_int_02"
            | "tile_mall_floor00"
            | "tilewall009b"
            | "dutile1" => Self::Tile,
            "brick_ext_04"
            | "concrete_ext_07"
            | "concrete_floor_04"
            | "de_mirage_brick_ver1_diffuse"
            | "de_mirage_brick_ver1pl_blend_diffuse"
            | "de_mirage_brick_ver2_blend_update"
            | "stonestep01"
            | "stonestep02"
            | "stonestep03"
            | "stoneblocks01"
            | "wall_arch_a1"
            | "dust_arch_small"
            | "base_rocks_a"
            | "cinderblock"
            | "curbs001" => Self::Stone,
            "mirage_plaster_2"
            | "mirage_plaster_blend_3"
            | "de_mirage_plaster_blue1_blend"
            | "de_mirage_plaster_blue1_diffuse"
            | "de_mirage_plaster_salmon1_blend"
            | "de_mirage_plaster_salmon1_diffuse"
            | "de_mirage_plaster_brick4_diffuse"
            | "hpe_plaster_tan_wall"
            | "hpe_plaster_tint_tan"
            | "hpe_plaster_yellow_wall"
            | "plaster"
            | "sitebwall07a"
            | "sitebwall08a"
            | "sitebwall13a"
            | "plaster_ext_19"
            | "plaster_int_02"
            | "plasterwall021a"
            | "marketwall02"
            | "marketwall05a"
            | "residwall04a"
            | "de_mirage_base_ver1_blend"
            | "de_mirage_mid_ver1_diffuse"
            | "de_mirage_top_ver1_blend"
            | "de_mirage_top_ver1_diffuse" => Self::Stucco,
            "door01"
            | "door011"
            | "door02"
            | "door04"
            | "door_a"
            | "door_b"
            | "door_c"
            | "wood_ver3_diffuse"
            | "de_mirage_wood_ver3_diffuse"
            | "woodbeam001a"
            | "woodsteps001"
            | "large_door_b"
            | "large_door_c"
            | "small_door_b_diffuse"
            | "wood_ext_05"
            | "wood_int_02"
            | "wooddoor019a"
            | "wooddoor026a"
            | "woodfloor005a"
            | "woodsiding_ext_05"
            | "wood_pallet_01"
            | "dust_shipping_crate_02_wood_color"
            | "bench_wood_color"
            | "mkt_table2"
            | "woodtrim_ext_01"
            | "window_6x8_shutters"
            | "window_6x8_shutters_flat" => Self::Timber,
            "metalrail011a"
            | "metal_corrugated03a"
            | "metal_corrugated03b"
            | "metaldoor034a"
            | "metalhull003a"
            | "metaltrack001a"
            | "blkmetal"
            | "metalfan001a"
            | "rolling_gate"
            | "hpe_italy_pipe_wall"
            | "warehouserailing"
            | "railing01"
            | "railing01a"
            | "manholecover01"
            | "ladderaluminium"
            | "gate_door01a"
            | "roof_vent003"
            | "van1"
            | "van2" => Self::Steel,
            "lampholder2a" | "lamp_diffuse" | "porch_light003" | "streetlight001" => Self::Brass,
            "ceiling_light" | "wall_lamp_bulb" | "light_orange2" | "lightbulb01a_on"
            | "light_shop" => Self::Lamp,
            "rug01" | "rug02" | "rug03" | "rug04" | "rug05" | "rug06" | "awning01"
            | "rug_green01" | "awning_smalldoor" | "hanging_cloth_a" | "tarp_a_diffuse"
            | "bomb_site_tarp" => Self::Cloth,
            _ => return None,
        })
    }
    fn apply(self, m: &mut StandardMaterial) {
        let (roughness, metallic) = match self {
            Self::Stucco => (0.93, 0.),
            Self::Stone => (0.84, 0.),
            Self::Tile => (0.53, 0.025),
            Self::Timber => (0.72, 0.),
            Self::Brass => (0.33, 0.68),
            Self::Steel => (0.42, 0.64),
            Self::Window => (0.15, 0.52),
            Self::Cloth => (0.96, 0.),
            Self::Lamp => (0.29, 0.1),
        };
        m.specular_tint = Color::WHITE;
        m.reflectance = 0.5;
        m.metallic = metallic;
        m.perceptual_roughness = roughness;
        if matches!(self, Self::Lamp) {
            m.emissive_texture = m.base_color_texture.clone();
            m.emissive = LinearRgba::rgb(3400., 1920., 780.);
        }
    }
}

// Use the original UVs to register bevels with the tile joints, mortar and
// worn grain. Take local differences so broad painted shadows stay flat.
fn relief(source: &Image, surface: Surface) -> Option<(Image, Image)> {
    let data = source.data.as_ref()?;
    if !matches!(
        source.texture_descriptor.format,
        TextureFormat::Rgba8UnormSrgb | TextureFormat::Rgba8Unorm
    ) {
        return None;
    }
    let (w, h) = (source.width() as usize, source.height() as usize);
    let size = w.max(h).min(512).next_power_of_two();
    if w == 0 || h == 0 || data.len() < 4 * w * h {
        return None;
    }
    let (strength, detail) = match surface {
        Surface::Tile => (1.15, 0.028),
        Surface::Stone => (1.43, 0.087),
        Surface::Timber => (0.86, 0.056),
        Surface::Stucco => (0.83, 0.129),
        Surface::Cloth => (0.32, 0.063),
        _ => return None,
    };
    let mut height = Vec::with_capacity(size * size);
    for y in 0..size {
        for x in 0..size {
            let offset = 4 * ((y * h / size) * w + x * w / size);
            let pixel = &data[offset..offset + 3];
            let luma = (pixel[0] as f32 + 2. * pixel[1] as f32 + pixel[2] as f32) / 1020.;
            let grain = grain(x, y) - 0.5;
            let weave = if matches!(surface, Surface::Cloth) {
                ((x ^ y) & 2) as f32 * 0.45
            } else {
                0.
            };
            height.push(strength * luma + detail * (grain + weave));
        }
    }
    let mut normals = Vec::with_capacity(size * size * 4);
    let mut response = Vec::with_capacity(size * size * 4);
    let sample = |x: usize, y: usize| height[(y % size) * size + x % size];
    for y in 0..size {
        for x in 0..size {
            let a = sample(x + size - 1, y);
            let b = sample(x + 1, y);
            let c = sample(x, y + size - 1);
            let d = sample(x, y + 1);
            let n = Vec3::new(a - b, d - c, 1.).normalize();
            normals.extend_from_slice(&[
                (127.5 + 127.5 * n.x) as u8,
                (127.5 + 127.5 * n.y) as u8,
                (127.5 + 127.5 * n.z) as u8,
                255,
            ]);
            let cavity = ((a + b + c + d) * 0.25 - sample(x, y)).clamp(0., 0.25);
            let wear = grain(x / 8, y / 8) * 0.12 + grain(x, y) * 0.055;
            response.extend_from_slice(&[
                (255. - cavity * 360.) as u8,
                (255. * (1. - wear + cavity)) as u8,
                255,
                255,
            ]);
        }
    }
    Some((
        repeating_tile(normals, size),
        repeating_tile(response, size),
    ))
}

// The source decal atlas was flattened to opaque JPEGs. Paint new masked
// letters, rings and arrows in the existing 0..1 decal UV space.
fn paint(name: &str) -> Option<Image> {
    let letter = match name {
        "bombsite_letter_a" | "bombsite_a" => 'A',
        "bombsite_letter_b" | "bombsite_b" => 'B',
        "bombsite_left_arrow" => '<',
        "bombsite_right_arrow" => '>',
        "bombsite_line_spray" => '-',
        _ => return None,
    };
    let ring = matches!(name, "bombsite_a" | "bombsite_b");
    let mut pixels = Vec::with_capacity(256 * 256 * 4);
    for y in 0..256 {
        for x in 0..256 {
            let mut p = Vec2::new(x as f32 - 127.5, y as f32 - 127.5) / 128.;
            let radius = p.length();
            if ring {
                p *= 1.54;
            }
            if letter == '<' {
                p.x = -p.x;
            }
            let stroke = |a: Vec2, b: Vec2| {
                let v = b - a;
                let rel = p - a;
                (rel - v * (rel.dot(v) / v.length_squared()).clamp(0., 1.)).length()
            };
            let line = match letter {
                'A' => stroke(Vec2::new(-0.59, 0.78), Vec2::new(-0.04, -0.78))
                    .min(stroke(Vec2::new(0.59, 0.78), Vec2::new(0.04, -0.78)))
                    .min(stroke(Vec2::new(-0.4, 0.28), Vec2::new(0.4, 0.28))),
                'B' => {
                    let stem = stroke(Vec2::new(-0.47, -0.76), Vec2::new(-0.47, 0.76));
                    let bowl = Vec2::new((p.x - 0.09).max(0.), p.y.abs() - 0.38);
                    if p.x < -0.47 {
                        stem
                    } else {
                        stem.min((bowl.length() - 0.38).abs())
                    }
                }
                '-' => p.y.abs() * 0.22,
                _ => stroke(Vec2::new(-0.8, 0.), Vec2::new(0.74, 0.))
                    .min(stroke(Vec2::new(0.23, -0.53), Vec2::new(0.76, 0.)))
                    .min(stroke(Vec2::new(0.23, 0.53), Vec2::new(0.76, 0.))),
            };
            let distance = if ring {
                line.min((radius - 0.83).abs() * 1.7)
            } else {
                line
            };
            let dust = grain(x, y);
            let edge = 0.094 + 0.035 * grain(x / 4, y / 4) + 0.035 * dust;
            let opacity = if distance < edge && dust > 0.045 {
                255
            } else {
                0
            };
            let rgb = if letter == 'B' {
                [0.96, 0.49, 0.055]
            } else {
                [0.85, 0.069, 0.032]
            };
            for c in rgb {
                pixels.push((c * (170. + 85. * dust)) as u8);
            }
            pixels.push(opacity);
        }
    }
    Some(repeating_tile(pixels, 256))
}

pub(super) fn finish(
    mut meshes: Query<
        (
            &mut Visibility,
            &Mesh3d,
            &GltfMaterialName,
            &MeshMaterial3d<StandardMaterial>,
        ),
        Added<GltfMaterialName>,
    >,
    mut models: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    for (mut visibility, mesh, name, handle) in &mut meshes {
        let Some(path) = handle.0.path().map(|p| p.path()) else {
            continue;
        };
        if !(path.ends_with("generated/mirage.glb") || path.ends_with("generated/menu/mirage.glb"))
        {
            continue;
        }
        // These flat overlays lost their alpha channel in the export.
        // Leave the underlying wall or paving visible through the whole quad.
        let slot = name.0.split('.').next().unwrap_or_default();
        if matches!(
            slot,
            "trash_00"
                | "trash_01"
                | "trashdecal01a"
                | "trashdecal01b"
                | "trashdecal02a"
                | "trashdecal03a"
                | "trashdecal04a"
                | "trashdecal05a"
                | "hpe_plaster_decal_decay_04"
                | "hpe_plaster_decal_decay_brick_03"
                | "hpe_plaster_decal_decay_brick_04"
                | "hpe_plaster_decal_decay_brick_06"
                | "wall_worna_decal"
                | "sanddecal01"
                | "sanddecal02"
                | "dirtfloor009c_decal"
                | "decalstain015a"
                | "decalstain002a"
                | "decalstain011a"
                | "decalstain005a"
                | "drainage_stain_01"
                | "drainage_stain_03"
                | "train_dirt_decal_05"
                | "train_dirt_decal_06"
                | "train_cement_stain_01"
                | "plaster_stain_7"
        ) {
            *visibility = Visibility::Hidden;
            continue;
        }
        if let Some(decal) = paint(slot) {
            if let Some(mat) = materials.get_mut(&handle.0) {
                mat.alpha_mode = AlphaMode::Mask(0.4);
                mat.base_color = Color::WHITE;
                mat.base_color_texture = Some(images.add(decal));
                mat.depth_bias = 1.;
            }
            continue;
        }
        let Some(surface) = Surface::named(&name.0) else {
            continue;
        };
        let Some(mat) = materials.get_mut(&handle.0) else {
            continue;
        };
        surface.apply(mat);
        if mat.normal_map_texture.is_some() {
            continue;
        }
        let Some(base) = mat.base_color_texture.as_ref().and_then(|h| images.get(h)) else {
            continue;
        };
        let Some((normal, orm)) = relief(base, surface) else {
            continue;
        };
        let Some(geometry) = models.get_mut(&mesh.0) else {
            continue;
        };
        if !geometry.contains_attribute(Mesh::ATTRIBUTE_TANGENT)
            && geometry.generate_tangents().is_err()
        {
            continue;
        }
        mat.normal_map_texture = Some(images.add(normal));
        let texture = images.add(orm);
        mat.metallic_roughness_texture = Some(texture.clone());
        mat.occlusion_texture = Some(texture);
    }
}

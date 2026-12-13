//! Local rotating radar drawn from the collision-validated walkable map.
use crate::game::{
    bots::navigation::Navigation,
    config::{GameConfig, GameMode},
    matchplay::{rounds::RoundState, Combatant},
    player::{
        player::LocalPlayer,
        presentation::{self, PoseHistory},
    },
    GameState,
};
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use bevy_fps_controller::controller::FpsControllerInput;
const SIZE: usize = 256;
#[derive(Resource)]
pub struct HudImages {
    pub radar: Handle<Image>,
    pub shield: Handle<Image>,
}
pub struct RadarPlugin;
impl Plugin for RadarPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, prepare)
            .add_systems(Update, update.run_if(in_state(GameState::Playing)));
    }
}
fn texture(width: usize, height: usize, data: Vec<u8>) -> Image {
    Image::new(
        Extent3d {
            width: width as u32,
            height: height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
}
fn icon(width: usize, height: usize, polygons: &[&[(f32, f32)]]) -> Image {
    let mut data = vec![0; width * height * 4];
    for y in 0..height {
        for x in 0..width {
            let point = Vec2::new(x as f32 / width as f32, y as f32 / height as f32);
            if polygons.iter().any(|polygon| {
                let mut inside = false;
                let mut previous = polygon.len() - 1;
                for current in 0..polygon.len() {
                    let (ax, ay) = polygon[current];
                    let (bx, by) = polygon[previous];
                    if (ay > point.y) != (by > point.y)
                        && point.x < (bx - ax) * (point.y - ay) / (by - ay) + ax
                    {
                        inside = !inside;
                    }
                    previous = current;
                }
                inside
            }) {
                data[(y * width + x) * 4..(y * width + x) * 4 + 4]
                    .copy_from_slice(&[8, 220, 211, 255]);
            }
        }
    }
    texture(width, height, data)
}
pub(super) fn prepare(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let shield = icon(
        32,
        40,
        &[&[
            (0.16, 0.06),
            (0.84, 0.06),
            (0.90, 0.50),
            (0.76, 0.77),
            (0.50, 0.98),
            (0.24, 0.77),
            (0.10, 0.50),
        ]],
    );
    commands.insert_resource(HudImages {
        radar: images.add(texture(SIZE, SIZE, vec![0; SIZE * SIZE * 4])),
        shield: images.add(shield),
    });
}

const ORIGIN: Vec2 = Vec2::splat(SIZE as f32 * 0.5);
const RADIUS: f32 = SIZE as f32 * 0.5 - 3.0;
const INK: [u8; 4] = [6, 13, 23, 255];
const MINT: [u8; 4] = [96, 232, 225, 255];

#[derive(Default)]
struct RadarCache {
    last_draw: f32,
    floor: Vec<Vec3>,
    mask: Vec<u8>,
}

impl RadarCache {
    fn rebuild(&mut self, nav: &Navigation) {
        self.floor.clear();
        self.mask.resize(SIZE * SIZE, 0);
        // Collision sampling also finds the insides of buildings and the
        // apron outside the level. Loading verifies a path from every spawn
        // to this destination, so only its connected component is playable.
        let Some(&root) = nav.destinations.first() else {
            return;
        };
        let mut seen = vec![false; nav.positions.len()];
        let mut stack = vec![root];
        seen[root] = true;
        while let Some(index) = stack.pop() {
            self.floor.push(nav.positions[index]);
            for &next in &nav.edges[index] {
                if !seen[next] {
                    stack.push(next);
                    seen[next] = true;
                }
            }
        }
    }

    fn draw_floor(
        &mut self,
        data: &mut [u8],
        height: f32,
        project: impl Fn(Vec3) -> Vec2,
        size: usize,
    ) {
        self.mask.fill(0);
        for &position in &self.floor {
            let dy = position.y - height;
            if dy.abs() > 5.0 {
                continue;
            }
            let p = project(position);
            if p.distance_squared(ORIGIN) > RADIUS * RADIUS {
                continue;
            }
            let start = (p - Vec2::splat((size - 1) as f32 * 0.5))
                .round()
                .as_uvec2();
            let shade = if dy > 0.0 { 2 } else { 1 };
            for y in start.y as usize..start.y as usize + size {
                let row = y * SIZE + start.x as usize;
                for cell in &mut self.mask[row..row + size] {
                    *cell = (*cell).max(shade);
                }
            }
        }
        for (i, pixel) in data.chunks_exact_mut(4).enumerate() {
            let (x, y) = (i % SIZE, i / SIZE);
            let d = Vec2::new(x as f32, y as f32).distance_squared(ORIGIN);
            let color = if d > (RADIUS + 2.0).powi(2) {
                [0; 4]
            } else if d > RADIUS * RADIUS {
                [167, 197, 208, 208]
            } else if self.mask[i] != 0 {
                // The circular mask leaves a three-pixel border around all
                // samples, including those at the horizontal and vertical axes.
                if [i - 1, i + 1, i - SIZE, i + SIZE]
                    .iter()
                    .any(|&j| self.mask[j] == 0)
                {
                    [137, 170, 189, 251]
                } else if self.mask[i] == 2 {
                    [96, 124, 145, 245]
                } else {
                    [61, 85, 106, 246]
                }
            } else if x % 32 == 0 || y % 32 == 0 {
                [23, 37, 52, 226]
            } else {
                [7, 14, 24, 223]
            };
            pixel.copy_from_slice(&color);
        }
    }
}

fn disc(data: &mut [u8], point: Vec2, radius: i32, color: [u8; 4]) {
    let p = point.round().as_ivec2();
    for y in -radius..=radius {
        for x in -radius..=radius {
            if x * x + y * y > radius * radius {
                continue;
            }
            let q = (p + IVec2::new(x, y)).as_vec2();
            if q.distance_squared(ORIGIN) >= RADIUS * RADIUS {
                continue;
            }
            let index = (q.y as usize * SIZE + q.x as usize) * 4;
            data[index..index + 4].copy_from_slice(&color);
        }
    }
}

const B: [u8; 7] = [
    0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110,
];
const A: [u8; 7] = [
    0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
];

fn site(data: &mut [u8], point: Vec2, glyph: [u8; 7], color: [u8; 4], active: bool) {
    let offset = (point - ORIGIN).clamp_length_max(RADIUS - 15.0);
    let center = if offset.length_squared() < 24.0 * 24.0 {
        // Keep the heading arrow readable while standing in the zone.
        ORIGIN + offset.try_normalize().unwrap_or(Vec2::NEG_Y) * 24.0
    } else {
        ORIGIN + offset
    };
    if active {
        disc(data, center, 14, [255, 255, 255, 255]);
    }
    disc(data, center, 12, INK);
    disc(data, center, 10, color);
    let start = center.round().as_uvec2() - UVec2::new(5, 7);
    for (row, bits) in glyph.into_iter().enumerate() {
        for col in 0..5 {
            if bits & (1 << (4 - col)) != 0 {
                for y in 0..2 {
                    let i =
                        ((start.y as usize + 2 * row + y) * SIZE + start.x as usize + 2 * col) * 4;
                    data[i..i + 4].copy_from_slice(&INK);
                    data[i + 4..i + 8].copy_from_slice(&INK);
                }
            }
        }
    }
}

fn update(
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    config: Res<GameConfig>,
    round: Res<RoundState>,
    mut cache: Local<RadarCache>,
    nav: Res<Navigation>,
    handles: Res<HudImages>,
    mut images: ResMut<Assets<Image>>,
    player: Query<(&Transform, &Combatant, &FpsControllerInput, &PoseHistory), With<LocalPlayer>>,
    allies: Query<(&Transform, &Combatant), Without<LocalPlayer>>,
) {
    if !config.mode.scored() {
        return;
    }
    if nav.is_changed() || cache.mask.is_empty() {
        cache.rebuild(&nav);
    } else if time.elapsed_secs() - cache.last_draw < 0.1 {
        return;
    }
    let Ok((body, local, input, history)) = player.single() else {
        return;
    };
    let Some(data) = images
        .get_mut(&handles.radar)
        .and_then(|image| image.data.as_mut())
    else {
        return;
    };
    cache.last_draw = time.elapsed_secs();
    let camera = presentation::position(history, body.translation, fixed.overstep_fraction());
    // Map XZ to screen XY. A positive camera yaw turns toward -X, which
    // must then project straight up, with the player's right on screen +X.
    let rotation = Mat2::from_angle(input.yaw);
    let (scale, cell_size) = if nav.objectives.is_some() {
        (2.0, 2)
    } else {
        (3.0, 3)
    };
    let project = |point: Vec3| ORIGIN + rotation * (point - camera).xz() * scale;
    cache.draw_floor(data, camera.y, project, cell_size);
    if config.mode.teams() {
        for (transform, actor) in &allies {
            if actor.alive() && actor.team == local.team {
                let point = project(transform.translation);
                disc(data, point, 5, INK);
                disc(data, point, 3, MINT);
            }
        }
    }
    let goal = round.goal(local.team);
    if let Some([b, a]) = nav.objectives.filter(|_| config.mode != GameMode::Rescue) {
        for (index, glyph, color) in [(b, B, [255, 199, 82, 255]), (a, A, [255, 125, 97, 255])] {
            let point = nav.positions[index];
            let active = goal == Some(point);
            if config.mode.rounds()
                && (goal.is_none()
                    || (!active && (config.mode == GameMode::Wingman || round.linked())))
            {
                continue;
            }
            site(
                data,
                project(point),
                glyph,
                if round.linked() {
                    [255, 71, 99, 255]
                } else {
                    color
                },
                active,
            );
        }
    } else if let Some(goal) = goal {
        let point = ORIGIN + (project(goal) - ORIGIN).clamp_length_max(RADIUS - 9.0);
        disc(data, point, 8, INK);
        disc(
            data,
            point,
            6,
            if config.mode == GameMode::Rescue {
                MINT
            } else {
                [255, 195, 86, 255]
            },
        );
        disc(data, point, 3, INK);
    }
    for (outline, color) in [(2, INK), (0, [255; 4])] {
        for y in 0..12 {
            disc(
                data,
                ORIGIN + Vec2::Y * (y as f32 - 10.0),
                y / 2 + outline,
                color,
            );
        }
    }
}

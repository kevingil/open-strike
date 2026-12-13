//! Match rules and spawn positions shared by offline play and dedicated servers.
pub mod rounds;
use crate::game::{
    bots::navigation::Navigation,
    config::{GameConfig, GameMode, WeaponId},
    game::SimulationSet,
    map::MapConfig,
    net::NetRole,
    player::player::BODY_HEIGHT,
    weapons::{WeaponState, KNIFE},
    GameState,
};
use bevy::prelude::*;
use bevy_fps_controller::controller::*;
use bevy_rapier3d::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Team {
    Attacker,
    Defender,
}
impl Team {
    pub fn index(self) -> usize {
        if self == Self::Attacker {
            0
        } else {
            1
        }
    }
}

pub const ARMS_RACE: [WeaponId; 12] = [
    WeaponId::Mp9,
    WeaponId::Mac10,
    WeaponId::P90,
    WeaponId::Nova,
    WeaponId::Xm1014,
    WeaponId::Galil,
    WeaponId::Famas,
    WeaponId::M4a4,
    WeaponId::AK47,
    WeaponId::Ssg08,
    WeaponId::Deagle,
    WeaponId::Glock18,
];
pub const ARMS_RACE_LIMIT: u32 = ARMS_RACE.len() as u32;

/// World-space feet and yaw used for both first entry and respawn.
#[derive(Resource)]
pub struct SpawnLayout {
    pads: [Vec<(Vec3, f32)>; 2],
}

impl SpawnLayout {
    pub fn new(mode: &GameMode, map: &MapConfig, navigation: &Navigation) -> Self {
        let transform = map.transform.to_transform();
        let pads = [Team::Attacker, Team::Defender].map(|team| {
            let mut points: Vec<_> = map
                .spawn_points
                .iter()
                .filter(|s| !mode.teams() || s.team.is_none() || s.team == Some(team))
                .map(|s| {
                    (
                        transform.transform_point(s.position.to_vec3()),
                        s.rotation.to_radians(),
                    )
                })
                .collect();
            // Six team pads cannot seat eight solo players. Include the map's
            // authored destinations after navigation has validated their routes.
            if mode.free_for_all() {
                for &node in &navigation.destinations {
                    let feet = navigation.positions[node];
                    if points.iter().all(|(p, _)| p.distance(feet) >= 1.5) {
                        points.push((feet, 0.0));
                    }
                }
            }
            points
        });
        let mut layout = Self { pads };
        // Expand larger squads outwards along connected floor cells from their
        // authored starts. Reserve both teams' pads before allocating new ones.
        if mode.rounds() {
            for team in [Team::Attacker, Team::Defender] {
                let mut queue = std::collections::VecDeque::new();
                let mut seen = vec![false; navigation.positions.len()];
                for &(position, yaw) in layout.for_team(team) {
                    if let Some(node) = navigation.nearest(position) {
                        queue.push_back((node, yaw));
                        seen[node] = true;
                    }
                }
                while layout.for_team(team).len() < mode.team_size() {
                    let Some((node, yaw)) = queue.pop_front() else {
                        break;
                    };
                    let p = navigation.positions[node];
                    if layout
                        .pads
                        .iter()
                        .flatten()
                        .all(|(other, _)| p.distance(*other) >= 1.5)
                    {
                        layout.pads[team.index()].push((p, yaw));
                    }
                    for &edge in &navigation.edges[node] {
                        if !seen[edge] {
                            seen[edge] = true;
                            queue.push_back((edge, yaw));
                        }
                    }
                }
            }
        }
        layout
    }

    pub fn for_team(&self, team: Team) -> &[(Vec3, f32)] {
        &self.pads[team.index()]
    }
}

#[derive(Component)]
pub struct Combatant {
    pub team: Team,
    pub health: f32,
    pub armor: f32,
    pub name: String,
    pub kills: u32,
    pub deaths: u32,
    pub respawn_remaining: f32,
    pub protection_remaining: f32,
    pub slot: usize,
    /// Increments on every respawn so a networked client can detect the teleport.
    pub respawn_seq: u32,
    /// Stable identity on the wire; 0 for purely local actors.
    pub net_id: u32,
}
pub const BOT_NAMES: [&str; 12] = [
    "CEDAR", "MASON", "ROOK", "FLINT", "ASH", "BIRCH", "SLATE", "HOLLOW", "MARSH", "REED", "QUILL",
    "VALE",
];
impl Combatant {
    pub fn new(team: Team, slot: usize) -> Self {
        Self::named(
            team,
            slot,
            if slot == 0 {
                "YOU".to_string()
            } else {
                BOT_NAMES[(slot - 1) % BOT_NAMES.len()].to_string()
            },
        )
    }
    pub fn named(team: Team, slot: usize, name: String) -> Self {
        Self {
            team,
            health: 100.0,
            armor: 100.0,
            name,
            kills: 0,
            deaths: 0,
            respawn_remaining: 0.0,
            protection_remaining: 2.0,
            slot,
            respawn_seq: 0,
            net_id: 0,
        }
    }
    pub fn alive(&self) -> bool {
        self.health > 0.0
    }
}

#[derive(Component, Default)]
pub struct ActorIntent {
    pub interact: bool,
    pub fire: bool,
    pub reload: bool,
    pub selection: Option<crate::game::weapons::WeaponSelection>,
}

#[derive(Resource, Default)]
pub struct MatchSession {
    pub waiting: bool,
    /// Team totals in TDM, the two highest individual scores in DM.
    pub score: [u32; 2],
    pub practice_hits: u32,
    pub practice_streak: u32,
    pub practice_best: u32,
    winner: Option<Winner>,
    pub elapsed: f32,
    pub result: String,
}

enum Winner {
    Team(Team),
    Player(Entity),
}

impl MatchSession {
    pub fn won(&self, id: Entity, team: Team) -> bool {
        match self.winner {
            Some(Winner::Player(winner)) => id == winner,
            Some(Winner::Team(side)) => team == side,
            None => false,
        }
    }
}

#[derive(Event, Clone)]
pub struct KillNotice {
    pub killer_entity: Entity,
    pub victim_entity: Entity,
    pub victim_team: Team,
    pub weapon: WeaponId,
    pub headshot: bool,
    pub killer: String,
    pub victim: String,
    pub team: Team,
}

pub struct MatchPlugin;
impl Plugin for MatchPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(rounds::RoundPlugin)
            .init_resource::<MatchSession>()
            .add_event::<KillNotice>()
            // A frame may have several fixed ticks before Finished takes effect.
            .configure_sets(
                FixedUpdate,
                SimulationSet::Combat.run_if(|session: Res<MatchSession>| {
                    !session.waiting && session.result.is_empty()
                }),
            )
            .add_systems(OnEnter(GameState::Loading), reset_match)
            .add_systems(
                FixedUpdate,
                update_match
                    .in_set(SimulationSet::Match)
                    .run_if(in_state(GameState::Playing)),
            );
    }
}
fn reset_match(mut session: ResMut<MatchSession>) {
    *session = MatchSession::default();
}

pub fn update_match(
    time: Res<Time>,
    role: Res<NetRole>,
    config: Res<GameConfig>,
    spawns: Res<SpawnLayout>,
    mut commands: Commands,
    mut session: ResMut<MatchSession>,
    mut next: ResMut<NextState<GameState>>,
    context: ReadRapierContext,
    mut actors: Query<(
        Entity,
        &mut Combatant,
        &mut Transform,
        &mut Velocity,
        &mut FpsControllerInput,
        &mut FpsController,
        &mut WeaponState,
        &mut ActorIntent,
    )>,
) {
    if session.waiting || config.mode.rounds() || !session.result.is_empty() {
        return;
    }
    let dt = time.delta_secs();
    session.elapsed += dt;
    let mut positions: Vec<(Entity, Vec3)> = actors
        .iter()
        .filter(|(_, a, ..)| a.alive())
        .map(|(e, _, t, ..)| (e, t.translation))
        .collect();
    for (
        entity,
        mut actor,
        mut transform,
        mut velocity,
        mut input,
        mut controller,
        mut weapon,
        mut intent,
    ) in &mut actors
    {
        // Resolve all promotions and melee demotions once after the combat tick.
        if config.mode == GameMode::ArmsRace {
            if let Some(&gun) = ARMS_RACE.get(actor.kills as usize) {
                if weapon.gun != gun {
                    *weapon = WeaponState {
                        shots: weapon.shots,
                        slashes: weapon.slashes,
                        equips: weapon.equips + 1,
                        equip_remaining: KNIFE.equip_seconds,
                        ..WeaponState::armed(gun, weapon.melee_weapon)
                    };
                }
            }
        }
        actor.protection_remaining = (actor.protection_remaining - dt).max(0.0);
        if transform.translation.y < -30.0 && actor.alive() && !role.is_client() {
            commands.entity(entity).insert(ColliderDisabled);
            actor.health = 0.0;
            actor.deaths += 1;
            actor.respawn_remaining = config.match_settings.respawn_time.as_secs_f32();
        }
        if actor.alive() {
            continue;
        }
        velocity.linvel = Vec3::ZERO;
        input.movement = Vec3::ZERO;
        input.jump = false;
        intent.fire = false;
        intent.reload = false;
        intent.selection = None;
        // A client only mirrors the server's respawn timer and teleport.
        if role.is_client() {
            continue;
        }
        actor.respawn_remaining -= dt;
        if actor.respawn_remaining > 0.0 {
            continue;
        }
        let candidates = spawns.for_team(actor.team);
        let Ok(physics) = context.single() else {
            continue;
        };
        for i in 0..candidates.len() {
            let (feet, yaw) =
                candidates[(i + actor.slot + actor.deaths as usize) % candidates.len()];
            let center = feet + Vec3::Y * (BODY_HEIGHT * 0.5 + 0.03);
            if positions
                .iter()
                .any(|(other, p)| *other != entity && p.distance(center) < 1.5)
            {
                continue;
            }
            let shape = Collider::cylinder(BODY_HEIGHT * 0.5 - 0.03, 0.29);
            let mut blocked = false;
            physics.intersections_with_shape(
                center,
                Quat::IDENTITY,
                &shape,
                QueryFilter::default()
                    .exclude_sensors()
                    .exclude_rigid_body(entity),
                |_| {
                    blocked = true;
                    false
                },
            );
            if blocked {
                continue;
            }
            commands.entity(entity).remove::<ColliderDisabled>();
            transform.translation = center;
            controller.height = BODY_HEIGHT;
            controller.ground_tick = 0;
            input.yaw = yaw;
            input.pitch = 0.0;
            *weapon = WeaponState::armed(weapon.gun, weapon.melee_weapon);
            actor.health = 100.0;
            actor.armor = 100.0;
            actor.protection_remaining = 2.0;
            actor.respawn_seq = actor.respawn_seq.wrapping_add(1);
            positions.push((entity, center));
            info!("Respawn {:?} at {:?}", entity, feet);
            break;
        }
    }
    if role.is_client() || !config.mode.scored() {
        return;
    }
    let mut leader = None;
    if config.mode.free_for_all() {
        let mut top = [0, 0];
        for (entity, actor, ..) in actors.iter() {
            if actor.kills > top[0] {
                top = [actor.kills, top[0]];
                leader = Some((entity, actor));
            } else {
                top[1] = top[1].max(actor.kills);
            }
        }
        session.score = top;
    }

    let score_limit = if config.mode == GameMode::ArmsRace {
        Some(ARMS_RACE_LIMIT)
    } else {
        config.match_settings.score_limit
    };
    let limit_hit =
        score_limit.is_some_and(|limit| session.score.iter().any(|&score| score >= limit));
    let expired = config
        .match_settings
        .time_limit
        .is_some_and(|limit| session.elapsed >= limit.as_secs_f32());
    if !limit_hit && !expired {
        return;
    }

    let [first, second] = session.score;
    let (result, winner) = if first == second {
        ("DRAW".to_owned(), None)
    } else if let Some((id, actor)) = leader {
        let result = if !role.online() && actor.slot == 0 {
            "YOU WIN".to_owned()
        } else {
            format!("{} WINS", actor.name)
        };
        (result, Some(Winner::Player(id)))
    } else if first > second {
        (
            "ATTACKERS WIN".to_owned(),
            Some(Winner::Team(Team::Attacker)),
        )
    } else {
        (
            "DEFENDERS WIN".to_owned(),
            Some(Winner::Team(Team::Defender)),
        )
    };
    session.result = result;
    session.winner = winner;
    next.set(GameState::Finished);
}

/// Free-for-all treats every other actor as hostile.
pub fn hostile(mode: &GameMode, a: Team, b: Team) -> bool {
    !mode.teams() || a != b
}

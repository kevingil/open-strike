//! Objective rounds shared by the offline game and dedicated server. Teams retain their colors and scores when roles swap.
use super::{ActorIntent, Combatant, MatchSession, SpawnLayout, Team, Winner};
use crate::game::{
    bots::{navigation::Navigation, BotController},
    config::{GameConfig, GameMode},
    game::SimulationSet,
    net::NetRole,
    player::player::BODY_HEIGHT,
    weapons::WeaponState,
    GameState,
};
use bevy::math::FloatOrd;
use bevy::prelude::*;
use bevy_fps_controller::controller::{FpsController, FpsControllerInput};
use bevy_rapier3d::prelude::{ColliderDisabled, PhysicsSet, Velocity};

const COMPETITIVE_TARGET: u32 = 7;
const RADIUS: f32 = 2.4;
const CAPTURE: f32 = 3.0;
const RECOVER: f32 = 4.0;

pub(crate) mod crew;

pub struct RoundPlugin;

fn active(config: Res<GameConfig>, role: Res<NetRole>) -> bool {
    config.mode.rounds() && !role.is_client()
}

fn live(round: Res<RoundState>) -> bool {
    round.break_time <= 0.0 && round.timeout <= 0.0
}

impl Plugin for RoundPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RoundState>()
            .add_systems(
                OnEnter(GameState::Loading),
                |mut round: ResMut<RoundState>| {
                    *round = default();
                },
            )
            .configure_sets(
                FixedUpdate,
                (
                    SimulationSet::Intent.run_if(live.or(|role: Res<NetRole>| role.online())),
                    SimulationSet::Movement.run_if(live),
                    PhysicsSet::StepSimulation.run_if(live),
                    SimulationSet::Combat.run_if(live),
                ),
            )
            .add_systems(
                FixedUpdate,
                tick.in_set(SimulationSet::Match)
                    .run_if(in_state(GameState::Playing))
                    .run_if(active),
            );
        if app.is_plugin_added::<bevy::gizmos::GizmoPlugin>() {
            app.add_systems(
                PostUpdate,
                crew::pose_arms
                    .after(bevy::app::Animation)
                    .before(TransformSystem::TransformPropagate)
                    .run_if(in_state(GameState::Playing))
                    .run_if(active),
            );
            app.add_systems(
                Update,
                (draw, crew::present)
                    .run_if(in_state(GameState::Playing))
                    .run_if(|config: Res<GameConfig>| config.mode.rounds()),
            );
        }
    }
}

/// Every bot assignment is a connected floor position within the same zone.
#[derive(Default, Clone, Debug, serde::Serialize, serde::Deserialize)]
struct Zone {
    center: Vec3,
    #[serde(skip)]
    pads: Vec<Vec3>,
}

impl Zone {
    fn at(nav: &Navigation, node: usize) -> Self {
        let center = nav.positions[node];
        let mut zone = Self {
            center,
            pads: vec![center],
        };
        let mut frontier = vec![node];
        let mut visited = vec![node];
        while let Some(next) = frontier.pop() {
            for &edge in &nav.edges[next] {
                let point = nav.positions[edge];
                if visited.contains(&edge) || !zone.contains(point) {
                    continue;
                }
                frontier.push(edge);
                visited.push(edge);
                if zone.pads.iter().all(|p| p.distance(point) >= 0.95) {
                    zone.pads.push(point);
                }
            }
        }
        zone
    }

    fn contains(&self, feet: Vec3) -> bool {
        (feet.y - self.center.y).abs() < 1.1 && feet.xz().distance(self.center.xz()) <= RADIUS
    }
}

#[derive(Default, Resource, Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct RoundState {
    bomb: Option<Bomb>,
    pub number: u32,
    pub target: u32,
    pub remaining: f32,
    sites: Vec<Zone>,
    exit: Zone,
    selected: usize,
    progress: f32,
    contested: bool,
    linked: bool,
    rescue: bool,
    #[serde(skip)]
    escort: Option<Entity>,
    swapped: bool,
    break_time: f32,
    announcement: String,
    replay: bool,
    timeout: f32,
    timeout_used: bool,
    concede: f32,
}

fn other(team: Team) -> Team {
    match team {
        Team::Attacker => Team::Defender,
        Team::Defender => Team::Attacker,
    }
}

fn label(team: Team) -> &'static str {
    match team {
        Team::Attacker => "RED",
        Team::Defender => "BLUE",
    }
}

impl RoundState {
    fn offense(&self) -> Team {
        if self.swapped {
            Team::Defender
        } else {
            Team::Attacker
        }
    }

    fn destination(&self, team: Team, slot: usize) -> Option<&Zone> {
        if self.break_time > 0.0 || self.sites.is_empty() {
            return None;
        }
        if self.escort.is_some() {
            return Some(&self.exit);
        }
        let choice = if self.linked || self.progress > 0.0 {
            self.selected
        } else {
            // Both squads split between available sites until someone starts a capture.
            (slot + self.number as usize + team.index()) % self.sites.len()
        };
        self.sites.get(choice)
    }

    pub fn linked(&self) -> bool {
        self.linked
    }

    pub fn goal(&self, team: Team) -> Option<Vec3> {
        self.destination(team, 0).map(|zone| zone.center)
    }

    pub fn bot_goal(&self, team: Team, slot: usize) -> Option<Vec3> {
        self.destination(team, slot)
            .filter(|zone| !zone.pads.is_empty())
            .map(|zone| zone.pads[slot % zone.pads.len()])
    }

    pub fn status(&self, team: Team, slot: usize) -> String {
        if self.concede > 0.0 {
            return format!("Surrender • Hold F8 {:.1}s", 2.0 - self.concede);
        }
        if self.timeout > 0.0 {
            return format!("Tactical timeout • {:.0}s", self.timeout.ceil());
        }
        if self.break_time > 0.0 {
            return format!("{} • {:.0}s", self.announcement, self.break_time.ceil());
        }
        let attacking = team == self.offense();
        if let Some(bomb) = &self.bomb {
            let role = if attacking { "T" } else { "CT" };
            let task = if self.linked {
                if attacking {
                    "Bomb planted • Defend site"
                } else {
                    "Bomb planted • Hold E to defuse"
                }
            } else if !attacking {
                "Defend A and B"
            } else if bomb.carrier == Some(slot) {
                "You have the bomb • Hold E at a site"
            } else if bomb.carrier.is_some() {
                "Escort carrier"
            } else {
                "Recover dropped bomb"
            };
            let mut status = format!("{role} • {task}");
            if bomb.user == Some(slot) {
                let duration = if self.linked { RECOVER } else { CAPTURE };
                status = format!(
                    "{role} • {}  {:.0}%",
                    if self.linked { "Defusing" } else { "Planting" },
                    100. * self.progress / duration
                );
            }
            return status;
        }
        let task = if self.escort.is_some() {
            if attacking {
                "Intercept escort"
            } else {
                "Escort to exit"
            }
        } else if self.rescue {
            if attacking {
                "Guard crew"
            } else {
                "Reach crew"
            }
        } else if self.linked {
            if attacking {
                "Protect link"
            } else {
                "Reclaim link"
            }
        } else if attacking {
            "Hold a site"
        } else {
            "Deny capture"
        };
        if self.contested {
            format!("{task} • Contested")
        } else if self.progress > 0.0 {
            let duration = if self.linked { RECOVER } else { CAPTURE };
            format!("{task} • {:.0}%", 100.0 * self.progress / duration)
        } else {
            task.into()
        }
    }

    fn start(&mut self, mode: &GameMode, nav: &Navigation, spawns: &SpawnLayout) {
        if !self.replay {
            self.number += 1;
        }
        self.replay = false;
        self.target = match mode {
            GameMode::Wingman => 5,
            GameMode::Competitive => self.target.max(COMPETITIVE_TARGET),
            GameMode::Casual => 2,
            _ => 3,
        };
        self.remaining = if *mode == GameMode::Wingman {
            75.0
        } else {
            105.0
        };
        self.bomb = None;
        self.rescue = *mode == GameMode::Rescue;
        self.progress = 0.0;
        self.contested = false;
        self.linked = false;
        self.escort = None;
        self.selected = 0;
        self.break_time = 0.0;
        let team_spawn = |team| spawns.for_team(team)[0].0;
        let a = team_spawn(Team::Attacker);
        let b = team_spawn(Team::Defender);
        if let Some(exit) = nav.nearest(b) {
            self.exit = Zone::at(nav, exit);
        }
        // Level loading establishes a route from every spawn to each destination.
        if let Some([first, second]) = nav.objectives {
            self.sites = vec![Zone::at(nav, first)];
            if !self.rescue && *mode != GameMode::Wingman {
                self.sites.push(Zone::at(nav, second));
            }
            return;
        }
        let destinations = &nav.destinations;
        let Some(&first) = destinations.iter().max_by_key(|&&node| {
            let point = nav.positions[node];
            FloatOrd(point.distance(a).min(point.distance(b)))
        }) else {
            return;
        };
        self.sites = vec![Zone::at(nav, first)];
        if !self.rescue && *mode != GameMode::Wingman {
            if let Some(&second) = destinations.iter().max_by_key(|&&node| {
                let point = nav.positions[node];
                FloatOrd(
                    point
                        .distance(a)
                        .min(point.distance(b))
                        .min(point.distance(nav.positions[first])),
                )
            }) {
                if nav.positions[first].distance(nav.positions[second]) > RADIUS * 2.0 {
                    self.sites.push(Zone::at(nav, second));
                }
            }
        }
    }

    fn resolve(
        &mut self,
        dt: f32,
        living: &[(Entity, Team, Vec3)],
        participants: &[Participant],
    ) -> Option<(Team, &'static str)> {
        let attack = self.offense();
        let defense = other(attack);
        let any = |team| living.iter().any(|(_, side, _)| *side == team);
        if !any(defense) {
            return Some((attack, "Elimination"));
        }
        // A completed link remains active even if its last owner is eliminated.
        if !any(attack) && !self.linked {
            return Some((defense, "Elimination"));
        }
        self.remaining = (self.remaining - dt).max(0.0);
        if self.remaining == 0.0 {
            return Some(if self.linked || self.rescue {
                (
                    attack,
                    if self.bomb.is_some() {
                        "Bomb timer expired"
                    } else if self.linked {
                        "Link complete"
                    } else {
                        "Time"
                    },
                )
            } else {
                (defense, "Time")
            });
        }
        if self.bomb.is_some() {
            return self.bomb_tick(dt, participants);
        }
        let occupants = |zone: &Zone, team| {
            living
                .iter()
                .find(|(_, side, p)| *side == team && zone.contains(*p))
                .map(|(e, _, _)| *e)
        };
        self.contested = false;
        if self.rescue {
            if let Some(carrier) = self.escort {
                if let Some((_, _, point)) = living.iter().find(|(entity, _, _)| *entity == carrier)
                {
                    if self.exit.contains(*point) {
                        return Some((defense, "Crew safe"));
                    }
                    return None;
                }
                self.escort = None;
            }
            let crew = &self.sites[0];
            self.contested = occupants(crew, attack).is_some();
            if !self.contested {
                self.escort = occupants(crew, defense);
            }
            return None;
        }

        let capturing = if self.linked { defense } else { attack };
        let current = self.selected;
        if !self.linked {
            let free = |site: &Zone| {
                occupants(site, capturing).is_some() && occupants(site, defense).is_none()
            };
            if !free(&self.sites[current]) {
                let candidate = self.sites.iter().position(free).or_else(|| {
                    self.sites
                        .iter()
                        .position(|site| occupants(site, capturing).is_some())
                });
                if let Some(index) = candidate {
                    if index != current {
                        self.progress = 0.0;
                        self.selected = index;
                    }
                }
            }
        }
        let site = &self.sites[self.selected];
        if occupants(site, capturing).is_none() {
            self.progress = 0.0;
        } else if occupants(site, other(capturing)).is_some() {
            self.contested = true;
        } else {
            self.progress += dt;
            if self.linked && self.progress >= RECOVER {
                return Some((defense, "Link reclaimed"));
            }
            if !self.linked && self.progress >= CAPTURE {
                self.linked = true;
                self.remaining = 30.0;
                self.progress = 0.0;
            }
        }
        None
    }
}

pub(crate) fn tick(
    role: Res<NetRole>,
    mut commands: Commands,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    config: Res<GameConfig>,
    spawns: Res<SpawnLayout>,
    nav: Res<Navigation>,
    mut round: ResMut<RoundState>,
    mut session: ResMut<MatchSession>,
    mut next: ResMut<NextState<GameState>>,
    mut actors: Query<(
        Entity,
        &mut Combatant,
        &mut Transform,
        &mut Velocity,
        &mut FpsControllerInput,
        &mut FpsController,
        &mut WeaponState,
        &mut ActorIntent,
        Option<&mut BotController>,
    )>,
) {
    if session.waiting || !session.result.is_empty() || actors.is_empty() {
        return;
    }
    let dt = time.delta_secs();
    let ranked = config.mode == GameMode::Competitive;
    if round.number == 0 {
        round.start(&config.mode, &nav, &spawns);
        if round.sites.is_empty() {
            session.result = "No objective locations".into();
            next.set(GameState::Finished);
            return;
        }
    }
    if round.break_time > 0.0 {
        round.break_time -= dt;
        if round.break_time > 0.0 {
            return;
        }
        round.start(&config.mode, &nav, &spawns);

        for (
            entity,
            mut actor,
            mut transform,
            mut velocity,
            mut input,
            mut controller,
            mut weapon,
            mut intent,
            bot,
        ) in &mut actors
        {
            let side = if round.swapped {
                other(actor.team)
            } else {
                actor.team
            };
            let (feet, yaw) = spawns.for_team(side)[actor.slot % config.mode.team_size()];
            commands.entity(entity).remove::<ColliderDisabled>();
            transform.translation = feet + Vec3::Y * (BODY_HEIGHT * 0.5 + 0.03);
            *velocity = Velocity::zero();
            *input = FpsControllerInput { yaw, ..default() };
            controller.yaw = yaw;
            controller.pitch = 0.0;
            controller.height = BODY_HEIGHT;
            controller.ground_tick = 0;
            *weapon = WeaponState::armed(weapon.gun, weapon.melee_weapon);
            *intent = default();
            if let Some(mut brain) = bot {
                *brain = BotController::new(actor.slot);
            }
            actor.health = 100.0;
            actor.armor = 100.0;
            actor.respawn_remaining = 0.0;
            actor.protection_remaining = 2.0;
            actor.respawn_seq = actor.respawn_seq.wrapping_add(1);
        }
        return;
    }
    if ranked && !role.online() {
        if keys.pressed(KeyCode::F8) {
            round.concede += dt;
            if round.concede >= 2.0 {
                if let Some((_, player, ..)) = actors.iter().find(|(_, actor, ..)| actor.slot == 0)
                {
                    let winner = other(player.team);
                    session.result = format!("{} WINS • SURRENDER", label(winner));
                    session.winner = Some(Winner::Team(winner));
                    next.set(GameState::Finished);
                }
                return;
            }
        } else {
            round.concede = 0.0;
        }
        if round.timeout > 0.0 {
            round.timeout = (round.timeout - dt).max(0.0);
            return;
        }
        if !round.timeout_used && keys.pressed(KeyCode::F6) {
            round.timeout = 20.0;
            round.timeout_used = true;
        }
    }
    session.elapsed += dt;
    let mut living = Vec::new();
    let mut participants = Vec::new();
    for (entity, mut actor, transform, mut velocity, mut input, controller, _, mut intent, _) in
        &mut actors
    {
        actor.protection_remaining = (actor.protection_remaining - dt).max(0.0);
        if transform.translation.y < -30.0 && actor.alive() {
            commands.entity(entity).insert(ColliderDisabled);
            actor.health = 0.0;
            actor.deaths += 1;
        }
        if actor.alive() {
            if role.is_server() && ranked {
                participants.push(Participant {
                    slot: actor.slot,
                    team: actor.team,
                    feet: transform.translation - Vec3::Y * controller.height * 0.5,
                    using: intent.interact && !intent.fire,
                });
            }
            living.push((
                entity,
                actor.team,
                transform.translation - Vec3::Y * controller.height * 0.5,
            ));
        } else {
            // Let the elimination animation finish while respawns stay disabled.
            actor.respawn_remaining = (actor.respawn_remaining - dt).max(0.0);
            *velocity = Velocity::zero();
            input.movement = Vec3::ZERO;
            input.jump = false;
            *intent = default();
        }
    }
    // Simultaneous elimination before a link is established replays the round.
    if living.is_empty() && !round.linked {
        round.replay = true;
        round.announcement = "Draw • Replay".into();
        round.break_time = 4.0;
        round.concede = 0.0;
        round.timeout = 0.0;
        return;
    }
    if ranked && role.is_server() && round.bomb.is_none() {
        let side = round.offense();
        if let Some(p) = participants
            .iter()
            .filter(|p| p.team == side)
            .min_by_key(|p| p.slot)
        {
            round.bomb = Some(Bomb {
                carrier: Some(p.slot),
                position: p.feet,
                user: None,
            });
        }
    }
    let Some((winner, reason)) = round.resolve(dt, &living, &participants) else {
        return;
    };
    session.score[winner.index()] += 1;
    let [red, blue] = session.score;
    if red.max(blue) >= round.target && (!ranked || red.abs_diff(blue) >= 2) {
        session.winner = Some(Winner::Team(winner));
        session.result = format!("{} WINS • {reason}", label(winner));
        next.set(GameState::Finished);
        return;
    }
    let halftime = (ranked || config.mode == GameMode::Wingman) && round.number == round.target - 1;
    let overtime = ranked && red.min(blue) >= COMPETITIVE_TARGET - 1;
    if halftime || overtime {
        round.swapped = !round.swapped;
    }
    if overtime {
        round.target = red.min(blue) + 2;
    }
    let detail = if halftime {
        "Switch sides"
    } else if overtime {
        "Overtime"
    } else {
        reason
    };
    round.announcement = format!("{} • {detail}", label(winner));
    round.break_time = 4.0;
    round.concede = 0.0;
    round.timeout = 0.0;
}

fn draw(
    mut gizmos: Gizmos,
    round: Res<RoundState>,
    time: Res<Time>,
    transforms: Query<&Transform, With<Combatant>>,
    local: Query<&Combatant, With<crate::game::player::player::LocalPlayer>>,
) {
    if round.break_time > 0.0 || round.sites.is_empty() || crate::game::dev_flag("CSRS_HIDE_HUD") {
        return;
    }
    let pulse = (time.elapsed_secs() * 4.0).sin() * 0.10;
    let mint = Color::srgb(0.21, 1.0, 0.81);
    let gold = Color::srgb(1.0, 0.68, 0.16);
    let crimson = Color::srgb(1.0, 0.24, 0.35);
    if let Some(bomb) = &round.bomb {
        if round.linked
            || (bomb.carrier.is_none() && local.single().is_ok_and(|p| p.team == round.offense()))
        {
            let color = if round.linked { crimson } else { mint };
            gizmos.cuboid(
                Transform::from_translation(bomb.position + Vec3::Y * 0.22)
                    .with_scale(Vec3::new(0.58, 0.44, 0.38)),
                color,
            );
            gizmos.line(bomb.position, bomb.position + Vec3::Y * 2., color);
        }
    }
    let mut marker = |center: Vec3, color: Color| {
        let floor = center + Vec3::Y * 0.06;
        let rotation = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
        gizmos.circle(Isometry3d::new(floor, rotation), RADIUS, color);
        gizmos.circle(
            Isometry3d::new(floor + Vec3::Y * 0.05, rotation),
            RADIUS - 0.12 + pulse,
            color,
        );
        let top = floor + Vec3::Y * (2.65 + pulse);
        for right in [Vec3::X, Vec3::Z] {
            gizmos.linestrip(
                [
                    top + Vec3::Y * 0.36,
                    top + right * 0.25,
                    top - Vec3::Y * 0.36,
                    top - right * 0.25,
                    top + Vec3::Y * 0.36,
                ],
                color,
            );
        }
    };
    if let Some(carrier) = round.escort {
        marker(round.exit.center, mint);
        if let Ok(actor) = transforms.get(carrier) {
            gizmos.sphere(actor.translation + Vec3::Y * 1.35, 0.18, mint);
        }
    } else {
        for (index, site) in round.sites.iter().enumerate() {
            if round.linked && index != round.selected {
                continue;
            }
            marker(
                site.center,
                if round.linked {
                    crimson
                } else if round.rescue {
                    mint
                } else {
                    gold
                },
            );
        }
    }
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct Bomb {
    carrier: Option<usize>,
    position: Vec3,
    user: Option<usize>,
}

struct Participant {
    slot: usize,
    team: Team,
    feet: Vec3,
    using: bool,
}

impl RoundState {
    fn bomb_tick(&mut self, dt: f32, players: &[Participant]) -> Option<(Team, &'static str)> {
        let attack = self.offense();
        let bomb = self.bomb.as_mut()?;
        // A dropped objective remains at the last living position. Only the
        // attacking team can recover it, and progress belongs to one player.
        let user = if self.linked {
            players
                .iter()
                .filter(|p| p.team != attack && p.using && p.feet.distance(bomb.position) <= 1.6)
                .min_by_key(|p| (Some(p.slot) != bomb.user, p.slot))
                .map(|p| p.slot)
        } else {
            let carrier = players
                .iter()
                .find(|p| Some(p.slot) == bomb.carrier)
                .or_else(|| {
                    players
                        .iter()
                        .filter(|p| p.team == attack && p.feet.distance(bomb.position) <= 1.4)
                        .min_by_key(|p| p.slot)
                });
            bomb.carrier = carrier.map(|p| p.slot);
            carrier.and_then(|p| {
                bomb.position = p.feet;
                let site = self.sites.iter().position(|site| site.contains(p.feet))?;
                if site != self.selected {
                    self.progress = 0.;
                    self.selected = site;
                }
                p.using.then_some(p.slot)
            })
        };
        if bomb.user != user || user.is_none() {
            self.progress = 0.;
        }
        bomb.user = user;
        user?;
        self.progress += dt;
        if self.linked && self.progress >= RECOVER {
            return Some((other(attack), "Bomb defused"));
        }
        if !self.linked && self.progress >= CAPTURE {
            self.linked = true;
            self.remaining = 30.;
            self.progress = 0.;
            bomb.carrier = None;
            bomb.user = None;
        }
        None
    }
}

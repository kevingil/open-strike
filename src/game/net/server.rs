//! Dedicated match server. Runs the core simulation headless, admits players with hub
//! tickets, applies their reported inputs and broadcasts snapshots every tick.
use super::{
    proto::*,
    transport::{Peer, Wire},
    NetRole,
};
use crate::game::{
    assets::GameAssets,
    bots::BotController,
    config::{GameConfig, GameMode, MapId, PlayerSettings, WeaponId},
    game::SimulationSet,
    level::level::LoadedGameplayMapConfig,
    matchplay::{ActorIntent, Combatant, KillNotice, MatchSession, SpawnLayout, Team},
    player::player::{spawn_actor, team_skin, ActorKind, ActorSpawn, BODY_HEIGHT},
    player::player_model::PlayerModel,
    weapons::{ShotFired, WeaponSelection, WeaponState},
    GameState,
};
use bevy::{app::ScheduleRunnerPlugin, prelude::*, window::ExitCondition, winit::WinitPlugin};
use bevy_fps_controller::controller::{FpsController, FpsControllerInput};
use bevy_rapier3d::prelude::*;
use std::{
    collections::{HashMap, VecDeque},
    time::Duration,
};

#[derive(Resource, Clone)]
pub struct ServerArgs {
    #[cfg(not(target_arch = "wasm32"))]
    http: Option<ureq::Agent>,
    pub hub: Option<String>,
    ranked: bool,
    pub server_id: String,
    pub port: u16,
    pub advertise: String,
    pub mode: GameMode,
    pub map: MapId,
    pub bots: usize,
    pub max_players: usize,
    pub key: String,
    pub time_limit_secs: u64,
    pub score_limit: u32,
}

impl ServerArgs {
    fn parse() -> Self {
        let args: Vec<String> = std::env::args().collect();
        let value = |flag: &str| {
            args.iter()
                .position(|a| a == flag)
                .and_then(|i| args.get(i + 1))
                .cloned()
        };
        let port = value("--port")
            .and_then(|v| v.parse().ok())
            .unwrap_or(27015);
        Self {
            #[cfg(not(target_arch = "wasm32"))]
            http: value("--hub").map(|url| super::hub_agent(&url, true).expect("secure hub URL")),
            hub: value("--hub"),
            ranked: args.iter().any(|s| s == "--ranked"),
            server_id: value("--server-id").unwrap_or_else(|| format!("srv-{port}")),
            port,
            advertise: value("--advertise").unwrap_or_else(|| "127.0.0.1".into()),
            mode: value("--mode")
                .and_then(|m| GameMode::from_key(&m))
                .unwrap_or(GameMode::Deathmatch),
            map: value("--map")
                .and_then(|m| MapId::from_key(&m))
                .unwrap_or(MapId::Dust2),
            bots: value("--bots").and_then(|v| v.parse().ok()).unwrap_or(6),
            max_players: value("--max-players")
                .and_then(|v| v.parse().ok())
                .unwrap_or(12),
            key: std::env::var("STRIKE_SERVER_KEY").unwrap_or_default(),
            time_limit_secs: value("--time-limit")
                .and_then(|v| v.parse().ok())
                .unwrap_or(600),
            score_limit: value("--score-limit")
                .and_then(|v| v.parse().ok())
                .unwrap_or(40),
        }
    }
}

struct ClientConn {
    net_id: u32,
    entity: Option<Entity>,
    name: String,
    account_id: i64,
    team: Team,
    primary: WeaponId,
    melee: WeaponId,
    slot: usize,
    last_seen: f64,
    latest: Option<PlayerInput>,
    last_seq: u32,
    input_at: f64,
    welcomed: bool,
}

#[derive(Resource)]
pub struct ServerNet {
    socket: Wire,
    clients: HashMap<Peer, ClientConn>,
    next_net_id: u32,
    next_slot: usize,
    events: VecDeque<NetEvent>,
    event_base: u32,
    tick: u32,
    buffer: Vec<u8>,
    finished_at: Option<f64>,
    next_result_send: f64,
    reported: bool,
    last_report: Option<f64>,
    live: bool,
    departed: Vec<(i64, Team, u32, u32)>,
}

impl ServerNet {
    fn push_event(&mut self, event: NetEvent) {
        self.events.push_back(event);
        while self.events.len() > EVENT_HISTORY {
            self.events.pop_front();
            self.event_base = self.event_base.wrapping_add(1);
        }
    }
    fn allocate_net_id(&mut self) -> u32 {
        let id = self.next_net_id;
        self.next_net_id += 1;
        id
    }
    fn send(&self, addr: Peer, message: &ServerMessage) {
        self.socket.send_to(&encode(message), addr);
    }
}

#[derive(Resource)]
struct Heartbeat(Timer);

pub struct NetServerPlugin;
impl Plugin for NetServerPlugin {
    fn build(&self, app: &mut App) {
        let args = ServerArgs::parse();
        app.insert_resource(args)
            .insert_resource(NetRole::Server)
            .insert_resource(Heartbeat(Timer::from_seconds(5.0, TimerMode::Repeating)))
            .add_systems(Startup, start)
            .add_systems(OnEnter(GameState::Playing), spawn_bots)
            .add_systems(
                FixedUpdate,
                (
                    receive,
                    spawn_pending_remotes,
                    ranked_ready,
                    apply_remote_inputs,
                )
                    .chain()
                    .in_set(SimulationSet::Intent)
                    .run_if(in_state(GameState::Playing)),
            )
            .add_systems(
                FixedUpdate,
                broadcast
                    .in_set(SimulationSet::Match)
                    .after(crate::game::matchplay::update_match)
                    .after(crate::game::matchplay::rounds::tick)
                    .run_if(in_state(GameState::Playing)),
            )
            .add_systems(
                Update,
                (
                    heartbeat,
                    finished.run_if(in_state(GameState::Finished)),
                    receive_idle.run_if(not(in_state(GameState::Playing))),
                ),
            )
            .add_systems(OnEnter(GameState::LoadFailed), load_failed);
    }
}

fn start(
    mut commands: Commands,
    args: Res<ServerArgs>,
    mut config: ResMut<GameConfig>,
    mut next: ResMut<NextState<GameState>>,
) {
    if args.ranked != (args.mode == GameMode::Competitive)
        || (args.ranked && (args.hub.is_none() || args.bots != 0 || args.max_players != 10))
    {
        error!("Competitive requires a ranked hub and exactly ten human seats");
        std::process::exit(2);
    }
    if !args.mode.online() {
        error!(
            "{} is local only. Use --mode dm or --mode tdm.",
            args.mode.name()
        );
        std::process::exit(2);
    }
    config.mode = args.mode.clone();
    config.map = args.map.clone();
    config.match_settings.time_limit = Some(Duration::from_secs(args.time_limit_secs));
    config.match_settings.score_limit = Some(args.score_limit);
    let bind_host = std::env::var("STRIKE_SERVER_BIND").unwrap_or_else(|_| "0.0.0.0".into());
    let bind_addr = format!("{bind_host}:{}", args.port);
    let (socket, certificate) = Wire::bind(&bind_addr, args.hub.is_some())
        .unwrap_or_else(|e| panic!("bind match port {bind_addr}: {e}"));
    info!(
        "open-strike-server {} listening on udp/{bind_addr} ({} on {}, {} bots, {} seats)",
        args.server_id,
        args.mode.name(),
        args.map.name(),
        args.bots,
        args.max_players
    );
    commands.insert_resource(ServerNet {
        socket,
        clients: HashMap::new(),
        next_net_id: 1,
        next_slot: 0,
        events: VecDeque::new(),
        event_base: 0,
        tick: 0,
        buffer: vec![0; MAX_DATAGRAM],
        finished_at: None,
        next_result_send: 0.,
        reported: false,
        last_report: None,
        live: !args.ranked,
        departed: Vec::new(),
    });
    if let Some(hub) = &args.hub {
        let body = serde_json::json!({
            "certificate":certificate, "key": args.key, "server_id": args.server_id, "host": args.advertise, "port": args.port,
            "mode": args.mode.key(), "map": args.map.key(), "max_players": args.max_players,
        });
        #[cfg(not(target_arch = "wasm32"))]
        match args
            .http
            .as_ref()
            .unwrap()
            .post(&format!("{hub}/v1/servers/register"))
            .send_json(body)
        {
            Ok(_) => info!("registered with hub {hub}"),
            Err(e) => {
                error!("hub registration failed: {e}");
                if args.ranked {
                    std::process::exit(2);
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = (hub, body);
            error!("hub registration skipped: hub HTTP is not compiled for wasm");
        }
    }
    next.set(GameState::Loading);
}

fn load_failed(status: Res<crate::game::level::level::LoadingStatus>) {
    error!("map failed to load: {}", status.message);
    std::process::exit(2);
}

fn spawn_bots(
    mut commands: Commands,
    args: Res<ServerArgs>,
    assets: Res<GameAssets>,
    gltfs: Res<Assets<Gltf>>,
    settings: Res<PlayerSettings>,
    config: Res<GameConfig>,
    map: Res<LoadedGameplayMapConfig>,
    mut net: ResMut<ServerNet>,
    existing: Query<(), With<BotController>>,
    spawns: Res<SpawnLayout>,
) {
    if !existing.is_empty() {
        return;
    }
    let Some(map) = map.config.as_ref() else {
        return;
    };
    for index in 0..args.bots {
        let team = if index % 2 == 0 {
            Team::Attacker
        } else {
            Team::Defender
        };
        let pad = if config.mode.teams() {
            index / 2
        } else {
            index
        };
        let Some(&placement) = spawns.for_team(team).get(pad) else {
            warn!("No more distinct starting pads. Spawned {index} bots.");
            break;
        };
        let slot = net.next_slot;
        net.next_slot += 1;
        let net_id = net.allocate_net_id();
        let body = spawn_actor(
            &mut commands,
            &assets,
            &gltfs,
            &settings,
            ActorSpawn {
                slot,
                team,
                kind: ActorKind::Bot,
                name: Some(crate::game::matchplay::BOT_NAMES[index % 12].to_string()),
                placement,
                melee_weapon: WeaponId::DefaultKnife,
                primary_weapon: WeaponId::AK47,
                skin: team_skin(team),
                map,
                cosmetic: false,
            },
        );
        commands.entity(body).insert(NetIdentity(net_id));
    }
}

/// Server-side tag so snapshot ids are stable even before Combatant is written.
#[derive(Component)]
pub struct NetIdentity(pub u32);

#[derive(Component)]
pub struct RemotePlayer {
    addr: Peer,
}

fn verify_ticket(args: &ServerArgs, ticket: &str) -> Result<(i64, String, Option<Team>), String> {
    let Some(hub) = &args.hub else {
        // Without a hub the ticket is the display name (LAN / development).
        return Ok((0, ticket.chars().take(20).collect(), None));
    };
    #[cfg(not(target_arch = "wasm32"))]
    {
        let response = args
            .http
            .as_ref()
            .unwrap()
            .post(&format!(
                "{hub}/v1/servers/{}/verify_ticket",
                args.server_id
            ))
            .send_json(serde_json::json!({ "key": args.key, "ticket": ticket }))
            .map_err(|e| format!("ticket rejected: {e}"))?;
        let value: serde_json::Value = response.into_json().map_err(|e| e.to_string())?;
        let account = &value["account"];
        let assigned = if args.ranked {
            Some(match value["team"].as_u64() {
                Some(0) => Team::Attacker,
                Some(1) => Team::Defender,
                _ => return Err("No ranked seat".into()),
            })
        } else {
            None
        };
        Ok((
            account["id"].as_i64().unwrap_or(0),
            account["display_name"]
                .as_str()
                .or(account["username"].as_str())
                .unwrap_or("PLAYER")
                .to_string(),
            assigned,
        ))
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (hub, args, ticket);
        Err("hub HTTP is not compiled for wasm".into())
    }
}

fn receive_idle(net: Option<ResMut<ServerNet>>, time: Res<Time<bevy::time::Real>>) {
    // Outside Playing, keep the socket drained and keep Join attempts alive.
    let Some(mut net) = net else { return };
    let net = &mut *net;
    let now = time.elapsed_secs_f64();
    loop {
        let (len, addr) = match net.socket.recv_from(&mut net.buffer) {
            Ok(r) => r,
            Err(_) => break,
        };
        let bytes = net.buffer[..len].to_vec();
        if let Some(ClientMessage::Input(_) | ClientMessage::Ping) = decode::<ClientMessage>(&bytes)
        {
            if let Some(conn) = net.clients.get_mut(&addr) {
                conn.last_seen = now;
            }
        }
    }
}

fn receive(
    mut net: ResMut<ServerNet>,
    args: Res<ServerArgs>,
    time: Res<Time<bevy::time::Real>>,
    mut commands: Commands,
    bots: Query<&Combatant, With<BotController>>,
    actors: Query<&Combatant>,
    session: Res<MatchSession>,
    models: Query<(Entity, &PlayerModel)>,
) {
    if !session.result.is_empty() {
        return;
    }
    let net = &mut *net;
    let now = time.elapsed_secs_f64();
    let mut departed = Vec::new();
    loop {
        let (len, addr) = match net.socket.recv_from(&mut net.buffer) {
            Ok(r) => r,
            Err(_) => break,
        };
        let bytes = net.buffer[..len].to_vec();
        let Some(message) = decode::<ClientMessage>(&bytes) else {
            continue;
        };
        match message {
            ClientMessage::Join {
                version,
                ticket,
                name,
            } => {
                if version != PROTOCOL_VERSION {
                    net.send(
                        addr,
                        &ServerMessage::Rejected {
                            reason: format!("protocol {version}, server speaks {PROTOCOL_VERSION}"),
                        },
                    );
                    continue;
                }
                if net.clients.contains_key(&addr) {
                    // Duplicate Join while the Welcome is in flight; it is re-sent below.
                    if let Some(conn) = net.clients.get_mut(&addr) {
                        conn.last_seen = now;
                        conn.welcomed = false;
                    }
                    continue;
                }
                let humans = net.clients.len();
                if humans >= args.max_players {
                    net.send(
                        addr,
                        &ServerMessage::Rejected {
                            reason: "match is full".into(),
                        },
                    );
                    continue;
                }
                match verify_ticket(&args, &ticket) {
                    Ok((account_id, display, assigned)) => {
                        let net_id = net.allocate_net_id();

                        // Include seats accepted earlier in this same tick.
                        let mut counts = [0; 2];
                        for team in bots
                            .iter()
                            .map(|bot| bot.team)
                            .chain(net.clients.values().map(|conn| conn.team))
                        {
                            counts[team.index()] += 1;
                        }
                        let team = assigned.unwrap_or(if counts[0] <= counts[1] {
                            Team::Attacker
                        } else {
                            Team::Defender
                        });
                        // Interleave the two teams so every player gets a distinct
                        // pad on round resets, regardless of connection order.
                        let slot = if args.ranked {
                            counts[team.index()] * 2 + team.index()
                        } else {
                            net.next_slot
                        };
                        net.next_slot += 1;
                        let (primary, melee) = decode::<(ClientMessage, [KitCodes; 2])>(&bytes)
                            .map(|(_, kits)| kits[team.index()])
                            .unwrap_or_else(|| {
                                KitCodes::new(WeaponId::AK47, WeaponId::DefaultKnife)
                            })
                            .resolve(team);
                        let name = if display.is_empty() { name } else { display };
                        info!("{name} joined from {addr:?} (net {net_id}, slot {slot})");
                        net.push_event(NetEvent::Joined { name: name.clone() });
                        net.clients.insert(
                            addr,
                            ClientConn {
                                net_id,
                                entity: None,
                                name,
                                account_id,
                                team,
                                primary,
                                melee,
                                slot,
                                last_seen: now,
                                latest: None,
                                last_seq: 0,
                                input_at: now,
                                welcomed: false,
                            },
                        );
                    }
                    Err(reason) => {
                        warn!("join from {addr:?} refused: {reason}");
                        net.send(addr, &ServerMessage::Rejected { reason });
                    }
                }
            }
            ClientMessage::Input(mut input) => {
                if !input.yaw.is_finite()
                    || !input.pitch.is_finite()
                    || !input.movement.is_finite()
                    || input.movement.y != 0.
                    || input.movement.abs().max_element() > 1.
                {
                    continue;
                }
                if let Some(conn) = net.clients.get_mut(&addr) {
                    conn.last_seen = now;
                    if (1..u32::MAX / 2).contains(&input.seq.wrapping_sub(conn.last_seq)) {
                        // Several packets may arrive in one tick. Preserve a
                        // pending reload, but never replay it across respawns.
                        if let Some(previous) = &conn.latest {
                            if previous.respawn_ack == input.respawn_ack {
                                input.reload |= previous.reload;
                            }
                        }
                        conn.input_at = now;
                        conn.last_seq = input.seq;
                        conn.latest = Some(input);
                    }
                }
            }
            ClientMessage::Ping => {
                if let Some(conn) = net.clients.get_mut(&addr) {
                    // Paused and loading clients keep their seat without playing
                    // back the last held input on every simulation tick.
                    conn.latest = None;
                    conn.last_seen = now;
                }
            }
            ClientMessage::Leave => departed.push(addr),
        }
    }
    departed.extend(
        net.clients
            .iter()
            .filter(|(_, c)| now - c.last_seen > CLIENT_TIMEOUT_SECS as f64)
            .map(|(addr, _)| *addr),
    );
    for addr in departed {
        let Some(conn) = net.clients.remove(&addr) else {
            continue;
        };
        if args.ranked {
            let (kills, deaths) = conn
                .entity
                .and_then(|e| actors.get(e).ok())
                .map(|a| (a.kills, a.deaths))
                .unwrap_or_default();
            net.departed
                .push((conn.account_id, conn.team, kills, deaths));
        }
        info!("{} left or timed out", conn.name);
        despawn_remote(&mut commands, &conn, &models);
        net.push_event(NetEvent::Left { name: conn.name });
        if args.ranked {
            break;
        }
    }
}

// Keep sending snapshots while maps load, but start scoring only after every
// reserved player has actually sent an input. A failed warmup costs no Elo.
fn ranked_ready(
    args: Res<ServerArgs>,
    mut net: ResMut<ServerNet>,
    time: Res<Time<bevy::time::Real>>,
    mut session: ResMut<MatchSession>,
    mut next: ResMut<NextState<GameState>>,
) {
    if !args.ranked || !session.result.is_empty() {
        return;
    }
    if !net.live {
        net.live = net.clients.len() == args.max_players
            && net
                .clients
                .values()
                .all(|c| c.entity.is_some() && c.latest.is_some());
        session.waiting = !net.live;
        if !net.live && (!net.departed.is_empty() || time.elapsed_secs() > 90.) {
            session.result = "RANKED CANCELLED • INCOMPLETE LOBBY".into();
            next.set(GameState::Finished);
        }
        return;
    }
    if let Some(&(_, team, ..)) = net.departed.first() {
        session.result = if team == Team::Attacker {
            "BLUE WINS BY FORFEIT"
        } else {
            "RED WINS BY FORFEIT"
        }
        .into();
        next.set(GameState::Finished);
    }
}

fn despawn_remote(
    commands: &mut Commands,
    conn: &ClientConn,
    models: &Query<(Entity, &PlayerModel)>,
) {
    if let Some(entity) = conn.entity {
        for (model, link) in models.iter() {
            if link.logical_entity == entity {
                commands.entity(model).despawn();
            }
        }
        commands.entity(entity).despawn();
    }
}

fn spawn_pending_remotes(
    mut commands: Commands,
    mut net: ResMut<ServerNet>,
    args: Res<ServerArgs>,
    assets: Res<GameAssets>,
    gltfs: Res<Assets<Gltf>>,
    settings: Res<PlayerSettings>,
    config: Res<GameConfig>,
    map: Res<LoadedGameplayMapConfig>,
    spawns: Res<SpawnLayout>,
    actors: Query<(&Combatant, &Transform, &FpsControllerInput)>,
) {
    let Some(map) = map.config.as_ref() else {
        return;
    };
    let mut pending: Vec<Peer> = net
        .clients
        .iter()
        .filter(|(_, c)| c.entity.is_none() || !c.welcomed)
        .map(|(a, _)| *a)
        .collect();
    if pending.is_empty() {
        return;
    }
    pending.sort_unstable_by_key(|addr| net.clients[addr].slot);
    let standing = Vec3::Y * (BODY_HEIGHT * 0.5 + 0.03);
    let mut occupied: Vec<_> = actors
        .iter()
        .filter(|(actor, ..)| actor.alive())
        .map(|(_, transform, _)| transform.translation)
        .collect();
    for addr in pending {
        let Some(conn) = net.clients.get_mut(&addr) else {
            continue;
        };
        let placement = if let Some(entity) = conn.entity {
            // Repeated Join must not move the player back to its original pad.
            let Ok((_, transform, input)) = actors.get(entity) else {
                continue;
            };
            (transform.translation - standing, input.yaw)
        } else {
            let pads = spawns.for_team(conn.team);
            let Some(placement) = (0..pads.len())
                .map(|i| pads[(i + conn.slot) % pads.len()])
                .find(|(feet, _)| occupied.iter().all(|p| p.distance(*feet + standing) >= 1.5))
            else {
                continue;
            };
            occupied.push(placement.0 + standing);
            let body = spawn_actor(
                &mut commands,
                &assets,
                &gltfs,
                &settings,
                ActorSpawn {
                    slot: conn.slot,
                    team: conn.team,
                    kind: ActorKind::Remote,
                    name: Some(conn.name.clone()),
                    placement,
                    melee_weapon: conn.melee,
                    primary_weapon: conn.primary,
                    skin: team_skin(conn.team),
                    map,
                    cosmetic: false,
                },
            );
            commands
                .entity(body)
                .insert((NetIdentity(conn.net_id), RemotePlayer { addr }));
            conn.entity = Some(body);
            placement
        };
        let welcome = ServerMessage::Welcome {
            net_id: conn.net_id,
            slot: conn.slot as u8,
            team: conn.team,
            mode: config.mode.code(),
            map: config.map.code(),
            position: placement.0,
            yaw: placement.1,
            time_limit_secs: args.time_limit_secs as u32,
            score_limit: args.score_limit,
        };
        conn.welcomed = true;
        let bytes = encode(&(welcome, KitCodes::new(conn.primary, conn.melee)));
        net.socket.send_to(&bytes, addr);
    }
}

fn apply_remote_inputs(
    args: Res<ServerArgs>,
    mut net: ResMut<ServerNet>,
    time: Res<Time<bevy::time::Real>>,
    mut remotes: Query<(
        &RemotePlayer,
        &Combatant,
        &WeaponState,
        &mut FpsControllerInput,
        &mut ActorIntent,
    )>,
) {
    if !net.live {
        return;
    }
    for (remote, actor, weapon, mut input, mut intent) in &mut remotes {
        let Some(latest) = net
            .clients
            .get_mut(&remote.addr)
            .filter(|c| time.elapsed_secs_f64() - c.input_at <= 0.25)
            .and_then(|c| c.latest.as_mut())
            .filter(|latest| actor.alive() && latest.respawn_ack == actor.respawn_seq)
        else {
            *intent = ActorIntent::default();
            input.movement = Vec3::ZERO;
            input.jump = false;
            input.sprint = false;
            input.crouch = false;
            continue;
        };
        input.yaw = latest.yaw.rem_euclid(std::f32::consts::TAU);
        input.pitch = latest.pitch.clamp(-1.52, 1.52);
        input.movement = latest.movement;
        input.crouch = latest.crouch;
        input.sprint = latest.sprint;
        input.jump = latest.jump;
        intent.interact = args.ranked && latest.interact;
        intent.fire = latest.fire && !intent.interact;
        intent.reload |= std::mem::take(&mut latest.reload);
        let previous = std::mem::take(&mut latest.select_previous);
        intent.selection = match latest.select {
            Some(code) => [weapon.gun, weapon.melee_weapon]
                .into_iter()
                .find(|id| id.code() == code && *id != weapon.active)
                .map(WeaponSelection::Select),
            None if previous => Some(WeaponSelection::Previous),
            None => None,
        };
    }
}

fn broadcast(
    round: Res<crate::game::matchplay::rounds::RoundState>,
    mut net: ResMut<ServerNet>,
    session: Res<MatchSession>,
    mut kills: EventReader<KillNotice>,
    mut shots: EventReader<ShotFired>,
    actors: Query<(
        Entity,
        &NetIdentity,
        &Combatant,
        &Transform,
        &Velocity,
        &FpsController,
        &FpsControllerInput,
        &WeaponState,
        Option<&BotController>,
    )>,
    ids: Query<&NetIdentity>,
) {
    net.tick = net.tick.wrapping_add(1);
    let id_of = |e: Entity| ids.get(e).map(|n| n.0).unwrap_or(0);
    for kill in kills.read() {
        let event = NetEvent::Kill {
            killer: id_of(kill.killer_entity),
            victim: id_of(kill.victim_entity),
            killer_name: kill.killer.clone(),
            victim_name: kill.victim.clone(),
            killer_team: kill.team,
            victim_team: kill.victim_team,
            weapon: weapon_code(kill.weapon),
            headshot: kill.headshot,
        };
        net.push_event(event);
    }
    for shot in shots.read() {
        let event = NetEvent::Shot {
            actor: id_of(shot.actor),
            weapon: weapon_code(shot.weapon),
            origin: shot.origin,
            end: shot.end,
        };
        net.push_event(event);
    }
    let mut states = Vec::new();
    for (_, id, actor, transform, velocity, controller, input, weapon, bot) in &actors {
        states.push(ActorState {
            input_ack: net
                .clients
                .values()
                .find(|c| c.net_id == id.0)
                .map_or(0, |c| c.last_seq),
            net_id: id.0,
            slot: actor.slot as u8,
            name: actor.name.clone(),
            team: actor.team,
            bot: bot.is_some(),
            position: transform.translation,
            velocity: velocity.linvel,
            yaw: input.yaw,
            pitch: input.pitch,
            height: controller.height,
            health: actor.health,
            armor: actor.armor,
            kills: actor.kills,
            deaths: actor.deaths,
            respawn_remaining: actor.respawn_remaining,
            respawn_seq: actor.respawn_seq,
            protection_remaining: actor.protection_remaining,
            weapon: weapon_code(weapon.active),
            magazine: weapon.magazine,
            reserve: weapon.reserve,
            cooldown: weapon.cooldown,
            reload_remaining: weapon.reload_remaining,
            knife_remaining: weapon.knife_remaining,
            equip_remaining: weapon.equip_remaining,
            flash_remaining: weapon.flash_remaining,
            shots: weapon.shots,
            slashes: weapon.slashes,
            equips: weapon.equips,
        });
    }
    let snapshot = ServerMessage::Snapshot(Snapshot {
        round: (round.number > 0).then(|| round.clone()),
        tick: net.tick,
        elapsed: session.elapsed,
        score: session.score,
        actors: states,
        event_base: net.event_base,
        events: net.events.iter().cloned().collect(),
    });
    let bytes = encode(&snapshot);
    for (addr, conn) in &net.clients {
        if conn.welcomed {
            net.socket.send_to(&bytes, *addr);
        }
    }
}

fn heartbeat(
    time: Res<Time<bevy::time::Real>>,
    mut timer: ResMut<Heartbeat>,
    args: Res<ServerArgs>,
    state: Res<State<GameState>>,
    net: Option<Res<ServerNet>>,
) {
    let Some(net) = net else { return };
    if !timer.0.tick(time.delta()).just_finished() {
        return;
    }
    let Some(hub) = &args.hub else { return };
    let phase = match state.get() {
        GameState::Playing if net.live => "live",
        GameState::Finished => "finished",
        _ => "warmup",
    };
    let players: Vec<i64> = net
        .clients
        .values()
        .filter(|c| c.account_id != 0)
        .map(|c| c.account_id)
        .collect();
    let body = serde_json::json!({ "key": args.key, "phase": phase, "players": players });
    #[cfg(not(target_arch = "wasm32"))]
    if let Err(e) = args
        .http
        .as_ref()
        .unwrap()
        .post(&format!("{hub}/v1/servers/{}/heartbeat", args.server_id))
        .send_json(body)
    {
        warn!("heartbeat failed: {e}");
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (hub, body);
    }
}

fn finished(
    time: Res<Time<bevy::time::Real>>,
    args: Res<ServerArgs>,
    session: Res<MatchSession>,
    mut net: ResMut<ServerNet>,
    actors: Query<(Entity, &Combatant, &RemotePlayer)>,
) {
    let now = time.elapsed_secs_f64();
    let started = *net.finished_at.get_or_insert(now);
    // Retry the final score independently of the headless frame rate.
    if now >= net.next_result_send {
        net.next_result_send = now + 0.5;
        let bytes = encode(&ServerMessage::Finished {
            result: session.result.clone(),
            score: session.score,
        });
        for addr in net.clients.keys() {
            net.socket.send_to(&bytes, *addr);
        }
    }
    if net.live && !net.reported && net.last_report.is_none_or(|t| now - t >= 2.) {
        net.last_report = Some(now);
        net.reported = true;
        info!("match finished: {}", session.result);
        if let Some(hub) = &args.hub {
            let mut results: Vec<serde_json::Value> = actors
                .iter()
                .filter_map(|(entity, actor, remote)| {
                    let addr = remote.addr;
                    let conn = net.clients.get(&addr)?;
                    (conn.account_id != 0).then(|| {
                        serde_json::json!({
                            "account_id": conn.account_id, "kills": actor.kills, "deaths": actor.deaths,
                            "won": if !net.departed.is_empty() {
                                actor.team != net.departed[0].1
                            } else {
                                session.won(entity, actor.team)
                            },
                        })
                    })
                })
                .collect();
            results.extend(net.departed.iter().map(|(id, _, kills, deaths)| {
                serde_json::json!({
                    "account_id": id,"kills":kills,"deaths":deaths,"won":false,"left":true
                })
            }));
            let body = serde_json::json!({ "key": args.key, "results": results });
            #[cfg(not(target_arch = "wasm32"))]
            if let Err(error) = args
                .http
                .as_ref()
                .unwrap()
                .post(&format!("{hub}/v1/servers/{}/report", args.server_id))
                .timeout(Duration::from_secs(2))
                .send_json(body)
            {
                warn!("result report failed: {error}");
                // Ranked reports are idempotent.
                net.reported = !args.ranked;
            }
            #[cfg(target_arch = "wasm32")]
            let _ = (hub, body);
        }
    }
    if now - started > 12.0 {
        info!("shutting down after match end");
        std::process::exit(0);
    }
}

/// Entry point for the `open-strike-server` binary.
pub fn run() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: None,
                    exit_condition: ExitCondition::DontExit,
                    ..default()
                })
                .disable::<WinitPlugin>()
                .set(bevy::log::LogPlugin {
                    filter:
                        "wgpu=error,naga=warn,bevy_render=warn,bevy_audio=error,bevy_gltf=error"
                            .into(),
                    ..default()
                }),
        )
        .add_plugins(ScheduleRunnerPlugin::run_loop(Duration::from_millis(2)))
        .add_plugins(crate::game::game::ServerPlugin)
        .run();
}

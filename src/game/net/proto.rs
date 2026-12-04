//! Wire types. Plain UDP datagrams, bincode encoded. Inputs and snapshots are
//! idempotent so nothing needs reliable delivery; events ride along in snapshots
//! with sequence numbers and the client deduplicates them.
use crate::game::{config::WeaponId, matchplay::Team};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

pub const PROTOCOL_VERSION: u16 = 2;
pub const MAX_DATAGRAM: usize = 60_000;
/// Snapshots and inputs both go once per fixed tick.
pub const TICK_HZ: f64 = 64.0;
pub const CLIENT_TIMEOUT_SECS: f32 = 15.0;
pub const EVENT_HISTORY: usize = 64;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum ClientMessage {
    Join {
        version: u16,
        ticket: String,
        name: String,
    },
    Input(PlayerInput),
    /// Keeps the seat while the client is still loading the map.
    Ping,
    Leave,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct PlayerInput {
    pub seq: u32,
    /// The respawn generation this input was produced for; the server ignores
    /// client positions until the client has seen its latest respawn.
    pub respawn_ack: u32,
    pub position: Vec3,
    pub velocity: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub height: f32,
    pub movement: Vec3,
    pub crouch: bool,
    pub sprint: bool,
    pub jump: bool,
    pub fire: bool,
    pub reload: bool,
    pub select: Option<u8>,
    pub select_previous: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum ServerMessage {
    Welcome {
        net_id: u32,
        slot: u8,
        team: Team,
        mode: u8,
        map: u8,
        position: Vec3,
        yaw: f32,
        time_limit_secs: u32,
        score_limit: u32,
    },
    Rejected {
        reason: String,
    },
    Snapshot(Snapshot),
    Finished {
        result: String,
        score: [u32; 2],
    },
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Snapshot {
    pub tick: u32,
    pub elapsed: f32,
    pub score: [u32; 2],
    pub actors: Vec<ActorState>,
    /// Sequence number of the first event in `events`.
    pub event_base: u32,
    pub events: Vec<NetEvent>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ActorState {
    pub net_id: u32,
    pub slot: u8,
    pub name: String,
    pub team: Team,
    pub bot: bool,
    pub position: Vec3,
    pub velocity: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub height: f32,
    pub health: f32,
    pub armor: f32,
    pub kills: u32,
    pub deaths: u32,
    pub respawn_remaining: f32,
    pub respawn_seq: u32,
    pub protection_remaining: f32,
    pub weapon: u8,
    pub magazine: u32,
    pub reserve: u32,
    pub cooldown: f32,
    pub reload_remaining: f32,
    pub knife_remaining: f32,
    pub equip_remaining: f32,
    pub flash_remaining: f32,
    pub shots: u64,
    pub slashes: u64,
    pub equips: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum NetEvent {
    Kill {
        killer: u32,
        victim: u32,
        killer_name: String,
        victim_name: String,
        killer_team: Team,
        victim_team: Team,
        weapon: u8,
        headshot: bool,
    },
    Shot {
        actor: u32,
        weapon: u8,
        origin: Vec3,
        end: Vec3,
    },
    Joined {
        name: String,
    },
    Left {
        name: String,
    },
}

pub fn weapon_code(id: WeaponId) -> u8 {
    id.code()
}

pub fn weapon_from_code(code: u8) -> WeaponId {
    WeaponId::from_code(code)
}

pub fn encode<T: Serialize>(message: &T) -> Vec<u8> {
    bincode::serialize(message).expect("wire types serialize")
}

pub fn decode<'a, T: Deserialize<'a>>(bytes: &'a [u8]) -> Option<T> {
    bincode::deserialize(bytes).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::matchplay::Team;

    fn actor(slot: u8) -> ActorState {
        ActorState {
            net_id: slot as u32 + 1,
            slot,
            name: format!("PLAYER{slot}"),
            team: if slot < 3 {
                Team::Attacker
            } else {
                Team::Defender
            },
            bot: slot != 0,
            position: Vec3::new(slot as f32, 1.0, -8.0),
            velocity: Vec3::new(0.2, 0.0, 1.5),
            yaw: 1.2,
            pitch: -0.1,
            height: 1.8,
            health: 100.0,
            armor: 50.0,
            kills: 1,
            deaths: 0,
            respawn_remaining: 0.0,
            respawn_seq: 1,
            protection_remaining: 0.0,
            weapon: 0,
            magazine: 30,
            reserve: 90,
            cooldown: 0.0,
            reload_remaining: 0.0,
            knife_remaining: 0.0,
            equip_remaining: 0.0,
            flash_remaining: 0.0,
            shots: 4,
            slashes: 0,
            equips: 1,
        }
    }

    #[test]
    fn live_snapshot_exceeds_a_browser_datagram() {
        // A tick keeps the whole event history, capped at EVENT_HISTORY.
        let snapshot = Snapshot {
            tick: 640,
            elapsed: 10.0,
            score: [4, 2],
            actors: (0..6).map(actor).collect(),
            event_base: 1,
            events: (0..EVENT_HISTORY as u32)
                .map(|actor_id| NetEvent::Shot {
                    actor: actor_id,
                    weapon: 0,
                    origin: Vec3::ZERO,
                    end: Vec3::new(12.0, 1.5, -6.0),
                })
                .collect(),
        };
        let bytes = encode(&ServerMessage::Snapshot(snapshot));
        assert!(
            bytes.len() > 1200,
            "6-actor snapshot with {EVENT_HISTORY} shots encoded to {} bytes",
            bytes.len()
        );
    }
}

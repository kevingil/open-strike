//! Ranked match lifecycle. The hub keeps searches and rosters in memory.
//! Only the selected map and reserved seats cross into the game server.
mod api;
mod lobby;
mod queue;
mod rating;
mod results;
mod store;

#[cfg(any(debug_assertions, feature = "dev-tools"))]
pub(super) use api::mine;
pub(super) use api::{cancel, find, report};

use crate::{server_command, token, Hub};
use lobby::Roster;
use queue::Queue;
use std::time::{Duration, Instant};

const TEAM_SIZE: usize = 5;
pub(super) const SEATS: usize = 2 * TEAM_SIZE;
pub(super) const MODE: &str = "competitive";
const SERVER_LIFETIME: Duration = Duration::from_secs(7200);

struct Game {
    id: String,
    key: String,
    port: u16,
    roster: Roster,
    process: tokio::process::Child,
    started: Instant,
    reported: bool,
}

impl Game {
    fn seat(&self, account: i64) -> Option<&lobby::Seat> {
        self.roster.iter().find(|s| s.player.account == account)
    }
}

#[derive(Default)]
pub(super) struct Ranked {
    waiting: Queue,
    games: Vec<Game>,
}

impl Ranked {
    pub(super) fn authorized(&self, id: &str, key: &str) -> bool {
        self.games.iter().any(|g| g.id == id && g.key == key)
    }

    pub(super) fn team(&self, id: &str, account: i64) -> Option<usize> {
        self.games
            .iter()
            .find(|g| g.id == id && !g.reported)?
            .seat(account)
            .map(|s| s.team)
    }

    pub(super) fn leave(&mut self, account: i64) {
        self.waiting.leave(account);
    }

    pub(super) fn clean(&mut self) {
        self.waiting.expire(Instant::now());
        self.games.retain_mut(|game| {
            game.started.elapsed() < SERVER_LIFETIME && matches!(game.process.try_wait(), Ok(None))
        });
    }

    // Before tickets are issued a cancellation can unwind the reservation.
    // Preserve the other nine players' original wait times and map preferences.
    fn dissolve(&mut self, index: usize, cancelled: i64) {
        let game = self.games.swap_remove(index);
        self.waiting.restore(
            game.roster
                .into_iter()
                .map(|s| s.player)
                .filter(|p| p.account != cancelled),
        );
    }

    fn start(&mut self, hub: &Hub, bin: &str) -> std::io::Result<()> {
        let Some(port) = hub
            .ranked_ports
            .clone()
            .find(|port| !self.games.iter().any(|g| g.port == *port))
        else {
            return Ok(());
        };
        let Some(players) = self.waiting.select(Instant::now()) else {
            return Ok(());
        };
        let id = format!("ranked-{}", token());
        let key = token();
        let map = lobby::map_vote(&players);
        let mut command = server_command(hub, bin, &id, port, MODE, map, &key);
        let roster = lobby::balance(players);
        let process = command
            .args([
                "--ranked",
                "--bots",
                "0",
                "--max-players",
                &SEATS.to_string(),
            ])
            .spawn()?;
        for seat in &roster {
            self.waiting.leave(seat.player.account);
        }
        self.games.push(Game {
            id,
            key,
            port,
            roster,
            process,
            started: Instant::now(),
            reported: false,
        });
        Ok(())
    }
}

//! Team balance and the map vote are independent decisions on the same ten entries.
use super::{queue::Entry, SEATS, TEAM_SIZE};

pub(super) struct Seat {
    pub player: Entry,
    pub team: usize,
}

pub(super) type Roster = [Seat; SEATS];

pub(super) fn map_vote(players: &[Entry; SEATS]) -> &str {
    // max_by_key keeps the last tie. Reverse queue order favors the oldest vote.
    &players
        .iter()
        .rev()
        .max_by_key(|p| players.iter().filter(|q| q.map == p.map).count())
        .expect("a full lobby has votes")
        .map
}

pub(super) fn balance(players: [Entry; SEATS]) -> Roster {
    // Equal team sizes make minimizing the sum gap equivalent to minimizing
    // the difference in averages. Keep the first split when several tie.
    let mut best = f64::INFINITY;
    let mut teams = 0;
    for mask in 0..(1usize << SEATS) {
        if mask.count_ones() as usize != TEAM_SIZE {
            continue;
        }
        let gap = players
            .iter()
            .enumerate()
            .map(|(i, p)| if mask & (1 << i) == 0 { p.elo } else { -p.elo })
            .sum::<f64>()
            .abs();
        if gap < best {
            best = gap;
            teams = mask;
        }
    }
    players.map(|player| {
        let team = teams & 1;
        teams >>= 1;
        Seat { player, team }
    })
}

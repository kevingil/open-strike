//! Pure team Elo. Inputs are the pre-match ratings and a verified outcome.
//! A player's individual stats never enter this calculation.
use super::{SEATS, TEAM_SIZE};

pub(super) const INITIAL: f64 = 1500.;
const K: f64 = 32.;

pub(super) struct Competitor {
    pub team: usize,
    pub elo: f64,
}

pub(super) struct Outcome {
    pub winning_team: usize,
    pub leaver_index: Option<usize>,
}

pub(super) fn changes(players: [Competitor; SEATS], outcome: Outcome) -> [f64; SEATS] {
    let mut means = [0.; 2];
    for player in &players {
        means[player.team] += player.elo / TEAM_SIZE as f64;
    }
    let winner = outcome.winning_team;
    let expected = 1. / (1. + 10f64.powf((means[1 - winner] - means[winner]) / 400.));
    let gain = K * (1. - expected);
    std::array::from_fn(|i| {
        let won = players[i].team == winner;
        match outcome.leaver_index {
            Some(leaver) if i == leaver => -gain,
            Some(_) if won => gain / TEAM_SIZE as f64,
            Some(_) => 0.,
            None if won => gain,
            None => -gain,
        }
    })
}

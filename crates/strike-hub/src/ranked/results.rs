//! Convert an unordered server report into one consistent team result.
//! All subsequent steps use the original roster order, never report order.
use super::{
    lobby::Roster,
    rating::{self, Competitor, Outcome},
    SEATS,
};
use crate::ReportEntry;

pub(super) struct ResultRow<'a> {
    pub stats: &'a ReportEntry,
    pub before: f64,
    pub after: f64,
}

pub(super) type Scorecard<'a> = [ResultRow<'a>; SEATS];

pub(super) enum InvalidReport {
    Roster,
    TeamResult,
    Forfeit,
}

fn verify<'a>(
    roster: &Roster,
    report: &'a [ReportEntry],
) -> Result<(Vec<&'a ReportEntry>, Outcome), InvalidReport> {
    if report.len() != SEATS {
        return Err(InvalidReport::Roster);
    }
    let mut winner = None;
    let mut leaver = None;
    let mut rows = Vec::with_capacity(SEATS);
    for (i, seat) in roster.iter().enumerate() {
        let row = report
            .iter()
            .find(|r| r.account_id == seat.player.account)
            .ok_or(InvalidReport::Roster)?;
        if row.kills < 0 || row.deaths < 0 {
            return Err(InvalidReport::Roster);
        }
        let winning_team = if row.won { seat.team } else { 1 - seat.team };
        if *winner.get_or_insert(winning_team) != winning_team {
            return Err(InvalidReport::TeamResult);
        }
        if row.left && (row.won || leaver.replace(i).is_some()) {
            return Err(InvalidReport::Forfeit);
        }
        rows.push(row);
    }
    let outcome = Outcome {
        winning_team: winner.ok_or(InvalidReport::TeamResult)?,
        leaver_index: leaver,
    };
    Ok((rows, outcome))
}

pub(super) fn scorecard<'a>(
    roster: &Roster,
    report: &'a [ReportEntry],
) -> Result<Scorecard<'a>, InvalidReport> {
    let (rows, outcome) = verify(roster, report)?;
    let players = roster.each_ref().map(|s| Competitor {
        team: s.team,
        elo: s.player.elo,
    });
    let changes = rating::changes(players, outcome);
    Ok(std::array::from_fn(|i| {
        let before = roster[i].player.elo;
        ResultRow {
            stats: rows[i],
            before,
            after: before + changes[i],
        }
    }))
}

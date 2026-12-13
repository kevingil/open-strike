//! The hub's SQLite boundary. A match updates the whole roster or nobody.
use super::{rating::INITIAL, results::Scorecard, MODE};
use crate::{audit, now, record_stats};
use rusqlite::{params, Connection, OptionalExtension, Result};
use serde_json::json;

pub(super) fn rating(db: &Connection, account: i64) -> Result<(f64, i64)> {
    Ok(db.query_row(
        "SELECT elo_after, (SELECT COUNT(*) FROM ranked_history WHERE account_id=?1 AND mode=?2)
         FROM ranked_history WHERE account_id=?1 AND mode=?2 ORDER BY games DESC LIMIT 1",
        params![account, MODE], |r| Ok((r.get(0)?, r.get(1)?))
    ).optional()?.unwrap_or((INITIAL, 0)))
}

pub(super) fn any_ticket(db: &Connection, server: &str) -> Result<bool> {
    db.query_row(
        "SELECT EXISTS(SELECT 1 FROM tickets WHERE server_id=?1)",
        [server],
        |r| r.get(0),
    )
}

pub(super) enum Ticket {
    Unissued,
    Issued(String),
    Consumed,
}

pub(super) fn ticket(db: &Connection, server: &str, account: i64) -> Result<Ticket> {
    Ok(db.query_row(
        "SELECT ticket, consumed_at IS NOT NULL FROM tickets WHERE server_id=?1 AND account_id=?2",
        params![server, account], |r| {
            Ok(if r.get::<_, bool>(1)? { Ticket::Consumed } else { Ticket::Issued(r.get(0)?) })
        },
    ).optional()?.unwrap_or(Ticket::Unissued))
}

// A valid report alone is insufficient. Verify each player's admission to this
// particular server in the same transaction as the history and stats writes.
pub(super) fn record(db: &mut Connection, server: &str, rows: &Scorecard<'_>) -> Result<bool> {
    let tx = db.transaction()?;
    let played_at = now();
    for row in rows {
        let account = row.stats.account_id;
        let consumed: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM tickets
             WHERE account_id=?1 AND server_id=?2 AND consumed_at IS NOT NULL)",
            params![account, server],
            |r| r.get(0),
        )?;
        if !consumed {
            return Ok(false);
        }
        record_stats(&tx, row.stats)?;
        tx.execute(
            "INSERT INTO ranked_history
             (server_id, account_id, mode, games, elo_before, elo_after, played_at)
             VALUES (?1,?2,?3,(SELECT COALESCE(MAX(games),0)+1 FROM ranked_history WHERE account_id=?2),?4,?5,?6)",
            params![server, account, MODE, row.before, row.after, played_at],
        )?;
    }
    audit(
        &tx,
        None,
        "ranked_report",
        server,
        json!({"players":rows.len()}),
    );
    tx.commit()?;
    Ok(true)
}

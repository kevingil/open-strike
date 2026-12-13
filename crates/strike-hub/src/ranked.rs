//! Ranked lobbies live as long as their hub-owned child process. Only completed
//! results are durable. The last history row is the account's current rating.
use super::*;
use std::time::Instant;

const INITIAL: f64 = 1500.0;
const K: f64 = 32.0;
const WAIT_TTL: u64 = 10;
const SMALL_LOBBY_AFTER: u64 = 12;

fn db_error(e: rusqlite::Error) -> HubError {
    eprintln!("ranked database: {e}");
    err(
        StatusCode::INTERNAL_SERVER_ERROR,
        "storage",
        "Could not access ranked history",
    )
}

fn rating(db: &Connection, account: i64) -> Result<(f64, i64), HubError> {
    db.query_row(
        "SELECT elo_after, games FROM ranked_history WHERE account_id=?1 ORDER BY games DESC LIMIT 1",
        [account], |r| Ok((r.get(0)?, r.get(1)?))
    ).optional().map_err(db_error).map(|v| v.unwrap_or((INITIAL, 0)))
}

#[cfg(any(debug_assertions, feature = "dev-tools"))]
pub(super) async fn mine(
    State(hub): State<Hub>,
    headers: HeaderMap,
) -> Result<Json<Value>, HubError> {
    let me = authenticate(&hub, &headers)?;
    let db = hub.db.lock().unwrap();
    let (elo, games) = rating(&db, me.id)?;
    Ok(Json(
        json!({"elo":elo.round() as i64, "games":games, "account_id":me.id}),
    ))
}

#[derive(Clone)]
struct Player {
    id: i64,
    search: u64,
    mode: String,
    map: String,
    elo: f64,
    games: i64,
    joined: Instant,
    seen: Instant,
    team: usize,
}

struct Game {
    id: String,
    key: String,
    port: u16,
    players: Vec<Player>,
    process: tokio::process::Child,
    started: Instant,
    reported: bool,
}

#[derive(Default)]
pub(super) struct Ranked {
    waiting: Vec<Player>,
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
            .players
            .iter()
            .find(|p| p.id == account)
            .map(|p| p.team)
    }

    pub(super) fn leave(&mut self, id: i64) {
        self.waiting.retain(|p| p.id != id);
    }

    pub(super) fn clean(&mut self) {
        self.waiting
            .retain(|p| p.seen.elapsed().as_secs() < WAIT_TTL);
        self.games.retain_mut(|game| {
            // kill_on_drop also bounds a stuck child that never registers.
            game.started.elapsed().as_secs() < 900 && matches!(game.process.try_wait(), Ok(None))
        });
    }

    fn start(&mut self, hub: &Hub, bin: &str) -> Result<(), HubError> {
        let Some(port) = hub
            .ranked_ports
            .clone()
            .find(|port| !self.games.iter().any(|g| g.port == *port))
        else {
            return Ok(());
        };
        let Some(players) = group(&self.waiting) else {
            return Ok(());
        };
        let mode = &players[0].mode;
        // A preference, so four maps do not split a small population four ways.
        // Reverse iteration breaks plurality ties in favour of the oldest ticket.
        let preference = players
            .iter()
            .rev()
            .max_by_key(|p| players.iter().filter(|q| q.map == p.map).count())
            .unwrap();
        let id = format!("ranked-{}", token());
        let key = token();
        let process = server_command(hub, bin, &id, port, mode, &preference.map, &key)
            .args([
                "--ranked",
                "--bots",
                "0",
                "--max-players",
                &players.len().to_string(),
            ])
            .spawn()
            .map_err(|e| {
                eprintln!("ranked spawn: {e}");
                err(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "spawn_failed",
                    "Could not start a ranked server",
                )
            })?;
        self.waiting
            .retain(|p| !players.iter().any(|q| p.id == q.id));
        self.games.push(Game {
            id,
            key,
            port,
            players,
            process,
            started: Instant::now(),
            reported: false,
        });
        Ok(())
    }
}

// Oldest feasible group first. Respect both players' wait limits. Recheck the
// whole lobby's spread so two opposite edges don't form a lopsided match.
fn group(queue: &[Player]) -> Option<Vec<Player>> {
    let range = |p: &Player| (100 + 50 * (p.joined.elapsed().as_secs() / 10)).min(400) as f64;
    for anchor in queue {
        let team = anchor.mode == "tdm";
        let cap = if team { 6 } else { 8 };
        let mut candidates: Vec<_> = queue
            .iter()
            .filter(|p| p.mode == anchor.mode && p.id != anchor.id)
            .collect();
        candidates.sort_by(|a, b| {
            (a.elo - anchor.elo)
                .abs()
                .total_cmp(&(b.elo - anchor.elo).abs())
        });
        let mut players = vec![anchor.clone()];
        let (mut low, mut high, mut limit) = (anchor.elo, anchor.elo, range(anchor));
        for p in candidates {
            let spread = high.max(p.elo) - low.min(p.elo);
            if spread > limit.min(range(p)) {
                continue;
            }
            low = low.min(p.elo);
            high = high.max(p.elo);
            limit = limit.min(range(p));
            players.push(p.clone());
            if players.len() == cap {
                break;
            }
        }
        if players.len() < cap && anchor.joined.elapsed().as_secs() < SMALL_LOBBY_AFTER {
            continue;
        }
        if team && players.len() % 2 == 1 {
            players.pop();
        }
        if players.len() < 2 {
            continue;
        }
        players.sort_by_key(|p| p.joined);
        if team {
            // At most 20 equal partitions for a six-person lobby.
            let n = players.len();
            let mut best = f64::INFINITY;
            for mask in 0..(1usize << n) {
                if mask.count_ones() as usize != n / 2 {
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
                    for (i, p) in players.iter_mut().enumerate() {
                        p.team = (mask >> i) & 1;
                    }
                }
            }
        } else {
            for (i, p) in players.iter_mut().enumerate() {
                p.team = i % 2;
            }
        }
        return Some(players);
    }
    None
}

#[derive(Deserialize)]
pub(super) struct Search {
    search: u64,
    // Only the initial request creates a queue entry. Polls cannot resurrect
    // cancelled searches or silently start another match after a child exits.
    mode: Option<String>,
    map: Option<String>,
}

pub(super) async fn cancel(
    State(hub): State<Hub>,
    headers: HeaderMap,
    Json(body): Json<Search>,
) -> Result<Json<Value>, HubError> {
    let me = authenticate(&hub, &headers)?;
    let db = hub.db.lock().unwrap();
    let mut pool = hub.ranked.lock().unwrap();
    let mine = |p: &Player| p.id == me.id && p.search == body.search;
    pool.waiting.retain(|p| !mine(p));
    // Cancellation may cross the poll that formed the group. Until any
    // ticket is issued, put everyone else back with their original wait.
    if let Some(i) = pool.games.iter().position(|g| g.players.iter().any(mine)) {
        let issued: bool = db
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM tickets WHERE server_id=?1)",
                [&pool.games[i].id],
                |r| r.get(0),
            )
            .map_err(db_error)?;
        if !issued {
            let game = pool.games.swap_remove(i);
            pool.waiting
                .extend(game.players.into_iter().filter(|p| !mine(p)));
            pool.waiting.sort_by_key(|p| p.joined);
        }
    }
    Ok(Json(json!({"ok":true})))
}

pub(super) async fn find(
    State(hub): State<Hub>,
    headers: HeaderMap,
    Json(body): Json<Search>,
) -> Result<Json<Value>, HubError> {
    let me = authenticate(&hub, &headers)?;
    let Some(bin) = &hub.ranked_bin else {
        return Err(err(
            StatusCode::SERVICE_UNAVAILABLE,
            "disabled",
            "Ranked is unavailable on this hub",
        ));
    };
    let db = hub.db.lock().unwrap();
    let mut pool = hub.ranked.lock().unwrap();
    pool.clean();
    let mine = |p: &Player| p.id == me.id && p.search == body.search;
    if let Some(game) = pool
        .games
        .iter()
        .find(|g| !g.reported && g.players.iter().any(|p| p.id == me.id))
    {
        if !game.players.iter().any(mine) {
            return Err(err(
                StatusCode::CONFLICT,
                "assigned",
                "You already have a ranked match",
            ));
        }
        let Some(server) = server_rows(&db)
            .into_iter()
            .find(|s| s["server_id"] == game.id)
        else {
            return Ok(Json(json!({"status":"starting"})));
        };
        let ticket: Option<(String, Option<i64>)> = db
            .query_row(
                "SELECT ticket, consumed_at FROM tickets WHERE server_id=?1 AND account_id=?2",
                params![game.id, me.id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(db_error)?;
        return match ticket {
            Some((_, Some(_))) => Err(err(
                StatusCode::CONFLICT,
                "joined",
                "Already joined this match",
            )),
            Some((ticket, None)) => Ok(Json(json!({"server":server,"ticket":ticket}))),
            None => Ok(Json(issue_ticket(&db, me.id, &server))),
        };
    }
    if let Some(p) = pool.waiting.iter_mut().find(|p| mine(p)) {
        p.seen = Instant::now();
    } else if let (Some(mode), Some(map)) = (body.mode, body.map) {
        if !matches!(mode.as_str(), "tdm" | "dm")
            || !matches!(map.as_str(), "inferno" | "mirage" | "solstice" | "dust2")
        {
            return Err(err(
                StatusCode::BAD_REQUEST,
                "invalid",
                "Invalid ranked mode or map",
            ));
        }
        pool.leave(me.id);
        let (elo, games) = rating(&db, me.id)?;
        let joined = Instant::now();
        pool.waiting.push(Player {
            id: me.id,
            search: body.search,
            mode,
            map,
            elo,
            games,
            joined,
            seen: joined,
            team: 0,
        });
    } else {
        return Err(err(
            StatusCode::GONE,
            "expired",
            "Ranked search ended. Please queue again.",
        ));
    }
    pool.start(&hub, bin)?;
    let state = if pool.waiting.iter().any(mine) {
        "waiting"
    } else {
        "starting"
    };
    Ok(Json(json!({"status":state})))
}

fn expected(a: f64, b: f64) -> f64 {
    1.0 / (1.0 + 10f64.powf((b - a) / 400.0))
}

// Use the same pre-match ratings for everyone. Each side of a transfer
// receives the opposite delta, including partial credit for a tie.
fn deltas(players: &[Player], rows: &[&ReportEntry]) -> Result<Vec<f64>, HubError> {
    if players[0].mode == "tdm" {
        let mut means = [0.; 2];
        let mut won = [false; 2];
        let mut counts = [0; 2];
        let size = players.len() / 2;
        for (p, r) in players.iter().zip(rows) {
            means[p.team] += p.elo / size as f64;
            counts[p.team] += usize::from(r.won);
            won[p.team] |= r.won;
        }
        if won == [true, true] || counts.iter().any(|&n| n != 0 && n != size) {
            return Err(err(
                StatusCode::BAD_REQUEST,
                "result",
                "Inconsistent team result",
            ));
        }
        let score = if won[0] {
            1.
        } else if won[1] {
            0.
        } else {
            0.5
        };
        let change = K * (score - expected(means[0], means[1]));
        if let Some(i) = rows.iter().position(|r| r.left) {
            // On a forfeit the leaver pays one loss. Split that transfer
            // across the other side without penalizing stranded teammates.
            let side = players[i].team;
            if !won[1 - side] || rows.iter().filter(|r| r.left).count() != 1 {
                return Err(err(StatusCode::BAD_REQUEST, "result", "Invalid forfeit"));
            }
            return Ok(players
                .iter()
                .enumerate()
                .map(|(j, p)| {
                    if i == j {
                        -change.abs()
                    } else if p.team != side {
                        change.abs() / size as f64
                    } else {
                        0.
                    }
                })
                .collect());
        }
        return Ok(players
            .iter()
            .map(|p| if p.team == 0 { change } else { -change })
            .collect());
    }
    // Free for All is a set of pairwise placements. Normalization keeps
    // the maximum change at K regardless of the number of opponents.
    let n = players.len();
    let mut delta = vec![0.; n];
    for i in 0..n {
        for j in i + 1..n {
            let place = |r: &ReportEntry| if r.left { -1 } else { r.kills };
            let score = match place(rows[i]).cmp(&place(rows[j])) {
                std::cmp::Ordering::Greater => 1.,
                std::cmp::Ordering::Less => 0.,
                std::cmp::Ordering::Equal => 0.5,
            };
            let change = K * (score - expected(players[i].elo, players[j].elo)) / (n - 1) as f64;
            delta[i] += change;
            delta[j] -= change;
        }
    }
    Ok(delta)
}

pub(super) fn report(hub: &Hub, id: &str, body: &ReportBody) -> Result<Json<Value>, HubError> {
    let mut db = hub.db.lock().unwrap();
    let mut pool = hub.ranked.lock().unwrap();
    let Some(game) = pool
        .games
        .iter_mut()
        .find(|g| g.id == id && g.key == body.key)
    else {
        return Err(err(
            StatusCode::FORBIDDEN,
            "unknown",
            "Unknown ranked server",
        ));
    };
    if game.reported {
        return Ok(Json(json!({"ok":true})));
    }
    let players = &game.players;
    let invalid = || {
        err(
            StatusCode::BAD_REQUEST,
            "roster",
            "Incomplete ranked result",
        )
    };
    let tx = db.transaction().map_err(db_error)?;
    if body.results.len() != players.len() {
        return Err(invalid());
    }
    let mut rows = Vec::new();
    for player in players {
        let row = body
            .results
            .iter()
            .find(|r| r.account_id == player.id)
            .ok_or_else(invalid)?;
        let verified: bool = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM tickets
             WHERE account_id=?1 AND server_id=?2 AND consumed_at IS NOT NULL)",
                params![player.id, id],
                |r| r.get(0),
            )
            .map_err(db_error)?;
        if !verified || row.kills < 0 || row.deaths < 0 {
            return Err(invalid());
        }
        rows.push(row);
    }
    let changes = deltas(players, &rows)?;
    for ((p, r), delta) in players.iter().zip(rows).zip(changes) {
        record_stats(&tx, r).map_err(db_error)?;
        tx.execute(
            "INSERT INTO ranked_history
             (server_id, account_id, mode, games, elo_before, elo_after, played_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7)",
            params![id, p.id, p.mode, p.games + 1, p.elo, p.elo + delta, now()],
        )
        .map_err(db_error)?;
    }
    audit(
        &tx,
        None,
        "ranked_report",
        id,
        json!({"players":players.len()}),
    );
    tx.commit().map_err(db_error)?;
    game.reported = true;
    Ok(Json(json!({"ok":true})))
}

//! HTTP boundary for ranked searches and game server reports.
//! When both locks are needed, acquire the database before the ranked pool.
use super::{
    results::{self, InvalidReport},
    store::{self, Ticket},
    MODE,
};
use crate::{authenticate, err, issue_ticket, server_rows, Hub, HubError, ReportBody};
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::time::Instant;

fn db_error(e: rusqlite::Error) -> HubError {
    eprintln!("ranked database: {e}");
    err(
        StatusCode::INTERNAL_SERVER_ERROR,
        "storage",
        "Could not access ranked history",
    )
}

#[cfg(any(debug_assertions, feature = "dev-tools"))]
pub(crate) async fn mine(
    State(hub): State<Hub>,
    headers: HeaderMap,
) -> Result<Json<Value>, HubError> {
    let me = authenticate(&hub, &headers)?;
    let db = hub.db.lock().unwrap();
    let (elo, games) = store::rating(&db, me.id).map_err(db_error)?;
    Ok(Json(
        json!({"elo":elo.round() as i64, "games":games, "account_id":me.id}),
    ))
}

#[derive(Deserialize)]
pub(crate) struct Search {
    search: u64,
    // Only initial requests have a mode and map. A late poll cannot requeue.
    mode: Option<String>,
    map: Option<String>,
}

pub(crate) async fn cancel(
    State(hub): State<Hub>,
    headers: HeaderMap,
    Json(body): Json<Search>,
) -> Result<Json<Value>, HubError> {
    let me = authenticate(&hub, &headers)?;
    let db = hub.db.lock().unwrap();
    let mut pool = hub.ranked.lock().unwrap();
    pool.waiting.cancel(me.id, body.search);
    if let Some(index) = pool.games.iter().position(|g| {
        g.seat(me.id)
            .is_some_and(|s| s.player.matches(me.id, body.search))
    }) {
        if !store::any_ticket(&db, &pool.games[index].id).map_err(db_error)? {
            pool.dissolve(index, me.id);
        }
    }
    Ok(Json(json!({"ok":true})))
}

fn assignment(db: &rusqlite::Connection, id: &str, account: i64) -> Result<Json<Value>, HubError> {
    let Some(server) = server_rows(db).into_iter().find(|s| s["server_id"] == id) else {
        return Ok(Json(json!({"status":"starting"})));
    };
    match store::ticket(db, id, account).map_err(db_error)? {
        Ticket::Consumed => Err(err(
            StatusCode::CONFLICT,
            "joined",
            "Already joined this match",
        )),
        Ticket::Issued(ticket) => Ok(Json(json!({"server":server,"ticket":ticket}))),
        Ticket::Unissued => Ok(Json(issue_ticket(db, account, &server))),
    }
}

pub(crate) async fn find(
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
    for game in pool.games.iter().filter(|g| !g.reported) {
        if let Some(seat) = game.seat(me.id) {
            if !seat.player.matches(me.id, body.search) {
                return Err(err(
                    StatusCode::CONFLICT,
                    "assigned",
                    "You already have a ranked match",
                ));
            }
            return assignment(&db, &game.id, me.id);
        }
    }
    let now = Instant::now();
    if !pool.waiting.refresh(me.id, body.search, now) {
        let (Some(mode), Some(map)) = (body.mode, body.map) else {
            return Err(err(
                StatusCode::GONE,
                "expired",
                "Ranked search ended. Please queue again.",
            ));
        };
        if mode != MODE || !matches!(map.as_str(), "inferno" | "mirage" | "solstice" | "dust2") {
            return Err(err(
                StatusCode::BAD_REQUEST,
                "invalid",
                "Invalid ranked mode or map",
            ));
        }
        let (elo, _) = store::rating(&db, me.id).map_err(db_error)?;
        pool.waiting.join(me.id, body.search, map, elo, now);
    }
    drop(db);
    pool.start(&hub, bin).map_err(|e| {
        eprintln!("ranked spawn: {e}");
        err(
            StatusCode::SERVICE_UNAVAILABLE,
            "spawn_failed",
            "Could not start a ranked server",
        )
    })?;
    let assigned = pool
        .games
        .iter()
        .any(|g| !g.reported && g.seat(me.id).is_some());
    let state = if assigned { "starting" } else { "waiting" };
    Ok(Json(json!({"status":state,"queued":pool.waiting.len()})))
}

pub(crate) fn report(hub: &Hub, id: &str, body: &ReportBody) -> Result<Json<Value>, HubError> {
    let mut db = hub.db.lock().unwrap();
    let mut pool = hub.ranked.lock().unwrap();
    let game = pool
        .games
        .iter_mut()
        .find(|g| g.id == id && g.key == body.key)
        .ok_or_else(|| err(StatusCode::FORBIDDEN, "unknown", "Unknown ranked server"))?;
    if !game.reported {
        let rows = results::scorecard(&game.roster, &body.results).map_err(|invalid| {
            let (code, reason) = match invalid {
                InvalidReport::Roster => ("roster", "Incomplete ranked result"),
                InvalidReport::TeamResult => ("result", "Inconsistent team result"),
                InvalidReport::Forfeit => ("result", "Invalid forfeit"),
            };
            err(StatusCode::BAD_REQUEST, code, reason)
        })?;
        if !store::record(&mut db, id, &rows).map_err(db_error)? {
            return Err(err(
                StatusCode::BAD_REQUEST,
                "roster",
                "Incomplete ranked result",
            ));
        }
        game.reported = true;
    }
    Ok(Json(json!({"ok":true})))
}

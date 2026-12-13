//! Search lifetime and lobby eligibility. A search has no assigned team.
use super::SEATS;
use std::time::{Duration, Instant};

const POLL_TTL: Duration = Duration::from_secs(10);

#[derive(Clone)]
pub(super) struct Entry {
    pub account: i64,
    search: u64,
    pub map: String,
    pub elo: f64,
    joined: Instant,
    seen: Instant,
}

impl Entry {
    pub fn matches(&self, account: i64, search: u64) -> bool {
        self.account == account && self.search == search
    }

    fn limit(&self, now: Instant) -> f64 {
        let steps = now.duration_since(self.joined).as_secs() / 10;
        (100 + 50 * steps).min(400) as f64
    }
}

#[derive(Default)]
pub(super) struct Queue(Vec<Entry>);

impl Queue {
    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn join(&mut self, account: i64, search: u64, map: String, elo: f64, now: Instant) {
        self.leave(account);
        self.0.push(Entry {
            account,
            search,
            map,
            elo,
            joined: now,
            seen: now,
        });
    }

    pub fn refresh(&mut self, account: i64, search: u64, now: Instant) -> bool {
        let Some(entry) = self.0.iter_mut().find(|p| p.matches(account, search)) else {
            return false;
        };
        entry.seen = now;
        true
    }

    pub fn leave(&mut self, account: i64) {
        self.0.retain(|p| p.account != account);
    }

    pub fn cancel(&mut self, account: i64, search: u64) {
        self.0.retain(|p| !p.matches(account, search));
    }

    pub fn restore(&mut self, entries: impl Iterator<Item = Entry>) {
        self.0.extend(entries);
        self.0.sort_by_key(|p| p.joined);
    }

    pub fn expire(&mut self, now: Instant) {
        self.0.retain(|p| now.duration_since(p.seen) < POLL_TTL);
    }

    // Preview a full group without removing anyone until a server starts.
    // The oldest search gets first choice of nearby players. Check the entire
    // spread against the strictest limit, using the same clock for everyone.
    pub fn select(&self, now: Instant) -> Option<[Entry; SEATS]> {
        if self.len() < SEATS {
            return None;
        }
        for anchor in &self.0 {
            let mut candidates: Vec<_> = self
                .0
                .iter()
                .filter(|p| p.account != anchor.account)
                .collect();
            candidates.sort_by(|a, b| {
                (a.elo - anchor.elo)
                    .abs()
                    .total_cmp(&(b.elo - anchor.elo).abs())
            });
            let mut group = vec![anchor];
            let (mut low, mut high, mut limit) = (anchor.elo, anchor.elo, anchor.limit(now));
            for p in candidates {
                let spread = high.max(p.elo) - low.min(p.elo);
                let next_limit = limit.min(p.limit(now));
                if spread > next_limit {
                    continue;
                }
                low = low.min(p.elo);
                high = high.max(p.elo);
                limit = next_limit;
                group.push(p);
                if group.len() == SEATS {
                    group.sort_by_key(|p| p.joined);
                    return Some(std::array::from_fn(|i| group[i].clone()));
                }
            }
        }
        None
    }
}

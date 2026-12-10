//! History: observation over time, bounded. ADR-0029.
//!
//! [`Snapshot`] is the present; `History` is how a scope got there. It keeps a
//! bounded series per scope — a health timeline (when it broke, when it
//! recovered) and a throughput series per counted kind (the curve) — so every
//! operator surface can show the past, not only the present. Bounded because a
//! node runs for weeks: each series holds its last `capacity` points and drops
//! the oldest, so memory is a function of how many scopes there are, not how
//! long the node has run.
//!
//! It is monitoring history, never content: a point is a state, a severity and a
//! number. Content that must be preserved is retention's, not this.

use std::collections::{BTreeMap, VecDeque};

use crate::counted::Counted;
use crate::snapshot::{Count, HealthRecord, Snapshot};

/// The default points a [`History`] keeps per series: enough to watch a shift
/// at one point a second without unbounded growth. Named for what it bounds,
/// because `activity.rs` has a default of its own and the two are not one
/// number.
pub const DEFAULT_SERIES_CAPACITY: usize = 4096;

/// A bounded series of observation over time, per scope.
#[derive(Debug)]
pub struct History {
    capacity: usize,
    health: BTreeMap<String, VecDeque<HealthRecord>>,
    /// Each scope's series, by the kind they count: a scope is looked up
    /// by its borrowed text, never copied to make a key.
    counts: BTreeMap<String, BTreeMap<Counted, VecDeque<Count>>>,
}

impl History {
    /// A history keeping `capacity` points per series. Capacity is clamped to at
    /// least one — a series that keeps nothing is not a history.
    #[must_use]
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            capacity: capacity.max(1),
            health: BTreeMap::new(),
            counts: BTreeMap::new(),
        }
    }

    /// Append everything a snapshot holds to its series, dropping the oldest
    /// point of any series that is now over capacity. Call it once per tick.
    pub fn record(&mut self, snapshot: &Snapshot) {
        let capacity = self.capacity;
        for record in snapshot.health_records() {
            if let Some(series) = self.health.get_mut(record.scope.as_str()) {
                push(series, record.clone(), capacity);
            } else {
                let series = VecDeque::from([record.clone()]);
                self.health.insert(record.scope.clone(), series);
            }
        }

        for count in snapshot.all_counts() {
            if let Some(kinds) = self.counts.get_mut(count.scope.as_str()) {
                push(
                    kinds.entry(count.counted).or_default(),
                    count.clone(),
                    capacity,
                );
            } else {
                let series = VecDeque::from([count.clone()]);
                let kinds = BTreeMap::from([(count.counted, series)]);
                self.counts.insert(count.scope.clone(), kinds);
            }
        }
    }

    /// One scope's health over time, oldest first.
    #[must_use]
    pub fn health_series(&self, scope: &str) -> Vec<HealthRecord> {
        self.health
            .get(scope)
            .map_or_default(|series| series.iter().cloned().collect())
    }

    /// One scope's throughput of one kind over time, oldest first.
    #[must_use]
    pub fn count_series(&self, scope: &str, counted: Counted) -> Vec<Count> {
        self.counts
            .get(scope)
            .and_then(|kinds| kinds.get(&counted))
            .map_or_default(|series| series.iter().cloned().collect())
    }
}

impl Default for History {
    fn default() -> Self {
        Self::with_capacity(DEFAULT_SERIES_CAPACITY)
    }
}

fn push<T>(series: &mut VecDeque<T>, point: T, capacity: usize) {
    series.push_back(point);
    while series.len() > capacity {
        series.pop_front();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::health::Health;
    use configure::fixture::test_cluster;

    /// The test cluster's first node, and `leaf` beneath it.
    fn node() -> String {
        test_cluster().node_scope(0)
    }

    fn at(leaf: &str) -> String {
        format!("{}/{leaf}", node())
    }

    fn health(scope: &str, health: Health, now: i64) -> HealthRecord {
        HealthRecord {
            scope: scope.to_string(),
            health,
            severity: 0,
            evidence: String::new(),
            observed_unix_nanos: now,
        }
    }

    fn count(scope: &str, value: u64, now: i64) -> Count {
        Count {
            scope: scope.to_string(),
            counted: Counted::Bytes,
            value,
            window_start_unix_nanos: now,
            window_end_unix_nanos: now,
            observed_unix_nanos: now,
        }
    }

    #[test]
    fn a_series_accumulates_over_ticks_oldest_first() {
        let mut history = History::default();
        let (node, a) = (node(), at("ReceiveLocation/a"));

        for tick in 0..3 {
            let mut snapshot = Snapshot::new();
            snapshot.record_health(health(&a, Health::Fine, tick));
            snapshot.record_count(count(&node, u64::try_from(tick).unwrap_or(0), tick));
            history.record(&snapshot);
        }

        let series = history.health_series(&a);
        assert_eq!(series.len(), 3);
        assert_eq!(series.first().map(|r| r.observed_unix_nanos), Some(0));
        assert_eq!(series.last().map(|r| r.observed_unix_nanos), Some(2));

        let throughput = history.count_series(&node, Counted::Bytes);
        assert_eq!(throughput.len(), 3);
        assert_eq!(throughput.last().map(|c| c.value), Some(2));
    }

    #[test]
    fn the_series_is_bounded_and_drops_the_oldest() {
        let mut history = History::with_capacity(2);
        let a = at("ReceiveLocation/a");

        for tick in 0..5 {
            let mut snapshot = Snapshot::new();
            snapshot.record_health(health(&a, Health::Fine, tick));
            history.record(&snapshot);
        }

        let series = history.health_series(&a);
        assert_eq!(series.len(), 2, "capacity is two");
        assert_eq!(series.first().map(|r| r.observed_unix_nanos), Some(3));
        assert_eq!(series.last().map(|r| r.observed_unix_nanos), Some(4));
    }

    #[test]
    fn an_unknown_scope_has_an_empty_series() {
        let history = History::default();
        let nothing = test_cluster().scope();
        assert_eq!(history.health_series(&nothing), [] as [HealthRecord; 0]);
        assert_eq!(
            history.count_series(&nothing, Counted::Streams),
            [] as [Count; 0]
        );
    }
}

//! The counts beneath each scope of one snapshot, found by a search and not
//! by a pass over every count: what a drawing that measures many scopes at
//! once reads (`topology::party`). It answers what [`Snapshot::measure`]
//! answers, by the one rule of the tree and the one roll-up.

use super::beneath::{Entry, ordered, run};
use super::{Count, Snapshot};
use crate::counted::Counted;

/// What was counted at and beneath each scope of one snapshot.
#[derive(Debug)]
pub struct Measures<'a>(Vec<Entry<'a, Count>>);

impl<'a> Measures<'a> {
    /// The counts of `snapshot`, ordered by path segment by segment.
    #[must_use]
    pub fn of(snapshot: &'a Snapshot) -> Self {
        let counts = snapshot.all_counts();
        Self(ordered(counts.map(|count| (count.scope.as_str(), count))))
    }

    /// One kind of count over everything at and beneath `scope`, as
    /// [`Snapshot::measure`] answers it.
    #[must_use]
    pub fn measure(&self, scope: &str, counted: Counted) -> Option<Count> {
        let parts: Vec<&Count> = run(&self.0, scope)
            .iter()
            .map(|(_, count)| *count)
            .filter(|count| count.counted == counted)
            .collect();
        Snapshot::rolled_up(scope, counted, &parts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The scope at `place` beneath the root.
    fn at(place: &str) -> String {
        format!("xmip:///{place}")
    }

    #[test]
    fn each_scope_measures_what_the_snapshot_measures_there() {
        let mut snapshot = Snapshot::new();
        let counts = [
            ("a/b", Counted::Streams, 1_u32),
            ("a/b/c", Counted::Streams, 2),
            ("a/b-2", Counted::Streams, 4),
            ("a/b/c", Counted::Latency, 8),
        ];
        for (place, counted, value) in counts {
            let seen = i64::from(value);
            snapshot.record_count(Count {
                scope: at(place),
                counted,
                value: u64::from(value),
                window_start_unix_nanos: seen,
                window_end_unix_nanos: seen,
                observed_unix_nanos: seen,
            });
        }
        let measures = Measures::of(&snapshot);
        for scope in ["a", "a/b", "a/b/", "a/b/c", "a/b-2", "a/bc"] {
            let scope = at(scope);
            for counted in [Counted::Streams, Counted::Latency, Counted::Bytes] {
                let whole = snapshot.measure(&scope, counted);
                assert_eq!(measures.measure(&scope, counted), whole, "{scope}");
            }
        }
        let b = measures.measure(&at("a/b"), Counted::Streams);
        assert_eq!(b.map(|count| count.value), Some(3));
    }
}

//! What a Party's link carries, as the stage facing it measured over the
//! Party's endpoints: how much it counted, and how long a document took
//! from its drop to its arrival (ADR-0052, amendment 2026-09-29; ADR-0072,
//! amendment 2026-12-09). Each endpoint is measured at its own scope, and
//! a whole stage beneath each kind on it, where it begins (ADR-0027,
//! amendment 2026-12-09).

use node::Stage;

use super::{Drawing, Facing, Side};
use crate::counted::Counted;

impl Drawing<'_, '_> {
    /// Measure Streams in either direction at just the endpoints facing this Party.
    pub(super) fn traffic(
        &self,
        node: &str,
        facing: &Facing<'_>,
    ) -> crate::topology::traffic::Traffic {
        let scopes = if self.over.is_none() && facing.whole {
            self.side.stage().begins(node)
        } else {
            facing.scopes.clone()
        };
        let bytes = scopes.iter().try_fold(0_u64, |sum, at| {
            self.from
                .measures
                .measure(at, Counted::Bytes)
                .map(|count| sum.saturating_add(count.value))
        });
        crate::topology::traffic::Traffic {
            journeys: false,
            streams: scopes
                .iter()
                .any(|at| self.from.measures.measure(at, Counted::Streams).is_some()),
            rate_known: false,
            payload_bytes: bytes,
            payload_rate: None,
        }
    }

    /// What the stage `stage` of the node at `node` counted over the Party's
    /// endpoints, each at its own scope: the whole stage's count, beneath
    /// each kind on it (`Stage::begins`), where it is reached over every one.
    pub(super) fn volume(&self, node: &str, stage: Stage, facing: &Facing<'_>) -> u64 {
        let measured = |at: &String| {
            self.from
                .measures
                .measure(at, Counted::Streams)
                .map_or(0, |count| count.value)
        };
        if self.over.is_none() && facing.whole {
            return stage.begins(node).iter().map(measured).sum();
        }
        facing.scopes.iter().map(measured).sum()
    }

    /// The longest median from a document's drop to its arrival, in
    /// milliseconds, over the Send Ports of the node at `node` that reach
    /// the Party — the whole send stage's, beneath each kind on it, where it
    /// is reached over every one: what a link a node delivers to the Party
    /// over takes (ADR-0072, amendment 2026-12-09). Zero where none was
    /// timed, or the Party sends rather than receives.
    pub(super) fn latency_ms(&self, node: &str, facing: &Facing<'_>) -> f64 {
        if !matches!(self.side, Side::Receiving) {
            return 0.0;
        }
        let measured = |at: &String| {
            self.from
                .measures
                .measure(at, Counted::Latency)
                .map(|count| count.value)
        };
        let longest = match &self.over {
            None => self
                .side
                .stage()
                .begins(node)
                .iter()
                .filter_map(measured)
                .max(),
            Some(_) => facing.scopes.iter().filter_map(measured).max(),
        };
        longest.map_or(0.0, |micros| {
            let whole = f64::from(u32::try_from(micros / 1000).unwrap_or(u32::MAX));
            whole + f64::from(u32::try_from(micros % 1000).unwrap_or(0)) / 1000.0
        })
    }
}

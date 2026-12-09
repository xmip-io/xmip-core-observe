//! What a Party's link carries, as the stage facing it measured over the
//! Party's endpoints: how much it counted, and how long a document took
//! from its drop to its arrival (ADR-0052, amendment 2026-09-29; ADR-0072,
//! amendment 2026-12-09).

use node::Stage;

use super::{Drawing, Facing, Side};
use crate::counted::Counted;

impl Drawing<'_> {
    /// What the stage at `scope` counted over the Party's endpoints: the
    /// whole stage's count where it is reached over every one.
    pub(super) fn volume(&self, scope: &str, stage: Stage, facing: &Facing) -> u64 {
        let measured = |at: &str| {
            self.snapshot
                .measure(at, Counted::at(stage))
                .map_or(0, |count| count.value)
        };
        if self.over.is_none() && facing.whole {
            return measured(scope);
        }
        facing
            .endpoints
            .iter()
            .map(|endpoint| measured(&format!("{scope}/{endpoint}")))
            .sum()
    }

    /// The longest median from a document's drop to its arrival, in
    /// milliseconds, over the Send Ports beneath the send stage at `scope`
    /// that reach the Party — the whole stage's where it is reached over
    /// every one: what a link a node delivers to the Party over takes
    /// (ADR-0072, amendment 2026-12-09). Zero where none was timed, or the
    /// Party sends rather than receives.
    pub(super) fn latency_ms(&self, scope: &str, facing: &Facing) -> f64 {
        if !matches!(self.side, Side::Receiving) {
            return 0.0;
        }
        let measured = |at: &str| {
            self.snapshot
                .measure(at, Counted::Latency)
                .map(|count| count.value)
        };
        let longest = match self.over {
            None => measured(scope),
            Some(_) => facing
                .endpoints
                .iter()
                .filter_map(|endpoint| measured(&format!("{scope}/{endpoint}")))
                .max(),
        };
        longest.map_or(0.0, |micros| {
            let whole = f64::from(u32::try_from(micros / 1000).unwrap_or(u32::MAX));
            whole + f64::from(u32::try_from(micros % 1000).unwrap_or(0)) / 1000.0
        })
    }
}

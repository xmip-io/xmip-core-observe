//! Pressure: what a resource a node bounds holds against its most, what
//! waits for room and how long the longest has waited (ADR-0076 clause 1),
//! and the mood said from it sustained across a window ([`sustained`];
//! clause 2).
//!
//! A node bounds threads (each pool's most), places (the arrivals a lane
//! carries, the Messages the Send pool holds in a lane, the turns the Work
//! pool holds) and bytes (each lane's byte budgets; ADR-0018, amendments
//! 2026-10-19 and 2026-12-03). Each is read as one [`Pressure`] and
//! published as four figures at the resource's scope
//! ([`Pressure::counts`]), named once in [`Counted`] and exported as every
//! figure is. *Backpressure is the normal state, not an incident*
//! (`runtime-model.md`): what waits says Working, never more, until it is
//! sustained.

pub mod sustained;

use std::time::Duration;

use crate::counted::Counted;

/// How long pressure must last before it is strain, where the node's
/// `[tuning] pressure_window` does not say: a minute — long enough that a
/// burst a queue absorbs, as it is there to, clears within it and is not
/// called strain; short enough that strain is said within the minute an
/// operator first looks, the span a load average is first read over. The
/// assistant's choice, 2026-12-03, on the owner's *For the rest do as you
/// recommend*.
pub const WINDOW: Duration = Duration::from_secs(60);

/// The share of its most, in percent, at which a resource is at its most,
/// where the node's `[tuning] exhausted_share` does not say: ninety — with
/// under a tenth left a resource cannot take in the burst that strained
/// it, a pool grows a thread at a time and a byte budget's waiting charge
/// is often larger than what is left, so a share below the whole reads
/// both. The assistant's choice, 2026-12-03, as [`WINDOW`].
pub const EXHAUSTED_SHARE: u8 = 90;

/// The window pressure is read across, and the share of a resource's most
/// at which it is at its most: `[tuning]`'s, set per cluster and per node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub window: Duration,
    /// In percent, 1 to 100.
    pub exhausted_share: u8,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            window: WINDOW,
            exhausted_share: EXHAUSTED_SHARE,
        }
    }
}

/// What a resource holds, and so the figures its pressure is published as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Threads,
    Places,
    Bytes,
}

impl Unit {
    /// The figures what it holds and its most are published as.
    #[must_use]
    pub const fn counted(self) -> (Counted, Counted) {
        match self {
            Self::Threads => (Counted::Threads, Counted::ThreadsMost),
            Self::Places => (Counted::Places, Counted::PlacesMost),
            Self::Bytes => (Counted::HeldBytes, Counted::HeldBytesMost),
        }
    }

    /// The word what it holds is said in.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Threads => "threads",
            Self::Places => "places",
            Self::Bytes => "bytes",
        }
    }
}

/// One resource's pressure at one moment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pressure {
    /// What it holds now, in its [`Unit`].
    pub held: u64,
    /// The most it may hold at once.
    pub most: u64,
    /// The work waiting for room now.
    pub waiting: u64,
    /// How long the work waiting longest has waited, in milliseconds; none
    /// while nothing waits.
    pub waited_ms: u64,
}

impl Pressure {
    /// The four figures it is published as, in its `unit`.
    #[must_use]
    pub const fn counts(self, unit: Unit) -> [(Counted, u64); 4] {
        let (held, most) = unit.counted();
        [
            (held, self.held),
            (most, self.most),
            (Counted::Waiting, self.waiting),
            (Counted::Waited, self.waited_ms),
        ]
    }

    /// How much of its most it holds, in percent, a hundred at most.
    #[must_use]
    pub fn share(self) -> u8 {
        let share = self.held.saturating_mul(100) / self.most.max(1);
        u8::try_from(share.min(100)).unwrap_or(100)
    }

    /// Whether it holds `share` percent of its most or more: no thread,
    /// place or byte left for it to grow into.
    #[must_use]
    pub fn at_its_most(self, share: u8) -> bool {
        self.held.saturating_mul(100) >= self.most.saturating_mul(u64::from(share))
    }
}

/// A time as a person reads it: tenths of a millisecond below ten, whole
/// milliseconds below a second, tenths of a second below a minute, and
/// minutes and seconds above.
#[must_use]
pub fn said(time: Duration) -> String {
    let millis = time.as_secs_f64() * 1000.0;
    if millis < 10.0 {
        format!("{millis:.1} ms")
    } else if millis < 1000.0 {
        format!("{millis:.0} ms")
    } else if time < Duration::from_secs(60) {
        format!("{:.1} s", time.as_secs_f64())
    } else {
        format!("{} min {} s", time.as_secs() / 60, time.as_secs() % 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pressure_is_four_figures_in_its_unit() {
        let pressure = Pressure {
            held: 40,
            most: 48,
            waiting: 3,
            waited_ms: 120,
        };
        assert_eq!(
            pressure.counts(Unit::Threads),
            [
                (Counted::Threads, 40),
                (Counted::ThreadsMost, 48),
                (Counted::Waiting, 3),
                (Counted::Waited, 120)
            ]
        );
        assert_eq!(pressure.counts(Unit::Bytes)[0].0, Counted::HeldBytes);
        assert_eq!(pressure.counts(Unit::Places)[1].0, Counted::PlacesMost);
        assert_eq!(pressure.share(), 83);
        assert!(!pressure.at_its_most(90) && pressure.at_its_most(80));
        assert_eq!(Pressure::default().share(), 0, "nothing of nothing");
    }

    #[test]
    fn a_time_reads_as_a_person_reads_it() {
        assert_eq!(said(Duration::from_micros(4200)), "4.2 ms");
        assert_eq!(said(Duration::from_millis(280)), "280 ms");
        assert_eq!(said(Duration::from_millis(12_400)), "12.4 s");
        assert_eq!(said(Duration::from_secs(192)), "3 min 12 s");
    }
}

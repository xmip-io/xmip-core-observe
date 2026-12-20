//! What a count counts, what each kind is called, and which kind a stage of
//! the message path counts: ADR-0027 clause 5, once.
//!
//! The words are what a publication writes and a surface reads; they were
//! written by the System Tests and parsed again by `Xmip.Surface` until
//! 2026-09-24 (open problem 25). The runtime's cdylib forwards them to a
//! surface over `xmip_operate.h` section 7 (`xmip_counted_word_v1`,
//! `xmip_stage_counted_v1`), and a publication's reader is
//! [`crate::publication`], so no surface keeps a table of its own.
//!
//! **The pressure on what a node bounds** is counted here too (ADR-0076
//! clause 1): each pool's threads against its most, the places and bytes
//! held against theirs, what waits for room and how long, the Ledger's
//! sync and the room left where Xmip Storage keeps its files
//! ([`Counted::PRESSURE`]). Each is a level, not a count over a window, and
//! reads above its scope as its [`Rollup`] says.

use node::Stage;

/// What a count counts. Never a bare number — ADR-0027 clause 5.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Counted {
    Streams,
    Messages,
    Journeys,
    Bytes,
    /// Delivery or processing attempts awaiting another try.
    Retrying,
    /// Delivery or processing outcomes that ended unsuccessfully.
    Failed,
    /// Threads a pool runs now.
    Threads,
    /// The most threads a pool may run.
    ThreadsMost,
    /// Places held now: arrivals a lane carries, Messages the Send pool
    /// holds in a lane, turns the Work pool holds.
    Places,
    /// The most places of their kind held at once.
    PlacesMost,
    /// Bytes a byte budget holds now.
    HeldBytes,
    /// The most bytes a byte budget lets be held at once.
    HeldBytesMost,
    /// Work waiting for room now.
    Waiting,
    /// How long the work waiting longest for room has waited, in
    /// milliseconds.
    Waited,
    /// How long the last Message sent waited for the Ledger to be durable,
    /// in microseconds.
    Sync,
    /// The room left where the node's own Xmip Storage keeps its files, in
    /// bytes.
    Room,
    /// The median time from a document's drop at its Receive Location to
    /// its arrival where a Send Port sent it, over the Port's latest sends,
    /// in microseconds (ADR-0072, amendment 2026-12-09).
    Latency,
    /// The bytes the node's own Xmip Storage keeps in its files.
    Stored,
    /// How fast what the node's own Xmip Storage keeps grew since the node
    /// started, in bytes an hour; zero where it did not grow, and none
    /// before time has passed since the node first measured it.
    Growth,
    /// Send passes actually retried after a previous attempt.
    RetryAttempts,
    /// Retried send passes that delivered the Message.
    RetrySuccesses,
    /// Age in milliseconds of the oldest known pending retry.
    RetryOldestMs,
    /// Unix time in nanoseconds when the node started its counters.
    PublisherStartedNs,
}

/// How a figure of many scopes reads at the scope above them: what
/// `Snapshot::measure` and a surface's index both say of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rollup {
    /// Added up: a quantity.
    Sum,
    /// The longest of them: a time.
    Longest,
    /// The least of them: room left.
    Least,
}

impl Rollup {
    /// `values` read as one at the scope above them; `None` of none.
    #[must_use]
    pub fn of(self, values: impl IntoIterator<Item = u64>) -> Option<u64> {
        let mut values = values.into_iter();
        let first = values.next()?;
        Some(values.fold(first, |rolled, value| self.with(rolled, value)))
    }

    /// `rolled` and `value` read as one.
    #[must_use]
    pub const fn with(self, rolled: u64, value: u64) -> u64 {
        match self {
            Self::Sum => rolled.saturating_add(value),
            Self::Longest => {
                if value > rolled {
                    value
                } else {
                    rolled
                }
            }
            Self::Least => {
                if value < rolled {
                    value
                } else {
                    rolled
                }
            }
        }
    }
}

impl Counted {
    /// Every kind, in the order a publication lists them.
    pub const ALL: [Counted; 23] = [
        Counted::Streams,
        Counted::Messages,
        Counted::Journeys,
        Counted::Bytes,
        Counted::Retrying,
        Counted::Failed,
        Counted::Threads,
        Counted::ThreadsMost,
        Counted::Places,
        Counted::PlacesMost,
        Counted::HeldBytes,
        Counted::HeldBytesMost,
        Counted::Waiting,
        Counted::Waited,
        Counted::Sync,
        Counted::Room,
        Counted::Latency,
        Counted::Stored,
        Counted::Growth,
        Counted::RetryAttempts,
        Counted::RetrySuccesses,
        Counted::RetryOldestMs,
        Counted::PublisherStartedNs,
    ];

    /// The pressure on what a node bounds (ADR-0076 clause 1), in the order
    /// a surface says them.
    pub const PRESSURE: [Counted; 10] = [
        Counted::Threads,
        Counted::ThreadsMost,
        Counted::Places,
        Counted::PlacesMost,
        Counted::HeldBytes,
        Counted::HeldBytesMost,
        Counted::Waiting,
        Counted::Waited,
        Counted::Sync,
        Counted::Room,
    ];

    /// The kind as the word the estate uses, lower case: what a publication
    /// writes and what a command names a figure by.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Counted::Streams => "streams",
            Counted::Messages => "messages",
            Counted::Journeys => "journeys",
            Counted::Bytes => "bytes",
            Counted::Retrying => "retrying",
            Counted::Failed => "failed",
            Counted::Threads => "threads",
            Counted::ThreadsMost => "threads_most",
            Counted::Places => "places",
            Counted::PlacesMost => "places_most",
            Counted::HeldBytes => "held_bytes",
            Counted::HeldBytesMost => "held_bytes_most",
            Counted::Waiting => "waiting",
            Counted::Waited => "waited_ms",
            Counted::Sync => "sync_us",
            Counted::Room => "room_bytes",
            Counted::Latency => "latency_us",
            Counted::Stored => "stored_bytes",
            Counted::Growth => "growth_bytes_per_hour",
            Counted::RetryAttempts => "retry_attempts",
            Counted::RetrySuccesses => "retry_successes",
            Counted::RetryOldestMs => "retry_oldest_ms",
            Counted::PublisherStartedNs => "publisher_started_ns",
        }
    }

    /// The kind a word names, exactly and in lower case, or `None` when no
    /// kind is called that.
    #[must_use]
    pub fn named(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|counted| counted.word() == word)
    }

    /// What a stage of the message path counts, the three words kept apart:
    /// Streams at Receive, Journeys in Process, Messages at Send.
    #[must_use]
    pub const fn at(stage: Stage) -> Self {
        match stage {
            Stage::Receive => Counted::Streams,
            Stage::Process => Counted::Journeys,
            Stage::Send => Counted::Messages,
        }
    }

    /// How the kind reads above the scopes it was counted at: a time the
    /// longest, room the least, everything else added up.
    #[must_use]
    pub const fn rollup(self) -> Rollup {
        match self {
            Counted::Waited
            | Counted::Sync
            | Counted::Latency
            | Counted::RetryOldestMs
            | Counted::PublisherStartedNs => Rollup::Longest,
            Counted::Room => Rollup::Least,
            _ => Rollup::Sum,
        }
    }

    /// Whether the kind is pressure on what a node bounds
    /// ([`Counted::PRESSURE`]): named, never told by its place, so a kind
    /// added after them is none of them unless it is.
    #[must_use]
    pub const fn pressure(self) -> bool {
        matches!(
            self,
            Counted::Threads
                | Counted::ThreadsMost
                | Counted::Places
                | Counted::PlacesMost
                | Counted::HeldBytes
                | Counted::HeldBytesMost
                | Counted::Waiting
                | Counted::Waited
                | Counted::Sync
                | Counted::Room
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_has_one_word_and_reads_back_from_it() {
        assert_eq!(
            Counted::ALL.map(Counted::word),
            [
                "streams",
                "messages",
                "journeys",
                "bytes",
                "retrying",
                "failed",
                "threads",
                "threads_most",
                "places",
                "places_most",
                "held_bytes",
                "held_bytes_most",
                "waiting",
                "waited_ms",
                "sync_us",
                "room_bytes",
                "latency_us",
                "stored_bytes",
                "growth_bytes_per_hour",
                "retry_attempts",
                "retry_successes",
                "retry_oldest_ms",
                "publisher_started_ns",
            ]
        );
        for counted in Counted::ALL {
            assert_eq!(Counted::named(counted.word()), Some(counted));
        }
        assert_eq!(Counted::named("Streams"), None);
        assert_eq!(Counted::named("throughput"), None);
    }

    #[test]
    fn each_stage_counts_its_own_kind() {
        assert_eq!(
            Stage::ALL.map(Counted::at),
            [Counted::Streams, Counted::Journeys, Counted::Messages]
        );
    }

    #[test]
    fn the_pressure_is_the_ten_it_names_and_each_rolls_up_as_it_reads() {
        let pressure: Vec<Counted> = Counted::ALL
            .into_iter()
            .filter(|counted| counted.pressure())
            .collect();
        assert_eq!(pressure, Counted::PRESSURE);
        assert_eq!(Counted::Waited.rollup().of([3, 9, 4]), Some(9), "longest");
        assert_eq!(Counted::Sync.rollup().of([3, 9]), Some(9));
        assert_eq!(Counted::Room.rollup().of([30, 9, 40]), Some(9), "least");
        assert_eq!(Counted::Latency.rollup().of([3, 9]), Some(9), "longest");
        assert_eq!(Counted::Stored.rollup().of([3, 9]), Some(12), "summed");
        assert!(!Counted::Latency.pressure() && !Counted::Stored.pressure());
        assert_eq!(Counted::Threads.rollup().of([3, 9]), Some(12), "summed");
        assert_eq!(Counted::Bytes.rollup().of([u64::MAX, 1]), Some(u64::MAX));
        assert_eq!(Counted::Streams.rollup().of([]), None);
    }
}

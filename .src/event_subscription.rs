//! An Event subscription as a node publishes it: who subscribed, where it
//! is held, what it asks for, whether its delivery is held, and what its
//! queue has done (ADR-0065, amendment 2026-09-29).
//!
//! The Event subscription itself lives in a node's hub (`xmip-core-event`),
//! and none is persisted; what a surface lists is this record, published
//! with the node's health and counts, so a surface reading a snapshot lists
//! the Event subscriptions of every node in the cluster without touching
//! one. It is not a [`crate::Subscription`], which picks a published Message
//! up.

use serde::{Deserialize, Serialize};

use crate::pause_state::PauseState;
use crate::word;

/// One Event subscription, as published: a publication writes it as it is,
/// its state as its word, and reads a field it leaves out as empty — a
/// state as paused ([`PauseState::read`]).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct EventSubscription {
    /// The node whose hub holds it: `xmip:///<cluster>/node/<name>`.
    pub node: String,
    /// Its number in that hub; with [`Self::node`] it names one.
    pub id: u64,
    /// The Party subscribed, by the name it was declared with — what an
    /// operator reads; empty where it was declared with none.
    pub subscriber: String,
    /// The Party subscribed, by its identifier.
    pub party: String,
    /// What it subscribes to, in words: the Event types and outcomes its
    /// filter asks for.
    pub action: String,
    /// The scope its filter reaches: the Events of what happened there or
    /// beneath.
    pub scope: String,
    /// Paused: the queue keeps filling up to its capacity and nothing is
    /// handed over until it is resumed.
    #[serde(default = "word::unknown", with = "word")]
    pub state: PauseState,
    /// Events waiting in its queue.
    pub queued: u64,
    /// How many its queue holds.
    pub capacity: u64,
    /// Events handed over since it was made.
    pub delivered: u64,
    /// Matching Events a full queue refused since it was made.
    pub missed: u64,
    /// When it was made, in unix nanoseconds.
    pub since_unix_nanos: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_state_no_one_is_called_reads_as_held() {
        for text in ["state = \"sulking\"", ""] {
            let read: EventSubscription = toml::from_str(text).expect("reads");
            assert_eq!(read.state, PauseState::Paused, "{text}");
        }
        let written = toml::to_string(&EventSubscription::default()).expect("writes");
        assert!(written.contains("state = \"active\""), "{written}");
    }
}

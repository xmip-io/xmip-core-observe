//! A Subscription as a node publishes it: what it subscribes to, where it
//! leads, the file it is configured in, whether an operator has paused it,
//! and what it has picked up and holds (ADR-0013, amendment 2026-09-30).
//!
//! A Subscription is configuration: drawn in a Xmip Application, bound by
//! a node's TOML, added and removed there and nowhere else (ADR-0064). The
//! runtime keeps its standing — paused or active, and the Messages it holds
//! while paused — in the node's runtime store; what a surface lists is this
//! record, published with the node's health and counts, so a surface reading
//! a snapshot lists the Subscriptions of every node in the cluster without
//! touching one. It is not an [`crate::EventSubscription`], which tells a
//! Party what Xmip did.

use serde::{Deserialize, Serialize};

use crate::pause_state::PauseState;
use crate::word;

/// One Subscription on one node, as published: a publication writes it as
/// it is, its state as its word, and reads a field it leaves out as empty —
/// a state as paused ([`PauseState::read`]).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Subscription {
    /// The node that routes by it: `xmip:///<cluster>/node/<name>`.
    pub node: String,
    /// Its configured name, unique on its node; with [`Self::node`] it names
    /// one Subscription.
    pub name: String,
    /// The Xmip Application it is drawn in.
    pub application: String,
    /// What it subscribes to: its filter, as configured.
    pub filter: String,
    /// Where it leads, in words: the Send Port, Send Port Group or Work
    /// Process a Message it picks up goes to.
    pub destination: String,
    /// The Send Ports its destination reaches, by name: the one it names,
    /// each of a Send Port Group's, none for a Work Process — where its
    /// work goes, what a surface says as its to (ADR-0013, amendment
    /// 2026-11-11).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub send_ports: Vec<String>,
    /// Nodes the configured destination is bound to, not inferred from roles.
    /// None means this publisher supplied no placement information.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination_nodes: Option<Vec<String>>,
    /// The file it is configured in.
    pub file: String,
    /// Its entry in that file, as the file says it.
    pub configuration: String,
    /// Paused: what it matches is held, not picked up, until it is resumed.
    #[serde(default = "word::unknown", with = "word")]
    pub state: PauseState,
    /// Who paused it; empty while it is active.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub by: String,
    /// Messages it picked up since the node started.
    pub picked_up: u64,
    /// Payload bytes of the Journeys picked up; absent if any pickup was unmeasured.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload_bytes: Option<u64>,
    /// Messages it holds, matched while it was paused and not yet picked up.
    pub held: u64,
    /// When its state began, in unix nanoseconds: when it was paused or
    /// resumed, or when the node took it up.
    pub since_unix_nanos: i64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use configure::fixture::test_cluster;

    #[test]
    fn a_subscription_reads_back_as_written() {
        let written = Subscription {
            node: test_cluster().node_scope(0),
            name: "structured".to_string(),
            state: PauseState::Paused,
            by: "alice".to_string(),
            held: 3,
            send_ports: vec!["Invoices to Party-A".to_string()],
            ..Subscription::default()
        };
        let text = toml::to_string(&written).expect("writes");
        assert!(text.contains("state = \"paused\""), "{text}");
        assert_eq!(toml::from_str::<Subscription>(&text), Ok(written));
        assert_eq!(
            toml::from_str::<Subscription>("").map(|read| read.state),
            Ok(PauseState::Paused),
            "a state left out reads as held"
        );
    }
}

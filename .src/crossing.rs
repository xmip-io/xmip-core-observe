//! What a node attempted across the firewall, as it publishes it: each
//! crossing's attempts, how many were refused, and when the first and the
//! last were (ADR-0072, amendment 2026-12-08; the owner, 2026-12-08: *The
//! firewall report has to be done. Open and closed, what are Xmip
//! banging*).
//!
//! The record is Xmip Storage's `crossing` table, written by the runtime at
//! each attempt's transport and carried with the commits its node makes
//! anyway; a node publishes its own beside its health, so a surface reads
//! them from a snapshot without touching Xmip Storage, and the Firewall &
//! Proxy Report sets them beside the crossings the cluster's file and its
//! firewall declare.

use serde::{Deserialize, Serialize};

/// One crossing one node attempted, as published.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Crossing {
    /// The node that made or took the attempts:
    /// `xmip:///<cluster>/node/<name>`.
    #[serde(default)]
    pub node: String,
    /// `inbound` or `outbound`, as the node meets it.
    #[serde(default)]
    pub direction: String,
    /// The protocol the attempts crossed over: a transport's scheme.
    #[serde(default)]
    pub protocol: String,
    /// The TCP port, or the path a file-based Location touches.
    #[serde(default)]
    pub place: String,
    /// The node or far end on the other side, as the node knew it; empty
    /// where it did not.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub peer: String,
    /// How many attempts.
    #[serde(default)]
    pub attempts: u64,
    /// How many of them were refused.
    #[serde(default)]
    pub refused: u64,
    /// The first attempt, in unix nanoseconds, the node's clock.
    #[serde(default)]
    pub first_unix_nanos: u64,
    /// The last attempt, in unix nanoseconds, the node's clock.
    #[serde(default)]
    pub last_unix_nanos: u64,
}

impl Crossing {
    /// What tells it from every other crossing: its node, direction,
    /// protocol, place and peer.
    #[must_use]
    pub fn key(&self) -> (String, String, String, String, String) {
        (
            self.node.clone(),
            self.direction.clone(),
            self.protocol.clone(),
            self.place.clone(),
            self.peer.clone(),
        )
    }

    /// The node's name in the cluster's file, read from its scope by
    /// position (`node::Scope::node`); the scope itself where it names none.
    #[must_use]
    pub fn node_name(&self) -> &str {
        node::Scope::new(&self.node).node().unwrap_or(&self.node)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use configure::fixture::test_cluster;

    #[test]
    fn a_crossing_reads_back_as_written_and_a_peer_not_known_is_left_out() {
        let written = Crossing {
            node: test_cluster().node_scope(0),
            direction: "outbound".to_string(),
            protocol: "file".to_string(),
            place: "invoices-to-party-a".to_string(),
            peer: String::new(),
            attempts: 12,
            refused: 3,
            first_unix_nanos: 1,
            last_unix_nanos: 2,
        };
        let text = toml::to_string(&written).expect("written");
        assert!(!text.contains("peer"), "{text}");
        let read: Crossing = toml::from_str(&text).expect("read");
        assert_eq!(read, written);
        let named = test_cluster().node(0).name.clone();
        assert_eq!(read.node_name(), named);
    }
}

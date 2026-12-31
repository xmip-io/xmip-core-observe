//! A Work Process's Instances, as the node that runs it publishes them
//! (`runtime-model.md` section 22; ADR-0066, amendment 2026-11-25; open
//! problem 192; `xmip_operate.h` section 29).
//!
//! The owner, 2026-11-25: *A Work Process is like an Orchestration in
//! BizTalk. So it is aware via subscriptions, even when running or not.*
//! So every surface shows which Instances each Work Process has, as
//! BizTalk's console shows running, dehydrated and suspended ones: each
//! running, waiting — for a Message of its key in each Correlation it
//! holds, until its earliest deadline — failed, with its code and why and
//! the Journey whose turn failed it, or completed; its own values; and its
//! history of Messages. Beside them, the Messages that failed in its queue,
//! each by its Journey, which the Journey's actions, Resume and Dismiss, act
//! on (type `journey`, as at a Send Port).
//!
//! **A window, newest first.** A node publishes the newest Instances it
//! knows of each Work Process it runs — read from the Ledger as it starts,
//! then as its own turns write them — and the rest are read from the Ledger
//! (`xmip_instances_v1`).
//!
//! **Where each went** (ADR-0066, amendment 2026-12-09; open problem 445):
//! an Instance's path is every step the Messages it handled took — received
//! at a Receive Location, work-processed by a Work Process, sent by a Send
//! Port — each on the node that took it, as Xmip Storage keeps them, its
//! hops. The owner, 2026-12-08, of the count of turns it said before:
//! *jumps between processes or nodes is instructive. The number presented
//! now is uninformative*. And a Receive Location's and a Send Location's
//! Instances are listed beside a Work Process's: each Message one
//! received, each Journey one sent, with its path. A send's Instance is the
//! Send Location's, the one its failover took, not its Send Port's: the
//! operator asks where it went (the owner, 2026-12-08: *more like Receive,
//! Send (location) and then guid*).

#![expect(clippy::doc_markdown, reason = "BizTalk is a product's name, not code")]

use node::ArtifactKind;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::failed_message::XmipFailedMessage;

/// What an Instance is a run of: Xmip's own Definitions an Instance is
/// listed for, a closed set. A word no kind is called reads as a Work
/// Process's, what every publication listed before 2026-12-09.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum InstanceKind {
    /// A run of a Work Process: it keeps its own values and waits for
    /// Messages of its key.
    #[default]
    WorkProcess,
    /// A Message a Receive Location received and published.
    ReceiveLocation,
    /// A Message a Send Location sent, or tried, on its Journey, for its
    /// Send Port.
    SendLocation,
}

impl InstanceKind {
    /// Every kind, in the order a Message meets them.
    pub const ALL: [Self; 3] = [Self::ReceiveLocation, Self::WorkProcess, Self::SendLocation];

    /// The word a publication and a query write it as.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::WorkProcess => "work-process",
            Self::ReceiveLocation => "receive-location",
            Self::SendLocation => "send-location",
        }
    }

    /// The kind `word` names, exactly, or `None`.
    #[must_use]
    pub fn named(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.word() == word)
    }

    /// The artifact its Definition is in a scope (ADR-0027, amendment
    /// 2026-10-06): its segment and the words a person reads it by.
    #[must_use]
    pub const fn artifact(self) -> ArtifactKind {
        match self {
            Self::WorkProcess => ArtifactKind::WorkProcess,
            Self::ReceiveLocation => ArtifactKind::ReceiveLocation,
            Self::SendLocation => ArtifactKind::SendLocation,
        }
    }

    /// The artifact a Definition of this kind sits beneath where it
    /// belongs to one: a Receive Location its Receive Port, a Send Location
    /// its Send Port; none for a Work Process.
    #[must_use]
    pub const fn port(self) -> Option<ArtifactKind> {
        match self {
            Self::WorkProcess => None,
            Self::ReceiveLocation => Some(ArtifactKind::ReceivePort),
            Self::SendLocation => Some(ArtifactKind::SendPort),
        }
    }
}

impl Serialize for InstanceKind {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.word())
    }
}

impl<'de> Deserialize<'de> for InstanceKind {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let word = String::deserialize(deserializer)?;
        Ok(Self::named(&word).unwrap_or_default())
    }
}

/// One Definition's Instances on one node, as published: a Work Process's,
/// a Receive Location's or a Send Location's.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkProcessInstances {
    /// Durable full-population facts, not counts of the recent rows below.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lifecycle: Option<crate::process_lifecycle::ProcessLifecycle>,
    /// The node that runs it: `xmip:///<cluster>/node/<name>`.
    #[serde(default)]
    pub node: String,
    /// What its Instances are runs of.
    #[serde(default)]
    pub kind: InstanceKind,
    /// The Definition, by its configured name: the Work Process, the
    /// Receive Location or the Send Location. Named `work_process` since the
    /// Work Process's were the only Instances listed (2026-11-25).
    #[serde(default)]
    pub work_process: String,
    /// The Port a Location belongs to, as configured: a Receive Location's
    /// Receive Port, a Send Location's Send Port; empty for a Work Process
    /// and a Location of no Port. Its Instances' URIs name it (ADR-0066,
    /// amendment 2026-12-09).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub port: String,
    /// Its newest Instances, newest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub instances: Vec<WorkProcessInstance>,
    /// How many Messages that failed wait in its queue now.
    #[serde(default)]
    pub failed_count: u64,
    /// The oldest of them, oldest first, each by its Journey.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub failed: Vec<XmipFailedMessage>,
}

/// One Instance of a Work Process.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkProcessInstance {
    /// A supported remaining-path model, not the next timer's deadline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_completion_unix_nanos: Option<i64>,
    /// Its identifier: the Journey of the Message that started it.
    #[serde(default)]
    pub instance: String,
    /// `running`, `waiting`, `failed`, `completed`, or `dismissed` where an
    /// operator dismissed the Message that failed it.
    #[serde(default)]
    pub state: String,
    /// What it waits for: `message`, `time`, both as `message or time`, or
    /// nothing.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub waits_for: String,
    /// Its earliest deadline, where a timer waits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until_unix_nanos: Option<i64>,
    /// Each Correlation it holds a key in, and the key: what a Message must
    /// carry to be handed to it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub correlations: Vec<[String; 2]>,
    /// Where it failed: the code no scope caught, why, and the Journey whose
    /// turn failed it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub code: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub reason: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub failed_by: String,
    /// Its own values, by name, as it keeps them across Messages.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<[String; 2]>,
    /// The Messages it handled, oldest first, the newest it keeps.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub history: Vec<InstanceHandled>,
    /// How many entries of its history came before those kept.
    #[serde(default)]
    pub earlier: u64,
    /// Where the Messages it handled went, oldest first: each step one
    /// took, on the node that took it. Until 2026-12-09 an Instance said
    /// how many turns it had taken instead (open problem 445).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub path: Vec<InstanceHop>,
    /// When Xmip Storage last wrote it.
    #[serde(default)]
    pub updated_unix_nanos: i64,
    /// When it started: the time of the Message that started it, what every
    /// surface lists it by, newest first (ADR-0066, amendment 2026-12-08).
    #[serde(default)]
    pub started_unix_nanos: i64,
    /// When it stopped running, where it no longer runs — completed, failed
    /// or dismissed: Storage's Instance write, including the finishing turn's
    /// work. None while it runs or waits, counted to now. Location entries use
    /// their recorded hop's time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stopped_unix_nanos: Option<i64>,
}

/// One step a Message took: a hop of an Instance's path.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstanceHop {
    /// `received`, `work-processed` or `sent`.
    #[serde(default)]
    pub step: String,
    /// The node that took it: `xmip:///<cluster>/node/<name>`.
    #[serde(default)]
    pub node: String,
    /// The Receive Location, the Work Process or the Send Location, by its
    /// configured name.
    #[serde(default)]
    pub definition: String,
    /// The Port of the Location that took it: for a step received, the
    /// Receive Location's Receive Port; for a step sent, the Send Port whose
    /// Send Location sent it; empty for any other.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub port: String,
    /// The Message, by its identifier.
    #[serde(default)]
    pub message: String,
    /// The Journey it took the step on, by its identifier; empty for a
    /// Message received, whose Journeys its Publication opens.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub journey: String,
    #[serde(default)]
    pub at_unix_nanos: i64,
}

/// One entry of an Instance's history.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstanceHandled {
    #[serde(default)]
    pub at_unix_nanos: i64,
    /// `started`, `arrived`, `due`, `made`, `published`, `failed`,
    /// `resumed` or `dismissed`.
    #[serde(default)]
    pub what: String,
    /// The Message, by its identifier.
    #[serde(default)]
    pub message: String,
    /// The Journey of the turn, by its identifier.
    #[serde(default)]
    pub journey: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use configure::fixture::test_cluster;

    fn instance(id: &str, updated: i64) -> WorkProcessInstance {
        WorkProcessInstance {
            instance: id.to_string(),
            state: "waiting".to_string(),
            waits_for: "message or time".to_string(),
            until_unix_nanos: Some(9),
            correlations: vec![["Order".to_string(), "A-1001".to_string()]],
            values: vec![["Delivered".to_string(), "2".to_string()]],
            history: vec![InstanceHandled {
                at_unix_nanos: 1,
                what: "started".to_string(),
                message: "m".to_string(),
                journey: "j".to_string(),
            }],
            path: vec![InstanceHop {
                step: "received".to_string(),
                node: test_cluster().node_scope(0),
                definition: "OrdersIn".to_string(),
                port: String::new(),
                message: "m".to_string(),
                journey: String::new(),
                at_unix_nanos: 1,
            }],
            updated_unix_nanos: updated,
            started_unix_nanos: 1,
            stopped_unix_nanos: Some(updated),
            ..WorkProcessInstance::default()
        }
    }

    #[test]
    fn a_work_processs_instances_read_back_as_written() {
        let written = WorkProcessInstances {
            lifecycle: None,
            node: test_cluster().node_scope(0),
            kind: InstanceKind::WorkProcess,
            work_process: "Order in parts".to_string(),
            port: String::new(),
            instances: vec![instance("i-1", 5)],
            failed_count: 1,
            failed: vec![XmipFailedMessage {
                journey: "j-2".to_string(),
                sequence: 4,
                reason: "Order in parts threw offline: the unit".to_string(),
            }],
        };
        let text = toml::to_string(&written).expect("written");
        let read: WorkProcessInstances = toml::from_str(&text).expect("read");
        assert_eq!(read, written);
    }
}

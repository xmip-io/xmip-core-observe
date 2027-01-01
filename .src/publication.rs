//! A publication: a [`Snapshot`] as the file a surface reads, written and
//! read here and nowhere else.
//!
//! A publisher and its readers are separate processes, and the bridge
//! between them is a file. Its shape — `source`, `node`,
//! `[[records]]`, `[[counts]]`, `[[subscriptions]]`, `[[event_subscriptions]]`,
//! `[[unheard]]`, `[[dead_messages]]`, `[[failed_messages]]`,
//! `[[work_process_instances]]`, `[[crossings]]`, how its cluster is named, `[cluster]`, and
//! a roll's `[run]` and `[topology]` — was written by the
//! System Tests and parsed again by `Xmip.Surface`'s `SnapshotOperator` until
//! 2026-09-24 (open problem 25). It has one home now: a publisher — the
//! System Tests, `xmip-service` — writes through [`Publication::write`], the
//! System Tests read their nodes' files back through [`Publication::read`], and
//! a surface reads through the same function in the runtime's library
//! (`xmip_publication_read_v1`, `xmip_operate.h` section 8).
//!
//! **Written whole or not at all** ([`write_atomic`]): a reader sees the
//! previous file or the next, never a torn one. The System Tests wrote it so
//! alone until 2026-09-30, when `xmip-service` began to publish too
//! (ADR-0018, amendment 2026-09-30).
//!
//! **TOML, not JSON.** On disk the estate is TOML — the owner's rule; JSON is
//! reserved for what lives in memory or on the wire.
//!
//! **What a reader does not know.** A mood no one is called reads as
//! `Stressed`, so it shows and is looked at; a counted kind no one is called
//! is skipped, because a count of it is no count of anything the reader
//! knows; a topology word falls back as [`crate::topology`] says. A file that
//! is not this shape at all is refused whole.

mod beneath;
mod document;

use std::io;
use std::path::Path;

use crate::crossing::Crossing;
use crate::dead_message::XmipDeadMessage;
use crate::event_subscription::EventSubscription;
use crate::failed_message::XmipFailedMessages;
use crate::naming::Naming;
use crate::run::Run;
use crate::snapshot::{Count, HealthRecord, Snapshot};
use crate::subscription::Subscription;
use crate::topology::Topology;
use crate::unheard::Unheard;
use crate::work_process_instance::WorkProcessInstances;
use document::{Document, View};

/// The active deployment reported by one running node. Absence of the
/// entire record means unknown, including publications from older nodes.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Deployment {
    pub node: String,
    pub observed_unix_nanos: i64,
    pub modules: std::collections::BTreeMap<String, String>,
    pub integrations: Vec<String>,
}

/// One publication, read or about to be written.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Publication {
    /// Who published it, in the publisher's words.
    pub source: String,
    /// The scope it publishes at: a node's, or a roll's cluster.
    pub node: String,
    /// The health records beneath `node`, worst first.
    pub records: Vec<HealthRecord>,
    /// The counts: each at the scope it was recorded at, or at `node` where
    /// the publisher summed them there.
    pub counts: Vec<Count>,
    /// The Subscriptions the nodes beneath `node` route by.
    pub subscriptions: Vec<Subscription>,
    /// The Event subscriptions the nodes beneath `node` hold.
    pub event_subscriptions: Vec<EventSubscription>,
    /// The members the nodes beneath `node` do not hear now.
    pub unheard: Vec<Unheard>,
    /// What the Dead Message Queues of the nodes beneath `node` keep.
    pub dead_messages: Vec<XmipDeadMessage>,
    /// The Messages that failed at the Send Ports of the nodes beneath
    /// `node`: how many at each, and the oldest.
    pub failed_messages: Vec<XmipFailedMessages>,
    /// The Instances of each Work Process the nodes beneath `node` run: the
    /// newest of each, and the Messages that failed in its queue.
    pub work_process_instances: Vec<WorkProcessInstances>,
    /// Durable lifecycle facts independent of the execution hosts' publications.
    pub process_populations: Vec<crate::process_lifecycle::ProcessPopulation>,
    /// The crossings the nodes beneath `node` attempted across the firewall.
    pub crossings: Vec<Crossing>,
    /// Per-node deployment evidence collected with this publication.
    pub deployments: Vec<Deployment>,
    /// How its cluster is named for a person, when the publisher says.
    pub naming: Option<Naming>,
    /// What the run was started with, when the publisher says.
    pub run: Option<Run>,
    /// The communication topology, when the publisher draws one.
    pub topology: Option<Topology>,
}

impl Publication {
    /// A publication — a node's or a roll's: the records beneath `node` and
    /// every count at the scope it was recorded at. Two tests on one node
    /// count the same kinds, a cluster assembling its nodes must tell them
    /// apart, and a surface asked about a node or a stage sums what is
    /// beneath it. Until 2026-09-26 a roll published only every kind summed
    /// at `node`, and no surface could say what a node or a stage had moved.
    #[must_use]
    pub fn whole(source: &str, node: &str, snapshot: &Snapshot) -> Self {
        Self {
            source: source.to_string(),
            node: node.to_string(),
            records: snapshot.health(node),
            counts: snapshot.all_counts().cloned().collect(),
            subscriptions: snapshot.subscriptions().cloned().collect(),
            event_subscriptions: snapshot.event_subscriptions().cloned().collect(),
            unheard: snapshot.unheard().cloned().collect(),
            dead_messages: snapshot.dead_messages().cloned().collect(),
            failed_messages: snapshot.failed_messages().cloned().collect(),
            work_process_instances: snapshot.work_process_instances().cloned().collect(),
            process_populations: snapshot.process_populations().cloned().collect(),
            crossings: snapshot.crossings().cloned().collect(),
            deployments: snapshot.deployments().cloned().collect(),
            naming: None,
            run: None,
            topology: None,
        }
    }

    /// The same publication saying how its cluster is named; none where
    /// `naming` says nothing.
    #[must_use]
    pub fn with_naming(mut self, naming: Option<Naming>) -> Self {
        self.naming = naming.filter(Naming::said);
        self
    }

    /// The same publication saying what its run was started with.
    #[must_use]
    pub fn with_run(mut self, run: Option<Run>) -> Self {
        self.run = run;
        self
    }

    /// The same publication carrying its topology.
    #[must_use]
    pub fn with_topology(mut self, topology: Option<Topology>) -> Self {
        self.topology = topology;
        self
    }

    /// The publication as the TOML its readers read, written from what it
    /// holds where it lies, nothing copied first. A count at `node` itself
    /// is written without a scope, as a roll's sums always were.
    ///
    /// # Errors
    ///
    /// Where what it holds cannot be written as TOML, in the writer's words.
    /// Until 2026-12-09 such a publication was written as nothing at all,
    /// and [`Publication::write`] put an empty file where the last good one
    /// was.
    pub fn to_toml(&self) -> Result<String, String> {
        toml::to_string(&View::of(self)).map_err(|error| error.to_string())
    }

    /// The publication written to `path` as [`Publication::to_toml`] says
    /// it, whole or not at all ([`write_atomic`]); the last good file stays
    /// where it cannot be said.
    ///
    /// # Errors
    ///
    /// As [`Publication::to_toml`]'s, and as [`write_atomic`]'s.
    pub fn write(&self, path: &Path) -> io::Result<()> {
        let text = self.to_toml().map_err(io::Error::other)?;
        write_atomic(path, &text)
    }

    /// A publication read back from its TOML. Counts are dated by the newest
    /// record, which is when the publisher last looked.
    ///
    /// # Errors
    ///
    /// When the text is not TOML of this shape, in the parser's words.
    pub fn read(text: &str) -> Result<Self, String> {
        toml::from_str::<Document>(text)
            .map(Document::into_publication)
            .map_err(|error| error.to_string())
    }

    /// The records and counts as a snapshot, for a publisher assembling
    /// several and keeping the publication: each is copied once, into the
    /// snapshot ([`Publication::into_snapshot`]).
    #[must_use]
    pub fn snapshot(&self) -> Snapshot {
        Self {
            records: self.records.clone(),
            counts: self.counts.clone(),
            subscriptions: self.subscriptions.clone(),
            event_subscriptions: self.event_subscriptions.clone(),
            unheard: self.unheard.clone(),
            dead_messages: self.dead_messages.clone(),
            failed_messages: self.failed_messages.clone(),
            work_process_instances: self.work_process_instances.clone(),
            process_populations: self.process_populations.clone(),
            crossings: self.crossings.clone(),
            deployments: self.deployments.clone(),
            ..Self::default()
        }
        .into_snapshot()
    }

    /// The records and counts as a snapshot, each moved into it: for a
    /// publisher assembling several that is done with the publication.
    #[must_use]
    pub fn into_snapshot(self) -> Snapshot {
        let mut snapshot = Snapshot::new();
        for population in self.process_populations {
            snapshot.record_process_population(population);
        }
        for record in self.records {
            snapshot.record_health(record);
        }
        for count in self.counts {
            snapshot.record_count(count);
        }
        for subscription in self.subscriptions {
            snapshot.record_subscription(subscription);
        }
        for subscription in self.event_subscriptions {
            snapshot.record_event_subscription(subscription);
        }
        for unheard in self.unheard {
            snapshot.record_unheard(unheard);
        }
        for dead in self.dead_messages {
            snapshot.record_dead_message(dead);
        }
        for failed in self.failed_messages {
            snapshot.record_failed_messages(failed);
        }
        for instances in self.work_process_instances {
            snapshot.record_work_process_instances(instances);
        }
        for deployment in self.deployments {
            snapshot.record_deployment(deployment);
        }
        for crossing in self.crossings {
            snapshot.record_crossing(crossing);
        }
        snapshot
    }
}

mod atomic;
pub use atomic::write_atomic;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::counted::Counted;
    use crate::health::Health;
    use crate::topology::{NodeKind, TopologyNode};
    use configure::fixture::test_cluster;

    fn record(scope: &str, health: Health, observed: i64) -> HealthRecord {
        HealthRecord {
            scope: scope.to_string(),
            health,
            severity: if health == Health::Fine { 0 } else { 60 },
            evidence: "said".to_string(),
            observed_unix_nanos: observed,
        }
    }

    fn count(scope: &str, counted: Counted, value: u64) -> Count {
        Count {
            scope: scope.to_string(),
            counted,
            value,
            window_start_unix_nanos: 0,
            window_end_unix_nanos: 0,
            observed_unix_nanos: 0,
        }
    }

    /// The test cluster's first node: the publisher every test here is.
    fn node() -> String {
        test_cluster().node_scope(0)
    }

    fn published() -> Snapshot {
        let node = node();
        let (a, b) = (
            format!("{node}/ReceiveLocation/a"),
            format!("{node}/SendPort/b"),
        );
        let mut snapshot = Snapshot::new();
        snapshot.record_health(record(&a, Health::Fine, 5));
        snapshot.record_health(record(&b, Health::Done, 9));
        snapshot.record_count(count(&a, Counted::Streams, 3));
        snapshot.record_count(count(&b, Counted::Messages, 2));
        snapshot.record_count(count(&b, Counted::Bytes, 40));
        snapshot
    }

    #[test]
    fn a_count_at_the_publishers_own_scope_is_written_without_one_and_reads_back_there() {
        let node = node();
        let mut summed = published();
        summed.record_count(count(&node, Counted::Bytes, 40));
        let text = Publication::whole("System Tests", &node, &summed)
            .to_toml()
            .expect("writes");
        assert!(text.contains("state = \"done\""), "{text}");
        assert!(text.contains("counted = \"streams\""), "{text}");
        assert!(!text.contains(&format!("scope = \"{node}\"")), "{text}");

        let read = Publication::read(&text).expect("reads");
        assert_eq!(read.node, node);
        assert_eq!(read.records, published().health(&node));
        let bytes = read
            .counts
            .iter()
            .find(|count| count.counted == Counted::Bytes && count.scope == node)
            .expect("bytes at the node itself");
        assert_eq!(bytes.value, 40);
        assert_eq!(bytes.observed_unix_nanos, 9, "dated by the newest record");
    }

    #[test]
    fn a_nodes_latest_deployment_survives_the_publication_round_trip() {
        let mut snapshot = published();
        let node = node();
        for observed_unix_nanos in [9, 3] {
            snapshot.record_deployment(Deployment {
                node: node.clone(),
                observed_unix_nanos,
                modules: [("Example".into(), "1".into())].into(),
                integrations: vec!["Orders".into()],
            });
        }
        let text = Publication::whole("n", &node, &snapshot)
            .to_toml()
            .expect("writes");
        let read = Publication::read(&text).expect("reads").into_snapshot();
        let current = read.deployments().next().expect("deployment");
        assert_eq!(current.observed_unix_nanos, 9);
        assert_eq!(current.modules["Example"], "1");
        assert_eq!(current.integrations, ["Orders"]);
    }

    #[test]
    fn a_nodes_own_file_keeps_each_count_where_it_was_recorded() {
        let (node, written) = (node(), published());
        let text = Publication::whole("n", &node, &written)
            .to_toml()
            .expect("writes");
        let snapshot = Publication::read(&text).expect("reads").into_snapshot();
        let send = format!("{node}/SendPort");

        assert_eq!(snapshot.health(&node), written.health(&node));
        assert_eq!(
            snapshot
                .measure(&send, Counted::Messages)
                .map(|count| count.value),
            Some(2)
        );
        assert!(snapshot.measure(&send, Counted::Streams).is_none());
    }

    #[test]
    fn what_a_reader_does_not_know_shows_or_is_skipped_and_a_stranger_is_refused() {
        let text = format!(
            "node = \"{node}\"\n\
             [[records]]\nscope = \"{node}/a\"\nstate = \"sulking\"\n\
             [[counts]]\ncounted = \"throughput\"\nvalue = 9\n\
             [[counts]]\ncounted = \"failed\"\nvalue = 1\n",
            node = node()
        );
        let read = Publication::read(&text).expect("reads");
        assert_eq!(read.records[0].health, Health::Stressed);
        assert_eq!(read.counts.len(), 1);
        assert_eq!(read.counts[0].counted, Counted::Failed);

        assert!(Publication::read("not = [toml").is_err());
        assert_eq!(
            Publication::read("").map(|read| read.node),
            Ok(String::new())
        );
    }

    #[test]
    fn both_kinds_of_subscription_and_where_acts_go_ride_along_each_by_its_own_key() {
        let cluster = test_cluster();
        let held = EventSubscription {
            node: cluster.node_scope(0),
            id: 2,
            subscriber: "operations".to_string(),
            party: "0190a0a0-0000-7000-8000-000000000001".to_string(),
            action: "every Event".to_string(),
            scope: cluster.node_scope(0),
            state: crate::PauseState::Paused,
            queued: 3,
            capacity: 64,
            delivered: 7,
            missed: 1,
            since_unix_nanos: 11,
        };
        let routed = Subscription {
            node: cluster.node_scope(1),
            name: "structured".to_string(),
            application: "RoundTrip".to_string(),
            filter: "message.MessageType == \"json\"".to_string(),
            state: crate::PauseState::Paused,
            by: "alice".to_string(),
            held: 4,
            ..Subscription::default()
        };
        let mut snapshot = Snapshot::new();
        snapshot.record_event_subscription(held.clone());
        snapshot.record_event_subscription(held.clone());
        snapshot.record_subscription(routed.clone());
        let text = Publication::whole("roll", &cluster.scope(), &snapshot)
            .to_toml()
            .expect("writes");
        assert!(text.contains("[[event_subscriptions]]"), "{text}");
        assert!(
            text.contains("[[subscriptions]]") && text.contains("held = 4"),
            "{text}"
        );

        let read = Publication::read(&text).expect("reads");
        assert_eq!(read.event_subscriptions, vec![held]);
        assert_eq!(read.subscriptions, vec![routed]);
        assert_eq!(read.snapshot().event_subscriptions().count(), 1);
        assert_eq!(read.snapshot().subscriptions().count(), 1);
        let bare = Publication::whole("n", &node(), &Snapshot::new())
            .to_toml()
            .expect("writes");
        assert!(!bare.contains("subscriptions"), "{bare}");
    }

    #[test]
    fn a_publication_is_written_whole_and_reads_back() {
        let folder = file::temporary::Folder::new("observe-publication");
        let path = folder.join("snapshot.xmip");

        let written = Publication::whole("n", &node(), &published());
        written.write(&path).expect("written");

        let text = std::fs::read_to_string(&path).expect("read");
        assert_eq!(text, written.to_toml().expect("writes"));
        assert_eq!(
            Publication::read(&text).map(|read| read.node),
            Ok(written.node)
        );
        let beside: Vec<_> = std::fs::read_dir(&folder).expect("listed").collect();
        assert_eq!(beside.len(), 1, "no temporary file is left behind");
    }

    #[test]
    fn how_the_cluster_is_named_rides_along_and_saying_nothing_writes_nothing() {
        let cluster = test_cluster();
        let naming = Naming {
            short_name: "Ab".to_string(),
            file: "configuration/a.xmip".to_string(),
        };
        let text = Publication::whole("roll", &cluster.scope(), &Snapshot::new())
            .with_naming(Some(naming.clone()))
            .to_toml()
            .expect("writes");
        assert!(
            text.contains("[cluster]") && text.contains("short_name = \"Ab\""),
            "{text}"
        );
        assert_eq!(
            Publication::read(&text).expect("reads").naming,
            Some(naming)
        );

        let silent = Publication::whole("n", &node(), &Snapshot::new())
            .with_naming(Some(Naming::default()))
            .to_toml()
            .expect("writes");
        assert!(!silent.contains("[cluster]"), "{silent}");
        assert_eq!(Publication::read(&silent).expect("reads").naming, None);
    }

    #[test]
    fn the_run_and_the_topology_ride_along_and_a_missing_label_is_the_id() {
        let cluster = test_cluster();
        let receiving = &cluster.with_role("receiving").name;
        let run = Run {
            cluster: cluster.name.clone(),
            nodes: vec![receiving.clone()],
            roles: vec![format!("{receiving}=receiving")],
            ..Run::default()
        };
        let topology = Topology {
            handovers: None,
            source: "drawn".to_string(),
            observed_unix_nanos: 7,
            nodes: vec![TopologyNode {
                id: "cluster".to_string(),
                parent: String::new(),
                label: String::new(),
                kind: NodeKind::Cluster,
                scope: cluster.scope(),
                state: Health::Fine,
                origin: crate::topology::Origin::Configured,
                load: 0.0,
                activity: 0.5,
                evidence: String::new(),
                roles: String::new(),
                place: None,
                standing: None,
            }],
            links: Vec::new(),
        };
        let text = Publication::whole("roll", &cluster.scope(), &Snapshot::new())
            .with_run(Some(run.clone()))
            .with_topology(Some(topology))
            .to_toml()
            .expect("writes");
        assert!(
            text.contains("[run]") && text.contains("[[topology.nodes]]"),
            "{text}"
        );

        let read = Publication::read(&text).expect("reads");
        assert_eq!(read.run, Some(run));
        let drawn = read.topology.expect("a topology");
        assert_eq!(drawn.nodes[0].label, "cluster");
        assert_eq!(drawn.nodes[0].kind, NodeKind::Cluster);
    }
}

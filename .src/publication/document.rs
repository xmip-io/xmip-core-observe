//! The file, as it lies: written from a view that borrows every field of
//! the [`Publication`] it writes ([`View`]), and read into a document whose
//! fields move into the publication it reads as ([`Document`]). Until
//! 2026-12-09 every record, count and Subscription was copied into a
//! document of its own before a word was written.

use serde::{Deserialize, Serialize, Serializer};

use super::Publication;
use crate::counted::Counted;
use crate::crossing::Crossing;
use crate::dead_message::XmipDeadMessage;
use crate::event_subscription::EventSubscription;
use crate::failed_message::XmipFailedMessages;
use crate::naming::Naming;
use crate::run::Run;
use crate::snapshot::{Count, HealthRecord};
use crate::subscription::Subscription;
use crate::topology::Topology;
use crate::unheard::Unheard;
use crate::work_process_instance::WorkProcessInstances;

/// A publication as its file says it, every field borrowed from it.
#[derive(Serialize)]
pub(super) struct View<'a> {
    source: &'a str,
    node: &'a str,
    records: &'a [HealthRecord],
    counts: Counts<'a>,
    #[serde(skip_serializing_if = "<[_]>::is_empty")]
    subscriptions: &'a [Subscription],
    #[serde(skip_serializing_if = "<[_]>::is_empty")]
    event_subscriptions: &'a [EventSubscription],
    #[serde(skip_serializing_if = "<[_]>::is_empty")]
    unheard: &'a [Unheard],
    #[serde(skip_serializing_if = "<[_]>::is_empty")]
    dead_messages: &'a [XmipDeadMessage],
    #[serde(skip_serializing_if = "<[_]>::is_empty")]
    failed_messages: &'a [XmipFailedMessages],
    #[serde(skip_serializing_if = "<[_]>::is_empty")]
    work_process_instances: &'a [WorkProcessInstances],
    #[serde(skip_serializing_if = "<[_]>::is_empty")]
    process_populations: &'a [crate::process_lifecycle::ProcessPopulation],
    #[serde(skip_serializing_if = "<[_]>::is_empty")]
    crossings: &'a [Crossing],
    #[serde(skip_serializing_if = "<[_]>::is_empty")]
    deployments: &'a [super::Deployment],
    #[serde(skip_serializing_if = "Option::is_none")]
    cluster: Option<&'a Naming>,
    #[serde(skip_serializing_if = "Option::is_none")]
    run: Option<&'a Run>,
    #[serde(skip_serializing_if = "Option::is_none")]
    topology: Option<&'a Topology>,
}

impl<'a> View<'a> {
    pub(super) fn of(publication: &'a Publication) -> Self {
        Self {
            source: &publication.source,
            node: &publication.node,
            records: &publication.records,
            counts: Counts {
                counts: &publication.counts,
                node: &publication.node,
            },
            subscriptions: &publication.subscriptions,
            event_subscriptions: &publication.event_subscriptions,
            unheard: &publication.unheard,
            dead_messages: &publication.dead_messages,
            failed_messages: &publication.failed_messages,
            work_process_instances: &publication.work_process_instances,
            process_populations: &publication.process_populations,
            crossings: &publication.crossings,
            deployments: &publication.deployments,
            cluster: publication.naming.as_ref(),
            run: publication.run.as_ref(),
            topology: publication.topology.as_ref(),
        }
    }
}

/// The counts, each as [`CountView`] writes it.
struct Counts<'a> {
    counts: &'a [Count],
    /// The publication's own scope, which a count there is written without.
    node: &'a str,
}

impl Serialize for Counts<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.counts.iter().map(|count| CountView {
            counted: count.counted.word(),
            value: count.value,
            scope: if count.scope == self.node {
                ""
            } else {
                &count.scope
            },
        }))
    }
}

/// One count as the file says it: what it counted, its value, and where it
/// was recorded — nothing for a count at the publication's own scope, as a
/// roll's sums always were.
#[derive(Serialize)]
struct CountView<'a> {
    counted: &'static str,
    value: u64,
    #[serde(skip_serializing_if = "str::is_empty")]
    scope: &'a str,
}

/// A publication as its file is read, each field moved into the
/// publication it reads as.
#[derive(Deserialize)]
pub(super) struct Document {
    #[serde(default)]
    source: String,
    #[serde(default)]
    node: String,
    #[serde(default)]
    records: Vec<HealthRecord>,
    #[serde(default)]
    counts: Vec<CountDocument>,
    #[serde(default)]
    subscriptions: Vec<Subscription>,
    #[serde(default)]
    event_subscriptions: Vec<EventSubscription>,
    #[serde(default)]
    unheard: Vec<Unheard>,
    #[serde(default)]
    dead_messages: Vec<XmipDeadMessage>,
    #[serde(default)]
    failed_messages: Vec<XmipFailedMessages>,
    #[serde(default)]
    work_process_instances: Vec<WorkProcessInstances>,
    #[serde(default)]
    process_populations: Vec<crate::process_lifecycle::ProcessPopulation>,
    #[serde(default)]
    crossings: Vec<Crossing>,
    #[serde(default)]
    deployments: Vec<super::Deployment>,
    #[serde(default)]
    cluster: Option<Naming>,
    #[serde(default)]
    run: Option<Run>,
    #[serde(default)]
    topology: Option<Topology>,
}

impl Document {
    /// The publication the file reads as. Counts are dated by the newest
    /// record, which is when the publisher last looked; a count of a kind
    /// no one is called is skipped, and a drawn thing with no label is
    /// labelled by its id.
    pub(super) fn into_publication(self) -> Publication {
        let newest = self
            .records
            .iter()
            .map(|record| record.observed_unix_nanos)
            .max()
            .unwrap_or(0);
        let counts = self
            .counts
            .into_iter()
            .filter_map(|count| count.into_count(&self.node, newest))
            .collect();
        let topology = self.topology.map(|mut topology| {
            for drawn in &mut topology.nodes {
                if drawn.label.is_empty() {
                    drawn.label.clone_from(&drawn.id);
                }
            }
            topology
        });
        Publication {
            source: self.source,
            node: self.node,
            records: self.records,
            counts,
            subscriptions: self.subscriptions,
            event_subscriptions: self.event_subscriptions,
            unheard: self.unheard,
            dead_messages: self.dead_messages,
            failed_messages: self.failed_messages,
            work_process_instances: self.work_process_instances,
            process_populations: self.process_populations,
            crossings: self.crossings,
            deployments: self.deployments,
            naming: self.cluster.filter(Naming::said),
            run: self.run,
            topology,
        }
    }
}

/// One count as the file is read.
#[derive(Deserialize)]
struct CountDocument {
    counted: String,
    #[serde(default)]
    value: u64,
    /// Where the count was recorded; empty for a count at the publication's
    /// own scope.
    #[serde(default)]
    scope: String,
}

impl CountDocument {
    /// The count it reads as — at `node` where it names no scope, dated
    /// `when` — or none where it counted a kind no one is called.
    fn into_count(self, node: &str, when: i64) -> Option<Count> {
        Some(Count {
            counted: Counted::named(&self.counted)?,
            scope: if self.scope.is_empty() {
                node.to_string()
            } else {
                self.scope
            },
            value: self.value,
            window_start_unix_nanos: when,
            window_end_unix_nanos: when,
            observed_unix_nanos: when,
        })
    }
}

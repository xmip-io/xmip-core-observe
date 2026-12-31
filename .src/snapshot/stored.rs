//! What each node's Xmip Storage keeps, published beside its health: its
//! Dead Message Queue, the Messages that failed at its Send Ports, its Work
//! Processes' Instances, and the crossings it attempted across the firewall
//! (ADR-0072, amendment 2026-12-08). Each is recorded by its own key, read
//! from the item itself (`kept::Keyed`), replacing what was there
//! for that key, and merged from another snapshot the same way.

use super::Snapshot;
use super::kept::ByKey;
use crate::crossing::Crossing;
use crate::dead_message::XmipDeadMessage;
use crate::failed_message::XmipFailedMessages;
use crate::work_process_instance::WorkProcessInstances;

impl Snapshot {
    /// Record a Storage-backed population separately from a host's Instance window.
    pub fn record_process_population(
        &mut self,
        population: crate::process_lifecycle::ProcessPopulation,
    ) {
        self.process_populations.replace(ByKey(population));
    }

    /// Configured populations as observed through monitoring or Storage nodes.
    pub fn process_populations(
        &self,
    ) -> impl Iterator<Item = &crate::process_lifecycle::ProcessPopulation> {
        self.process_populations.iter().map(|kept| &kept.0)
    }
    /// Record one Message a node's Dead Message Queue keeps. Replaces what
    /// was there for that node and place.
    pub fn record_dead_message(&mut self, dead: XmipDeadMessage) {
        self.dead_messages.replace(ByKey(dead));
    }

    /// Every Message the nodes' Dead Message Queues keep, by node and place:
    /// oldest first on each node.
    pub fn dead_messages(&self) -> impl Iterator<Item = &XmipDeadMessage> {
        self.dead_messages.iter().map(|kept| &kept.0)
    }

    /// Record the Messages that failed at one node's Send Port. Replaces
    /// what was there for that node and Port.
    pub fn record_failed_messages(&mut self, failed: XmipFailedMessages) {
        self.failed_messages.replace(ByKey(failed));
    }

    /// The Messages that failed at every node's Send Ports, by node and
    /// Port.
    pub fn failed_messages(&self) -> impl Iterator<Item = &XmipFailedMessages> {
        self.failed_messages.iter().map(|kept| &kept.0)
    }

    /// Record the Instances of one Definition a node runs — a Work Process,
    /// a Receive Location or a Send Location. Replaces what was there for that
    /// node and Definition.
    pub fn record_work_process_instances(&mut self, instances: WorkProcessInstances) {
        self.work_process_instances.replace(ByKey(instances));
    }

    /// Every node's Instances, by node, kind and Definition.
    pub fn work_process_instances(&self) -> impl Iterator<Item = &WorkProcessInstances> {
        self.work_process_instances.iter().map(|kept| &kept.0)
    }

    /// Keep the newest deployment for each fully scoped node.
    pub fn record_deployment(&mut self, deployment: crate::publication::Deployment) {
        if self
            .deployments
            .get(&deployment.node)
            .is_none_or(|old| old.observed_unix_nanos <= deployment.observed_unix_nanos)
        {
            self.deployments.insert(deployment.node.clone(), deployment);
        }
    }

    /// The deployments these nodes reported.
    pub fn deployments(&self) -> impl Iterator<Item = &crate::publication::Deployment> {
        self.deployments.values()
    }

    /// Record one crossing a node attempted. Replaces what was there for
    /// that node, direction, protocol, place and peer.
    pub fn record_crossing(&mut self, crossing: Crossing) {
        self.crossings.replace(ByKey(crossing));
    }

    /// Every crossing the nodes attempted, by node, direction, protocol,
    /// place and peer.
    pub fn crossings(&self) -> impl Iterator<Item = &Crossing> {
        self.crossings.iter().map(|kept| &kept.0)
    }

    /// Each of these tables of `from` copied into this snapshot, as
    /// [`Snapshot::merge`] copies every table.
    pub(super) fn merge_stored(&mut self, from: &Self) {
        for population in from.process_populations() {
            self.record_process_population(population.clone());
        }
        for dead in from.dead_messages() {
            self.record_dead_message(dead.clone());
        }
        for failed in from.failed_messages() {
            self.record_failed_messages(failed.clone());
        }
        for instances in from.work_process_instances() {
            self.record_work_process_instances(instances.clone());
        }
        for deployment in from.deployments() {
            self.record_deployment(deployment.clone());
        }
        for crossing in from.crossings() {
            self.record_crossing(crossing.clone());
        }
    }
}

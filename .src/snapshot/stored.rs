//! What each node's Xmip Storage keeps, published beside its health: its
//! Dead Message Queue, the Messages that failed at its Send Ports, its Work
//! Processes' Instances, and the crossings it attempted across the firewall
//! (ADR-0072, amendment 2026-12-08). Each is recorded by its own key,
//! replacing what was there for that key, and merged from another
//! snapshot the same way.

use super::Snapshot;
use crate::crossing::Crossing;
use crate::dead_message::DeadMessage;
use crate::failed_message::FailedMessages;
use crate::work_process_instance::WorkProcessInstances;

impl Snapshot {
    /// Record one Message a node's Dead Message Queue keeps. Replaces what
    /// was there for that node and place.
    pub fn record_dead_message(&mut self, dead: DeadMessage) {
        self.dead_messages
            .insert((dead.node.clone(), dead.sequence), dead);
    }

    /// Every Message the nodes' Dead Message Queues keep, by node and place:
    /// oldest first on each node.
    pub fn dead_messages(&self) -> impl Iterator<Item = &DeadMessage> {
        self.dead_messages.values()
    }

    /// Record the Messages that failed at one node's Send Port. Replaces
    /// what was there for that node and Port.
    pub fn record_failed_messages(&mut self, failed: FailedMessages) {
        self.failed_messages
            .insert((failed.node.clone(), failed.send_port.clone()), failed);
    }

    /// The Messages that failed at every node's Send Ports, by node and
    /// Port.
    pub fn failed_messages(&self) -> impl Iterator<Item = &FailedMessages> {
        self.failed_messages.values()
    }

    /// Record the Instances of one Definition a node runs — a Work Process,
    /// a Receive Location or a Send Location. Replaces what was there for that
    /// node and Definition.
    pub fn record_work_process_instances(&mut self, instances: WorkProcessInstances) {
        let key = (
            instances.node.clone(),
            instances.kind,
            instances.work_process.clone(),
        );
        self.work_process_instances.insert(key, instances);
    }

    /// Every node's Work Processes' Instances, by node and Work Process.
    pub fn work_process_instances(&self) -> impl Iterator<Item = &WorkProcessInstances> {
        self.work_process_instances.values()
    }

    /// Record one crossing a node attempted. Replaces what was there for
    /// that node, direction, protocol, place and peer.
    pub fn record_crossing(&mut self, crossing: Crossing) {
        self.crossings.insert(crossing.key(), crossing);
    }

    /// Every crossing the nodes attempted, by node, direction, protocol,
    /// place and peer.
    pub fn crossings(&self) -> impl Iterator<Item = &Crossing> {
        self.crossings.values()
    }

    /// Each of these tables of `from` copied into this snapshot, as
    /// [`Snapshot::merge`] copies every table.
    pub(super) fn merge_stored(&mut self, from: &Self) {
        for dead in from.dead_messages.values() {
            self.record_dead_message(dead.clone());
        }
        for failed in from.failed_messages.values() {
            self.record_failed_messages(failed.clone());
        }
        for instances in from.work_process_instances.values() {
            self.record_work_process_instances(instances.clone());
        }
        for crossing in from.crossings.values() {
            self.record_crossing(crossing.clone());
        }
    }
}

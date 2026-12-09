//! A snapshot's health records and counts, each kept by what it is found by
//! — a record by its scope, a count by its scope and what it counted — read
//! from the record itself: the scope is written once, in the record, never
//! again as a key beside it. Until 2026-11-14 every record and count carried
//! a copy of its scope as its key, a text written twice each time a snapshot
//! was recorded or merged (ADR-0052, amendment 2026-11-14). The other tables
//! — Subscriptions, Event subscriptions, unheard members, Dead Message
//! Queues, failed Messages, Instances — are kept by their node and a name or
//! number the same way ([`Keyed`]) since 2026-12-09.

use std::borrow::Borrow;
use std::cmp::Ordering;

use super::{Count, HealthRecord};
use crate::dead_message::DeadMessage;
use crate::event_subscription::EventSubscription;
use crate::failed_message::FailedMessages;
use crate::subscription::Subscription;
use crate::unheard::Unheard;
use crate::work_process_instance::WorkProcessInstances;

/// What an item of a snapshot's tables is found by, read from the item
/// itself: the node it is of, and what tells it apart there.
pub(super) trait Keyed {
    /// What tells two items of one node apart: a number or a name.
    type Within: Ord + ?Sized;

    /// The node it is of, and what tells it apart there.
    fn key(&self) -> (&str, &Self::Within);
}

/// An item of a table, found and ordered by its [`Keyed::key`].
#[derive(Clone, Debug)]
pub(super) struct ByKey<T>(pub(super) T);

impl<T: Keyed> PartialEq for ByKey<T> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl<T: Keyed> Eq for ByKey<T> {}

impl<T: Keyed> PartialOrd for ByKey<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T: Keyed> Ord for ByKey<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.key().cmp(&other.0.key())
    }
}

impl Keyed for EventSubscription {
    type Within = u64;

    fn key(&self) -> (&str, &u64) {
        (&self.node, &self.id)
    }
}

impl Keyed for Subscription {
    type Within = str;

    fn key(&self) -> (&str, &str) {
        (&self.node, &self.name)
    }
}

impl Keyed for Unheard {
    type Within = str;

    fn key(&self) -> (&str, &str) {
        (&self.by, &self.node)
    }
}

impl Keyed for DeadMessage {
    type Within = u64;

    fn key(&self) -> (&str, &u64) {
        (&self.node, &self.sequence)
    }
}

impl Keyed for FailedMessages {
    type Within = str;

    fn key(&self) -> (&str, &str) {
        (&self.node, &self.send_port)
    }
}

impl Keyed for WorkProcessInstances {
    type Within = str;

    fn key(&self) -> (&str, &str) {
        (&self.node, &self.work_process)
    }
}

/// A health record, found and ordered by its scope.
#[derive(Clone, Debug)]
pub(super) struct Kept(pub(super) HealthRecord);

impl Borrow<str> for Kept {
    fn borrow(&self) -> &str {
        &self.0.scope
    }
}

impl PartialEq for Kept {
    fn eq(&self, other: &Self) -> bool {
        self.0.scope == other.0.scope
    }
}

impl Eq for Kept {}

impl PartialOrd for Kept {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Kept {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.scope.cmp(&other.0.scope)
    }
}

/// A count, found and ordered by its scope and then what it counted.
#[derive(Clone, Debug)]
pub(super) struct Counting(pub(super) Count);

impl PartialEq for Counting {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Counting {}

impl PartialOrd for Counting {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Counting {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.0.scope.as_str(), self.0.counted).cmp(&(other.0.scope.as_str(), other.0.counted))
    }
}

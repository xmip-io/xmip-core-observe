//! A snapshot's health records and counts, each kept by what it is found by
//! — a record by its scope, a count by its scope and what it counted — read
//! from the record itself: the scope is written once, in the record, never
//! again as a key beside it. Until 2026-11-14 every record and count carried
//! a copy of its scope as its key, a text written twice each time a snapshot
//! was recorded or merged (ADR-0052, amendment 2026-11-14). The other tables
//! — Subscriptions, Event subscriptions, unheard members, Dead Message
//! Queues, failed Messages, Instances, crossings — are kept by their node
//! and what tells them apart there the same way ([`Keyed`]) since
//! 2026-12-09.

use std::borrow::Borrow;
use std::cmp::Ordering;

use super::{Count, HealthRecord};
use crate::crossing::Crossing;
use crate::dead_message::XmipDeadMessage;
use crate::event_subscription::EventSubscription;
use crate::failed_message::XmipFailedMessages;
use crate::subscription::Subscription;
use crate::unheard::Unheard;
use crate::work_process_instance::{InstanceKind, WorkProcessInstances};

/// What an item of a snapshot's tables is found by, read from the item
/// itself: the node it is of, and what tells it apart there.
pub(super) trait Keyed {
    /// The node it is of first, then what tells two items of one node
    /// apart — a number, a name or several parts — each borrowed from it.
    type Key<'a>: Ord
    where
        Self: 'a;

    /// The node it is of, and what tells it apart there.
    fn key(&self) -> Self::Key<'_>;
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
    type Key<'a> = (&'a str, u64);

    fn key(&self) -> Self::Key<'_> {
        (&self.node, self.id)
    }
}

impl Keyed for Subscription {
    type Key<'a> = (&'a str, &'a str);

    fn key(&self) -> Self::Key<'_> {
        (&self.node, &self.name)
    }
}

impl Keyed for Unheard {
    type Key<'a> = (&'a str, &'a str);

    fn key(&self) -> Self::Key<'_> {
        (&self.by, &self.node)
    }
}

impl Keyed for XmipDeadMessage {
    type Key<'a> = (&'a str, u64);

    fn key(&self) -> Self::Key<'_> {
        (&self.node, self.sequence)
    }
}

impl Keyed for XmipFailedMessages {
    type Key<'a> = (&'a str, &'a str);

    fn key(&self) -> Self::Key<'_> {
        (&self.node, &self.send_port)
    }
}

/// An Instance list is found by its node, its kind and its Definition: a
/// Work Process and a Receive Location may share a name.
impl Keyed for WorkProcessInstances {
    type Key<'a> = (&'a str, InstanceKind, &'a str);

    fn key(&self) -> Self::Key<'_> {
        (&self.node, self.kind, &self.work_process)
    }
}

impl Keyed for crate::process_lifecycle::ProcessPopulation {
    type Key<'a> = (&'a str, &'a str);

    fn key(&self) -> Self::Key<'_> {
        (&self.node, &self.work_process)
    }
}

impl Keyed for Crossing {
    type Key<'a> = (&'a str, &'a str, &'a str, &'a str, &'a str);

    fn key(&self) -> Self::Key<'_> {
        Crossing::key(self)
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

//! Each type of object an operator finds implements the trait that
//! declares its actions (`super::Actionable`): what a node publishes of it,
//! and the objects a Report finds that no node publishes.

use super::types::{
    EVENT_SUBSCRIPTION, FIREWALL_CROSSING, IDENTITY, JOURNEY, MESSAGE, RECEIVE_LOCATION, SEND_PORT,
    SETTING, SUBSCRIPTION,
};
use super::{Actionable, ObjectType};
use crate::{DeadMessage, EventSubscription, FailedMessage, Subscription};

/// A Message in a Dead Message Queue: a Message no Subscription matched,
/// so with no Journey.
impl Actionable for DeadMessage {
    const TYPE: &'static ObjectType = &MESSAGE;

    fn key(&self) -> String {
        self.message.clone()
    }

    fn state(&self) -> String {
        "no Journey".to_string()
    }
}

/// A Message that failed, by its Journey: the Journey waits Failed in its
/// queue (ADR-0013).
impl Actionable for FailedMessage {
    const TYPE: &'static ObjectType = &JOURNEY;

    fn key(&self) -> String {
        self.journey.clone()
    }

    fn state(&self) -> String {
        "Failed".to_string()
    }
}

impl Actionable for Subscription {
    const TYPE: &'static ObjectType = &SUBSCRIPTION;

    fn key(&self) -> String {
        self.name.clone()
    }

    fn state(&self) -> String {
        self.state.word().to_string()
    }
}

impl Actionable for EventSubscription {
    const TYPE: &'static ObjectType = &EVENT_SUBSCRIPTION;

    fn key(&self) -> String {
        self.id.to_string()
    }

    fn state(&self) -> String {
        self.state.word().to_string()
    }
}

/// A Send Port found at its scope, `<node>/send/<Port>`, with its mood.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SendPortObject {
    pub scope: String,
    pub mood: String,
}

impl Actionable for SendPortObject {
    const TYPE: &'static ObjectType = &SEND_PORT;

    fn key(&self) -> String {
        self.scope.clone()
    }

    fn state(&self) -> String {
        self.mood.clone()
    }
}

/// A Receive Location found at its scope, `<node>/receive/<Location>`,
/// with its mood.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReceiveLocationObject {
    pub scope: String,
    pub mood: String,
}

impl Actionable for ReceiveLocationObject {
    const TYPE: &'static ObjectType = &RECEIVE_LOCATION;

    fn key(&self) -> String {
        self.scope.clone()
    }

    fn state(&self) -> String {
        self.mood.clone()
    }
}

/// A setting a Report found, by its key in `cluster.xmip`, with the value
/// it has there.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SettingObject {
    pub key: String,
    pub value: String,
}

impl Actionable for SettingObject {
    const TYPE: &'static ObjectType = &SETTING;

    fn key(&self) -> String {
        self.key.clone()
    }

    fn state(&self) -> String {
        self.value.clone()
    }
}

/// A person's identity, the data subject a request names.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IdentityObject {
    pub subject: String,
}

impl Actionable for IdentityObject {
    const TYPE: &'static ObjectType = &IDENTITY;

    fn key(&self) -> String {
        self.subject.clone()
    }

    fn state(&self) -> String {
        String::new()
    }
}

/// A firewall crossing a Report found: where from, where to and on which
/// port, in its words, and whether the firewall lets it through.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CrossingObject {
    pub crossing: String,
    pub state: String,
}

impl Actionable for CrossingObject {
    const TYPE: &'static ObjectType = &FIREWALL_CROSSING;

    fn key(&self) -> String {
        self.crossing.clone()
    }

    fn state(&self) -> String {
        self.state.clone()
    }
}

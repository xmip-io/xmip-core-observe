//! What a node publishes that an operator acts on implements the trait that
//! declares its actions where it is declared, here (`action::Actionable`;
//! ADR-0052, amendment 2026-12-09): a Message in a Dead Message Queue, a
//! failed Message by its Journey, a Subscription and an Event subscription.
//! The types and their actions are `xmip-core-action`'s.

use action::{Actionable, EVENT_SUBSCRIPTION, JOURNEY, MESSAGE, ObjectType, SUBSCRIPTION};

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PauseState;

    #[test]
    fn a_published_object_greys_what_does_not_apply_with_the_reason() {
        let mut subscription = Subscription {
            name: "edi".to_string(),
            ..Subscription::default()
        };
        let [pause, resume] = SUBSCRIPTION.actions else {
            panic!("two")
        };
        assert_eq!(subscription.applies(pause), Ok(()));
        assert_eq!(subscription.applies(resume), Err("not paused".to_string()));
        subscription.state = PauseState::Paused;
        assert_eq!(
            subscription.applies(pause),
            Err("already paused".to_string())
        );
        assert_eq!(subscription.key(), "edi");
        let failed = FailedMessage {
            journey: "j-1".to_string(),
            ..FailedMessage::default()
        };
        assert_eq!(
            (failed.key(), failed.state()),
            ("j-1".to_string(), "Failed".to_string())
        );
        assert_eq!(failed.applies(&JOURNEY.actions[0]), Ok(()));
        let dead = DeadMessage {
            message: "m-1".to_string(),
            ..DeadMessage::default()
        };
        assert_eq!(dead.applies(&MESSAGE.actions[0]), Ok(()));
        let event = EventSubscription {
            id: 7,
            ..EventSubscription::default()
        };
        assert_eq!(event.key(), "7");
        assert_eq!(event.applies(&EVENT_SUBSCRIPTION.actions[2]), Ok(()));
    }
}

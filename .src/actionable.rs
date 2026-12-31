//! What a node publishes that an operator acts on implements the trait that
//! declares its actions where it is declared, here (`action::Actionable`;
//! ADR-0052, amendment 2026-12-09): a Message in a Dead Message Queue, a
//! failed Message by its Journey, a Subscription and an Event subscription.
//! What takes work at a scope — the node, a stage, a Receive Location, a
//! Work Process or a Send Port — is its type by its place ([`held`]). The
//! types and their actions are `xmip-core-action`'s.

use action::{Actionable, EVENT_SUBSCRIPTION, JOURNEY, MESSAGE, ObjectType, SUBSCRIPTION};
use action::{NODE, RECEIVE_LOCATION, SEND_PORT, STAGE, WORK_PROCESS};
use node::Scope;
use node::artifact::{self, ArtifactKind};

use crate::{EventSubscription, Subscription, XmipDeadMessage, XmipFailedMessage};

/// The type of what takes work at `scope`, read by its place beneath its
/// node: the node itself; a stage whole, where it begins,
/// `<node>/SendPort` (`Scope::whole_stage`); or a Receive Location, Work
/// Process or Send Port, the kind its scope ends at, `<node>/ReceivePort/
/// Orders/ReceiveLocation/OrdersIn` (`action::HELD`; ADR-0027, amendment
/// 2026-12-09); none for any other scope. The one reading of it: the
/// surfaces ask a node's door with its type's own Pause or Resume, and the
/// node pauses and resumes a scope as what it is (ADR-0014 and ADR-0052,
/// amendments 2026-12-09).
#[must_use]
pub fn held(scope: &str) -> Option<&'static ObjectType> {
    let within = Scope::new(scope);
    within.node()?;
    if within.segments().nth(3).is_none() {
        return Some(&NODE);
    }
    if within.whole_stage().is_some() {
        return Some(&STAGE);
    }
    let last = artifact::artifacts(scope).pop()?;
    if Scope::new(last.scope) != within {
        return None;
    }
    match last.kind {
        ArtifactKind::ReceiveLocation => Some(&RECEIVE_LOCATION),
        ArtifactKind::WorkProcess => Some(&WORK_PROCESS),
        ArtifactKind::SendPort => Some(&SEND_PORT),
        _ => None,
    }
}

/// A Message in a Dead Message Queue: a Message no Subscription matched,
/// so with no Journey.
impl Actionable for XmipDeadMessage {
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
impl Actionable for XmipFailedMessage {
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
        let [pause, resume, debug] = SUBSCRIPTION.actions else {
            panic!("three")
        };
        assert_eq!(subscription.applies(pause), Ok(()));
        assert_eq!(subscription.applies(resume), Err("not paused".to_string()));
        assert_eq!(subscription.applies(debug), Ok(()));
        subscription.state = PauseState::Paused;
        assert_eq!(
            subscription.applies(pause),
            Err("already paused".to_string())
        );
        assert_eq!(subscription.key(), "edi");
        let failed = XmipFailedMessage {
            journey: "j-1".to_string(),
            ..XmipFailedMessage::default()
        };
        assert_eq!(
            (failed.key(), failed.state()),
            ("j-1".to_string(), "Failed".to_string())
        );
        assert_eq!(failed.applies(&JOURNEY.actions[0]), Ok(()));
        let dead = XmipDeadMessage {
            message: "m-1".to_string(),
            ..XmipDeadMessage::default()
        };
        assert_eq!(dead.applies(&MESSAGE.actions[0]), Ok(()));
        let event = EventSubscription {
            id: 7,
            ..EventSubscription::default()
        };
        assert_eq!(event.key(), "7");
        assert_eq!(event.applies(&EVENT_SUBSCRIPTION.actions[2]), Ok(()));
    }

    #[test]
    fn what_takes_work_is_its_own_type_by_its_place_beneath_its_node() {
        let cluster = configure::fixture::test_cluster();
        let node = cluster.node_scope(0);
        for (scope, of) in [
            (node.clone(), &NODE),
            (format!("{node}/ReceivePort"), &STAGE),
            (format!("{node}/Subscription"), &STAGE),
            (format!("{node}/SendPort"), &STAGE),
            (
                format!("{node}/ReceivePort/Orders/ReceiveLocation/In"),
                &RECEIVE_LOCATION,
            ),
            (format!("{node}/WorkProcess/Approval"), &WORK_PROCESS),
            (format!("{node}/SendPort/Out"), &SEND_PORT),
        ] {
            assert_eq!(held(&scope).map(|is| is.number), Some(of.number), "{scope}");
            assert!(
                action::HELD.iter().any(|one| one.number == of.number),
                "{scope}"
            );
        }
        let root = cluster.scope();
        for none in [
            root.clone(),
            format!("{root}/ReceiveLocation/In"),
            format!("{node}/certificate"),
            format!("{node}/SendPort/Out/SendLocation/Primary"),
            format!("{node}/ReceivePort/Orders"),
        ] {
            assert_eq!(held(&none), None, "{none}");
        }
    }
}

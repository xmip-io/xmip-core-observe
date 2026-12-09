//! An operator's act on what a node publishes (ADR-0065, amendment
//! 2026-09-29; ADR-0013, amendment 2026-09-30; ADR-0052, amendment
//! 2026-12-09), written here once: the acts a node takes and their words
//! ([`Act`]), and the one act asked of a node ([`Order`]). Which type of
//! object takes which act is its type's declaration (`crate::action`).
//!
//! A Subscription is paused or resumed, since it is added and removed in the
//! TOML configuration of the Xmip Application that draws it; an Event
//! subscription is paused, resumed or removed; a Message no Subscription
//! matched, in the Dead Message Queue, is replayed (ADR-0052, amendment
//! 2026-10-01); a Journey that failed is resumed from its last checkpoint or
//! dismissed (`runtime-model.md` section 13; ADR-0013).
//!
//! Every act reaches its node through Xmip Storage: the node a surface
//! reaches admits it and writes it there, and the node it is asked of takes
//! it (ADR-0014, amendment 2026-11-13). A snapshot is read and never acted
//! on.

use crate::action::ActionId;

/// What a node does to what it publishes, as an Operator asks it.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Act {
    /// Hold it: an Event subscription keeps queuing and hands nothing over,
    /// a Subscription holds what it matches and picks nothing up.
    Pause,
    /// Let go of what was held, oldest first; a Journey that failed is
    /// taken up again from its last checkpoint, its tries begun anew.
    Resume,
    /// Unsubscribe an Event subscription. No Subscription takes it.
    Remove,
    /// Re-publish a Message of the Dead Message Queue, against the
    /// Subscriptions of now.
    Replay,
    /// End a Journey that failed, by a decision: Dismissed, its history
    /// kept.
    Dismiss,
}

impl Act {
    /// Every act, in the order a surface offers them.
    pub const ALL: [Self; 5] = [
        Self::Pause,
        Self::Resume,
        Self::Remove,
        Self::Replay,
        Self::Dismiss,
    ];

    /// The word the estate names the act by.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Pause => "pause",
            Self::Resume => "resume",
            Self::Remove => "remove",
            Self::Replay => "replay",
            Self::Dismiss => "dismiss",
        }
    }

    /// The act a word names, exactly.
    #[must_use]
    pub fn named(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|act| act.word() == word)
    }
}

/// One action, on one object a node owns, asked of that node.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Order {
    /// The node that owns it: `xmip:///<cluster>/node/<name>`.
    pub node: String,
    /// The action, by its typed identifier.
    pub action: ActionId,
    /// Which one: what its type names it by
    /// (`crate::action::ObjectType::key`).
    pub target: String,
    /// What the asker saw it as (`crate::action::Actionable::state`): the
    /// node refuses the act where it is no longer so. Empty: nothing
    /// expected.
    pub expected: String,
    /// Who acted, for the audit record.
    pub who: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_act_is_its_word() {
        for act in Act::ALL {
            assert_eq!(Act::named(act.word()), Some(act));
        }
        assert_eq!(Act::named("Pause"), None);
        assert_eq!(Act::named("retry"), None);
    }
}

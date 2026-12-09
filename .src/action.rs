//! What an operator can do to an object, wherever it is found (ADR-0052,
//! amendment 2026-12-09; the owner, 2026-12-09: *An Action can be done to an
//! item that can be handled, regardless how it is found*; *Or use Rust
//! terms*).
//!
//! **An action belongs to the type of an object; the type implements the
//! trait that declares its actions** ([`Actionable`]). A type declares its
//! actions once, as static data ([`ObjectType`]), so every object of it has
//! them wherever it shows up — any Report, any view, the command line's
//! output, the PowerShell pipeline — and showing them costs nothing per
//! object. A Report or a view only finds objects; none owns an action.
//!
//! **What an action is** is Xmip's own fixed answer, a closed enum
//! ([`ActionKind`]): an act a node takes at its door, a change to
//! `cluster.xmip`, something done outside Xmip by whoever owns it, or not
//! yet available in Xmip. The Regulation Quest's actions that close a gap
//! are these (ADR-0072 clause 5).
//!
//! **An action is addressed by a typed identifier** ([`ActionId`]), never by
//! a name: the type's number and the action's number within it, one
//! integer across the C ABI. A module's own type crosses the C ABI as the
//! same declaration, data, numbered from [`MODULE_TYPES`]: a trait object
//! cannot cross it.

mod objects;
pub mod preview;
mod types;

pub use objects::{
    CrossingObject, IdentityObject, ReceiveLocationObject, SendPortObject, SettingObject,
};
pub use types::{
    EVENT_SUBSCRIPTION, FIREWALL_CROSSING, IDENTITY, JOURNEY, MESSAGE, RECEIVE_LOCATION, SEND_PORT,
    SETTING, SUBSCRIPTION, TYPES,
};

use crate::order::Act;

/// What an action is: Xmip's own fixed answer, a closed set, numbered as
/// `XmipActionKind` crosses the C ABI.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ActionKind {
    /// An act the node that owns the object takes at its door, by an
    /// Operator, audited there.
    Act,
    /// A change to `cluster.xmip`, signed at its save and rolled out as
    /// every change is; never a patch to a running node.
    Configure,
    /// Done outside Xmip by whoever owns it: Xmip says what and who, and
    /// runs nothing (ADR-0034).
    Outside,
    /// What would do it is not yet available in Xmip, said so.
    NotYetAvailable,
}

impl ActionKind {
    /// Every kind, in the order a surface groups them.
    pub const ALL: [Self; 4] = [
        Self::Act,
        Self::Configure,
        Self::Outside,
        Self::NotYetAvailable,
    ];

    /// The word the estate writes the kind in.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Act => "act",
            Self::Configure => "configure",
            Self::Outside => "outside",
            Self::NotYetAvailable => "not-yet-available",
        }
    }

    /// Its number across the C ABI, `XmipActionKind`.
    #[must_use]
    pub const fn number(self) -> i32 {
        match self {
            Self::Act => 0,
            Self::Configure => 1,
            Self::Outside => 2,
            Self::NotYetAvailable => 3,
        }
    }

    /// The kind a number names.
    #[must_use]
    pub fn numbered(number: i32) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.number() == number)
    }
}

/// The first number a module's own type is numbered from; Xmip's own are
/// below it.
pub const MODULE_TYPES: u16 = 0x8000;

/// An action's typed identifier: the number of the type that declares it
/// and its own number within the type. It crosses the C ABI as one
/// integer, the type's number in the high half ([`ActionId::wire`]).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ActionId {
    pub of: u16,
    pub number: u16,
}

impl ActionId {
    /// The action numbered `number` of the type numbered `of`.
    #[must_use]
    pub const fn of(of: u16, number: u16) -> Self {
        Self { of, number }
    }

    /// The one integer it crosses the C ABI as.
    #[must_use]
    pub fn wire(self) -> u32 {
        (u32::from(self.of) << 16) | u32::from(self.number)
    }

    /// The identifier an integer from the C ABI is.
    #[must_use]
    pub fn from_wire(wire: u32) -> Self {
        Self {
            of: u16::try_from(wire >> 16).unwrap_or_default(),
            number: u16::try_from(wire & 0xFFFF).unwrap_or_default(),
        }
    }

    /// The type and the action it names, where it is one of Xmip's own.
    #[must_use]
    pub fn declared(self) -> Option<(&'static ObjectType, &'static Action)> {
        let of = TYPES.into_iter().find(|of| of.number == self.of)?;
        of.actions
            .iter()
            .find(|action| action.id == self)
            .map(|action| (of, action))
    }
}

/// One action a type declares: static data.
#[derive(Debug, Eq, PartialEq)]
pub struct Action {
    pub id: ActionId,
    pub kind: ActionKind,
    /// Its name, as the estate names the act: `Resume`.
    pub name: &'static str,
    /// The act a node takes for it, where it is [`ActionKind::Act`].
    pub act: Option<Act>,
    /// What it does to an object, in words: what a preview and a tooltip
    /// say.
    pub says: &'static str,
    /// Who carries it out: an Operator at the node, the operator editing
    /// `cluster.xmip`, or whoever owns what it changes outside Xmip.
    pub who: &'static str,
    /// The states of an object it applies in; none: every state.
    pub when: &'static [&'static str],
    /// A state it does not apply in, and why, as a surface greys it.
    pub otherwise: &'static [(&'static str, &'static str)],
}

impl Action {
    /// Its word: its name, lower case, as a command line and a pipeline
    /// name it.
    #[must_use]
    pub fn word(&self) -> String {
        self.name.to_ascii_lowercase()
    }

    /// Whether it applies to an object in `state`: why not, in words, where
    /// it does not. What is not yet available applies to none.
    ///
    /// # Errors
    ///
    /// Why it does not apply, as a surface greys it.
    pub fn applies(&self, state: &str) -> Result<(), String> {
        if self.kind == ActionKind::NotYetAvailable {
            return Err(self.says.to_string());
        }
        if let Some((_, why)) = self.otherwise.iter().find(|(not, _)| *not == state) {
            return Err((*why).to_string());
        }
        if self.when.is_empty() || self.when.contains(&state) {
            Ok(())
        } else {
            Err(format!("not while it is {state}"))
        }
    }
}

/// The type of an object an operator finds: its number, its words and the
/// actions it declares, once, as static data.
#[derive(Debug, Eq, PartialEq)]
pub struct ObjectType {
    /// Its number, the high half of each of its actions' identifiers.
    pub number: u16,
    /// Its word: `journey`.
    pub word: &'static str,
    /// Its name: `Journey`.
    pub name: &'static str,
    /// What one is called in a sentence: `a Journey`.
    pub called: &'static str,
    /// What an act on one is audited under, before the act's word:
    /// `journey` for `journey.resume`.
    pub audited: &'static str,
    /// What an act on one names it by: `its Journey's identifier`.
    pub key: &'static str,
    /// Its actions, in the order a surface offers them.
    pub actions: &'static [Action],
}

impl ObjectType {
    /// The type a word names, exactly.
    #[must_use]
    pub fn named(word: &str) -> Option<&'static Self> {
        TYPES.into_iter().find(|of| of.word == word)
    }

    /// Its action called `name`, without regard to case: what a command
    /// line and a pipeline name it by.
    ///
    /// # Errors
    ///
    /// REFUSED, naming its actions, for a name that is none of them.
    pub fn action(&self, name: &str) -> Result<&'static Action, String> {
        let actions: &'static [Action] = self.actions;
        actions
            .iter()
            .find(|action| action.name.eq_ignore_ascii_case(name))
            .ok_or_else(|| {
                format!(
                    "REFUSED: '{name}' is no action of {}; its actions are {}",
                    self.called,
                    self.listed()
                )
            })
    }

    /// The act `act`, where one of its actions is it; the refusal in words
    /// otherwise, naming its actions.
    ///
    /// # Errors
    ///
    /// REFUSED, for an act none of its actions is.
    pub fn takes(&self, act: Act) -> Result<Act, String> {
        if self.actions.iter().any(|action| action.act == Some(act)) {
            Ok(act)
        } else {
            Err(format!(
                "REFUSED: '{}' is no act on {}; its actions are {}",
                act.word(),
                self.called,
                self.listed()
            ))
        }
    }

    /// The audit action an act on one records: `journey.resume`.
    #[must_use]
    pub fn audit(&self, act: Act) -> String {
        format!("{}.{}", self.audited, act.word())
    }

    fn listed(&self) -> String {
        let names: Vec<&str> = self.actions.iter().map(|action| action.name).collect();
        names.join(", ")
    }
}

/// What a type implements: the trait that declares its actions. Its
/// actions are [`Actionable::TYPE`]'s, static; an object says only which
/// one it is and what it is now.
pub trait Actionable {
    /// The type that declares its actions.
    const TYPE: &'static ObjectType;

    /// What an act names it by on its node.
    fn key(&self) -> String;

    /// What it is now: what an act on it expects, and what the node that
    /// owns it checks again before it acts.
    fn state(&self) -> String;

    /// Whether `action` applies to it now: why not, where it does not.
    ///
    /// # Errors
    ///
    /// Why not, as a surface greys the action.
    fn applies(&self, action: &Action) -> Result<(), String> {
        action.applies(&self.state())
    }
}

#[cfg(test)]
mod tests;

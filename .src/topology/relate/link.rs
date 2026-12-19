//! The link each relation is drawn as: its words, saying what is placed on
//! each end's stages and, for a hand-over, the Storage node it is written
//! into and the standbys asked after it; and its mood, the worse of its two
//! ends' `<node>/reached` and `<node>/storage` records, with that record's
//! words.

use std::collections::BTreeMap;

use node::Stage;

use super::Member;
use crate::health::Health;
use crate::snapshot::{Beneath, HealthRecord};
use crate::topology::draw::{node_id, placed};
use crate::topology::{
    Origin, Pattern, Relation, TopologyLink, XMIP_OPERATE, XMIP_STORAGE, link_id,
};

/// What the relations are drawn from.
pub(super) struct Relating<'a> {
    /// The members declaring storage, the configured primary first ([`super::listed`]).
    pub(super) listed: Vec<&'a Member>,
    /// What is known of each member, by its name.
    known: BTreeMap<&'a str, Known<'a>>,
}

/// What a relation says of a stage where nothing is placed on it.
const NONE: &str = "none placed";

/// What a member's relations read of it, searched once.
struct Known<'a> {
    /// The worst of its `<node>/reached` and `<node>/storage`.
    held: Option<&'a HealthRecord>,
    /// What is placed on it, each stage it serves by its title; empty where
    /// the cluster relates no node by Storage.
    placed: String,
}

impl<'a> Known<'a> {
    /// What `member` of the cluster at `root` is known by in `beneath`,
    /// asked of its own records, what is placed on it only where the
    /// cluster is `storing`: each stage's line written once, at its length.
    fn of(root: &str, member: &Member, beneath: &'a Beneath<'_>, storing: bool) -> Self {
        let scope = [root, "/node/", member.node.as_str()].concat();
        let own = beneath.within(&scope);
        let held = ["reached", "storage"]
            .into_iter()
            .filter_map(|leaf| own.worst_beneath(&scope, leaf))
            .min_by(|a, b| a.standing().cmp(&b.standing()));
        let on = Stage::ALL.map(|stage| {
            (storing && member.serves(stage)).then(|| (stage.title(), placed(&own, &scope, stage)))
        });
        let length = on
            .iter()
            .flatten()
            .map(|(title, placed)| {
                let names: usize = placed.keys().map(String::len).sum();
                let between = ", ".len() * placed.len().saturating_sub(1);
                let none = if placed.is_empty() { NONE.len() } else { 0 };
                "; ".len() + title.len() + ": ".len() + names + between + none
            })
            .sum();
        let mut said = String::with_capacity(length);
        for (title, placed) in on.iter().flatten() {
            said.push_str("; ");
            said.push_str(title);
            said.push_str(": ");
            if placed.is_empty() {
                said.push_str(NONE);
            }
            for (at, one) in placed.keys().enumerate() {
                said.push_str(if at == 0 { "" } else { ", " });
                said.push_str(one);
            }
        }
        Self { held, placed: said }
    }
}

impl<'a> Relating<'a> {
    /// What the relations of `members` of the cluster at `root` are drawn
    /// from: `listed`, the members declaring storage, and each member as
    /// `beneath` knows it, what is placed on it read only where the cluster
    /// relates its nodes by Storage.
    pub(super) fn new(
        root: &str,
        members: &'a [Member],
        listed: Vec<&'a Member>,
        beneath: &'a Beneath<'_>,
    ) -> Self {
        let storing = !listed.is_empty();
        let known = members
            .iter()
            .map(|member| {
                let known = Known::of(root, member, beneath, storing);
                (member.node.as_str(), known)
            })
            .collect();
        Self { listed, known }
    }

    /// The hand-over from `from` to `to`, through Xmip Storage: written
    /// into `primary`, the configured primary, what is placed on each end's
    /// stages, and which standby is asked if the primary is gone — the
    /// relation to Storage kept as the line's words, never as a line of its
    /// own.
    pub(super) fn hand_over(
        &self,
        (from, to): (&Member, &Member),
        primary: &Member,
    ) -> TopologyLink {
        let standbys: Vec<&str> = self
            .listed
            .iter()
            .skip(1)
            .map(|standby| standby.node.as_str())
            .collect();
        let asked = match standbys.as_slice() {
            [] => String::new(),
            [one] => format!("; {one}, a standby, is asked if {} is gone", primary.node),
            many => format!(
                "; {}, standbys, are asked if {} is gone",
                many.join(", "),
                primary.node
            ),
        };
        let placed = |member: &Member| {
            self.known
                .get(member.node.as_str())
                .map_or("", |known| known.placed.as_str())
        };
        let relation = Relation::HandsWorkTo;
        let said = [
            from.node.as_str(),
            " ",
            relation.name(),
            " ",
            to.node.as_str(),
            " through ",
            XMIP_STORAGE,
            ", written into ",
            primary.node.as_str(),
            placed(from),
            placed(to),
            asked.as_str(),
        ]
        .concat();
        let over = (Pattern::PublishConsume, XMIP_STORAGE);
        self.link((from, to), relation, over, said)
    }

    /// What the configured primary copies to `standby`.
    pub(super) fn copies(&self, primary: &Member, standby: &Member) -> TopologyLink {
        let relation = Relation::CopiesTo;
        let said = [
            primary.node.as_str(),
            " ",
            relation.name(),
            " ",
            standby.node.as_str(),
        ]
        .concat();
        let over = (Pattern::Streaming, XMIP_STORAGE);
        self.link((primary, standby), relation, over, said)
    }

    /// The configured access to one Storage node, in both directions.
    pub(super) fn storage(&self, member: &Member, storage: &Member) -> [TopologyLink; 2] {
        [
            self.link(
                (member, storage),
                Relation::WritesInto,
                (Pattern::PublishConsume, XMIP_STORAGE),
                format!(
                    "{} writes into {} over configured Xmip Storage",
                    member.node, storage.node
                ),
            ),
            self.link(
                (storage, member),
                Relation::HandsWorkTo,
                (Pattern::PublishConsume, XMIP_STORAGE),
                format!(
                    "{} hands work to {} over configured Xmip Storage",
                    storage.node, member.node
                ),
            ),
        ]
    }

    /// A relation over the operate listener from `member` to `other`.
    pub(super) fn operate(
        &self,
        member: &Member,
        other: &Member,
        relation: Relation,
    ) -> TopologyLink {
        let said = [
            member.node.as_str(),
            " ",
            relation.name(),
            " ",
            other.node.as_str(),
        ]
        .concat();
        let ends = (member, other);
        self.link(
            ends,
            relation,
            (Pattern::RequestResponse, XMIP_OPERATE),
            said,
        )
    }

    /// The link, configured, its mood the worse of its ends' reach and
    /// Storage records with that record's words.
    fn link(
        &self,
        (from, to): (&Member, &Member),
        relation: Relation,
        (pattern, protocol): (Pattern, &str),
        said: String,
    ) -> TopologyLink {
        let (state, evidence) = match self.worse(from, to) {
            Some(record) if record.health != Health::Fine => (
                record.health,
                [
                    said.as_str(),
                    "; ",
                    record.scope.as_str(),
                    ": ",
                    record.evidence.as_str(),
                ]
                .concat(),
            ),
            _ => (Health::Fine, said),
        };
        let (from, to) = (node_id(&from.node), node_id(&to.node));
        TopologyLink {
            id: link_id(&from, &to, relation),
            from,
            to,
            pattern,
            origin: Origin::Configured,
            relation,
            protocol: protocol.to_string(),
            state,
            volume: 0,
            rate: 0.0,
            latency_ms: 0.0,
            progress: 0.0,
            attempts: 0,
            evidence,
            traffic: crate::topology::traffic::Traffic::default(),
            over: Vec::new(),
        }
    }

    /// The worst of each end's `<node>/reached` and `<node>/storage`.
    fn worse(&self, one: &Member, other: &Member) -> Option<&'a HealthRecord> {
        [one, other]
            .into_iter()
            .filter_map(|member| self.known.get(member.node.as_str())?.held)
            .min_by(|a, b| a.standing().cmp(&b.standing()))
    }
}

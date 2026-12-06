//! How a cluster's nodes are related: by the roles each declares and the
//! order of `[storage] nodes`, labelled by what the bindings placed on each,
//! and never by a name (the owner, 2026-11-12: *I miss how the cluster nodes
//! are related*; *Related by its role in the cluster, not by name*; ADR-0052
//! and ADR-0056, amendments 2026-11-13).
//!
//! | Relation | From → to, by role |
//! | --- | --- |
//! | hands work to | each member serving a stage → each serving the next, through Xmip Storage ([`handed_over`]) |
//! | copies to | the configured primary → each later-listed Storage node |
//! | operates, monitors | a member declaring either → every other member |
//!
//! Xmip's work runs from stage to stage, receive to process to send, and
//! the map draws it so: no line runs from a node into Storage (the owner,
//! 2026-12-05: *The major messaging takes place from external TXs handled
//! by Xmip going to external RXs*; *The DSs are a support service to
//! Xmip*; ADR-0052, amendment 2026-12-05).
//! Every hand-over still goes through Xmip Storage, and says so: written
//! into the configured primary, the Storage node `[storage] nodes` lists
//! first (`runtime-model.md` section 3), and which standby is asked if the
//! primary is gone. The configured lines never move with a promotion, so
//! after one the configured words still name the first listed, which is the
//! truth of the configuration. Standbys are reached through *copies to*.
//! Each relation is drawn configured, its volume zero, until traffic
//! crosses it ([`super::Topology::merge`] joins the two by
//! [`super::link_id`]); what a Storage node measured between it and each
//! node is carried on the hand-overs ([`carried`]). A relation's mood is the
//! worse of its two ends' `<node>/reached` and `<node>/storage` records,
//! with that record's words, so a node that cannot reach Storage shows a
//! troubled line, never a calm one.
//!
//! The one pairing of stages the rig hands work along, receive to process to
//! send ([`handed`]), is this module's too (ADR-0052, amendment 2026-09-19).
//! A lone node's own publication draws no relation: relations are the
//! cluster's facts, drawn wherever a cluster is.

mod riding;

pub use riding::carried;

use std::collections::BTreeMap;

use node::{Capability, NodeRole, Stage};

use super::draw::{joined, node_id, placed};
use super::{Origin, Pattern, Relation, TopologyLink, XMIP_OPERATE, XMIP_STORAGE, link_id};
use crate::health::Health;
use crate::snapshot::{Beneath, HealthRecord, Snapshot};

/// One member of a cluster as it is related and drawn: its name, an opaque
/// id here, the roles it declares and — a Storage node `[storage] nodes`
/// lists — its place in that list, from zero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub node: String,
    pub roles: Vec<NodeRole>,
    pub storage_place: Option<u32>,
}

impl Member {
    /// `node`, declaring `roles`, at `storage_place` in `[storage] nodes`.
    #[must_use]
    pub fn new(node: &str, roles: &[NodeRole], storage_place: Option<u32>) -> Self {
        Self {
            node: node.to_string(),
            roles: NodeRole::said(roles),
            storage_place,
        }
    }

    /// Its roles as a drawn node says them (`node::Capability::words`).
    #[must_use]
    pub fn words(&self) -> String {
        Capability::of(&self.roles).words()
    }

    /// Whether it declares `role`.
    #[must_use]
    pub fn declares(&self, role: NodeRole) -> bool {
        self.roles.contains(&role)
    }

    /// Whether one of its roles serves `stage`.
    #[must_use]
    pub fn serves(&self, stage: Stage) -> bool {
        self.roles.iter().any(|role| role.stages().contains(&stage))
    }
}

/// The members declaring storage, in the order `[storage] nodes` lists
/// them, the configured primary first; one listed nowhere after them all,
/// in the order the members are given — the order the cluster declares
/// them — and never by a name (ADR-0052, amendment 2026-11-25).
#[must_use]
pub fn listed(members: &[Member]) -> Vec<&Member> {
    let mut storing: Vec<&Member> = members
        .iter()
        .filter(|member| member.declares(NodeRole::Storage))
        .collect();
    storing.sort_by_key(|member| (member.storage_place.is_none(), member.storage_place));
    storing
}

/// Every relation between `members` of the cluster at `root`, configured,
/// labelled by what `snapshot` holds beneath each node's stages and moody
/// as its ends' reach and Storage records say: each member's searched once,
/// in the snapshot's records ordered once ([`Beneath`]), and none where no
/// member relates to another.
#[must_use]
pub fn relations(root: &str, members: &[Member], snapshot: &Snapshot) -> Vec<TopologyLink> {
    let listed = listed(members);
    let storing = !listed.is_empty();
    if !storing && !members.iter().any(|member| operating(member).is_some()) {
        return Vec::new();
    }
    let beneath = Beneath::of(snapshot);
    let relating = Relating {
        known: members
            .iter()
            .map(|member| {
                let known = Known::of(root, member, &beneath, storing);
                (member.node.as_str(), known)
            })
            .collect(),
        listed,
    };
    let mut links = Vec::new();
    if let Some(primary) = relating.listed.first() {
        for ends in handed_over(members) {
            links.push(relating.hand_over(ends, primary));
        }
        for standby in relating.listed.iter().skip(1) {
            links.push(relating.copies(primary, standby));
        }
    }
    for member in members {
        let Some(relation) = operating(member) else {
            continue;
        };
        for other in members.iter().filter(|other| other.node != member.node) {
            links.push(relating.operate(member, other, relation));
        }
    }
    links
}

/// How `member` relates to every other member over the operate listener,
/// by the operational and monitoring roles it declares; none where it
/// declares neither.
fn operating(member: &Member) -> Option<Relation> {
    match (
        member.declares(NodeRole::Operational),
        member.declares(NodeRole::Monitoring),
    ) {
        (true, true) => Some(Relation::OperatesAndMonitors),
        (true, false) => Some(Relation::Operates),
        (false, true) => Some(Relation::Monitors),
        (false, false) => None,
    }
}

/// Every pair of stages work is handed along between `members`: from each
/// that receives to each that processes, and from each that processes to
/// each that sends, in the order they are given — the rig's simulated
/// hand-off (`test/core/system-test`, `handoff.rs`) and the one pairing.
#[must_use]
pub fn handed(members: &[Member]) -> Vec<(String, Stage, String, Stage)> {
    ALONG
        .into_iter()
        .flat_map(|step| paired(members, step, |_, _| true))
        .map(|((sender, from), (receiver, to))| {
            (sender.node.clone(), from, receiver.node.clone(), to)
        })
        .collect()
}

/// Every hand-over the map draws between two members, node to node: from
/// each serving a stage and not the next to each serving the next and not
/// the one before — receive to process, process to send — or, where no
/// member serves process but one serving every stage, receive to send. A
/// member serving every stage, the executing lane, keeps each hand-over
/// within itself, and a Storage node is what every hand-over goes through,
/// never an end of one (the owner, 2026-12-05: *Xmip in center and its RX,
/// EX and TXs*).
#[must_use]
pub fn handed_over(members: &[Member]) -> Vec<(&Member, &Member)> {
    let every = |one: &Member| Stage::ALL.into_iter().all(|stage| one.serves(stage));
    let processing = members
        .iter()
        .any(|one| one.serves(Stage::Process) && !every(one));
    let steps: &[(Stage, Stage)] = if processing {
        &ALONG
    } else {
        &[(Stage::Receive, Stage::Send)]
    };
    steps
        .iter()
        .flat_map(|&(from, to)| {
            paired(members, (from, to), move |sender, receiver| {
                !sender.serves(to) && !receiver.serves(from)
            })
        })
        .map(|((sender, _), (receiver, _))| (sender, receiver))
        .collect()
}

/// The stages work is handed along, each to the next.
const ALONG: [(Stage, Stage); 2] = [
    (Stage::Receive, Stage::Process),
    (Stage::Process, Stage::Send),
];

/// Each member serving `from` paired with each serving `to`, in the order
/// they are given, where `kept` holds of the two.
fn paired(
    members: &[Member],
    (from, to): (Stage, Stage),
    kept: impl Fn(&Member, &Member) -> bool + Copy,
) -> impl Iterator<Item = ((&Member, Stage), (&Member, Stage))> {
    members
        .iter()
        .filter(move |sender| sender.serves(from))
        .flat_map(move |sender| {
            members
                .iter()
                .filter(move |receiver| receiver.serves(to) && kept(sender, receiver))
                .map(move |receiver| ((sender, from), (receiver, to)))
        })
}

/// What the relations are drawn from.
struct Relating<'a> {
    listed: Vec<&'a Member>,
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
        let scope = joined(&[root, "/node/", &member.node]);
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
                let names: usize = placed.iter().map(|one| one.len()).sum();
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
            for (at, one) in placed.iter().enumerate() {
                said.push_str(if at == 0 { "" } else { ", " });
                said.push_str(one);
            }
        }
        Self { held, placed: said }
    }
}

impl<'a> Relating<'a> {
    /// The hand-over from `from` to `to`, through Xmip Storage: written
    /// into `primary`, the configured primary, what is placed on each end's
    /// stages, and which standby is asked if the primary is gone — the
    /// relation to Storage kept as the line's words, never as a line of its
    /// own.
    fn hand_over(&self, (from, to): (&Member, &Member), primary: &Member) -> TopologyLink {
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
        let said = joined(&[
            &from.node,
            " ",
            relation.name(),
            " ",
            &to.node,
            " through ",
            XMIP_STORAGE,
            ", written into ",
            &primary.node,
            placed(from),
            placed(to),
            &asked,
        ]);
        let over = (Pattern::PublishConsume, XMIP_STORAGE);
        self.link((from, to), relation, over, said)
    }

    /// What the configured primary copies to `standby`.
    fn copies(&self, primary: &Member, standby: &Member) -> TopologyLink {
        let relation = Relation::CopiesTo;
        let said = joined(&[&primary.node, " ", relation.name(), " ", &standby.node]);
        let over = (Pattern::Streaming, XMIP_STORAGE);
        self.link((primary, standby), relation, over, said)
    }

    /// A relation over the operate listener from `member` to `other`.
    fn operate(&self, member: &Member, other: &Member, relation: Relation) -> TopologyLink {
        let said = joined(&[&member.node, " ", relation.name(), " ", &other.node]);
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
                joined(&[&said, "; ", &record.scope, ": ", &record.evidence]),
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

#[cfg(test)]
mod tests;

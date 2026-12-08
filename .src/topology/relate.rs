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

mod along;
mod link;
mod riding;

pub use along::{handed, handed_over};
pub use riding::carried;

use node::{Capability, NodeRole, Stage};

use self::link::Relating;
use super::{Relation, TopologyLink};
use crate::snapshot::{Beneath, Snapshot};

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

    /// Whether its roles serve every stage, a Message's whole Journey kept
    /// in its one process (`node::NodeRole::serve_every_stage`).
    #[must_use]
    pub fn serves_every_stage(&self) -> bool {
        NodeRole::serve_every_stage(&self.roles)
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
    let relating = Relating::new(root, members, listed, &beneath);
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

#[cfg(test)]
mod tests;

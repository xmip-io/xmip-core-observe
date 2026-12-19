//! Cluster members drawn through a shared health index.

use node::scope::NODE;

use super::{Beneath, Member, Snapshot, TopologyNode, cluster, node, stages};

/// The cluster at `root` and every member, each saying the roles it
/// declares and its place in `[storage] nodes` as its caller knows them —
/// the roll from the cluster's file, a running node from itself — and
/// followed by its stages and their endpoints, in the order given. The
/// snapshot's records are ordered once, each member's searched once, and
/// every scope of a member asked of its own run of them ([`Beneath`]); each
/// text is written once, into the drawn thing that keeps it.
#[must_use]
pub fn members(snapshot: &Snapshot, root: &str, members: &[Member]) -> Vec<TopologyNode> {
    members_from(&Beneath::of(snapshot), root, members)
}

/// Draw members using the health index already built for this assembly.
#[must_use]
pub fn members_from(beneath: &Beneath<'_>, root: &str, members: &[Member]) -> Vec<TopologyNode> {
    let mut drawn = Vec::with_capacity(1 + members.len());
    drawn.push(cluster(beneath, root));
    for member in members {
        let scope = [root, "/", NODE, "/", member.node.as_str()].concat();
        let own = beneath.within(&scope);
        let at = drawn.len();
        stages(&own, &member.node, &scope, &mut drawn);
        // The node before its stages, its scope moved into it.
        let node = TopologyNode {
            roles: member.words(),
            place: member.storage_place,
            ..node(&own, &member.node, scope)
        };
        drawn.insert(at, node);
    }
    drawn
}

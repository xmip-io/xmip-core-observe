//! Lease exchanges are neither replication nor Message journeys.
use super::Member;
use crate::Health;
use crate::topology::{Origin, Pattern, Relation, TopologyLink, draw::node_id, link_id};
use node::NodeRole;

pub(crate) const PROTOCOL: &str = "Xmip Witness";

/// One stable link shared by the configured map and the witness measurement.
#[must_use]
pub fn arbitration(store: &str, witness: &str) -> TopologyLink {
    let from = node_id(store);
    let to = node_id(witness);
    let relation = Relation::Traffic;
    TopologyLink {
        id: link_id(&from, &to, relation),
        from,
        to,
        pattern: Pattern::RequestResponse,
        origin: Origin::Configured,
        protocol: PROTOCOL.into(),
        relation,
        state: Health::Fine,
        volume: 0,
        rate: 0.0,
        latency_ms: 0.0,
        progress: 0.0,
        attempts: 0,
        evidence: format!("{store} requests and renews writer ownership at {witness}"),
        traffic: crate::topology::traffic::Traffic::default(),
        over: Vec::new(),
    }
}

/// Draw only the configured grant endpoint and the nodes listed for this set.
#[must_use]
pub fn witness_links(members: &[Member], host: Option<&str>) -> Vec<TopologyLink> {
    let Some(witness) = members
        .iter()
        .find(|member| member.declares(NodeRole::Witness) && Some(member.node.as_str()) == host)
    else {
        return Vec::new();
    };
    members
        .iter()
        .filter(|member| {
            member.storage_place.is_some()
                && member.declares(NodeRole::Storage)
                && member.node != witness.node
        })
        .map(|store| arbitration(&store.node, &witness.node))
        .collect()
}

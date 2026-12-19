//! Storage diagnostics beside configured hand-overs. Storage IO never supplies
//! a message route's Journey count or rate (ADR-0052, amendment 2026-12-16).

use std::collections::BTreeMap;

use node::NodeRole;

use crate::topology::draw::label;
use crate::topology::{NodeKind, Origin, Relation, Topology, TopologyLink};

/// Which side of a hand-over a measurement is at: what its sender wrote
/// into Storage, or what its receiver took on from it.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Side {
    Wrote,
    Took,
}

/// Each storage measurement's words at one node on one side.
#[derive(Default)]
struct Measured {
    said: String,
}

/// Carry storage diagnostics on the configured hand-overs at each node, keeping
/// their measured Journey counts unchanged, including zero on idle routes.
/// Physical storage access stays on the map independently of message routes.
pub fn carried(topology: &mut Topology) {
    super::primary::access(topology);
    let storing: Vec<&str> = topology
        .nodes
        .iter()
        .filter(|node| node.kind == NodeKind::Node)
        .filter(|node| node.declared().contains(&NodeRole::Storage))
        .map(|node| node.id.as_str())
        .collect();
    if storing.is_empty() {
        return;
    }
    let stores = |id: &str| storing.contains(&id);
    let hand_over = |link: &TopologyLink| {
        link.relation == Relation::HandsWorkTo && !stores(&link.from) && !stores(&link.to)
    };
    let measured = |link: &TopologyLink| match link.relation {
        _ if link.origin == Origin::Configured => None,
        Relation::WritesInto if stores(&link.to) => Some((Side::Wrote, link.from.clone())),
        Relation::HandsWorkTo if stores(&link.from) => Some((Side::Took, link.to.clone())),
        _ => None,
    };
    let mut at: BTreeMap<(Side, String), Measured> = BTreeMap::new();
    for link in &topology.links {
        if let Some(side) = measured(link) {
            let node = label(&side.1).to_string();
            let one = at.entry(side).or_default();
            for part in ["; ", node.as_str(), ": ", link.evidence.as_str()] {
                one.said.push_str(part);
            }
        }
    }
    if at.is_empty() {
        return;
    }
    for link in topology.links.iter_mut().filter(|link| hand_over(link)) {
        let (from, to) = (
            (Side::Wrote, link.from.clone()),
            (Side::Took, link.to.clone()),
        );
        for side in [&from, &to] {
            if let Some(one) = at.get(side) {
                link.evidence.push_str(&one.said);
            }
        }
    }
    // Keep storage access visible: the configuration owns these links,
    // independently of whether a hand-over also carries the measurement.
}

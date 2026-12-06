//! What a Storage node measured, carried on the hand-overs it passes
//! between. A Storage node draws what each node wrote into it, *writes
//! into*, and took on from it, *hands work to* (the runtime's
//! `running/publication/drawn.rs`); the cluster's map draws no line into
//! Storage, so each measurement moves onto the hand-over at its node, where
//! its pulses ride from stage to stage (the owner, 2026-12-05: *The major
//! messaging takes place from external TXs handled by Xmip going to
//! external RXs*; ADR-0052, amendment 2026-12-05).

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

/// What was measured at one node on one side, over every Storage node:
/// the volume and rate summed, and each measurement's words.
#[derive(Default)]
struct Measured {
    volume: u64,
    rate: f64,
    said: String,
}

/// Each measurement between a node and a Storage node in `topology`
/// carried on the hand-overs at that node: a hand-over line carries what
/// its receiving end took on where no other hand-over reaches that end, else
/// what its sending end wrote where it hands to no other — what was
/// measured, never apportioned between lines — and says each measurement at
/// its two ends in its words. A measurement at a node a hand-over reaches is
/// then taken off the map; one at a node none reaches — a member serving
/// every stage, a cluster with nothing to hand over — stays drawn as it was
/// measured. Asked once a drawing's nodes are merged, before its window
/// states what moved (`window::Window::state`), so the pulses ride the
/// hand-overs at the measured rate.
pub fn carried(topology: &mut Topology) {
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
    let mut reached: BTreeMap<(Side, String), usize> = BTreeMap::new();
    let mut at: BTreeMap<(Side, String), Measured> = BTreeMap::new();
    for link in &topology.links {
        if hand_over(link) {
            *reached.entry((Side::Wrote, link.from.clone())).or_default() += 1;
            *reached.entry((Side::Took, link.to.clone())).or_default() += 1;
        } else if let Some(side) = measured(link) {
            let node = label(&side.1).to_string();
            let one = at.entry(side).or_default();
            one.volume = one.volume.saturating_add(link.volume);
            one.rate += link.rate;
            for part in ["; ", node.as_str(), ": ", link.evidence.as_str()] {
                one.said.push_str(part);
            }
        }
    }
    if reached.is_empty() || at.is_empty() {
        return;
    }
    let alone = |side: Side, id: &str| reached.get(&(side, id.to_string())) == Some(&1);
    for link in topology.links.iter_mut().filter(|link| hand_over(link)) {
        let (from, to) = (
            (Side::Wrote, link.from.clone()),
            (Side::Took, link.to.clone()),
        );
        let carries = if alone(Side::Took, &link.to) && at.contains_key(&to) {
            at.get(&to)
        } else if alone(Side::Wrote, &link.from) {
            at.get(&from)
        } else {
            None
        };
        if let Some(carried) = carries {
            link.volume = carried.volume;
            link.rate = carried.rate;
            link.origin = link.origin.joined(Origin::Observed);
        }
        for side in [&from, &to] {
            if let Some(one) = at.get(side) {
                link.evidence.push_str(&one.said);
            }
        }
    }
    topology
        .links
        .retain(|link| measured(link).is_none_or(|side| !reached.contains_key(&side)));
}

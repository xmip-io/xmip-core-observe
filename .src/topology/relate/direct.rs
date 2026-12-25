//! Conditional paths declared by published Subscriptions and their bound nodes.
//! A Work Process is optional. No filter is guessed or evaluated here.

use std::collections::BTreeMap;
use std::fmt::Write;

use node::Stage;

use super::Member;
use super::link::Relating;
use crate::snapshot::Snapshot;
use crate::topology::{Origin, TopologyLink};

pub(super) fn append(
    root: &str,
    members: &[Member],
    snapshot: &Snapshot,
    relating: &Relating<'_>,
    links: &mut Vec<TopologyLink>,
) {
    let Some(primary) = relating.listed.first() else {
        return;
    };
    let publishing: BTreeMap<String, &Member> = members
        .iter()
        .filter(|member| member.serves(Stage::Receive) || member.serves(Stage::Process))
        .map(|member| (format!("{root}/node/{}", member.node), member))
        .collect();
    let mut paths: BTreeMap<(String, String), TopologyLink> = BTreeMap::new();
    for subscription in snapshot.subscriptions() {
        let Some(from) = publishing.get(&subscription.node) else {
            continue;
        };
        let Some(nodes) = &subscription.destination_nodes else {
            continue;
        };
        let destinations: BTreeMap<&str, &Member> = members
            .iter()
            .filter(|member| nodes.contains(&member.node))
            .map(|member| (member.node.as_str(), member))
            .collect();
        let attributed = nodes.len() == 1;
        for to in destinations.values() {
            if from.node == to.node {
                continue;
            }
            let path = paths
                .entry((from.node.clone(), to.node.clone()))
                .or_insert_with(|| {
                    let mut link = relating.hand_over((from, to), primary);
                    link.traffic.journeys = true;
                    link.traffic.payload_bytes = Some(0);
                    link
                });
            // A uniquely placed destination attributes each pickup to this link.
            // A group spanning nodes cannot be divided without recipient evidence.
            path.traffic.journeys &= attributed;
            if attributed {
                path.traffic.payload_bytes =
                    match (path.traffic.payload_bytes, subscription.payload_bytes) {
                        (Some(before), Some(bytes)) => Some(before.saturating_add(bytes)),
                        _ => None,
                    };
            } else {
                path.traffic.payload_bytes = None;
            }
            let kind = if subscription.send_ports.is_empty() {
                "configured Work Process route"
            } else {
                "direct routing, no Work Process required"
            };
            #[expect(
                clippy::let_underscore_must_use,
                reason = "writing into a String cannot fail"
            )]
            let _ = write!(
                path.evidence,
                "; {kind}: {} / {} to {}, if {}",
                subscription.application,
                subscription.name,
                subscription.destination,
                subscription.filter
            );
            if attributed && subscription.picked_up > 0 {
                path.volume = path.volume.saturating_add(subscription.picked_up);
                path.origin = Origin::Both;
                #[expect(
                    clippy::let_underscore_must_use,
                    reason = "writing into a String cannot fail"
                )]
                let _ = write!(
                    path.evidence,
                    "; {} picked up {} Messages for this destination",
                    subscription.name, subscription.picked_up
                );
            }
        }
    }
    for (_, path) in paths {
        if let Some(existing) = links.iter_mut().find(|one| one.id == path.id) {
            existing.evidence.push_str(&path.evidence);
            existing.volume = path.volume;
            existing.origin = path.origin;
            existing.traffic = path.traffic;
        } else {
            links.push(path);
        }
    }
}

/// The consumer knows which publisher handed it work even when a group
/// spans nodes. Update configured routes only. Storage IO is independent.
pub(in crate::topology) fn accepted(
    topology: &mut crate::topology::Topology,
    receivers: &BTreeMap<&str, &crate::topology::Handovers>,
) {
    use crate::topology::{NodeKind, Relation, draw};
    let stores: std::collections::BTreeSet<_> = topology
        .nodes
        .iter()
        .filter(|node| {
            node.kind == NodeKind::Node && node.declared().contains(&node::NodeRole::Storage)
        })
        .map(|node| node.id.as_str())
        .collect();
    for link in &mut topology.links {
        if link.relation != Relation::HandsWorkTo
            || link.origin == Origin::Observed
            || stores.contains(link.from.as_str())
        {
            continue;
        }
        let Some(counts) = receivers.get(draw::label(&link.to)) else {
            continue;
        };
        let (volume, bytes) = counts
            .get(draw::label(&link.from))
            .copied()
            .unwrap_or_default();
        link.volume = volume;
        link.traffic.journeys = true;
        link.traffic.payload_bytes = Some(bytes);
        link.origin = if volume == 0 {
            Origin::Configured
        } else {
            Origin::Both
        };
    }
}

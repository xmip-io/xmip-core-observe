//! What a node that does not answer is drawn as: what it last drew of
//! itself, still (ADR-0052, amendment 2026-12-26). Until then its stages, its
//! Parties' lines and any Party it alone faced left the map with it, and the
//! Parties beside it moved each time it stopped and started, for a Party
//! stands beside what its lines reach ([`super::layout`]).

use std::collections::HashSet;

use super::{NodeKind, Origin, Topology, TopologyLink, TopologyNode, draw};
use crate::health::Health;

impl Topology {
    /// This drawing, the last the node `name` drew of itself, as it stands
    /// while the node answers nothing: what is beneath it, the Parties it
    /// faces and the lines between them, each configured and none observed,
    /// moving nothing, and in the mood `health` its reader found it in, said
    /// as `evidence`. A line keeps the volume last counted over it, so no
    /// rate rises when the node answers again. What it measured of other
    /// nodes is theirs to say, and left out.
    #[must_use]
    pub fn silent(&self, name: &str, (health, evidence): (Health, &str)) -> Self {
        let node = draw::node_id(name);
        let parties: HashSet<&str> = self
            .nodes
            .iter()
            .filter(|one| one.kind == NodeKind::Party)
            .map(|one| one.id.as_str())
            .collect();
        let own = |id: &str| draw::owns(name, id);
        let links: Vec<TopologyLink> = self
            .links
            .iter()
            .filter(|one| one.origin != Origin::Observed)
            .filter(|one| own(&one.from) || own(&one.to))
            .filter(|one| {
                [&one.from, &one.to]
                    .into_iter()
                    .all(|end| own(end) || parties.contains(end.as_str()))
            })
            .map(|one| TopologyLink {
                origin: Origin::Configured,
                state: health,
                rate: 0.0,
                evidence: evidence.to_string(),
                ..one.clone()
            })
            .collect();
        let faced: HashSet<&str> = links
            .iter()
            .flat_map(|one| [one.from.as_str(), one.to.as_str()])
            .collect();
        let nodes = self
            .nodes
            .iter()
            .filter(|one| one.id != node)
            .filter(|one| {
                own(&one.id) || (one.kind == NodeKind::Party && faced.contains(one.id.as_str()))
            })
            .map(|one| TopologyNode {
                origin: Origin::Configured,
                state: if one.kind == NodeKind::Endpoint {
                    health
                } else {
                    health.rolled()
                },
                load: 0.0,
                activity: 0.0,
                evidence: evidence.to_string(),
                ..one.clone()
            })
            .collect();
        Self {
            source: self.source.clone(),
            observed_unix_nanos: self.observed_unix_nanos,
            nodes,
            links,
            handovers: None,
        }
    }
}

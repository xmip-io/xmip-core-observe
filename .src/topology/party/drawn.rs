//! What the Parties of one topology are drawn from, found once: the nodes
//! whose stages face outside with the endpoints each holds, the snapshot's
//! records and counts by scope, and what is drawn of it. A Party asks for
//! the nodes holding its own endpoints, never of every drawn node.

use std::collections::{BTreeMap, BTreeSet};

use super::Side;
use crate::snapshot::{Beneath, Measures, Snapshot};
use crate::topology::draw::node_id;
use crate::topology::{NodeKind, Topology, TopologyLink, TopologyNode};

/// One node's stage that faces outside on a side, and its endpoints.
pub(super) struct Faced<'a> {
    /// The node's name.
    pub(super) name: &'a str,
    /// The stage's id on the topology.
    pub(super) id: String,
    /// Every endpoint the stage holds, in the order drawn.
    pub(super) endpoints: Vec<&'a TopologyNode>,
}

/// Every stage that faces outside on one side, in the order of its nodes.
#[derive(Default)]
pub(super) struct Facers<'a> {
    stages: Vec<Faced<'a>>,
    /// The places of the stages holding an endpoint of each label.
    by_label: BTreeMap<&'a str, Vec<usize>>,
    /// The places of the stages holding none.
    empty: Vec<usize>,
}

impl<'a> Facers<'a> {
    /// The stages holding an endpoint labeled as one of `over`, and those
    /// holding none yet; every one where `over` is `None`.
    pub(super) fn holding(
        &self,
        over: Option<&BTreeSet<&str>>,
    ) -> impl Iterator<Item = &Faced<'a>> {
        let places: BTreeSet<usize> = over.map_or_else(
            || (0..self.stages.len()).collect(),
            |over| {
                let labeled = over.iter().filter_map(|label| self.by_label.get(label));
                labeled.flatten().chain(&self.empty).copied().collect()
            },
        );
        places.into_iter().filter_map(|at| self.stages.get(at))
    }
}

/// What every Party of one topology is drawn from.
pub(super) struct Drawn<'a> {
    pub(super) root: &'a str,
    pub(super) beneath: Beneath<'a>,
    pub(super) measures: Measures<'a>,
    /// The id of everything drawn already.
    ids: BTreeSet<&'a str>,
    sending: Facers<'a>,
    receiving: Facers<'a>,
}

impl<'a> Drawn<'a> {
    /// What faces outside of the nodes `names`, their stages and endpoints
    /// among `nodes`, with what `snapshot` holds of the cluster at `root`.
    pub(super) fn of(
        snapshot: &'a Snapshot,
        root: &'a str,
        names: &[&'a str],
        nodes: &'a [TopologyNode],
    ) -> Self {
        let mut endpoints: BTreeMap<&str, Vec<&TopologyNode>> = BTreeMap::new();
        for node in nodes.iter().filter(|node| node.kind == NodeKind::Endpoint) {
            endpoints.entry(&node.parent).or_default().push(node);
        }
        let ids: BTreeSet<&str> = nodes.iter().map(|node| node.id.as_str()).collect();
        let facers = |side: Side| {
            let mut facers = Facers::default();
            for name in names {
                let id = format!("{}/{}", node_id(name), side.stage().name());
                if !ids.contains(id.as_str()) {
                    continue;
                }
                let at = facers.stages.len();
                let held = endpoints.get(id.as_str()).cloned().unwrap_or_default();
                if held.is_empty() {
                    facers.empty.push(at);
                }
                for endpoint in &held {
                    facers.by_label.entry(&endpoint.label).or_default().push(at);
                }
                facers.stages.push(Faced {
                    name,
                    id,
                    endpoints: held,
                });
            }
            facers
        };
        Self {
            root,
            beneath: Beneath::of(snapshot),
            measures: Measures::of(snapshot),
            sending: facers(Side::Sending),
            receiving: facers(Side::Receiving),
            ids,
        }
    }

    /// The stages that face outside on `side`.
    pub(super) const fn side(&self, side: Side) -> &Facers<'a> {
        match side {
            Side::Sending => &self.sending,
            Side::Receiving => &self.receiving,
        }
    }

    /// Whether `id` is drawn already.
    pub(super) fn draws(&self, id: &str) -> bool {
        self.ids.contains(id)
    }
}

/// The boxes and the links drawn so far, for the topology they are read from.
#[derive(Default)]
pub(super) struct Added {
    /// The id of each box among `nodes`.
    pub(super) boxes: BTreeSet<String>,
    pub(super) nodes: Vec<TopologyNode>,
    pub(super) links: Vec<TopologyLink>,
}

impl Added {
    /// Add them to `topology`, in the order drawn.
    pub(super) fn onto(self, topology: &mut Topology) {
        topology.nodes.extend(self.nodes);
        topology.links.extend(self.links);
    }
}

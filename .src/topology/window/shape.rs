//! The stable identities and measurement positions of one topology drawing.

use super::FIGURES;
use crate::topology::{NodeKind, Topology, draw};
use node::Scope;
use std::collections::HashMap;
/// A drawing as a window reads it: each link by its id and its ends, and
/// each drawn thing by its id, its kind and its scope, in the drawing's
/// order. Its figures are each link's volume, in that order, then what was
/// counted beneath each thing, one figure per stage and count kind.
#[derive(Clone, Debug, Default)]
pub(super) struct Shape {
    pub(super) links: Vec<[String; 3]>,
    traffic: Vec<[u8; 2]>,
    pub(super) things: Vec<(String, NodeKind, String)>,
    /// Each link's ends, as the places of the things they are drawn at.
    pub(super) ends: Vec<[Option<usize>; 2]>,
}

/// One figure of a [`Shape`], by what it is of: a link, or a kind counted
/// beneath a thing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Figure<'s> {
    Link(&'s str, usize, u8),
    Thing(&'s str, usize),
}

fn units(link: &crate::topology::TopologyLink) -> [u8; 2] {
    let count = u8::from(link.traffic.journeys) | (u8::from(link.traffic.streams) << 1);
    [count, u8::from(link.traffic.payload_bytes.is_some())]
}

impl Shape {
    pub(super) fn of(topology: &Topology) -> Self {
        let places: HashMap<&str, usize> = topology
            .nodes
            .iter()
            .enumerate()
            .map(|(place, node)| (node.id.as_str(), place))
            .collect();
        let at = |end: &str| places.get(end).copied();
        Self {
            traffic: topology
                .links
                .iter()
                .map(units)
                .collect(),
            links: topology
                .links
                .iter()
                .map(|link| [link.id.clone(), link.from.clone(), link.to.clone()])
                .collect(),
            things: topology
                .nodes
                .iter()
                .map(|node| (node.id.clone(), node.kind, node.scope.clone()))
                .collect(),
            ends: topology
                .links
                .iter()
                .map(|link| [at(&link.from), at(&link.to)])
                .collect(),
        }
    }

    /// Whether `topology` is drawn in this shape.
    pub(super) fn is(&self, topology: &Topology) -> bool {
        self.links.len() == topology.links.len()
            && self
                .traffic
                .iter()
                .zip(&topology.links)
                .all(|(known, link)| {
                    *known == units(link)
                })
            && self.things.len() == topology.nodes.len()
            && self
                .links
                .iter()
                .zip(&topology.links)
                .all(|([id, from, to], link)| {
                    *id == link.id && *from == link.from && *to == link.to
                })
            && self
                .things
                .iter()
                .zip(&topology.nodes)
                .all(|((id, kind, scope), node)| {
                    *id == node.id && *kind == node.kind && *scope == node.scope
                })
    }

    /// Every figure, in the order a reading holds them.
    pub(super) fn figures(&self) -> impl Iterator<Item = Figure<'_>> {
        let links = self
            .links
            .iter()
            .zip(&self.traffic)
            .flat_map(|([id, _, _], known)| {
                (0..2).map(move |kind| Figure::Link(id, kind, known[kind]))
            });
        let things = self
            .things
            .iter()
            .flat_map(|(id, _, _)| (0..FIGURES).map(move |kind| Figure::Thing(id, kind)));
        links.chain(things)
    }

    /// Where the thing at `place` is measured: at and beneath its scope, the
    /// cluster's beneath its nodes, and a stage's beneath each kind on it
    /// where it begins (`Stage::begins`; ADR-0027, amendment 2026-12-09).
    pub(super) fn measured(&self, place: usize) -> Vec<String> {
        let (_, kind, scope) = &self.things[place];
        match (kind, Scope::new(scope).stage(), scope.rsplit_once('/')) {
            (NodeKind::Cluster, _, _) => vec![draw::node_rollup(scope)],
            (NodeKind::Stage, Some(stage), Some((node, _))) => stage.begins(node),
            _ => vec![scope.clone()],
        }
    }
}

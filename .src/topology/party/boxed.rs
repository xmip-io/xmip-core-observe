//! The Party's box on the map: one per side, Fine or Holding over the worst
//! leaf of every stage it faces (ADR-0041; ADR-0052, amendment 2026-09-29).

use super::{Drawing, Facing, Side};
use crate::topology::draw::{CLUSTER, drawn};
use crate::topology::{NodeKind, Origin, TopologyNode};

impl Drawing<'_> {
    /// The Party's box on this side: Fine or Holding over the worst leaf of
    /// every stage it faces (ADR-0041), and what that leaf said.
    pub(super) fn party(&self, facing: &[(&str, Facing)]) -> TopologyNode {
        let worse = facing
            .iter()
            .filter_map(|(name, facing)| {
                facing
                    .worst
                    .as_ref()
                    .map(|(endpoint, record)| (*name, endpoint, record))
            })
            .min_by(|(_, _, a), (_, _, b)| a.standing().cmp(&b.standing()));
        let scope = self.scope.clone();
        let (state, said) = drawn(worse.map(|(_, _, record)| record), &scope);
        let names: Vec<&str> = facing.iter().map(|(name, _)| *name).collect();
        let verb = match self.side {
            Side::Sending => "sends into",
            Side::Receiving => "is delivered to by",
        };
        let evidence = worse.map_or_else(
            || format!("{verb} {}; no transport reported yet", names.join(", ")),
            |(name, endpoint, _)| {
                format!(
                    "{verb} {}; worst at {name} over {endpoint}: {said}",
                    names.join(", ")
                )
            },
        );
        TopologyNode {
            id: self.id.clone(),
            parent: CLUSTER.to_string(),
            label: self.party.clone(),
            kind: NodeKind::Party,
            scope,
            state,
            origin: if worse.is_some() {
                Origin::Both
            } else {
                Origin::Configured
            },
            load: 0.0,
            activity: 0.0,
            evidence,
            roles: String::new(),
            place: None,
            standing: None,
        }
    }
}

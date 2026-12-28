//! Named external machines and the Parties they serve, carried by a
//! Location's binding, before the Parties facing otherwise unnamed endpoints.

use std::collections::{BTreeMap, BTreeSet};

use super::{Added, Drawing, Drawn, EndpointNames, Side};
use crate::Snapshot;
use crate::topology::{Topology, draw::node_id};
use node::Stage;

/// A Location's external machine. Its label may name associated Parties on
/// a second line; its identity is always the machine's configured name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct External {
    pub stage: Stage,
    pub endpoint: String,
    pub name: String,
    pub label: String,
}

/// Draw the Parties facing a node where no external machine is named.
pub fn facing(
    snapshot: &Snapshot,
    root: &str,
    names: &[&str],
    endpoints: (&EndpointNames, &EndpointNames),
    topology: &mut Topology,
) {
    facing_with(snapshot, root, names, endpoints, &[], topology);
}

/// Draw configured external machines on both sides, over their own
/// endpoints only. The remaining endpoints retain named or numbered Parties.
pub fn facing_with(
    snapshot: &Snapshot,
    root: &str,
    names: &[&str],
    (transports, delivered): (&EndpointNames, &EndpointNames),
    external: &[External],
    topology: &mut Topology,
) {
    let from = Drawn::of(snapshot, root, names, &topology.nodes);
    let (mut added, none) = (Added::default(), BTreeSet::new());
    let mut chosen: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (location, transport) in transports {
        chosen.entry(location).or_default().push(transport);
    }
    for side in [Side::Sending, Side::Receiving] {
        let peers = external.iter().filter(|peer| peer.stage == side.stage());
        let mut groups = Groups::default();
        for peer in peers {
            groups.add((&peer.name, &peer.label), &peer.endpoint);
        }
        if side == Side::Receiving {
            let machines = groups.taken();
            for (endpoint, party) in delivered {
                if !machines.contains(endpoint.as_str()) {
                    groups.add((party, party), endpoint);
                }
            }
        }
        let taken = groups.taken();
        for (name, label, over) in groups.held {
            Drawing {
                from: &from,
                id: format!("party/{}/{name}", side.word()),
                scope: format!("{root}/party/{name}"),
                party: label.to_string(),
                side,
                over: Some(over.into_iter().collect()),
                except: &none,
                locations: true,
                transports: &chosen,
            }
            .side(&mut added);
        }
        let mut number = 1;
        for one in from.side(side).holding(None) {
            let id = format!("party/{}/{}", side.word(), node_id(one.name));
            let drawing = Drawing {
                from: &from,
                scope: format!("{root}/{id}"),
                id,
                party: format!("{} {number}", side.numbered()),
                side,
                over: None,
                except: &taken,
                locations: true,
                transports: &chosen,
            };
            if drawing.at(&mut added, std::iter::once(one)) {
                number += 1;
            }
        }
    }
    added.onto(topology);
}

/// The Parties named on one side, in the order each is first named: its
/// name, its label and the endpoints it is reached over.
#[derive(Default)]
struct Groups<'a> {
    held: Vec<(&'a str, &'a str, Vec<&'a str>)>,
    /// Where each name is held.
    places: BTreeMap<&'a str, usize>,
}

impl<'a> Groups<'a> {
    /// `endpoint` reached by the Party `name`, labeled `label` where it is
    /// first named here.
    fn add(&mut self, (name, label): (&'a str, &'a str), endpoint: &'a str) {
        let next = self.held.len();
        let place = *self.places.entry(name).or_insert(next);
        if place == next {
            self.held.push((name, label, Vec::new()));
        }
        self.held[place].2.push(endpoint);
    }

    /// Every endpoint one of them is reached over.
    fn taken(&self) -> BTreeSet<&'a str> {
        let over = self.held.iter().flat_map(|(_, _, over)| over);
        over.copied().collect()
    }
}

//! Named external machines and the Parties they serve, carried by a
//! Location's binding, before the Parties facing otherwise unnamed endpoints.

use super::{Drawing, EndpointNames, Side};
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
    for side in [Side::Sending, Side::Receiving] {
        let mut groups: Vec<(&str, &str, Vec<String>)> = Vec::new();
        for peer in external.iter().filter(|peer| peer.stage == side.stage()) {
            match groups.iter_mut().find(|(name, _, _)| *name == peer.name) {
                Some((_, _, over)) => over.push(peer.endpoint.clone()),
                None => groups.push((&peer.name, &peer.label, vec![peer.endpoint.clone()])),
            }
        }
        if side == Side::Receiving {
            for (endpoint, party) in delivered {
                if external
                    .iter()
                    .any(|peer| peer.stage == Stage::Send && peer.endpoint == *endpoint)
                {
                    continue;
                }
                match groups.iter_mut().find(|(name, _, _)| *name == party) {
                    Some((_, _, over)) => over.push(endpoint.clone()),
                    None => groups.push((party, party, vec![endpoint.clone()])),
                }
            }
        }
        for (name, label, over) in &groups {
            Drawing {
                snapshot,
                root,
                id: format!("party/{}/{name}", side.word()),
                scope: format!("{root}/party/{name}"),
                party: (*label).to_string(),
                side,
                over: Some(over),
                except: &[],
                locations: true,
                transports,
            }
            .side(topology, names);
        }
        let taken: Vec<String> = groups.into_iter().flat_map(|(_, _, over)| over).collect();
        let mut number = 1;
        for name in names {
            let id = format!("party/{}/{}", side.word(), node_id(name));
            let drawing = Drawing {
                snapshot,
                root,
                scope: format!("{root}/{id}"),
                id,
                party: format!("{} {number}", side.numbered()),
                side,
                over: None,
                except: &taken,
                locations: true,
                transports,
            };
            if drawing.side(topology, &[name]) {
                number += 1;
            }
        }
    }
}

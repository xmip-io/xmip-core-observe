//! The Parties outside a cluster's nodes and the links to them (ADR-0019;
//! ADR-0052, amendment 2026-09-29). The owner, 2026-09-29: *Something is
//! sending streams to a Xmip Node. A Xmip Node sends streams to somethings.*
//! A link carries what its stage counted over the Party's transports
//! (`Counted::at`) and the worst leaf of the Party's endpoints beneath the
//! stage, and says which endpoint that was.
//!
//! Which Parties there are is the publisher's to say. Where its
//! configuration names them ([`Party`], [`draw`]) — the System Tests'
//! `[[parties]]`, each on its share of the transports (ADR-0028, amendment
//! 2026-10-13) — each is drawn once for every side it is on, linked to each
//! stage it faces. Configured and running nodes draw the external machine,
//! the declared source or the destination Party for the relevant endpoints
//! ([`facing_with`], ADR-0052). Where no name is known, one Party is drawn per
//! node facing outside, on each side, over those endpoints: [`TX_PARTY`]
//! 1, 2, …, each sending into one node serving receive, and [`RX_PARTY`]
//! 1, 2, …, each delivered to by one node serving send, numbered per side
//! in the order the nodes stand on the map (`layout::place_order`), never
//! by a name (the owner, 2026-11-12; the labels his, 2026-11-13; ADR-0052,
//! amendment 2026-11-13). Drawn here once for both.

mod boxed;
mod drawn;
mod facing;
pub use facing::{External, facing, facing_with};
mod measured;
mod over;

use std::collections::{BTreeMap, BTreeSet};

use node::Stage;

use super::draw::mood;
use super::{Relation, link_id};
use crate::snapshot::{HealthRecord, Snapshot};
use crate::topology::{Origin, Pattern, Topology, TopologyLink, TopologyNode};
use drawn::{Added, Drawn, Faced};

/// What a Party sending into one node is labelled, numbered after it.
pub const TX_PARTY: &str = "TX-Party";

/// What a Party one node delivers to is labelled, numbered after it.
pub const RX_PARTY: &str = "RX-Party";

/// A Party to draw, and the endpoints — by the label each is drawn with —
/// it is reached over on each side. `None` on a side is every endpoint a
/// stage holds; an empty list is not on that side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Party<'a> {
    pub name: &'a str,
    /// What it sends into the receive stages over.
    pub sends: Option<&'a [String]>,
    /// What the send stages deliver to it over.
    pub receives: Option<&'a [String]>,
}

/// Which side of the cluster a Party is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    /// It sends into the cluster's receive stages.
    Sending,
    /// The cluster's send stages deliver to it.
    Receiving,
}

impl Side {
    /// The stage of the message path that faces a Party on this side.
    const fn stage(self) -> Stage {
        match self {
            Side::Sending => Stage::Receive,
            Side::Receiving => Stage::Send,
        }
    }

    /// The segment of the Party's id that tells its two boxes apart.
    const fn word(self) -> &'static str {
        match self {
            Side::Sending => "sending",
            Side::Receiving => "receiving",
        }
    }

    /// What a Party facing one node on this side is called.
    const fn numbered(self) -> &'static str {
        match self {
            Side::Sending => TX_PARTY,
            Side::Receiving => RX_PARTY,
        }
    }
}

/// What is drawn: what it is drawn from, the Party — its id and what it is
/// called — and the side.
struct Drawing<'d, 'a> {
    from: &'d Drawn<'a>,
    id: String,
    /// The scope its box is drawn at: a named Party's `<root>/party/<name>`,
    /// one facing a node its id beneath the root.
    scope: String,
    party: String,
    side: Side,
    /// The endpoints it is reached over on this side; `None`, every one.
    over: Option<BTreeSet<&'d str>>,
    /// The endpoints a named Party is reached over, which this one is not.
    except: &'d BTreeSet<&'d str>,
    /// Whether the endpoints are a running node's Locations, each reached
    /// over the transport `transports` names it with, rather than the
    /// transports themselves.
    locations: bool,
    /// Each Location by its name, and the transports its address chose.
    transports: &'d BTreeMap<&'d str, Vec<&'d str>>,
}

/// The Party's endpoints beneath one stage, by label, and the scope each is
/// drawn at, the worst leaf beneath them and the endpoint it is under.
struct Facing<'a> {
    endpoints: Vec<String>,
    scopes: Vec<String>,
    worst: Option<(&'a str, &'a HealthRecord)>,
    /// Whether they are every endpoint the stage holds.
    whole: bool,
}

/// Add each of `parties` on each side any named node's stage faces it,
/// with a link to or from each such stage; nothing on a side no stage
/// faces. Call it once the stages and their endpoints are drawn
/// ([`super::draw::members`]).
pub fn draw(
    snapshot: &Snapshot,
    root: &str,
    names: &[&str],
    parties: &[Party<'_>],
    topology: &mut Topology,
) {
    let from = Drawn::of(snapshot, root, names, &topology.nodes);
    let (except, transports) = (BTreeSet::new(), BTreeMap::new());
    let mut added = Added::default();
    for party in parties {
        for (side, over) in [
            (Side::Sending, party.sends),
            (Side::Receiving, party.receives),
        ] {
            if over.is_some_and(<[String]>::is_empty) {
                continue;
            }
            let drawing = Drawing {
                from: &from,
                id: format!("party/{}/{}", side.word(), party.name),
                scope: format!("{root}/party/{}", party.name),
                party: party.name.to_string(),
                side,
                over: over.map(|over| over.iter().map(String::as_str).collect()),
                except: &except,
                locations: false,
                transports: &transports,
            };
            drawing.side(&mut added);
        }
    }
    added.onto(topology);
}

/// Each endpoint with a name said of it: a Location with the transport it
/// is reached over, or a Send Port with the Party it delivers to.
pub type EndpointNames = [(String, String)];

impl Drawing<'_, '_> {
    /// The Party on this side, linked to each node whose stage faces it.
    fn side(&self, added: &mut Added) {
        let faced = self.from.side(self.side);
        self.at(added, faced.holding(self.over.as_ref()));
    }

    /// The Party linked to each of the nodes `faced` whose stage faces it:
    /// whether any did.
    fn at<'f>(&self, added: &mut Added, faced: impl Iterator<Item = &'f Faced<'f>>) -> bool {
        let mut facing = Vec::new();
        let mut links = Vec::new();
        for one in faced {
            if let Some((stage, link)) = self.link(one) {
                facing.push((one.name, stage));
                links.push(link);
            }
        }
        if links.is_empty() {
            return false;
        }
        // A named Party is one box, however many drawings reach it.
        if !self.from.draws(&self.id) && added.boxes.insert(self.id.clone()) {
            added.nodes.push(self.party(&facing));
        }
        added.links.extend(links);
        true
    }

    /// Whether the Party is reached over the endpoint labeled `label`.
    fn reaches(&self, label: &str) -> bool {
        self.over.as_ref().is_none_or(|over| over.contains(label)) && !self.except.contains(label)
    }

    /// The Party's endpoints the stage `faced` holds, and the worst leaf
    /// beneath them in the snapshot's own order, worst first (ADR-0041: the
    /// worst record, not a rollup).
    /// `None` where the stage holds endpoints and none is the Party's.
    fn facing<'f>(&'f self, faced: &Faced<'f>) -> Option<Facing<'f>> {
        let held = &faced.endpoints;
        let mine: Vec<&TopologyNode> = held
            .iter()
            .copied()
            .filter(|endpoint| self.reaches(&endpoint.label))
            .collect();
        if mine.is_empty() && !held.is_empty() {
            return None;
        }
        let worst = mine
            .iter()
            .filter_map(|endpoint| {
                let worst = self.from.beneath.worst(&endpoint.scope)?;
                Some((endpoint.label.as_str(), worst))
            })
            .min_by(|(_, a), (_, b)| a.standing().cmp(&b.standing()));
        Some(Facing {
            endpoints: mine.iter().map(|endpoint| endpoint.label.clone()).collect(),
            scopes: mine.iter().map(|endpoint| endpoint.scope.clone()).collect(),
            worst,
            whole: mine.len() == held.len(),
        })
    }

    /// The link between the Party and the node's stage `faced`, where that
    /// holds the Party's endpoints or none yet.
    fn link<'f>(&'f self, faced: &Faced<'f>) -> Option<(Facing<'f>, TopologyLink)> {
        let stage = self.side.stage();
        let (name, stage_id) = (faced.name, faced.id.clone());
        let facing = self.facing(faced)?;
        let node = format!("{}/node/{name}", self.from.root);
        let volume = self.volume(&node, stage, &facing);
        let latency_ms = self.latency_ms(&node, &facing);
        let (health, said) = mood(facing.worst.map(|(_, record)| record));
        let party = &self.party;
        let (from, to, ends) = match self.side {
            Side::Sending => (
                self.id.clone(),
                stage_id,
                format!("{party} sends into {name}"),
            ),
            Side::Receiving => (
                stage_id,
                self.id.clone(),
                format!("{name} delivers to {party}"),
            ),
        };
        let link = TopologyLink {
            traffic: self.traffic(&node, &facing),
            id: link_id(&from, &to, Relation::Traffic),
            from,
            to,
            pattern: Pattern::SendReceive,
            // The stage is configured, and the Location accepts or presents
            // the Party; an endpoint reported on is observed.
            origin: if facing.endpoints.is_empty() {
                Origin::Configured
            } else {
                Origin::Both
            },
            relation: Relation::Traffic,
            protocol: self.over_what(&facing),
            state: health,
            volume,
            rate: 0.0,
            latency_ms,
            progress: 0.0,
            attempts: 0,
            evidence: facing.worst.as_ref().map_or_else(
                || format!("{ends}; no transport reported yet"),
                |(endpoint, _)| {
                    let over = self.over_what(&facing);
                    let at = self.at_what(&facing);
                    format!("{ends} over {over}{at}; worst over {endpoint}: {said}")
                },
            ),
            // A running node's Locations, where the Party is reached over
            // some of the stage's and not all, so a Port's from and to says
            // its own Party (`from_to`).
            over: if self.locations && !facing.whole {
                facing.endpoints.clone()
            } else {
                Vec::new()
            },
        };
        Some((facing, link))
    }
}

#[cfg(test)]
mod tests;

//! What a Storage node measured, carried on the hand-overs it passes
//! between (`relate::carried`; ADR-0052, amendment 2026-12-05).

use super::*;
use crate::topology::draw::members as members_drawn;
use crate::topology::relate::carried;
use crate::topology::{Pattern, Topology, XMIP_STORAGE, link_id};

#[test]
fn an_attributed_route_keeps_its_own_count_instead_of_aggregate_storage_writes() {
    let members = cluster(&str::to_string);
    let root = root();
    let mut snapshot = Snapshot::new();
    let receive = alone(&members, Stage::Receive)[0].clone();
    let process = alone(&members, Stage::Process)[0].clone();
    let primary = listed(&members)[0].node.clone();
    configured_route(&mut snapshot, &receive, &process);
    let mut topology = Topology {
        nodes: members_drawn(&snapshot, &root, &members),
        links: relations(&root, &members, &snapshot),
        ..Topology::default()
    };
    for link in &mut topology.links {
        if link.from == format!("node/{receive}") {
            if link.to == format!("node/{primary}") {
                link.volume = 999;
                link.origin = Origin::Both;
            } else if link.to == format!("node/{process}") {
                link.volume = 7;
                link.origin = Origin::Both;
            }
        }
    }
    carried(&mut topology);
    let route = topology
        .links
        .iter()
        .find(|link| link.from == format!("node/{receive}") && link.to == format!("node/{process}"))
        .expect("configured hand-over");
    assert_eq!(route.volume, 7);
}

/// Storage measurements remain visible on their physical links and in route
/// diagnostics. They never supply Journey counts on an idle message route.
#[test]
fn storage_measurements_never_turn_configured_idle_routes_into_journey_traffic() {
    let members = cluster(&|name| name.to_string());
    let root = root();
    let mut snapshot = Snapshot::new();
    for member in &members {
        snapshot.record_health(record(
            format!("{root}/node/{}/capability", member.node),
            Health::Fine,
            &node::Capability::of(&member.roles).evidence(),
        ));
    }
    let primary = listed(&members)[0].node.clone();
    let [receiving, processing, sending] = [Stage::Receive, Stage::Process, Stage::Send]
        .map(|stage| alone(&members, stage)[0].clone());
    let whole = members
        .iter()
        .find(|member| member.serves_every_stage())
        .map(|member| member.node.clone())
        .expect("a node serving every stage");
    for receive in alone(&members, Stage::Receive) {
        configured_route(&mut snapshot, &receive, &processing);
    }
    for send in alone(&members, Stage::Send) {
        configured_route(&mut snapshot, &processing, &send);
    }
    let id = |name: &str| format!("node/{name}");
    let measured = |from: &str, to: &str, relation: Relation, volume: u64| TopologyLink {
        id: link_id(&id(from), &id(to), relation),
        from: id(from),
        to: id(to),
        pattern: Pattern::PublishConsume,
        origin: Origin::Observed,
        relation,
        protocol: XMIP_STORAGE.to_string(),
        state: Health::Fine,
        volume,
        rate: 0.0,
        latency_ms: 0.0,
        progress: 0.0,
        attempts: 0,
        evidence: format!("{volume} measured"),
        traffic: crate::topology::traffic::Traffic::default(),
        over: Vec::new(),
    };
    let mut topology = Topology {
        nodes: members_drawn(&snapshot, &root, &members),
        links: relations(&root, &members, &snapshot),
        ..Topology::default()
    };
    let observed = [
        measured(&receiving, &primary, Relation::WritesInto, 4),
        measured(&primary, &sending, Relation::HandsWorkTo, 3),
        measured(&primary, &processing, Relation::HandsWorkTo, 7),
        measured(&whole, &primary, Relation::WritesInto, 5),
    ];
    for link in &mut topology.links {
        if let Some(measured) = observed.iter().find(|one| one.id == link.id) {
            link.volume = measured.volume;
            link.origin = Origin::Both;
            link.evidence = measured.evidence.clone();
        }
    }
    carried(&mut topology);
    let line = |from: &str, to: &str| {
        topology
            .links
            .iter()
            .find(|link| link.from == id(from) && link.to == id(to))
    };
    let written = line(&receiving, &processing).expect("handed over");
    assert_eq!((written.volume, written.origin), (0, Origin::Configured));
    assert!(
        written
            .evidence
            .contains(&format!("; {receiving}: 4 measured"))
            && written
                .evidence
                .contains(&format!("; {processing}: 7 measured")),
        "{}",
        written.evidence
    );
    let taken = line(&processing, &sending).expect("handed over");
    assert_eq!((taken.volume, taken.origin), (0, Origin::Configured));
    for (from, to) in [
        (&receiving, &primary),
        (&primary, &sending),
        (&primary, &processing),
    ] {
        assert!(line(from, to).is_some(), "{from} to {to} stays visible");
    }
    assert_eq!(
        line(&whole, &primary).map(|link| link.volume),
        Some(5),
        "no hand-over reaches the node serving every stage"
    );
}

//! What a Storage node measured, carried on the hand-overs it passes
//! between (`relate::carried`; ADR-0052, amendment 2026-12-05).

use super::*;
use crate::topology::draw::members as members_drawn;
use crate::topology::relate::carried;
use crate::topology::{Pattern, Topology, XMIP_STORAGE, link_id};

/// What a Storage node measured rides the hand-overs: a receiving node's
/// writes on its one hand-over, a sending node's takes on the one handed
/// to it, each said in the line's words, and the measured lines into
/// Storage taken off the map; the node's serving every stage, which no
/// hand-over reaches, stay as measured (ADR-0052, amendment 2026-12-05).
#[test]
fn what_storage_measured_rides_the_hand_overs_and_no_line_runs_into_it() {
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
        over: Vec::new(),
    };
    let mut topology = Topology {
        nodes: members_drawn(&snapshot, &root, &members),
        links: relations(&root, &members, &snapshot),
        ..Topology::default()
    };
    topology.links.extend([
        measured(&receiving, &primary, Relation::WritesInto, 4),
        measured(&primary, &sending, Relation::HandsWorkTo, 3),
        measured(&primary, &processing, Relation::HandsWorkTo, 7),
        measured(&whole, &primary, Relation::WritesInto, 5),
    ]);
    carried(&mut topology);
    let line = |from: &str, to: &str| {
        topology
            .links
            .iter()
            .find(|link| link.from == id(from) && link.to == id(to))
    };
    let written = line(&receiving, &processing).expect("handed over");
    assert_eq!((written.volume, written.origin), (4, Origin::Both));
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
    assert_eq!((taken.volume, taken.origin), (3, Origin::Both));
    for (from, to) in [
        (&receiving, &primary),
        (&primary, &sending),
        (&primary, &processing),
    ] {
        assert!(line(from, to).is_none(), "{from} to {to} carried");
    }
    assert_eq!(
        line(&whole, &primary).map(|link| link.volume),
        Some(5),
        "no hand-over reaches the node serving every stage"
    );
}

use super::{Party, RX_PARTY, TX_PARTY, draw, facing};
use crate::health::Health;
use crate::snapshot::{Count, HealthRecord, Snapshot};
use crate::topology::relate::Member;
use crate::topology::{Relation, Topology, draw::members, link_id};
use crate::{Counted, NodeKind};

use configure::fixture::test_cluster;

fn root() -> String {
    test_cluster().scope()
}

/// The test cluster's first node, the one drawn.
fn node() -> String {
    test_cluster().node(0).name.clone()
}

fn health_at(snapshot: &mut Snapshot, name: &str, leaf: &str, health: Health) {
    snapshot.record_health(HealthRecord {
        scope: format!("{}/node/{name}/{leaf}", root()),
        health,
        severity: if health == Health::Fine { 0 } else { 60 },
        evidence: format!("{leaf} said so"),
        observed_unix_nanos: 7,
    });
}

fn health(snapshot: &mut Snapshot, leaf: &str, health: Health) {
    health_at(snapshot, &node(), leaf, health);
}

fn count(snapshot: &mut Snapshot, at: &str, counted: Counted, value: u64) {
    snapshot.record_count(Count {
        scope: format!("{}/node/{}/{at}", root(), node()),
        counted,
        value,
        window_start_unix_nanos: 7,
        window_end_unix_nanos: 7,
        observed_unix_nanos: 7,
    });
}

/// The snapshot's nodes `names` drawn, declaring nothing.
fn drawing(snapshot: &Snapshot, names: &[&str]) -> Topology {
    let declaring: Vec<Member> = names
        .iter()
        .map(|name| Member::new(name, &[], None))
        .collect();
    Topology {
        source: String::new(),
        observed_unix_nanos: 9,
        nodes: members(snapshot, &root(), &declaring),
        links: Vec::new(),
    }
}

/// The test cluster's first node receiving over `a` and `b` and sending
/// over `a`, `b` failed at receive; two Parties, the first sending over `a`
/// and receiving over `b`, the second the other way round.
fn drawn() -> Topology {
    let mut snapshot = Snapshot::new();
    health(&mut snapshot, "ReceiveLocation/a/json", Health::Fine);
    health(&mut snapshot, "ReceiveLocation/b/json", Health::Done);
    health(&mut snapshot, "SendPort/a/json", Health::Fine);
    // Three incoming Streams carry eight Messages. Routing those Messages
    // produces twelve Journeys. Only three Streams crossed the external link.
    count(&mut snapshot, "ReceiveLocation/a", Counted::Streams, 3);
    count(&mut snapshot, "ReceiveLocation/a", Counted::Messages, 8);
    count(&mut snapshot, "Subscription/orders", Counted::Journeys, 12);
    count(&mut snapshot, "ReceiveLocation/b", Counted::Streams, 4);
    count(&mut snapshot, "SendPort/a", Counted::Messages, 17);
    count(&mut snapshot, "SendPort/a", Counted::Streams, 5);
    count(&mut snapshot, "SendPort/a", Counted::Latency, 12_345);
    let mut topology = drawing(&snapshot, &[node().as_str()]);
    let (a, b) = (["a".to_string()], ["b".to_string()]);
    let parties = [
        Party {
            name: "one",
            sends: Some(&a),
            receives: Some(&b),
        },
        Party {
            name: "two",
            sends: Some(&b),
            receives: Some(&a),
        },
    ];
    draw(
        &snapshot,
        &root(),
        &[node().as_str()],
        &parties,
        &mut topology,
    );
    topology
}

#[test]
fn each_party_is_drawn_over_its_own_transports_on_each_side() {
    let topology = drawn();
    let parties: Vec<&str> = topology
        .nodes
        .iter()
        .filter(|node| node.kind == NodeKind::Party)
        .map(|node| node.id.as_str())
        .collect();
    // The first is delivered to over b, which no send stage holds.
    assert_eq!(
        parties,
        [
            "party/sending/one",
            "party/sending/two",
            "party/receiving/two"
        ]
    );
    let link = |from: &str, to: &str| {
        let id = link_id(from, to, Relation::Traffic);
        topology
            .links
            .iter()
            .find(|link| link.id == id)
            .unwrap_or_else(|| panic!("{id}"))
    };
    let (receive, send) = (
        format!("node/{}/receive", node()),
        format!("node/{}/send", node()),
    );
    let one = link("party/sending/one", &receive);
    assert_eq!(
        (one.protocol.as_str(), one.volume, one.state),
        ("a", 3, Health::Fine)
    );
    let two = link("party/sending/two", &receive);
    assert_eq!(
        (two.protocol.as_str(), two.volume, two.state),
        ("b", 4, Health::Done)
    );
    let delivered = link(&send, "party/receiving/two");
    assert_eq!(delivered.volume, 5);
    for external in [one, two, delivered] {
        assert!(external.traffic.streams);
        assert!(!external.traffic.journeys);
    }
    // The link a node delivers over takes the median from a document's
    // drop to its arrival there, in milliseconds; a link it takes from
    // times none (ADR-0072, amendment 2026-12-09).
    assert!(
        (delivered.latency_ms - 12.345).abs() < 1e-9,
        "{}",
        delivered.latency_ms
    );
    assert!(one.latency_ms.abs() < f64::EPSILON && two.latency_ms.abs() < f64::EPSILON);
}

#[test]
fn a_facing_party_faces_every_endpoint_and_the_whole_count() {
    let mut snapshot = Snapshot::new();
    health(&mut snapshot, "ReceiveLocation/a/json", Health::Fine);
    health(&mut snapshot, "ReceiveLocation/b/json", Health::Fine);
    count(&mut snapshot, "ReceiveLocation", Counted::Streams, 9);
    let topology = drawing(&snapshot, &[node().as_str()]);
    let transports = [
        ("a".to_string(), "file".to_string()),
        ("b".to_string(), "sftp".to_string()),
    ];
    let drawn = |transports| {
        let mut drawn = topology.clone();
        facing(
            &snapshot,
            &root(),
            &[node().as_str()],
            (transports, &[]),
            &mut drawn,
        );
        drawn.links[0].clone()
    };
    // A running node's endpoints are its Locations: its link says the
    // transports their addresses chose and names the Locations only in
    // its evidence (ADR-0018, amendment 2026-11-11).
    let link = drawn(&transports);
    assert_eq!((link.protocol.as_str(), link.volume), ("2 transports", 9));
    assert!(link.evidence.contains("at a, b"), "{}", link.evidence);
    let one = [("a".to_string(), "file".to_string())];
    assert_eq!(
        drawn(&one).protocol,
        "file",
        "one Location facing a Party says its transport, never its name"
    );
}

#[test]
fn one_location_facing_a_party_gives_its_transport_never_its_name() {
    let mut snapshot = Snapshot::new();
    health(
        &mut snapshot,
        "ReceiveLocation/Sales%20orders%20from%20Party-A",
        Health::Fine,
    );
    let mut topology = drawing(&snapshot, &[node().as_str()]);
    let transports = [("Sales orders from Party-A".to_string(), "file".to_string())];
    facing(
        &snapshot,
        &root(),
        &[node().as_str()],
        (&transports, &[]),
        &mut topology,
    );
    let link = &topology.links[0];
    assert_eq!(link.protocol, "file");
    assert!(
        link.evidence.contains("at Sales orders from Party-A"),
        "{}",
        link.evidence
    );
}

/// ADR-0052, amendment 2026-12-09: a Party a Send Port names is drawn by
/// its name over that Port, and the numbered RX-Party only over the Ports
/// no Party is named for; none where every Port names one.
#[test]
fn a_party_a_send_port_names_is_drawn_by_its_name_and_the_numbered_one_over_the_rest() {
    let mut snapshot = Snapshot::new();
    for leaf in [
        "ReceiveLocation/In",
        "SendPort/Orders",
        "SendPort/Invoices",
        "SendPort/Stock",
    ] {
        health(&mut snapshot, leaf, Health::Fine);
    }
    count(&mut snapshot, "SendPort/Orders", Counted::Streams, 2);
    count(&mut snapshot, "SendPort/Invoices", Counted::Streams, 3);
    count(&mut snapshot, "SendPort/Stock", Counted::Streams, 4);
    let transports =
        ["In", "Orders", "Invoices", "Stock"].map(|one| (one.to_string(), "file".to_string()));
    let to = |port: &str, party: &str| (port.to_string(), party.to_string());
    let delivered = [to("Orders", "Party-A"), to("Invoices", "Party-A")];
    let mut topology = drawing(&snapshot, &[node().as_str()]);
    facing(
        &snapshot,
        &root(),
        &[node().as_str()],
        (&transports, &delivered),
        &mut topology,
    );

    let party = topology
        .nodes
        .iter()
        .find(|one| one.id == "party/receiving/Party-A")
        .expect("the named Party");
    assert_eq!(
        (party.label.as_str(), party.scope.clone()),
        ("Party-A", format!("{}/party/Party-A", root()))
    );
    let into = |id: &str| {
        topology
            .links
            .iter()
            .find(|link| link.to == id)
            .unwrap_or_else(|| panic!("{id}: {:?}", topology.links))
    };
    let named = into("party/receiving/Party-A");
    assert_eq!((named.protocol.as_str(), named.volume), ("file", 5));
    assert!(
        ["Orders", "Invoices"]
            .iter()
            .all(|port| named.evidence.contains(port))
            && !named.evidence.contains("Stock"),
        "{}",
        named.evidence
    );
    let numbered = into(&format!("party/receiving/node/{}", node()));
    assert_eq!((numbered.protocol.as_str(), numbered.volume), ("file", 4));
    assert!(
        numbered.evidence.contains("at Stock"),
        "{}",
        numbered.evidence
    );
    assert!(
        topology
            .nodes
            .iter()
            .any(|one| one.label == format!("{TX_PARTY} 1")),
        "the sending side, which names none, keeps its numbered Party"
    );

    let every = [to("Stock", "Party-B")];
    let mut whole = drawing(&snapshot, &[node().as_str()]);
    let all: Vec<(String, String)> = delivered.iter().chain(&every).cloned().collect();
    facing(
        &snapshot,
        &root(),
        &[node().as_str()],
        (&transports, &all),
        &mut whole,
    );
    assert!(
        !whole
            .nodes
            .iter()
            .any(|one| one.label == format!("{RX_PARTY} 1")),
        "no numbered Party where every Port names one"
    );
}

/// The owner's 2026-11-12/13 rule: one Party per external-facing node,
/// numbered per side in node order, labelled TX-Party or RX-Party. With
/// three receivers and two senders, their stable ids merge node and cluster drawings.
#[test]
fn each_node_facing_outside_has_a_party_of_its_own_numbered_in_the_order_given() {
    let test = test_cluster();
    let [first, second, third] = [0, 1, 2].map(|at| test.node(at).name.clone());
    let mut snapshot = Snapshot::new();
    for (name, leaf) in [
        (&first, "ReceiveLocation/In"),
        (&first, "SendPort/Out"),
        (&second, "ReceiveLocation/In"),
        (&third, "ReceiveLocation/In"),
        (&third, "SendPort/Out"),
    ] {
        health_at(&mut snapshot, name, leaf, Health::Fine);
    }
    // The order given is the map's, here the reverse of the names'.
    let order = [third.as_str(), second.as_str(), first.as_str()];
    let mut topology = drawing(&snapshot, &order);
    facing(&snapshot, &root(), &order, (&[], &[]), &mut topology);
    let party = |side: &str, name: &str| {
        let id = format!("party/{side}/node/{name}");
        topology
            .nodes
            .iter()
            .find(|node| node.id == id)
            .map(|node| node.label.clone())
    };
    assert_eq!(party("sending", &third), Some(format!("{TX_PARTY} 1")));
    assert_eq!(party("sending", &second), Some(format!("{TX_PARTY} 2")));
    assert_eq!(party("sending", &first), Some(format!("{TX_PARTY} 3")));
    assert_eq!(party("receiving", &third), Some(format!("{RX_PARTY} 1")));
    assert_eq!(party("receiving", &second), None, "it sends nothing out");
    assert_eq!(party("receiving", &first), Some(format!("{RX_PARTY} 2")));
}

#[test]
fn external_machines_replace_only_the_endpoints_the_environment_names_on_both_sides() {
    use super::{External, facing_with};
    use node::Stage;
    let mut snapshot = Snapshot::new();
    for leaf in ["ReceiveLocation/In", "SendPort/Out", "SendPort/Other"] {
        health(&mut snapshot, leaf, Health::Fine);
    }
    let mut topology = drawing(&snapshot, &[node().as_str()]);
    let peers = [
        External {
            stage: Stage::Receive,
            endpoint: "In".to_string(),
            name: "OutsideSender".to_string(),
            label: "OutsideSender\nPartner One".to_string(),
        },
        External {
            stage: Stage::Send,
            endpoint: "Out".to_string(),
            name: "OutsideReceiver".to_string(),
            label: "OutsideReceiver\nPartner Two".to_string(),
        },
    ];
    let delivered = [("Out".to_string(), "Partner Two".to_string())];
    facing_with(
        &snapshot,
        &root(),
        &[node().as_str()],
        (&[], &delivered),
        &peers,
        &mut topology,
    );
    let named = |id: &str| {
        topology
            .nodes
            .iter()
            .find(|one| one.id == id)
            .expect("external is drawn")
    };
    assert_eq!(named("party/sending/OutsideSender").label, peers[0].label);
    assert_eq!(
        named("party/receiving/OutsideReceiver").label,
        peers[1].label
    );
    assert!(
        !topology
            .nodes
            .iter()
            .any(|one| one.id == "party/receiving/Partner Two")
    );
    assert!(
        !topology
            .nodes
            .iter()
            .any(|one| one.label == format!("{TX_PARTY} 1"))
    );
    let other = named(&format!("party/receiving/node/{}", node()));
    let link = topology
        .links
        .iter()
        .find(|one| one.to == other.id)
        .expect("unnamed endpoint kept");
    assert!(link.evidence.contains("Other"));
    assert!(!link.evidence.contains("at Out;"));
}

use configure::fixture::test_cluster;

use super::*;
use crate::health::Health;
use crate::snapshot::HealthRecord;
use crate::subscription::Subscription;
use crate::topology::{Origin, Pattern, TopologyNode};

const LOCATION: &str = "Sales orders from Party-A";
const SUBSCRIPTION: &str = "Sales orders";
const PORT: &str = "Sales orders to ERP";

fn linked(from: &str, to: &str, protocol: &str) -> TopologyLink {
    TopologyLink {
        id: super::super::link_id(from, to, Relation::Traffic),
        from: from.to_string(),
        to: to.to_string(),
        pattern: Pattern::PublishConsume,
        origin: Origin::Observed,
        relation: Relation::Traffic,
        protocol: protocol.to_string(),
        state: Health::Fine,
        volume: 1,
        rate: 0.0,
        latency_ms: 0.0,
        progress: 0.0,
        attempts: 0,
        evidence: String::new(),
        traffic: crate::topology::traffic::Traffic::default(),
        over: Vec::new(),
    }
}

/// The Receive Location's scope on the node at `node`, by kind and name
/// beneath its Receive Port (ADR-0027, amendment 2026-12-09).
fn location(node: &str) -> String {
    let port = artifact::beneath(node, ArtifactKind::ReceivePort, SUBSCRIPTION);
    artifact::beneath(&port, ArtifactKind::ReceiveLocation, LOCATION)
}

/// Three nodes: one receiving, routing and writing into the Storage node,
/// one Storage node, and one sending the Send Port the Subscription reaches.
fn path() -> (Snapshot, Topology, [String; 3]) {
    let cluster = test_cluster();
    let [receiving, storing, sending] = [0, 1, 2].map(|at| cluster.node(at).name.clone());
    let mut snapshot = Snapshot::new();
    let port = artifact::beneath(&cluster.node_scope(2), ArtifactKind::SendPort, PORT);
    for scope in [location(&cluster.node_scope(0)), port] {
        snapshot.record_health(HealthRecord {
            scope,
            health: Health::Fine,
            severity: 0,
            evidence: String::new(),
            observed_unix_nanos: 1,
        });
    }
    snapshot.record_subscription(Subscription {
        node: cluster.node_scope(0),
        name: SUBSCRIPTION.to_string(),
        send_ports: vec![PORT.to_string()],
        ..Subscription::default()
    });
    let at = |name: &str, beneath: &str| format!("node/{name}{beneath}");
    // Each Party facing one node, as a running node draws it, said by what
    // it is drawn as.
    let (into, out) = (
        format!("party/sending/{}", at(&receiving, "")),
        format!("party/receiving/{}", at(&sending, "")),
    );
    let party = |id: &str, label: &str| TopologyNode {
        id: id.to_string(),
        parent: "cluster".to_string(),
        label: label.to_string(),
        kind: crate::topology::NodeKind::Party,
        scope: String::new(),
        state: Health::Fine,
        origin: Origin::Both,
        load: 0.0,
        activity: 0.0,
        evidence: String::new(),
        roles: String::new(),
        place: None,
        standing: None,
    };
    let topology = Topology {
        nodes: vec![party(&into, "TX-Party 1"), party(&out, "RX-Party 1")],
        links: vec![
            linked(&into, &at(&receiving, "/receive"), "file"),
            linked(
                &at(&receiving, &format!("/receive/{LOCATION}")),
                &at(&receiving, &format!("/process/{SUBSCRIPTION}")),
                "",
            ),
            linked(&at(&receiving, ""), &at(&storing, ""), XMIP_STORAGE),
            linked(&at(&storing, ""), &at(&sending, ""), XMIP_STORAGE),
            linked(&at(&sending, "/send"), &out, "file"),
        ],
        ..Topology::default()
    };
    (snapshot, topology, [receiving, storing, sending])
}

fn kinds(found: &FromTo) -> Vec<(&str, &str, &str)> {
    found
        .hops
        .iter()
        .map(|hop| (hop.kind, hop.name.as_str(), hop.node.as_str()))
        .collect()
}

#[test]
fn a_receive_location_goes_from_its_party_through_storage_to_the_send_port_and_its_party() {
    let (snapshot, topology, [receiving, storing, sending]) = path();
    let scope = format!("{}/delivery", location(&test_cluster().node_scope(0)));

    let found = from_to(&snapshot, Some(&topology), &scope);

    assert_eq!(
        kinds(&found),
        [
            ("Sending Party", "TX-Party 1", ""),
            ("Receive Location", LOCATION, receiving.as_str()),
            ("Subscription", SUBSCRIPTION, receiving.as_str()),
            ("Storage node", storing.as_str(), storing.as_str()),
            ("Send Port", PORT, sending.as_str()),
            ("Receiving Party", "RX-Party 1", ""),
        ]
    );
    assert_eq!(found.from, "TX-Party 1 over file");
    assert_eq!(found.to, "RX-Party 1 over file");
    assert_eq!(found.hops[4].words(), format!("{PORT} [{sending}]"));
    assert_eq!(
        found.line,
        "from TX-Party 1 over file → to RX-Party 1 over file"
    );
    assert!(
        found.path.starts_with(&format!(
            "TX-Party 1 over file → {LOCATION} [{receiving}] → "
        )),
        "{}",
        found.path
    );
}

#[test]
fn a_send_port_comes_from_the_subscription_that_reaches_it_on_another_node() {
    let (snapshot, topology, [receiving, storing, sending]) = path();
    let scope = artifact::beneath(&test_cluster().node_scope(2), ArtifactKind::SendPort, PORT);

    let found = from_to(&snapshot, Some(&topology), &scope);

    assert_eq!(
        kinds(&found),
        [
            ("Sending Party", "TX-Party 1", ""),
            ("Receive Location", LOCATION, receiving.as_str()),
            ("Subscription", SUBSCRIPTION, receiving.as_str()),
            ("Storage node", storing.as_str(), storing.as_str()),
            ("Send Port", PORT, sending.as_str()),
            ("Receiving Party", "RX-Party 1", ""),
        ]
    );
}

#[test]
fn a_send_port_goes_to_the_party_it_names_and_not_to_the_one_over_the_stage_s_other_ports() {
    let (snapshot, mut topology, [_, _, sending]) = path();
    // As a running node draws it (`party::facing`): the Port names Party-A,
    // and the numbered Party is delivered to over the stage's other Port.
    let named = "party/receiving/Party-A";
    let mut party = topology.nodes[1].clone();
    party.id = named.to_string();
    party.label = "Party-A".to_string();
    topology.nodes.push(party);
    let stage = format!("node/{sending}/send");
    for link in &mut topology.links {
        if link.from == stage {
            link.over = vec!["Stock to the warehouse".to_string()];
        }
    }
    topology.links.push(TopologyLink {
        over: vec![PORT.to_string()],
        ..linked(&stage, named, "file")
    });
    let port = artifact::beneath(&test_cluster().node_scope(2), ArtifactKind::SendPort, PORT);
    let location = location(&test_cluster().node_scope(0));

    for scope in [port, location] {
        let found = from_to(&snapshot, Some(&topology), &scope);

        assert_eq!(found.to, "Party-A over file", "{scope}");
        assert_eq!(
            found
                .hops
                .iter()
                .filter(|hop| hop.kind == "Receiving Party")
                .count(),
            1
        );
    }
}

#[test]
fn a_node_goes_from_what_hands_it_work_to_what_it_hands_work_to() {
    let (snapshot, topology, [receiving, storing, _]) = path();
    let scope = test_cluster().node_scope(0);

    let found = from_to(&snapshot, Some(&topology), &scope);

    assert_eq!(
        kinds(&found),
        [
            ("Sending Party", "TX-Party 1", ""),
            ("Node", receiving.as_str(), receiving.as_str()),
            ("Node", storing.as_str(), storing.as_str()),
        ]
    );
    assert_eq!(found.from, "TX-Party 1 over file");
    assert_eq!(found.to, format!("{storing} [{storing}]"));
}

#[test]
fn a_node_says_only_what_carries_messages_and_what_carries_none_beneath_it_has_none() {
    let (snapshot, mut topology, [receiving, storing, sending]) = path();
    let at = |name: &str| format!("node/{name}");
    // A node operating and monitoring another, and a Storage node copying
    // to its standby: lines on the map that carry none of the work.
    for (from, to, relation) in [
        (at(&sending), at(&receiving), Relation::OperatesAndMonitors),
        (at(&receiving), at(&sending), Relation::Monitors),
        (at(&storing), at(&receiving), Relation::CopiesTo),
    ] {
        topology.links.push(TopologyLink {
            relation,
            ..linked(&from, &to, XMIP_STORAGE)
        });
    }
    let node = test_cluster().node_scope(0);

    let itself = from_to(&snapshot, Some(&topology), &node);
    assert_eq!(
        kinds(&itself),
        [
            ("Sending Party", "TX-Party 1", ""),
            ("Node", receiving.as_str(), receiving.as_str()),
            ("Node", storing.as_str(), storing.as_str()),
        ]
    );
    assert!(!itself.beneath, "a node's from and to is its own");

    let location = from_to(&snapshot, Some(&topology), &location(&node));
    assert!(location.beneath, "a Location's leaves carry its traffic");
    for leaf in [
        "pressure/carries/small",
        "capability/receive",
        "ReceivePort",
    ] {
        let found = from_to(&snapshot, Some(&topology), &format!("{node}/{leaf}"));
        assert!(found.hops.is_empty() && !found.beneath, "{leaf}");
    }
}

#[test]
fn a_node_says_its_ends_in_one_order_whichever_order_they_were_drawn_in() {
    let (snapshot, mut topology, [_, storing, _]) = path();
    // A second node writes into the Storage node.
    let writing = test_cluster().node(3).name.clone();
    topology.links.push(TopologyLink {
        relation: Relation::WritesInto,
        ..linked(
            &format!("node/{writing}"),
            &format!("node/{storing}"),
            XMIP_STORAGE,
        )
    });
    let node = test_cluster().node_scope(1);
    let first = from_to(&snapshot, Some(&topology), &node);
    topology.links.reverse();
    let again = from_to(&snapshot, Some(&topology), &node);
    assert_eq!(first.hops.len(), 4, "{:?}", first.hops);
    assert_eq!(first, again);
}

#[test]
fn a_scope_on_no_node_has_no_from_or_to_and_an_unrouted_entry_goes_to_no_subscription() {
    let (snapshot, topology, _) = path();
    let found = from_to(&snapshot, Some(&topology), &test_cluster().scope());
    assert_eq!((found.from.as_str(), found.to.as_str()), ("", ""));
    assert!(found.hops.is_empty() && found.line.is_empty() && found.path.is_empty());
    assert_eq!(found.unrouted, "no Subscription");
    let undrawn = from_to(&snapshot, None, &location(&test_cluster().node_scope(0)));
    assert_eq!(
        kinds(&undrawn).first().map(|hop| hop.0),
        Some("Receive Location"),
        "nothing guessed where nothing was drawn"
    );
}

#[test]
fn witness_requests_are_never_part_of_a_message_route() {
    let lease = super::super::relate::arbitration("data", "arbiter");
    assert!(!carries(&lease));
}

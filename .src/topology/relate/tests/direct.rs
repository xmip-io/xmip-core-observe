use super::*;

#[test]
fn send_subscriptions_draw_conditional_bypasses_even_with_processing_members() {
    let members = cluster(&str::to_string);
    let receive = alone(&members, Stage::Receive)[0].clone();
    let send = alone(&members, Stage::Send)[0].clone();
    let root = root();
    let mut snapshot = Snapshot::new();
    snapshot.record_health(record(
        format!("{root}/node/{send}/SendPort/Deliver"),
        Health::Fine,
        "started",
    ));
    for (name, ports) in [
        ("route", vec!["Deliver".to_string()]),
        ("process", Vec::new()),
    ] {
        snapshot.record_subscription(crate::Subscription {
            node: format!("{root}/node/{receive}"),
            name: name.to_string(),
            application: "Conditional routing".to_string(),
            filter: "message.Kind == \"direct\"".to_string(),
            destination_nodes: Some(if ports.is_empty() {
                Vec::new()
            } else {
                vec![send.clone()]
            }),
            send_ports: ports,
            ..crate::Subscription::default()
        });
    }
    let links = relations(&root, &members, &snapshot);
    let bypass: Vec<_> = links
        .iter()
        .filter(|link| {
            link.from == format!("node/{receive}")
                && link.to == format!("node/{send}")
                && link.relation == Relation::HandsWorkTo
        })
        .collect();
    assert_eq!(bypass.len(), 1);
    assert!(bypass[0].evidence.contains("no Work Process required"));
    assert!(bypass[0].evidence.contains("message.Kind == \"direct\""));
    assert_eq!(bypass[0].origin, Origin::Configured);
    assert_eq!(bypass[0].volume, 0, "configuration invents no traffic");
    assert!(!bypass[0].evidence.contains(" / process "));
}

#[test]
fn pickup_counts_follow_direct_and_processed_routes_without_copying_node_totals() {
    let members = cluster(&str::to_string);
    let [receive, process, send] = [Stage::Receive, Stage::Process, Stage::Send]
        .map(|stage| alone(&members, stage)[0].clone());
    let root = root();
    let mut snapshot = Snapshot::new();
    for (from, to, name, picked, ports) in [
        (&receive, &process, "approve", 7, Vec::new()),
        (&process, &send, "approved", 5, vec!["Out".to_string()]),
        (&receive, &send, "direct", 3, vec!["Out".to_string()]),
        (&receive, &send, "another", 2, vec!["Other".to_string()]),
    ] {
        snapshot.record_subscription(crate::Subscription {
            node: format!("{root}/node/{from}"),
            name: name.to_string(),
            destination_nodes: Some(vec![to.clone()]),
            picked_up: picked,
            payload_bytes: Some(picked * 100),
            send_ports: ports,
            ..crate::Subscription::default()
        });
    }
    let links = relations(&root, &members, &snapshot);
    let volume = |from: &str, to: &str| {
        links
            .iter()
            .find(|link| link.from == format!("node/{from}") && link.to == format!("node/{to}"))
            .map(|link| (link.volume, link.origin))
    };
    assert_eq!(volume(&receive, &process), Some((7, Origin::Both)));
    assert_eq!(volume(&process, &send), Some((5, Origin::Both)));
    assert_eq!(volume(&receive, &send), Some((5, Origin::Both)));
    let direct = links
        .iter()
        .find(|link| link.from == format!("node/{receive}") && link.to == format!("node/{send}"))
        .expect("configured direct route");
    assert!(direct.traffic.journeys);
    assert_eq!(direct.traffic.payload_bytes, Some(500));
}

#[test]
fn pickup_with_multiple_possible_destination_nodes_is_not_duplicated() {
    let members = cluster(&str::to_string);
    let receive = alone(&members, Stage::Receive)[0].clone();
    let process = alone(&members, Stage::Process)[0].clone();
    let send = alone(&members, Stage::Send)[0].clone();
    let root = root();
    let mut snapshot = Snapshot::new();
    snapshot.record_subscription(crate::Subscription {
        node: format!("{root}/node/{receive}"),
        name: "ambiguous".to_string(),
        destination_nodes: Some(vec![process.clone(), send.clone()]),
        picked_up: 9,
        ..crate::Subscription::default()
    });
    let links = relations(&root, &members, &snapshot);
    let paths: Vec<_> = links
        .iter()
        .filter(|link| {
            link.from == format!("node/{receive}")
                && [format!("node/{process}"), format!("node/{send}")].contains(&link.to)
        })
        .collect();
    assert_eq!(paths.len(), 2);
    assert!(
        paths
            .iter()
            .all(|link| !link.traffic.journeys && link.traffic.payload_bytes.is_none())
    );
    assert!(
        paths
            .iter()
            .all(|link| link.volume == 0 && link.origin == Origin::Configured)
    );
}

#[test]
fn explicit_bindings_replace_role_pairings_and_can_explicitly_name_no_destination() {
    let members = cluster(&str::to_string);
    let receive = alone(&members, Stage::Receive)[0].clone();
    let send = alone(&members, Stage::Send)[0].clone();
    let root = root();
    for destinations in [vec![send.clone()], Vec::new()] {
        let mut snapshot = Snapshot::new();
        snapshot.record_subscription(crate::Subscription {
            node: format!("{root}/node/{receive}"),
            name: "route".to_string(),
            destination_nodes: Some(destinations.clone()),
            send_ports: vec!["Out".to_string()],
            ..crate::Subscription::default()
        });
        let links = relations(&root, &members, &snapshot);
        let paths = links
            .iter()
            .filter(|link| {
                link.relation == Relation::HandsWorkTo && link.evidence.contains("routing")
            })
            .count();
        assert_eq!(paths, destinations.len());
        for link in &links {
            if link.relation == Relation::HandsWorkTo && link.from == format!("node/{receive}") {
                assert_eq!(link.to, format!("node/{send}"));
            }
        }
    }
}

#[test]
fn missing_placement_never_creates_role_or_same_named_port_routes() {
    let members = cluster(&str::to_string);
    let receive = alone(&members, Stage::Receive)[0].clone();
    let send = alone(&members, Stage::Send)[0].clone();
    let mut snapshot = Snapshot::new();
    snapshot.record_health(record(
        format!("{}/node/{send}/SendPort/Deliver", root()),
        Health::Fine,
        "started",
    ));
    snapshot.record_subscription(crate::Subscription {
        node: format!("{}/node/{receive}", root()),
        send_ports: vec!["Deliver".to_string()],
        ..crate::Subscription::default()
    });
    let paths = relations(&root(), &members, &snapshot);
    assert!(
        paths
            .iter()
            .filter(|link| link.relation == Relation::HandsWorkTo)
            .all(|link| listed(&members)
                .iter()
                .any(|storage| link.from == format!("node/{}", storage.node)))
    );
}

#[test]
fn two_publishers_and_two_consumers_keep_independent_journey_and_byte_rates() {
    use crate::topology::{Topology, draw, window::Window};

    let members = cluster(&str::to_string);
    let sources = alone(&members, Stage::Receive);
    let targets = alone(&members, Stage::Send);
    let mut snapshot = Snapshot::new();
    for source in &sources[..2] {
        for (name, nodes) in [
            ("group", targets[..2].to_vec()),
            ("same link", vec![targets[0].clone()]),
        ] {
            snapshot.record_subscription(crate::Subscription {
                node: format!("{}/node/{source}", root()),
                name: name.into(),
                destination_nodes: Some(nodes),
                picked_up: 100,
                payload_bytes: Some(9999),
                ..crate::Subscription::default()
            });
        }
    }
    let mut window = Window::new();
    let mut view = |second: i64, pairs: [[u64; 2]; 2]| {
        let mut map = Topology {
            observed_unix_nanos: second * 1_000_000_000,
            nodes: draw::members(&snapshot, &root(), &members),
            links: relations(&root(), &members, &snapshot),
            ..Topology::default()
        };
        let configured = map.links.len();
        for (to, counts) in targets.iter().zip(pairs) {
            let mut handovers = BTreeMap::new();
            for (from, n) in sources.iter().zip(counts) {
                if n != 0 {
                    handovers.insert(from.clone(), (n, n * 31));
                }
            }
            handovers.insert("unconfigured".into(), (88, 123));
            let drawing = Topology {
                handovers: Some(handovers),
                ..Topology::default()
            };
            map.merge(to, &drawing);
            map.merge(to, &drawing);
        }
        assert_eq!(map.links.len(), configured);
        window.state(&mut map, &snapshot);
        map
    };
    view(1, [[0, 0], [0, 0]]);
    let pairs = [[4, 0], [2, 8]];
    let map = view(3, pairs);
    for (to, counts) in targets.iter().zip(pairs) {
        for (from, n) in sources.iter().zip(counts) {
            let link = map
                .links
                .iter()
                .find(|item| item.from == draw::node_id(from) && item.to == draw::node_id(to))
                .expect("configured pair");
            assert_eq!(link.volume, n);
            assert!(link.traffic.journeys && link.traffic.rate_known);
            assert_eq!(link.traffic.payload_bytes, Some(n * 31));
            let rate = f64::from(u32::try_from(n).expect("small count")) / 2.0;
            assert!((link.rate - rate).abs() < f64::EPSILON);
            assert_eq!(link.traffic.payload_rate, Some(rate * 31.0));
        }
    }
}

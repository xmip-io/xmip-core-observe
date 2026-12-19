use super::*;
use crate::Health;
use crate::topology::{Origin, Pattern, Relation, TopologyLink, traffic::Traffic};

fn drawing(at: i64, journeys: u64, bytes: Option<u64>) -> Topology {
    Topology {
        observed_unix_nanos: at * 1_000_000_000,
        links: vec![TopologyLink {
            id: "route".into(),
            from: "from".into(),
            to: "to".into(),
            pattern: Pattern::default(),
            origin: Origin::Both,
            relation: Relation::default(),
            protocol: String::new(),
            state: Health::Fine,
            volume: journeys,
            rate: 0.0,
            latency_ms: 0.0,
            progress: 0.0,
            attempts: 0,
            evidence: String::new(),
            over: Vec::new(),
            traffic: Traffic {
                journeys: true,
                payload_bytes: bytes,
                ..Traffic::default()
            },
        }],
        ..Topology::default()
    }
}

#[test]
fn journey_and_payload_rates_share_the_observation_interval_and_respect_restarts() {
    let mut window = Window::new();
    let snapshot = Snapshot::new();
    let mut first = drawing(1, 100, Some(1_000));
    window.state(&mut first, &snapshot);
    assert!(!first.links[0].traffic.rate_known);
    assert_eq!(first.links[0].traffic.payload_rate, None);

    let mut next = drawing(3, 104, Some(11_000));
    window.state(&mut next, &snapshot);
    assert_eq!(next.links[0].rate, 2.0);
    assert!(next.links[0].traffic.rate_known);
    assert_eq!(next.links[0].traffic.payload_rate, Some(5_000.0));

    let mut restarted = drawing(4, 1, Some(100));
    window.state(&mut restarted, &snapshot);
    assert!(!restarted.links[0].traffic.rate_known);
    assert_eq!(restarted.links[0].traffic.payload_rate, None);
    let mut recovered = drawing(6, 3, Some(500));
    window.state(&mut recovered, &snapshot);
    assert_eq!(recovered.links[0].rate, 1.0);
    assert_eq!(recovered.links[0].traffic.payload_rate, Some(200.0));
}

#[test]
fn newly_available_byte_metadata_starts_a_new_interval_instead_of_spiking() {
    let mut window = Window::new();
    let snapshot = Snapshot::new();
    window.state(&mut drawing(1, 100, None), &snapshot);
    let mut known = drawing(2, 102, Some(1_000_000));
    window.state(&mut known, &snapshot);
    assert_eq!(known.links[0].traffic.payload_rate, None);
    let mut next = drawing(4, 106, Some(1_002_000));
    window.state(&mut next, &snapshot);
    assert_eq!(next.links[0].traffic.payload_rate, Some(1_000.0));
}

#[test]
fn switching_from_legacy_journeys_to_streams_requires_a_new_interval() {
    let mut window = Window::new();
    let snapshot = Snapshot::new();
    window.state(&mut drawing(1, 1, None), &snapshot);
    let streams = |at, count| {
        let mut map = drawing(at, count, None);
        map.links[0].traffic.journeys = false;
        map.links[0].traffic.streams = true;
        map
    };
    let mut first = streams(2, 100);
    window.state(&mut first, &snapshot);
    assert!(!first.links[0].traffic.rate_known);
    let mut second = streams(4, 106);
    window.state(&mut second, &snapshot);
    assert!(second.links[0].traffic.rate_known);
    assert_eq!(second.links[0].rate, 3.0);
}

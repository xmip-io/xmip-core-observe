//! The map's order: the Reference Environment stands as its map
//! (ADR-0052, amendment 2026-12-05).

use super::*;

/// How far down the highest of `places` stands.
fn top(places: &[&Place]) -> f64 {
    places.iter().map(|one| one.y).fold(f64::MAX, f64::min)
}

/// How far down the lowest of `places` stands.
fn bottom(places: &[&Place]) -> f64 {
    places.iter().map(|one| one.y).fold(f64::MIN, f64::max)
}

/// Halfway between the highest and the lowest of `places`.
fn middle(places: &[&Place]) -> f64 {
    f64::midpoint(top(places), bottom(places))
}

/// The Reference Environment stands as the map the owner approved on
/// 2026-12-05 (`Xmip-reference-environment.pptx`, its first slide): the
/// operation band on top; the receiving nodes, the work-processing node and
/// the sending nodes on the path, left to right, the work-processing node
/// centered between them; the combined lane below; Xmip Storage at the
/// bottom, the primary and its standby halving the row beneath the path; and
/// the links stage to stage, receiving to work processing to sending, with
/// configured storage access also visible (amendment 2026-12-15). The owner,
/// 2026-12-05: *Xmip in center and its RX, EX and TXs*;
/// ADR-0052, amendment 2026-12-05). Run with `--nocapture`, it says where
/// each node stands.
#[test]
fn the_reference_environment_stands_as_its_map() {
    let of = cluster(&same(), false);
    let topology = drawn(&of, 0);
    let places = stands(&topology);
    let at = |member: &Member| &places[&format!("node/{}", member.node)];
    let mut said: Vec<String> = of
        .iter()
        .map(|member| {
            let place = at(member);
            format!("{} ({:.3}, {:.3})", member.node, place.x, place.y)
        })
        .collect();
    said.sort();
    eprintln!("{}", said.join(", "));
    let all = |role: NodeRole| -> Vec<&Place> {
        of.iter()
            .filter(|member| member.declares(role))
            .map(at)
            .collect()
    };
    // The nodes serving `stage` and no other: the path's.
    let alone = |stage: Stage| -> Vec<&Place> {
        of.iter()
            .filter(|member| {
                Stage::ALL
                    .into_iter()
                    .all(|one| member.serves(one) == (one == stage))
            })
            .map(at)
            .collect()
    };
    let combined: Vec<&Place> = of
        .iter()
        .filter(|member| member.serves_every_stage())
        .map(at)
        .collect();
    let (operating, storing) = (all(NodeRole::Operational), all(NodeRole::Storage));
    let (receiving, processing) = (alone(Stage::Receive), alone(Stage::Process));
    let sending = alone(Stage::Send);
    let path: Vec<&Place> = [
        receiving.as_slice(),
        processing.as_slice(),
        sending.as_slice(),
    ]
    .concat();
    assert!(bottom(&operating) < top(&path), "the operation band on top");
    assert!(
        bottom(&path) < top(&combined),
        "the combined lane below the path"
    );
    assert!(
        bottom(&combined) < top(&storing),
        "Xmip Storage at the bottom"
    );
    for (column, x) in [(&receiving, 0.2), (&processing, 0.5), (&sending, 0.8)] {
        assert!(
            column.iter().all(|one| (one.x - x).abs() < 1e-9),
            "{column:?}"
        );
    }
    assert!(
        (middle(&processing) - middle(&receiving)).abs() < 1e-9
            && (middle(&receiving) - middle(&sending)).abs() < 1e-9,
        "the work-processing node centered between the receiving and the sending nodes"
    );
    let listed = crate::topology::relate::listed(&of);
    let (primary, standby) = (at(listed[0]), at(listed[1]));
    let witnesses = all(NodeRole::Witness);
    let [witness] = witnesses.as_slice() else {
        panic!("one configured witness")
    };
    assert!((primary.y - standby.y).abs() < 1e-9);
    assert!((primary.y - witness.y).abs() < 1e-9);
    assert!(primary.x < standby.x && standby.x < witness.x);
    assert_eq!(listed.len(), 2, "arbitration adds no data copy");
    assert_eq!(
        handed_over(&topology, &places),
        0,
        "node roles alone do not configure any message route"
    );
}

/// How many of `topology`'s links, standing at `places`, hand work over:
/// each stage to stage, receiving to work processing to sending, and no
/// configured storage access visible beside the hand-overs.
fn handed_over(topology: &Topology, places: &BTreeMap<String, Place>) -> usize {
    let band = |id: &str| places.get(id).map(|place| (place.band, place.column));
    let mut handed = 0;
    for link in &topology.links {
        let ends = (band(&link.from), band(&link.to));
        if link.relation == Relation::HandsWorkTo
            && ends.0.is_none_or(|(band, _)| band != Band::Storage)
        {
            handed += 1;
            assert!(
                matches!(
                    ends,
                    (
                        Some((Band::Path, Column::Receiving)),
                        Some((Band::Path, Column::WorkProcessing))
                    ) | (
                        Some((Band::Path, Column::WorkProcessing)),
                        Some((Band::Path, Column::Sending))
                    )
                ),
                "stage to stage: {} {ends:?}",
                link.id
            );
        }
        let stored = [ends.0, ends.1]
            .iter()
            .any(|end| end.is_some_and(|(band, _)| band == Band::Storage));
        assert!(
            !stored
                || matches!(
                    link.relation,
                    Relation::WritesInto
                        | Relation::HandsWorkTo
                        | Relation::CopiesTo
                        | Relation::Operates
                        | Relation::Monitors
                        | Relation::OperatesAndMonitors
                ),
            "into Storage: {}",
            link.id
        );
    }
    handed
}

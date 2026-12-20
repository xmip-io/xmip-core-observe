use super::*;

#[test]
fn external_machines_replace_only_the_endpoints_the_environment_names_on_both_sides() {
    use super::super::{External, facing_with};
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

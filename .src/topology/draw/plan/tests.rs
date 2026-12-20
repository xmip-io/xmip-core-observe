use super::*;
use crate::{Health, Snapshot, Subscription};
use node::{Capability, NodeRole};

fn record(scope: String, evidence: &str, health: Health) -> HealthRecord {
    HealthRecord {
        scope,
        health,
        severity: if health == Health::Fine { 0 } else { 60 },
        evidence: evidence.to_string(),
        observed_unix_nanos: 1,
    }
}

fn same(plan: &mut DrawPlan, snapshot: &Snapshot, root: &str, members: &[Member]) {
    assert_eq!(
        plan.members(&Beneath::of(snapshot), root, members),
        super::super::members(snapshot, root, members)
    );
}

#[test]
fn a_reused_plan_reads_current_moods_and_rebuilds_for_each_shape_input() {
    let cluster = configure::fixture::test_cluster();
    let root = cluster.scope();
    let node = cluster.node_scope(0);
    let roles = [NodeRole::Receiving, NodeRole::WorkProcessing];
    let mut members = vec![Member::new(&cluster.node(0).name, &roles, None)];
    let capability = crate::capability::scope(&node);
    let location = format!("{node}/ReceiveLocation/Orders");
    let mut snapshot = Snapshot::new();
    snapshot.record_health(record(
        capability.clone(),
        &Capability::of(&roles).evidence(),
        Health::Fine,
    ));
    snapshot.record_health(record(location.clone(), "ready", Health::Fine));
    let mut plan = DrawPlan::default();
    same(&mut plan, &snapshot, &root, &members);
    snapshot.record_health(record(location, "network failed", Health::Done));
    same(&mut plan, &snapshot, &root, &members);
    assert!(
        plan.members(&Beneath::of(&snapshot), &root, &members)
            .iter()
            .any(|node| node.evidence == "network failed")
    );
    snapshot.record_health(record(
        format!("{node}/ReceiveLocation/Returns"),
        "ready",
        Health::Fine,
    ));
    same(&mut plan, &snapshot, &root, &members);
    snapshot.record_subscription(Subscription {
        node,
        name: "Route".to_string(),
        ..Subscription::default()
    });
    same(&mut plan, &snapshot, &root, &members);
    snapshot.record_health(record(
        capability,
        &Capability::of(&[NodeRole::Sending]).evidence(),
        Health::Fine,
    ));
    same(&mut plan, &snapshot, &root, &members);
    members.push(Member::new(
        &cluster.node(1).name,
        &[NodeRole::Storage],
        Some(0),
    ));
    same(&mut plan, &snapshot, &root, &members);
    same(
        &mut plan,
        &Snapshot::new(),
        &format!("xmip:///{}", cluster.other()),
        &members,
    );
    same(&mut plan, &snapshot, &root, &members);
}

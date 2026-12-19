//! Reuse an unchanged drawing's scope bindings; read moods and evidence
//! afresh every time. Configuration and record-shape changes rebuild it.

use node::Scope;

use super::{Beneath, HealthRecord, Member, NodeKind, TopologyNode, drawn, members_from, origin};

#[derive(Clone, Debug, Default)]
pub(crate) struct DrawPlan {
    root: String,
    members: Vec<Member>,
    records: Vec<(String, Option<String>)>,
    subscriptions: Vec<(String, String)>,
    nodes: Vec<Bound>,
}

#[derive(Clone, Debug)]
struct Bound {
    node: TopologyNode,
    records: Vec<usize>,
}

fn capability(record: &HealthRecord) -> Option<&str> {
    Scope::new(&record.scope)
        .path()
        .ends_with("/capability")
        .then_some(record.evidence.as_str())
}

impl DrawPlan {
    pub(crate) fn members(
        &mut self,
        beneath: &Beneath<'_>,
        root: &str,
        members: &[Member],
    ) -> Vec<TopologyNode> {
        let snapshot = beneath.snapshot();
        let records: Vec<&HealthRecord> = snapshot.health_records().collect();
        let same = !self.nodes.is_empty()
            && self.root == root
            && self.members == members
            && self.records.len() == records.len()
            && self
                .records
                .iter()
                .zip(&records)
                .all(|((scope, known), current)| {
                    *scope == current.scope && known.as_deref() == capability(current)
                })
            && self
                .subscriptions
                .iter()
                .map(|(node, name)| (node.as_str(), name.as_str()))
                .eq(snapshot
                    .subscriptions()
                    .map(|one| (one.node.as_str(), one.name.as_str())));
        if !same {
            self.root = root.to_string();
            self.members = members.to_vec();
            self.records = records
                .iter()
                .map(|record| (record.scope.clone(), capability(record).map(str::to_string)))
                .collect();
            self.subscriptions = snapshot
                .subscriptions()
                .map(|one| (one.node.clone(), one.name.clone()))
                .collect();
            self.nodes = members_from(beneath, root, members)
                .into_iter()
                .map(|mut node| {
                    let scopes = match node.kind {
                        NodeKind::Cluster => vec![super::node_rollup(root)],
                        NodeKind::Stage => {
                            let parent =
                                node.scope.rsplit_once('/').map_or("", |(parent, _)| parent);
                            Scope::new(&node.scope)
                                .stage()
                                .map_or_else(Vec::new, |stage| {
                                    stage
                                        .kinds()
                                        .iter()
                                        .map(|kind| format!("{parent}/{}", kind.word()))
                                        .collect()
                                })
                        }
                        _ => vec![node.scope.clone()],
                    };
                    let slots = records
                        .iter()
                        .enumerate()
                        .filter_map(|(at, record)| {
                            scopes
                                .iter()
                                .any(|scope| Scope::new(scope).contains(Scope::new(&record.scope)))
                                .then_some(at)
                        })
                        .collect();
                    node.evidence.clear();
                    Bound {
                        node,
                        records: slots,
                    }
                })
                .collect();
        }
        self.nodes
            .iter()
            .map(|bound| {
                let mut node = bound.node.clone();
                let worst = bound
                    .records
                    .iter()
                    .map(|at| records[*at])
                    .min_by(|one, other| one.standing().cmp(&other.standing()));
                (node.state, node.evidence) = drawn(worst, &node.scope);
                if node.kind != NodeKind::Cluster {
                    node.origin = origin(worst);
                }
                node
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;

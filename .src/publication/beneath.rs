//! A node's part of a gathered publication, using the execution tree's one scope rule.

use node::Scope;

use super::Publication;

impl Publication {
    /// Only the records published at or beneath `scope`, with no other node's topology.
    #[must_use]
    pub fn beneath(&self, scope: &str) -> Self {
        let contains = |at: &str| Scope::new(scope).contains(Scope::new(at));
        Self {
            source: self.source.clone(),
            process_populations: self
                .process_populations
                .iter()
                .filter(|item| contains(&item.cluster) || contains(&item.node))
                .cloned()
                .collect(),
            node: scope.to_string(),
            records: self
                .records
                .iter()
                .filter(|item| contains(&item.scope))
                .cloned()
                .collect(),
            counts: self
                .counts
                .iter()
                .filter(|item| contains(&item.scope))
                .cloned()
                .collect(),
            subscriptions: self
                .subscriptions
                .iter()
                .filter(|item| contains(&item.node))
                .cloned()
                .collect(),
            event_subscriptions: self
                .event_subscriptions
                .iter()
                .filter(|item| contains(&item.node))
                .cloned()
                .collect(),
            unheard: self
                .unheard
                .iter()
                .filter(|item| contains(&item.by))
                .cloned()
                .collect(),
            dead_messages: self
                .dead_messages
                .iter()
                .filter(|item| contains(&item.node))
                .cloned()
                .collect(),
            failed_messages: self
                .failed_messages
                .iter()
                .filter(|item| contains(&item.node))
                .cloned()
                .collect(),
            work_process_instances: self
                .work_process_instances
                .iter()
                .filter(|item| contains(&item.node))
                .cloned()
                .collect(),
            deployments: self
                .deployments
                .iter()
                .filter(|item| contains(&item.node))
                .cloned()
                .collect(),
            crossings: self
                .crossings
                .iter()
                .filter(|item| contains(&item.node))
                .cloned()
                .collect(),
            naming: self.naming.clone(),
            run: self.run.clone(),
            topology: None,
        }
    }
}

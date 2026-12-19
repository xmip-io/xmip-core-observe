//! Full-population lifecycle facts, independently of the recent Instance window.

use serde::{Deserialize, Serialize};

/// A configured definition's population read through a monitoring or Storage node.
/// This is independent of the recent Instance list and its execution host.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProcessPopulation {
    /// The observing node, never a claim that it executes this definition.
    pub node: String,
    pub cluster: String,
    pub work_process: String,
    pub lifecycle: Option<ProcessLifecycle>,
}

/// Initial history choices, their shared labels and calendar-day spans.
/// None denotes all captured history; presentation does not preselect a choice.
pub const HISTORY_PERIODS: [(&str, &str, Option<u64>); 4] = [
    ("all", "All captured history", None),
    ("today", "Today (UTC)", Some(1)),
    ("7-days", "7 calendar days (UTC)", Some(7)),
    ("30-days", "30 calendar days (UTC)", Some(30)),
];

/// A Work Process's durable lifecycle projection, shared by its replicas.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProcessLifecycle {
    /// The configured cluster's definition identity, not its hosting node.
    pub definition: String,
    pub observed_unix_nanos: i64,
    /// False when retained Instances predate lifecycle capture. Counts are then
    /// partial and must not be presented as complete cluster totals.
    pub complete: bool,
    /// False where older, already-cleaned-up completion history is unrecoverable.
    #[serde(default)]
    pub history_complete: bool,
    pub since_unix_nanos: i64,
    pub active: u64,
    pub running: u64,
    pub waiting: u64,
    pub suspended: u64,
    pub dismissed: u64,
    /// No default period is selected by the presentation.
    pub history: Vec<CompletionPeriod>,
}

/// A historical count and elapsed durations, never Work Processes per time unit.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompletionPeriod {
    /// `all`, `today`, `7-days`, or `30-days`.
    pub period: String,
    pub label: String,
    pub from_unix_nanos: i64,
    pub to_unix_nanos: i64,
    pub completed: u64,
    pub timed: u64,
    pub mean_nanos: Option<u64>,
    pub shortest_nanos: Option<u64>,
    pub longest_nanos: Option<u64>,
}

#[cfg(test)]
mod tests {
    #[test]
    fn populations_roundtrip_and_merge_without_becoming_execution_windows() {
        use super::{ProcessLifecycle, ProcessPopulation};
        use crate::{Publication, Snapshot};
        let names = configure::fixture::test_cluster();
        let source = names.node_scope(0);
        let population = ProcessPopulation {
            node: source.clone(),
            cluster: names.scope(),
            work_process: "Orders".to_string(),
            lifecycle: Some(ProcessLifecycle {
                definition: "configured".to_string(),
                active: 72,
                ..ProcessLifecycle::default()
            }),
        };
        let mut snapshot = Snapshot::new();
        snapshot.record_process_population(population.clone());
        let publication = Publication::whole("Storage", &source, &snapshot);
        let read = Publication::read(&publication.to_toml().expect("writes")).expect("reads");
        assert_eq!(read.process_populations, [population]);
        assert_eq!(
            read.work_process_instances,
            Vec::<crate::WorkProcessInstances>::new()
        );
        let mut combined = Snapshot::new();
        combined.merge(&read.into_snapshot());
        assert_eq!(combined.process_populations().count(), 1);
        assert_eq!(combined.work_process_instances().count(), 0);
    }
}

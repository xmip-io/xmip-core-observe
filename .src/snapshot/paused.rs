//! An operator's pause of a scope in a snapshot: everything at and beneath
//! it held paused, its state before kept for its resume (`super`).

use node::Scope;

use super::kept::Kept;
use super::{HealthRecord, PAUSED_SEVERITY, Snapshot};
use crate::health::Health;

impl Snapshot {
    /// Pause everything at and beneath a scope. Each affected record is held at
    /// [`PAUSED_SEVERITY`], its prior state kept for resume, and its counts stop.
    /// `who` names the operator, for the evidence line. Returns
    /// how many scopes it paused — zero when the scope names nothing.
    pub fn pause(&mut self, scope: &str, who: &str, now: i64) -> usize {
        let scope = Scope::new(scope);
        let targets: Vec<String> = self
            .health_records()
            .map(|record| &record.scope)
            .filter(|recorded| scope.contains(Scope::new(recorded)))
            .cloned()
            .collect();

        for target in &targets {
            if let Some(record) = self.health.take(target.as_str()) {
                self.paused.replace(record);
            }

            self.health.insert(Kept(HealthRecord {
                scope: target.clone(),
                health: Health::Paused,
                severity: PAUSED_SEVERITY,
                evidence: format!("paused by {who}"),
                observed_unix_nanos: now,
            }));

            self.counts.retain(|counting| counting.0.scope != *target);
        }

        targets.len()
    }

    /// Resume everything at and beneath a scope, putting back the state each
    /// had before it was paused. Returns how many scopes it resumed.
    pub fn resume(&mut self, scope: &str) -> usize {
        let scope = Scope::new(scope);
        let targets: Vec<String> = self
            .paused
            .iter()
            .map(|kept| &kept.0.scope)
            .filter(|recorded| scope.contains(Scope::new(recorded)))
            .cloned()
            .collect();

        for target in &targets {
            if let Some(record) = self.paused.take(target.as_str()) {
                self.health.replace(record);
            }
        }

        targets.len()
    }

    /// Whether a scope is paused — itself or an ancestor of it.
    #[must_use]
    pub fn is_paused(&self, scope: &str) -> bool {
        let scope = Scope::new(scope);
        self.paused
            .iter()
            .any(|paused| Scope::new(&paused.0.scope).contains(scope))
    }
}

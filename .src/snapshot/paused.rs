//! An operator's pause of a snapshot's scopes, and its resume: each record
//! at and beneath the scope moved aside whole, kept for resume, and moved
//! back — never copied, and its scope never written out again as a key.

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
        let within = Scope::new(scope);
        let before: Vec<Kept> = self
            .health
            .extract_if(.., |kept| within.contains(Scope::new(&kept.0.scope)))
            .collect();
        let evidence = format!("paused by {who}");
        for kept in &before {
            let target = kept.0.scope.as_str();
            self.counts.retain(|counting| counting.0.scope != target);
            self.health.insert(Kept(HealthRecord {
                scope: target.to_string(),
                health: Health::Paused,
                severity: PAUSED_SEVERITY,
                evidence: evidence.clone(),
                observed_unix_nanos: now,
            }));
        }
        let paused = before.len();
        for kept in before {
            self.paused.replace(kept);
        }
        paused
    }

    /// Resume everything at and beneath a scope, putting back the state each
    /// had before it was paused. Returns how many scopes it resumed.
    pub fn resume(&mut self, scope: &str) -> usize {
        let within = Scope::new(scope);
        let back: Vec<Kept> = self
            .paused
            .extract_if(.., |kept| within.contains(Scope::new(&kept.0.scope)))
            .collect();
        let resumed = back.len();
        for kept in back {
            self.health.replace(kept);
        }
        resumed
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

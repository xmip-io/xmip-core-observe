//! One configured or observed communication relationship and its measured traffic.

use super::{Origin, Pattern, Relation};
use crate::{health::Health, word};
use serde::{Deserialize, Serialize};
/// One communication relationship, `from` one node id `to` another, and how
/// its two ends are related ([`Relation`]). `rate` is the rise in its volume
/// per second over its publisher's [`super::window::Window`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TopologyLink {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub from: String,
    #[serde(default)]
    pub to: String,
    #[serde(default)]
    pub pattern: Pattern,
    #[serde(default)]
    pub origin: Origin,
    #[serde(default)]
    pub relation: Relation,
    #[serde(default)]
    pub protocol: String,
    #[serde(default = "word::unknown", with = "word")]
    pub state: Health,
    #[serde(default)]
    pub volume: u64,
    #[serde(default)]
    pub rate: f64,
    #[serde(default)]
    pub latency_ms: f64,
    #[serde(default)]
    pub progress: f64,
    #[serde(default)]
    pub attempts: u32,
    #[serde(default)]
    pub evidence: String,
    /// The endpoints a Party's link runs over, by the label each is drawn
    /// with, where it runs over some of its stage's and not all: a Party a
    /// Send Port names, and the numbered one over the Ports left (ADR-0052,
    /// amendment 2026-12-09). Empty, every endpoint the stage holds.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub over: Vec<String>,
    #[serde(default)]
    pub traffic: super::traffic::Traffic,
}

impl TopologyLink {
    /// All of `drawn`, written into what this link holds rather than copied
    /// anew.
    pub(super) fn taken_from(&mut self, drawn: &Self) {
        let Self {
            id,
            from,
            to,
            pattern,
            origin,
            relation,
            protocol,
            state,
            volume,
            rate,
            latency_ms,
            progress,
            attempts,
            evidence,
            over,
            traffic,
        } = drawn;
        self.id.clone_from(id);
        self.from.clone_from(from);
        self.to.clone_from(to);
        self.pattern = *pattern;
        self.origin = *origin;
        self.relation = *relation;
        self.protocol.clone_from(protocol);
        self.state = *state;
        self.volume = *volume;
        self.rate = *rate;
        self.latency_ms = *latency_ms;
        self.progress = *progress;
        self.attempts = *attempts;
        self.evidence.clone_from(evidence);
        self.over.clone_from(over);
        self.traffic = *traffic;
    }
}

//! Traffic measurements attributed to one link, never inferred from node-wide totals.

use serde::{Deserialize, Serialize};

/// Whether the link's volume and rate count Journeys, and its payload throughput.
/// Missing measurements remain unavailable, including publications predating these counters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Traffic {
    /// True only when the link's volume and rate are actual Journey counts.
    pub journeys: bool,
    /// True for measured Streams on an external Party link.
    #[serde(default)]
    pub streams: bool,
    /// Two observations of the same unit provide an interval for the rate.
    pub rate_known: bool,
    /// Payload bytes attributed to this link since its publisher started.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload_bytes: Option<u64>,
    /// Rise in payload bytes per second over the publisher's observation window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload_rate: Option<f64>,
}

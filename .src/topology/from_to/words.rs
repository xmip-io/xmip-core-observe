//! The hops of a path said in words: each hop as a person reads it, and the
//! from, the to, the one line and the whole path every surface says
//! (ADR-0052, amendments 2026-11-11 and 2026-12-09).

use super::{FromTo, Hop, UNROUTED};

impl Hop {
    /// The hop as a person reads it in a from or a to: `Sales orders to ERP
    /// [TX2]`, `TX-Party 1 over file`.
    #[must_use]
    pub fn words(&self) -> String {
        match (self.node.is_empty(), self.transport.is_empty()) {
            (false, _) => format!("{} [{}]", self.name, self.node),
            (true, false) => format!("{} over {}", self.name, self.transport),
            (true, true) => self.name.clone(),
        }
    }
}

/// The hops, with the first as the from and the last of the last kind,
/// reached the same way — over a transport or not — as the to: a node's
/// own hop is never its to.
pub(super) fn said(hops: Vec<Hop>, beneath: bool) -> FromTo {
    let from = hops.first().map(Hop::words).unwrap_or_default();
    let last = hops.last().map(|hop| (hop.kind, hop.transport.is_empty()));
    let to: Vec<String> = hops
        .iter()
        .rev()
        .take_while(|hop| Some((hop.kind, hop.transport.is_empty())) == last)
        .map(Hop::words)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    let to = to.join(", ");
    let line = if hops.is_empty() {
        String::new()
    } else {
        format!("from {from} → to {to}")
    };
    let path = hops.iter().map(Hop::words).collect::<Vec<_>>().join(" → ");
    FromTo {
        from,
        to,
        hops,
        unrouted: UNROUTED,
        line,
        path,
        beneath,
    }
}

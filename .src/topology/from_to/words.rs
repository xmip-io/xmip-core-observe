//! The hops of a path said in words: each hop as a person reads it, and the
//! from, the to, the one line and the whole path every surface says
//! (ADR-0052, amendments 2026-11-11 and 2026-12-09). Each is written once,
//! straight into the text it is part of.

use super::{FromTo, Hop, UNROUTED};

impl Hop {
    /// The hop as a person reads it in a from or a to: `Sales orders to ERP
    /// [TX2]`, `TX-Party 1 over file`.
    #[must_use]
    pub fn words(&self) -> String {
        let mut words = String::new();
        self.write_words(&mut words);
        words
    }

    /// [`Hop::words`], appended to `out`.
    fn write_words(&self, out: &mut String) {
        out.push_str(&self.name);
        if !self.node.is_empty() {
            out.push_str(" [");
            out.push_str(&self.node);
            out.push(']');
        } else if !self.transport.is_empty() {
            out.push_str(" over ");
            out.push_str(&self.transport);
        }
    }
}

/// Each of `hops`' words, `between` each two, appended to `out`.
fn write_joined<'h>(hops: impl Iterator<Item = &'h Hop>, between: &str, out: &mut String) {
    for (at, hop) in hops.enumerate() {
        if at > 0 {
            out.push_str(between);
        }
        hop.write_words(out);
    }
}

/// The hops, with the first as the from and the last of the last kind,
/// reached the same way — over a transport or not — as the to: a node's
/// own hop is never its to.
pub(super) fn said(hops: Vec<Hop>, beneath: bool) -> FromTo {
    let mut from = String::new();
    if let Some(first) = hops.first() {
        first.write_words(&mut from);
    }
    let last = hops.last().map(|hop| (hop.kind, hop.transport.is_empty()));
    let ends = hops
        .iter()
        .rev()
        .take_while(|hop| Some((hop.kind, hop.transport.is_empty())) == last)
        .count();
    let mut to = String::new();
    write_joined(hops.iter().skip(hops.len() - ends), ", ", &mut to);
    let line = if hops.is_empty() {
        String::new()
    } else {
        ["from ", &from, " → to ", &to].concat()
    };
    let mut path = String::new();
    write_joined(hops.iter(), " → ", &mut path);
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

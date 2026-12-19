//! The stages work is handed along between a cluster's members: the one
//! pairing the simulation rig hands work along ([`handed`]). The map uses
//! configured Subscriptions instead of these simulated stage pairings.

use node::Stage;

use super::Member;

/// Every pair of stages work is handed along between `members`: from each
/// that receives to each that processes, and from each that processes to
/// each that sends, in the order they are given — the rig's simulated
/// hand-off (`test/core/system-test`, `handoff.rs`) and the one pairing.
#[must_use]
pub fn handed(members: &[Member]) -> Vec<(String, Stage, String, Stage)> {
    ALONG
        .into_iter()
        .flat_map(|step| paired(members, step, |_, _| true))
        .map(|((sender, from), (receiver, to))| {
            (sender.node.clone(), from, receiver.node.clone(), to)
        })
        .collect()
}

/// The stages work is handed along, each to the next.
const ALONG: [(Stage, Stage); 2] = [
    (Stage::Receive, Stage::Process),
    (Stage::Process, Stage::Send),
];

/// Each member serving `from` paired with each serving `to`, in the order
/// they are given, where `kept` holds of the two.
fn paired(
    members: &[Member],
    (from, to): (Stage, Stage),
    kept: impl Fn(&Member, &Member) -> bool + Copy,
) -> impl Iterator<Item = ((&Member, Stage), (&Member, Stage))> {
    members
        .iter()
        .filter(move |sender| sender.serves(from))
        .flat_map(move |sender| {
            members
                .iter()
                .filter(move |receiver| receiver.serves(to) && kept(sender, receiver))
                .map(move |receiver| ((sender, from), (receiver, to)))
        })
}

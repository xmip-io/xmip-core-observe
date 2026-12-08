//! The stages work is handed along between a cluster's members: the one
//! pairing the rig hands work along ([`handed`]), and the hand-overs the map
//! draws node to node ([`handed_over`]).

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

/// Every hand-over the map draws between two members, node to node: from
/// each serving a stage and not the next to each serving the next and not
/// the one before — receive to process, process to send — or, where no
/// member serves process but one serving every stage, receive to send. A
/// member serving every stage, in the combined lane, keeps each hand-over
/// within itself, and a Storage node is what every hand-over goes through,
/// never an end of one (the owner, 2026-12-05: *Xmip in center and its RX,
/// EX and TXs*).
#[must_use]
pub fn handed_over(members: &[Member]) -> Vec<(&Member, &Member)> {
    let processing = members
        .iter()
        .any(|one| one.serves(Stage::Process) && !one.serves_every_stage());
    let steps: &[(Stage, Stage)] = if processing {
        &ALONG
    } else {
        &[(Stage::Receive, Stage::Send)]
    };
    steps
        .iter()
        .flat_map(|&(from, to)| {
            paired(members, (from, to), move |sender, receiver| {
                !sender.serves(to) && !receiver.serves(from)
            })
        })
        .map(|((sender, _), (receiver, _))| (sender, receiver))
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

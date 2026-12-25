//! The Parties beside what they face, a TX-Party on the left and an
//! RX-Party on the right, kept apart down their side.

use std::collections::HashMap;

use super::{Band, Column, PARTY_GAP, Place, TopologyNode, fraction, place};

/// Each Party beside what it faces: one that sends into the cluster to the
/// left, one delivered to on the right, at the mean height of the things its
/// lines reach, with [`PARTY_GAP`] spacing reduced when the count requires it.
/// The lines and places are each read once, whatever the count of Parties.
pub(super) fn beside(
    parties: &[&TopologyNode],
    places: &[Place],
    lines: &[(&str, &str)],
) -> Vec<Place> {
    let height: HashMap<&str, f64> = places
        .iter()
        .map(|place| (place.id.as_str(), place.y))
        .collect();
    // For each end of a line, whether it sends and the heights it faces.
    let mut facing: HashMap<&str, (bool, Vec<f64>)> = HashMap::new();
    for &(from, to) in lines {
        let sending = facing.entry(from).or_default();
        sending.0 = true;
        if let Some(y) = height.get(to) {
            sending.1.push(*y);
        }
        if let Some(y) = height.get(from) {
            facing.entry(to).or_default().1.push(*y);
        }
    }
    // A change in link order must not change rounding in the mean.
    for party in parties {
        if let Some((_, heights)) = facing.get_mut(party.id.as_str()) {
            heights.sort_unstable_by(f64::total_cmp);
        }
    }
    let mut sides: Vec<Place> = parties
        .iter()
        .map(|party| {
            let (sends, faced) = facing
                .get(party.id.as_str())
                .map_or((false, &[][..]), |(sends, faced)| {
                    (*sends, faced.as_slice())
                });
            let y = if faced.is_empty() {
                0.5
            } else {
                faced.iter().sum::<f64>() / fraction(faced.len())
            };
            let column = if sends {
                Column::TxParty
            } else {
                Column::RxParty
            };
            place(party, (column.x(), y), Band::Path, column)
        })
        .collect();
    for column in [Column::TxParty, Column::RxParty] {
        apart(&mut sides, column);
    }
    if parties.len() > 16 {
        for column in [Column::TxParty, Column::RxParty] {
            compact(&mut sides, column);
        }
    }
    sides
}

/// Dense external sides use up to three columns rather than one long tower.
/// Facing height orders the rows, keeping related machines near each other.
fn compact(sides: &mut [Place], column: Column) {
    let mut side: Vec<&mut Place> = sides
        .iter_mut()
        .filter(|one| one.column == column)
        .collect();
    side.sort_by(|one, other| {
        one.y
            .total_cmp(&other.y)
            .then_with(|| one.id.cmp(&other.id))
    });
    let columns = side.len().div_ceil(8).clamp(1, 3);
    let rows = side.len().div_ceil(columns);
    for (index, one) in side.into_iter().enumerate() {
        let across = fraction(index % columns) * 0.085;
        one.x = if column == Column::TxParty {
            across
        } else {
            1.0 - across
        };
        one.y = if rows <= 1 {
            0.4
        } else {
            0.85 * fraction(index / columns) / fraction(rows - 1)
        };
    }
}

/// The Parties of one side kept apart, up to [`PARTY_GAP`], top to bottom, as
/// near where each would stand as they may be — a run pushed apart stays
/// centered on where its Parties would stand — and inside the unit square.
fn apart(sides: &mut [Place], column: Column) {
    let mut side: Vec<&mut Place> = sides
        .iter_mut()
        .filter(|one| one.column == column)
        .collect();
    side.sort_by(|one, other| {
        one.y
            .total_cmp(&other.y)
            .then_with(|| one.id.cmp(&other.id))
    });
    let wanted: f64 = side.iter().map(|one| one.y).sum::<f64>() / fraction(side.len().max(1));
    let gap = PARTY_GAP.min(1.0 / fraction(side.len().saturating_sub(1).max(1)));
    for index in 1..side.len() {
        let floor = side[index - 1].y + gap;
        if side[index].y < floor {
            side[index].y = floor;
        }
    }
    if let Some(last) = side.last_mut() {
        last.y = last.y.min(1.0);
    }
    for index in (0..side.len().saturating_sub(1)).rev() {
        side[index].y = side[index].y.min(side[index + 1].y - gap);
    }
    let now: f64 = side.iter().map(|one| one.y).sum::<f64>() / fraction(side.len().max(1));
    let first = side.first().map_or(0.0, |first| first.y);
    let last = side.last().map_or(0.0, |last| last.y);
    let up = (now - wanted).min(first).max(last - 1.0);
    for one in &mut side {
        one.y = (one.y - up).clamp(0.0, 1.0);
    }
}

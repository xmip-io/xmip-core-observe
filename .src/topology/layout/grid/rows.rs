//! The rows of a cluster's map, top to bottom: which bands there are, how
//! many rows each takes, and where each row stands in the unit square.

use super::{Band, Column, TopologyNode, fraction};

/// The rows of a cluster's map, top to bottom, and where each stands.
pub(super) struct Rows {
    /// Where each band's first row stands before the map is scaled, and how
    /// many rows it takes.
    first: Vec<(Band, f64, usize)>,
    /// How far down the last row stands before the map is scaled.
    last: f64,
}

impl Rows {
    /// The rows of the bands `stood` fills: the operation band, the path as
    /// many rows as its fullest column, the combined lane and the storage
    /// band, each a row.
    pub(super) fn of(stood: &[(&TopologyNode, Band, Column, f64)]) -> Self {
        let count = |band: Band, column: Option<Column>| {
            stood
                .iter()
                .filter(|one| one.1 == band && column.is_none_or(|column| one.2 == column))
                .count()
        };
        let path = [Column::Receiving, Column::WorkProcessing, Column::Sending]
            .map(|column| count(Band::Path, Some(column)))
            .into_iter()
            .max()
            .unwrap_or(0);
        let mut first = Vec::new();
        let (mut down, mut last) = (0.0, 0.0);
        for (band, rows) in [
            (Band::Operation, count(Band::Operation, None).min(1)),
            (Band::Path, path),
            (Band::Combined, count(Band::Combined, None).min(1)),
            (Band::Storage, count(Band::Storage, None).min(1)),
        ] {
            if rows == 0 {
                continue;
            }
            first.push((band, down, rows));
            last = down + fraction(rows - 1);
            down += fraction(rows);
        }
        Self { first, last }
    }

    /// Where the `index`th of `of` things of one column of `band` stands,
    /// scaled to the unit square: a column with fewer things than its band
    /// has rows centered down them, as the work-processing node stands between
    /// the receiving and the sending nodes.
    pub(super) fn y(&self, band: Band, index: usize, of: usize) -> f64 {
        let at =
            self.first
                .iter()
                .find(|(one, ..)| *one == band)
                .map_or(0.0, |(_, first, rows)| {
                    let centered = (fraction(*rows) - fraction(of)).max(0.0) / 2.0;
                    first + centered + fraction(index)
                });
        if self.last <= f64::EPSILON {
            0.5
        } else {
            at / self.last
        }
    }
}

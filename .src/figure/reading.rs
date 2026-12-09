//! A snapshot read for export once, for every figure ([`super::FIGURES`]):
//! its scopes each once and in order, and each figure's points knowing
//! which of them they are of.

use super::{Figure, Point, Source};
use crate::counted::Counted;
use crate::snapshot::{Count, HealthRecord, Snapshot};

/// A snapshot read for export, in one pass over each of its two maps: the
/// scopes it holds, each once and in order, and each figure's points
/// knowing which of those scopes they are of.
///
/// An export writes figure after figure, and every figure's points carry
/// their scope: asked of the snapshot once per figure, the counts were
/// walked once per kind, sixteen times over, and a scope's text written
/// once per figure it has. Read here
/// once, an exporter writes each scope's text once ([`Reading::scopes`])
/// and each point takes its scope's by [`Point::at`].
#[derive(Debug)]
pub struct Reading<'s> {
    scopes: Vec<&'s str>,
    health: Vec<(&'s HealthRecord, usize)>,
    counts: [Vec<(&'s Count, usize)>; Counted::ALL.len()],
}

impl<'s> Reading<'s> {
    /// Read `snapshot`. Its health and its counts are each in scope order,
    /// so the scopes are the two merged.
    #[must_use]
    pub fn of(snapshot: &'s Snapshot) -> Self {
        let mut health = snapshot.health_records().peekable();
        let mut counts = snapshot.all_counts().peekable();
        let mut reading = Self {
            scopes: Vec::new(),
            health: Vec::new(),
            counts: Default::default(),
        };
        loop {
            let next = match (health.peek(), counts.peek()) {
                (Some(record), Some(count)) => record.scope.as_str().min(count.scope.as_str()),
                (Some(record), None) => record.scope.as_str(),
                (None, Some(count)) => count.scope.as_str(),
                (None, None) => break,
            };
            let at = reading.scopes.len();
            reading.scopes.push(next);
            while let Some(record) = health.next_if(|record| record.scope == next) {
                reading.health.push((record, at));
            }
            while let Some(count) = counts.next_if(|count| count.scope == next) {
                reading.counts[count.counted as usize].push((count, at));
            }
        }
        reading
    }

    /// Every scope the snapshot holds a point of, each once, in order.
    #[must_use]
    pub fn scopes(&self) -> &[&'s str] {
        &self.scopes
    }

    /// The points of `figure`, one per scope, in scope order.
    #[must_use]
    pub fn points(&self, figure: &Figure) -> Points<'_, 's> {
        type Health<'r, 's> = &'r [(&'s HealthRecord, usize)];
        type Counts<'r, 's> = &'r [(&'s Count, usize)];
        let (health, counts): (Health<'_, 's>, Counts<'_, 's>) = match figure.source {
            Source::Mood | Source::Severity => (&self.health, &[]),
            Source::Count(counted) => (&[], &self.counts[counted as usize]),
        };
        Points {
            source: figure.source,
            health: health.iter(),
            counts: counts.iter(),
        }
    }
}

/// The points of one figure in a [`Reading`].
#[derive(Debug)]
pub struct Points<'r, 's> {
    source: Source,
    health: std::slice::Iter<'r, (&'s HealthRecord, usize)>,
    counts: std::slice::Iter<'r, (&'s Count, usize)>,
}

impl<'s> Iterator for Points<'_, 's> {
    type Item = Point<'s>;

    fn next(&mut self) -> Option<Point<'s>> {
        if let Some(&(count, at)) = self.counts.next() {
            return Some(Point {
                scope: &count.scope,
                at,
                mood: None,
                value: count.value,
                start_unix_nanos: count.window_start_unix_nanos,
                time_unix_nanos: count.window_end_unix_nanos,
            });
        }
        let &(record, at) = self.health.next()?;
        Some(Point {
            scope: &record.scope,
            at,
            mood: Some(record.health),
            value: if self.source == Source::Severity {
                u64::from(record.severity)
            } else {
                u64::from(record.health.rank())
            },
            start_unix_nanos: record.observed_unix_nanos,
            time_unix_nanos: record.observed_unix_nanos,
        })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = self.health.len() + self.counts.len();
        (left, Some(left))
    }
}

impl ExactSizeIterator for Points<'_, '_> {}

//! A crowded map may have no clear position for the operation band alone.
//! Separate an obstructing node from a line by sharing the displacement
//! between the node and both ends of the segment. Only accept a fully
//! clear result. The ordinary grid remains the fallback for dense maps.

use super::{Band, Column, PARTY_GAP, Place, fraction};
use crate::topology::layout::geometry::{CLEARANCE, Point, offset};

/// Leave room for a box at the default canvas width. The vertical spacing
/// already used between Parties also separates adjacent rows.
const WIDTH: f64 = 0.17;
const HEIGHT: f64 = PARTY_GAP;
/// A small margin lets successive corrections converge past the threshold.
const TARGET: f64 = CLEARANCE * 1.2;
const PASSES: usize = 64;
const MAX_CHECKS: usize = 64_000;

type Edge = (usize, usize);

pub(super) fn adjust(places: &mut [Place], lines: &[(&str, &str)]) {
    // Bound the entire search, including graphs with many external Parties.
    let budget = MAX_CHECKS / PASSES;
    if lines.is_empty()
        || places.len().saturating_mul(places.len()) > budget
        || places.len().saturating_mul(lines.len()) > 2 * budget
    {
        return;
    }
    let index = |id: &str| places.iter().position(|place| place.id == id);
    let mut edges: Vec<Edge> = lines
        .iter()
        .filter_map(|&(from, to)| {
            let (a, b) = (index(from)?, index(to)?);
            Some((a.min(b), a.max(b)))
        })
        .collect();
    // Reciprocal links share a segment. Work in layout order, independent
    // of the order the publications arrived in.
    edges.sort_unstable();
    edges.dedup();
    if edges.len() * places.len() > budget {
        return;
    }
    let mut points: Vec<Point> = places.iter().map(|p| (p.x, p.y)).collect();
    if clear(&points, &edges) {
        return;
    }
    let bounds = limits(places);
    let columns = path_columns(places);
    // Seed the combined lane at the receiving side, away from radial
    // links through the middle of the grid.
    if let Some(i) = places.iter().position(|p| p.band == Band::Combined) {
        points[i].0 = Column::Receiving.x();
    }
    for _ in 0..PASSES {
        for &(a, b) in &edges {
            separate(&mut points, &bounds, a, b);
        }
        space(places, &mut points);
        center(&columns, &mut points);
        if clear(&points, &edges) && ordered(places, &points) {
            for (place, (x, y)) in places.iter_mut().zip(points) {
                place.x = x;
                place.y = y;
            }
            return;
        }
    }
}

fn clear(points: &[Point], edges: &[Edge]) -> bool {
    edges.iter().all(|&(a, b)| {
        points.iter().enumerate().all(|(i, &point)| {
            if i == a || i == b {
                return true;
            }
            offset(point, points[a], points[b], CLEARANCE)
                .is_none_or(|(_, (x, y))| x * x + y * y >= CLEARANCE * CLEARANCE)
        })
    })
}

struct Limits {
    horizontal: Point,
    vertical: Point,
}

fn limits(places: &[Place]) -> Vec<Limits> {
    let combined = places.iter().find(|p| p.band == Band::Combined);
    let bottom = places
        .iter()
        .filter(|p| p.band == Band::Path && !external(p))
        .map(|p| p.y)
        .fold(0.0, f64::max);
    let split = combined.map_or(1.0, |p| f64::midpoint(bottom, p.y));
    places
        .iter()
        .map(|p| {
            let horizontal = match p.band {
                Band::Path => (p.x, p.x),
                Band::Combined => (Column::Receiving.x(), Column::Sending.x()),
                _ => (0.0, 1.0),
            };
            let vertical = match p.band {
                _ if external(p) => (0.0, 1.0),
                Band::Path => (HEIGHT, (split - HEIGHT / 2.0).max(HEIGHT)),
                Band::Combined => ((split + HEIGHT / 2.0).min(1.0 - HEIGHT), 1.0 - HEIGHT),
                _ => (p.y, p.y),
            };
            Limits {
                horizontal,
                vertical,
            }
        })
        .collect()
}

fn path_columns(places: &[Place]) -> Vec<(usize, usize)> {
    [Column::Receiving, Column::WorkProcessing, Column::Sending]
        .into_iter()
        .filter_map(|column| {
            let belongs = |p: &Place| p.band == Band::Path && p.column == column;
            Some((
                places.iter().position(belongs)?,
                places.iter().rposition(belongs)?,
            ))
        })
        .collect()
}

// Keep the vertical midpoint shared without changing the order of the rows.
fn center(columns: &[(usize, usize)], points: &mut [Point]) {
    if columns.len() < 2 {
        return;
    }
    let middle = columns
        .iter()
        .map(|&(a, b)| points[a].1.midpoint(points[b].1))
        .sum::<f64>()
        / fraction(columns.len());
    for &(a, b) in columns {
        let shift = middle - points[a].1.midpoint(points[b].1);
        points[a].1 += shift;
        if b != a {
            points[b].1 += shift;
        }
    }
}

fn separate(points: &mut [Point], bounds: &[Limits], a: usize, b: usize) {
    let (start, end) = (points[a], points[b]);
    for i in 0..points.len() {
        if i == a || i == b {
            continue;
        }
        let Some((along, (mut x, mut y))) = offset(points[i], start, end, TARGET) else {
            continue;
        };
        let squared = x * x + y * y;
        if squared >= TARGET * TARGET {
            continue;
        }
        let distance = squared.sqrt();
        let mut length = distance;
        if squared <= f64::EPSILON {
            // On the segment itself use its normal, with a stable sign.
            (x, y) = (start.1 - end.1, end.0 - start.0);
            length = x.hypot(y);
            if length <= f64::EPSILON {
                continue;
            }
        }
        // Dampen the correction so two adjacent links do not oscillate.
        // Each endpoint takes its share according to the projection.
        let scale = 0.85 * (TARGET - distance) / length;
        for (index, weight) in [(a, along - 1.0), (b, -along), (i, 1.0)] {
            let limit = &bounds[index];
            let (left, right) = limit.horizontal;
            let (top, bottom) = limit.vertical;
            points[index].0 = (points[index].0 + weight * scale * x).clamp(left, right);
            points[index].1 = (points[index].1 + weight * scale * y).clamp(top, bottom);
        }
    }
}

fn external(p: &Place) -> bool {
    matches!(p.column, Column::TxParty | Column::RxParty)
}

fn space(places: &[Place], points: &mut [Point]) {
    for (i, p) in places.iter().enumerate() {
        for (j, other) in places.iter().enumerate().skip(i + 1) {
            if (p.band, p.column) != (other.band, other.column) {
                continue;
            }
            let (first, last) = points.split_at_mut(j);
            let (a, b, gap) = if p.band == Band::Path {
                if p.y < other.y {
                    (&mut first[i].1, &mut last[0].1, HEIGHT)
                } else {
                    (&mut last[0].1, &mut first[i].1, HEIGHT)
                }
            } else {
                (&mut first[i].0, &mut last[0].0, WIDTH)
            };
            let push = (gap - (*b - *a)) / 2.0;
            if push > 0.0 {
                *a = (*a - push).max(0.0);
                *b = (*b + push).min(1.0);
            }
        }
    }
}

fn ordered(places: &[Place], points: &[Point]) -> bool {
    places.iter().enumerate().all(|(i, p)| {
        let (x, y) = points[i];
        if !(0.0..=1.0).contains(&x) || !(0.0..=1.0).contains(&y) {
            return false;
        }
        (i + 1..places.len()).all(|j| {
            let other = &places[j];
            let dx = points[j].0 - points[i].0;
            let dy = points[j].1 - points[i].1;
            if !external(p)
                && !external(other)
                && p.band != other.band
                && dy * (other.y - p.y) <= 0.0
            {
                return false;
            }
            if p.band == other.band && p.column == other.column {
                if p.band == Band::Path {
                    return dy * (other.y - p.y).signum() >= HEIGHT - f64::EPSILON;
                }
                return dx >= WIDTH - f64::EPSILON;
            }
            dx.abs() >= WIDTH - f64::EPSILON || dy.abs() >= HEIGHT - f64::EPSILON
        })
    })
}

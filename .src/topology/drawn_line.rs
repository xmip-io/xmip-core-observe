//! A line of the map as it is drawn: the way it takes between two boxes and
//! the curve that way is drawn as. A clear way is one smooth curve; a way
//! something stands in goes round it, its corners rounded. The end of a line
//! keeps a small gap to its box, since it has no arrow tip.
//!
//! Coordinates are the drawing's own, y downward, a box named by its center.

use std::fmt::Write as _;

/// How far a line's end keeps from the box it meets.
const GAP: f64 = 4.0;
/// The free way a routed line keeps beside a box it runs down.
const BESIDE: f64 = 20.0;
/// The largest radius a corner is rounded by.
const ROUND: f64 = 48.0;
/// The pieces a curved part is measured in.
const PIECES: u8 = 24;

/// Half the width of the box a thing is drawn as.
pub const HALF_WIDTH: f64 = 56.0;
/// Half the height of the box a thing is drawn as.
pub const HALF_HEIGHT: f64 = 30.0;

/// A point of the drawing.
pub type Point = (f64, f64);

/// A box of the drawing, by its center.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub x: f64,
    pub y: f64,
    pub half_width: f64,
    pub half_height: f64,
    /// Whether it stands outside the frame, as a Party does.
    pub outside: bool,
}

impl Spot {
    /// The box a thing is drawn as, standing at `x` and `y`.
    #[must_use]
    pub const fn drawn((x, y): Point, outside: bool) -> Self {
        Self {
            x,
            y,
            half_width: HALF_WIDTH,
            half_height: HALF_HEIGHT,
            outside,
        }
    }

    /// Where a line from here toward `toward` leaves the box; a box with no
    /// size is a point, which the line meets.
    fn edge(&self, toward: Point) -> Point {
        if self.half_width <= 0.0 || self.half_height <= 0.0 {
            return (self.x, self.y);
        }
        let (dx, dy) = (toward.0 - self.x, toward.1 - self.y);
        let share = |half: f64, way: f64| {
            if way == 0.0 {
                f64::INFINITY
            } else {
                (half + GAP) / way.abs()
            }
        };
        let along = share(self.half_width, dx)
            .min(share(self.half_height, dy))
            .min(1.0);
        (dx.mul_add(along, self.x), dy.mul_add(along, self.y))
    }

    /// Half the room it is given across: its own, and never less than a drawn
    /// box's, so a line beside a point keeps the way it has beside a box.
    const fn wide(&self) -> f64 {
        self.half_width.max(HALF_WIDTH)
    }

    /// Half the room it is given down.
    const fn tall(&self) -> f64 {
        self.half_height.max(HALF_HEIGHT)
    }

    /// Whether it stands in the rectangle `from` and `to` are corners of.
    fn between(&self, from: &Self, to: &Self) -> bool {
        self.x + self.half_width + GAP > from.x.min(to.x)
            && self.x - self.half_width - GAP < from.x.max(to.x)
            && self.y + self.half_height + GAP > from.y.min(to.y)
            && self.y - self.half_height - GAP < from.y.max(to.y)
    }
}

/// One part of a line: straight, or bent toward one point or two.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Part {
    from: Point,
    to: Point,
    bends: Bends,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Bends {
    Straight,
    Corner(Point),
    Smooth(Point, Point),
}

fn between(from: Point, to: Point, along: f64) -> Point {
    (
        (to.0 - from.0).mul_add(along, from.0),
        (to.1 - from.1).mul_add(along, from.1),
    )
}

fn distance(from: Point, to: Point) -> f64 {
    (to.0 - from.0).hypot(to.1 - from.1)
}

impl Part {
    /// The point `along` the part, from 0 to 1.
    fn at(&self, along: f64) -> Point {
        let one = |from, to| between(from, to, along);
        match self.bends {
            Bends::Straight => one(self.from, self.to),
            Bends::Corner(corner) => one(one(self.from, corner), one(corner, self.to)),
            Bends::Smooth(first, second) => {
                let middle = one(first, second);
                one(
                    one(one(self.from, first), middle),
                    one(middle, one(second, self.to)),
                )
            }
        }
    }

    /// The points it is measured by, after its first.
    fn points(&self) -> impl Iterator<Item = Point> {
        let pieces = if self.bends == Bends::Straight {
            1
        } else {
            PIECES
        };
        (1..=pieces).map(move |piece| self.at(f64::from(piece) / f64::from(pieces)))
    }
}

/// A line as it is drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawnLine {
    parts: Vec<Part>,
}

impl DrawnLine {
    /// The line from `from` to `to`, round every one of `others`, the boxes
    /// it does not join.
    #[must_use]
    pub fn new(from: &Spot, to: &Spot, others: &[Spot]) -> Self {
        if !others.iter().any(|other| other.between(from, to)) {
            return Self::smooth(from, to);
        }
        let mut way = vec![(from.x, from.y)];
        way.extend(corners(from, to, others));
        way.push((to.x, to.y));
        way.dedup();
        if let [_, next, ..] = way[..] {
            way[0] = from.edge(next);
        }
        if let [.., before, last] = &mut way[..] {
            *last = to.edge(*before);
        }
        Self::rounded(&way)
    }

    /// The line straight from `from` to `to`, whatever stands between them.
    #[must_use]
    pub fn straight(from: &Spot, to: &Spot) -> Self {
        Self {
            parts: vec![Part {
                from: from.edge((to.x, to.y)),
                to: to.edge((from.x, from.y)),
                bends: Bends::Straight,
            }],
        }
    }

    /// One curve that leaves and arrives straight down, whatever stands
    /// between them.
    #[must_use]
    pub fn down(from: &Spot, to: &Spot) -> Self {
        Self::curved(from, to, false)
    }

    /// One curve, leaving and arriving straight across, or straight down
    /// where the boxes stand above each other.
    fn smooth(from: &Spot, to: &Spot) -> Self {
        let across = from.outside
            || to.outside
            || (to.x - from.x).abs() >= 4.0f64.mul_add(GAP, from.wide() + to.wide());
        Self::curved(from, to, across)
    }

    fn curved(from: &Spot, to: &Spot, across: bool) -> Self {
        let (start, end) = if across {
            (from.edge((to.x, from.y)), to.edge((from.x, to.y)))
        } else {
            (from.edge((from.x, to.y)), to.edge((to.x, from.y)))
        };
        let middle = between(start, end, 0.5);
        let bends = if across {
            Bends::Smooth((middle.0, start.1), (middle.0, end.1))
        } else {
            Bends::Smooth((start.0, middle.1), (end.0, middle.1))
        };
        Self {
            parts: vec![Part {
                from: start,
                to: end,
                bends,
            }],
        }
    }

    /// The way through `way`, each corner rounded.
    fn rounded(way: &[Point]) -> Self {
        let mut parts = Vec::new();
        let mut current = way.first().copied().unwrap_or_default();
        for corner in way.windows(3) {
            let (entering, leaving) = (
                distance(corner[0], corner[1]),
                distance(corner[1], corner[2]),
            );
            let radius = ROUND.min(entering.min(leaving) / 2.0);
            if radius <= 0.0 {
                continue;
            }
            let start = between(corner[1], corner[0], radius / entering);
            let end = between(corner[1], corner[2], radius / leaving);
            if start != current {
                parts.push(Part {
                    from: current,
                    to: start,
                    bends: Bends::Straight,
                });
            }
            parts.push(Part {
                from: start,
                to: end,
                bends: Bends::Corner(corner[1]),
            });
            current = end;
        }
        parts.push(Part {
            from: current,
            to: way.last().copied().unwrap_or_default(),
            bends: Bends::Straight,
        });
        Self { parts }
    }

    /// The line as an SVG path's `d`.
    #[must_use]
    pub fn path(&self) -> String {
        let mut path = String::new();
        let mut write = |word: &str, points: &[Point]| {
            path.push_str(word);
            for (x, y) in points {
                #[expect(
                    clippy::let_underscore_must_use,
                    reason = "writing to a String never fails"
                )]
                let _ = write!(path, " {} {}", rounded(*x), rounded(*y));
            }
        };
        if let Some(first) = self.parts.first() {
            write("M", &[first.from]);
        }
        for part in &self.parts {
            match part.bends {
                Bends::Straight => write(" L", &[part.to]),
                Bends::Corner(corner) => write(" Q", &[corner, part.to]),
                Bends::Smooth(first, second) => write(" C", &[first, second, part.to]),
            }
        }
        path
    }

    /// The point `along` the line by its length, from 0 to 1: where its
    /// words are written.
    #[must_use]
    pub fn at(&self, along: f64) -> Point {
        let points: Vec<Point> = self
            .parts
            .first()
            .map(|part| part.from)
            .into_iter()
            .chain(self.parts.iter().flat_map(Part::points))
            .collect();
        let length: f64 = points
            .windows(2)
            .map(|pair| distance(pair[0], pair[1]))
            .sum();
        let mut left = length * along.clamp(0.0, 1.0);
        for pair in points.windows(2) {
            let piece = distance(pair[0], pair[1]);
            if piece > 0.0 && left <= piece {
                let (x, y) = between(pair[0], pair[1], left / piece);
                return (rounded(x), rounded(y));
            }
            left -= piece;
        }
        points.last().copied().unwrap_or_default()
    }

    /// The left, top, right and bottom the line reaches.
    #[must_use]
    pub fn reach(&self) -> [f64; 4] {
        let points = self.parts.iter().flat_map(Part::points);
        let from = self.parts.first().map_or((0.0, 0.0), |part| part.from);
        points.fold([from.0, from.1, from.0, from.1], |[l, t, r, b], (x, y)| {
            [l.min(x), t.min(y), r.max(x), b.max(y)]
        })
    }
}

/// Two decimals, as the drawing is written.
fn rounded(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// The corners a line from `from` to `to` turns at. A box outside the frame
/// is left below, and joined from below, so the line passes no box beside
/// it; within the frame the line runs halfway between the two, or beneath
/// what stands there.
fn corners(from: &Spot, to: &Spot, others: &[Spot]) -> Vec<Point> {
    let direction = if to.x >= from.x { 1.0 } else { -1.0 };
    let below = |party: &Spot| 3.0f64.mul_add(GAP, party.y + party.tall());
    if from.outside {
        let rail = rail(from, to, others, direction);
        return vec![(from.x, below(from)), (rail, below(from)), (rail, to.y)];
    }
    if to.outside {
        let rail = rail(to, from, others, -direction);
        return vec![(rail, from.y), (rail, below(to)), (to.x, below(to))];
    }
    let inner = |other: &Spot| 2.0f64.mul_add(GAP, other.wide());
    let lowest = others
        .iter()
        .filter(|other| {
            !other.outside
                && other.x > from.x.min(to.x) + inner(other)
                && other.x < from.x.max(to.x) - inner(other)
                && other.y >= from.y.min(to.y) - other.tall()
                && other.y <= from.y.max(to.y) + other.tall()
        })
        .map(|other| other.y + other.tall())
        .reduce(f64::max);
    if let Some(lowest) = lowest {
        let beneath = lowest + 14.0;
        let (left, right) = (
            direction.mul_add(from.wide() + BESIDE, from.x),
            direction.mul_add(-(to.wide() + BESIDE), to.x),
        );
        return vec![
            (left, from.y),
            (left, beneath),
            (right, beneath),
            (right, to.y),
        ];
    }
    let middle = if (to.x - from.x).abs() < from.wide() + to.wide() + 32.0 {
        (from.x + from.wide()).max(to.x + to.wide()) + 28.0
    } else {
        f64::midpoint(from.x, to.x)
    };
    vec![(middle, from.y), (middle, to.y)]
}

/// The free way beside the boxes outside the frame on `party`'s side.
fn rail(party: &Spot, inner: &Spot, others: &[Spot], direction: f64) -> f64 {
    let nearest = others
        .iter()
        .filter(|other| other.outside && (inner.x - other.x) * direction > 0.0)
        .map(|other| other.x * direction)
        .fold(party.x * direction, f64::max);
    direction * (nearest + party.wide() + BESIDE)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: f64, y: f64) -> Spot {
        Spot::drawn((x, y), false)
    }

    #[test]
    fn a_clear_way_is_one_curve_that_keeps_a_gap_to_both_boxes() {
        let line = DrawnLine::new(&at(0.0, 0.0), &at(300.0, 100.0), &[]);
        assert_eq!(line.path(), "M 60 0 C 150 0 150 100 240 100");
        assert_eq!(line.at(0.5), (150.0, 50.0));
        assert_eq!(line.reach(), [60.0, 0.0, 240.0, 100.0]);

        let down = DrawnLine::new(&at(0.0, 0.0), &at(0.0, 200.0), &[]);
        assert_eq!(down.path(), "M 0 34 C 0 100 0 100 0 166");
    }

    #[test]
    fn a_line_asked_for_straight_or_down_is_drawn_so_and_a_point_is_met() {
        let point = Spot {
            half_width: 0.0,
            half_height: 0.0,
            ..at(0.0, 0.0)
        };
        let down = DrawnLine::down(&point, &at(300.0, 200.0));
        assert_eq!(down.path(), "M 0 0 C 0 83 300 83 300 166");
        let straight = DrawnLine::straight(&at(0.0, 0.0), &at(300.0, 0.0));
        assert_eq!(straight.path(), "M 60 0 L 240 0");
    }

    #[test]
    fn a_box_in_the_way_is_passed_beneath_with_rounded_corners() {
        let standing = at(200.0, 0.0);
        let line = DrawnLine::new(&at(0.0, 0.0), &at(400.0, 0.0), &[standing]);
        assert!(line.path().contains(" Q "), "{}", line.path());
        for step in 0..=100_u8 {
            let (x, y) = line.at(f64::from(step) / 100.0);
            assert!(
                (x - standing.x).abs() >= HALF_WIDTH || (y - standing.y).abs() >= HALF_HEIGHT,
                "{x} {y}"
            );
        }
    }

    #[test]
    fn a_frame_in_the_way_is_passed_beneath_whatever_its_size() {
        let frame = |x: f64, half_width: f64, half_height: f64| Spot {
            half_width,
            half_height,
            ..at(x, 0.0)
        };
        let standing = frame(700.0, 320.0, 150.0);
        let ends = [frame(0.0, 160.0, 70.0), frame(1400.0, 160.0, 70.0)];
        let line = DrawnLine::new(&ends[0], &ends[1], &[standing]);
        for step in 0..=100_u8 {
            let (x, y) = line.at(f64::from(step) / 100.0);
            assert!((x - 700.0).abs() >= 320.0 || y >= 150.0, "{x} {y}");
        }
    }

    #[test]
    fn a_party_is_left_beneath_its_box_where_another_stands_beside_it() {
        let party = Spot::drawn((0.0, 0.0), true);
        let beside = Spot::drawn((144.0, 0.0), true);
        let line = DrawnLine::new(&party, &at(400.0, 100.0), &[beside]);
        assert!(line.path().starts_with("M 0 34 "), "{}", line.path());
        let back = DrawnLine::new(&at(400.0, 100.0), &party, &[beside]);
        assert_ne!(back.path(), line.path());
    }

    #[test]
    fn boxes_on_one_spot_and_numbers_that_are_none_draw_without_a_panic() {
        let one = at(5.0, 5.0);
        assert!(DrawnLine::new(&one, &one, &[]).path().starts_with('M'));
        assert!(DrawnLine::new(&one, &one, &[one]).path().starts_with('M'));
        let none = at(f64::NAN, f64::INFINITY);
        assert!(DrawnLine::new(&none, &one, &[one]).path().starts_with('M'));
    }
}

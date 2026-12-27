//! Keeps the strands of the line apart.
//!
//! The line is a way around the silhouette and through all channels, with strokes that stand on it.
//! Two strokes of one row are parallel. Any other two that come too close to each other both get shorter,
//! and so does a stroke that comes too close to the way. A shorter stroke is a part of the longer one, so nothing else gets closer by that.
use crate::fill::{Slim, fill};
use crate::frame::Bar;
use crate::hand::Dot;
use crate::real::{Path, Real, Spot};
use crate::row::{Row, STROKE};
use crate::style::*;

/// A stroke on a row at `x`, which stands at some height or hangs there.
pub struct Stroke {
    pub row: Row,
    pub x: Real,
    pub foot: Real,
    pub hangs: bool,
    /// Whether the way goes against the row.
    pub back: bool,
    pub long: Real,
    /// How long it may get where there is place.
    pub most: Real,
}

/// The way as it is walked, with all strokes on it.
pub enum Step {
    Go(Spot),
    Stroke(Stroke),
}

impl Step {
    /// The same step on a page where the box is so much larger.
    pub fn zoomed(self, zoom: f64) -> Self {
        match self {
            Step::Go(to) => Step::Go(Spot::ZERO.go(to, zoom)),
            Step::Stroke(Stroke { row, x, foot, hangs, back, long, most }) => {
                Step::Stroke(Stroke { row: row.zoomed(zoom), x: x * zoom, foot: foot * zoom, hangs, back, long: long * zoom, most: most * zoom })
            }
        }
    }
}

/// All places up to the ends of `sides` before and after the middle.
#[derive(Clone, Copy)]
struct Piece {
    middle: Spot,
    sides: [Spot; 2],
}

impl Piece {
    fn new(from: Spot, to: Spot, side: Spot) -> Self {
        Piece { middle: from.mix(to, 0.5), sides: [Spot::ZERO.go(to - from, 0.5), side] }
    }

    fn zone(&self) -> Zone {
        let corner = |[one, two]: [f64; 2]| Zone::new(self.middle.go(self.sides[0], one).go(self.sides[1], two));
        [[1.0, 1.0], [1.0, -1.0], [-1.0, 1.0], [-1.0, -1.0]].map(corner).into_iter().reduce(Zone::with).unwrap()
    }

    /// How far two pieces are from each other, but no more than `CLEAR`, and nothing if they touch.
    ///
    /// Seen along any direction they are at most so far apart as they are, and along the shortest way between them exactly so far.
    /// This way is across one of their sides or leads from corner to corner.
    fn apart(&self, other: &Piece) -> Real {
        let between = other.middle - self.middle;
        let sides = [self.sides[0], self.sides[1], other.sides[0], other.sides[1]];
        let missing = |along: Spot| sides.iter().map(|side| side.dot(along).abs()).sum::<Real>() - between.dot(along).abs() + CLEAR;
        let across = sides.iter().map(|side| missing(side.unit().left())).fold(Real::new(CLEAR), Real::min);
        let corner = |n: usize| (0..4).fold(between, |way, side| way.go(sides[side], if n >> side & 1 == 0 { 1.0 } else { -1.0 }));
        -across.up_to(|_| (0..16).map(|n| missing(corner(n).unit())).fold(across, Real::min)) + CLEAR
    }
}

/// An upright box around something, to see at a glance that it is far away.
#[derive(Clone, Copy)]
struct Zone {
    low: Spot,
    high: Spot,
}

impl Zone {
    fn new(place: Spot) -> Self {
        Zone { low: place, high: place }
    }

    fn with(self, other: Zone) -> Self {
        let low = Spot { x: self.low.x.min(other.low.x), y: self.low.y.min(other.low.y) };
        Zone { low, high: Spot { x: self.high.x.max(other.high.x), y: self.high.y.max(other.high.y) } }
    }

    /// Whether something in these two may be so close to each other that it matters.
    fn meets(&self, other: &Zone) -> bool {
        let [one, two] = [self.low - other.high, other.low - self.high];
        (-one.x.max(two.x).max(one.y.max(two.y)) + CLEAR).is_too_close()
    }
}

/// A side of the way between two corners of it.
struct Side {
    from: Spot,
    run: Spot,
    /// How far along the whole way it begins and ends.
    ways: [Real; 2],
    zone: Zone,
    /// The same with its strokes.
    around: Zone,
    strokes: Vec<Stood>,
}

impl Side {
    /// What lies between two places on it.
    fn piece(&self, ways: [Real; 2]) -> Piece {
        let [from, to] = ways.map(|way| self.from.go(self.run, way));
        Piece::new(from, to, Spot::ZERO)
    }
}

/// A stroke, and what is known about it before the others are looked at.
struct Stood {
    at: usize,
    long: Real,
    /// Where on the whole way the middle of it stands, and how far it goes to both sides from there.
    way: Real,
    wide: Real,
    /// The whole stroke, and what is left of it above its foot.
    pieces: [[Piece; 2]; 2],
    zone: Zone,
}

impl Stroke {
    /// Where it is so far from its foot.
    pub fn up(&self, far: Real) -> Real {
        self.foot + if self.hangs { -far } else { far }
    }

    fn around(&self, slim: Slim) -> [(Spot, Real); STROKE] {
        let mut places = self.row.stroke(self.x, self.foot, self.up(self.long), self.hangs, slim);
        if self.back {
            places.reverse();
        }
        places
    }

    fn stood(&self, at: usize, from: Spot, way: Real) -> Stood {
        let wide = self.row.pitch * 0.25;
        let side = Spot::ZERO.go(self.row.run, wide);
        let place = |high: Real| self.row.place(self.x + self.row.sway(high), high);
        let pieces = [Real::ZERO, self.long.min(FREE)].map(|from| {
            let [low, high] = [self.up(from), self.up(self.long)];
            let knee = self.row.knee_between(low, high);
            [Piece::new(place(low), place(knee), side), Piece::new(place(knee), place(high), side)]
        });
        let zone = pieces[0].iter().map(Piece::zone).reduce(Zone::with).unwrap();
        Stood { at, long: self.long, way: way + (place(self.foot) - from).norm(), wide, pieces, zone }
    }
}

fn least(one: &[Piece], two: &[Piece]) -> Real {
    one.iter().flat_map(|one| two.iter().map(|two| one.apart(two))).fold(Real::new(FAR), Real::min)
}

/// One for two pieces that are far enough apart, and zero if they are too close.
fn share(apart: Real) -> Real {
    ((apart - CLOSE) * (1.0 / (CLEAR - CLOSE))).ramp()
}

impl Stood {
    /// How long it may be next to a side. Its foot may be close to what is next to it on the way.
    ///
    /// Only places count here, so it is all the same how the way is cut into sides.
    fn beside(&self, side: &Side, all: Real) -> Real {
        let above = least(&self.pieces[1], &[side.piece([Real::ZERO, side.ways[1] - side.ways[0]])]);
        // The way is closed, so it leads on to the stroke from both ends.
        let far = [Real::ZERO, all].into_iter().filter_map(|turn| {
            let ways = [(side.ways[0] + turn).max(self.way + NEXT), (side.ways[1] + turn).min(self.way + all - NEXT)];
            (ways[1] - ways[0]).grows(|| Some(side.piece(ways.map(|way| way - turn - side.ways[0]))))
        });
        let whole = far.map(|piece| least(&self.pieces[0], &[piece])).fold(Real::new(FAR), Real::min);
        self.long.min(FREE).mix(self.long, share(above)).min(self.long * share(whole))
    }

    /// How long it may be next to another stroke. One that is born changes nothing: it is a place on its side, and counts no more than that.
    fn next_to(&self, other: &Stood, all: Real) -> Real {
        let [whole, above] = [0, 1].map(|n| least(&self.pieces[n], &other.pieces[0]));
        let between = (self.way - other.way).abs();
        let far = ((between.min(all - between) - other.wide - NEXT) * (1.0 / FREE)).ramp();
        self.long.min(FREE).mix(self.long, share(above)).min(self.long.mix(self.long * share(whole), far))
    }
}

fn walk(steps: &[Step]) -> Vec<Side> {
    let mut sides = Vec::new();
    let mut way = Real::ZERO;
    let mut from = None;
    let mut strokes: Vec<Stood> = Vec::new();
    for (at, step) in steps.iter().enumerate() {
        match (step, from) {
            (Step::Go(to), None) => from = Some(*to),
            (Step::Go(to), Some(begin)) => {
                let long = (*to - begin).norm();
                let strokes = std::mem::take(&mut strokes);
                sides.extend(long.grows(|| {
                    let zone = Zone::new(begin).with(Zone::new(*to));
                    let around = strokes.iter().map(|stroke| stroke.zone).fold(zone, Zone::with);
                    Some(Side { from: begin, run: (*to - begin).unit(), ways: [way, way + long], zone, around, strokes })
                }));
                (way, from) = (way + long, Some(*to));
            }
            (Step::Stroke(stroke), Some(begin)) => strokes.push(stroke.stood(at, begin, way)),
            (Step::Stroke(_), None) => {}
        }
    }
    sides
}

/// The finished line.
pub fn apart(steps: Vec<Step>, bars: &[Bar]) -> Vec<Dot> {
    let sides = walk(&steps);
    let all = sides[sides.len() - 1].ways[1];
    let mut long: Vec<Real> = steps.iter().map(|step| if let Step::Stroke(stroke) = step { stroke.long } else { Real::ZERO }).collect();
    for (n, own) in sides.iter().enumerate() {
        // Its own side is never in the way: more than `NEXT` from its foot a stroke that leans is already high above it.
        for other in (0..sides.len()).filter(|&m| m != n).map(|m| &sides[m]).filter(|other| own.around.meets(&other.around)) {
            for stroke in own.strokes.iter().filter(|stroke| stroke.zone.meets(&other.around)) {
                if stroke.zone.meets(&other.zone) {
                    long[stroke.at] = long[stroke.at].min(stroke.beside(other, all));
                }
                for next in other.strokes.iter().filter(|next| stroke.zone.meets(&next.zone)) {
                    long[stroke.at] = long[stroke.at].min(stroke.next_to(next, all));
                }
            }
        }
    }
    let slims = fill(&steps, &mut long, bars);
    let mut line = Path::new();
    for ((step, long), slim) in steps.into_iter().zip(long).zip(slims) {
        match step {
            Step::Go(to) => line.go(to),
            Step::Stroke(stroke) => line.detour(long, || Stroke { long, ..stroke }.around(slim)),
        }
    }
    line.dots()
}

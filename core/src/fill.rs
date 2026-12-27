//! Lets the line wobble into the empty places of the figure.
//!
//! The rows are laid out by rules, and where they meet, the rules leave some places to nobody. Here every stroke grows on
//! while it is inside of the figure and far enough from the rest of the line as it really is.
//! All of them grow at the same time and equally fast, so it does not matter which one is asked first.
use crate::apart::{Step, Stroke};
use crate::channel::free;
use crate::frame::Bar;
use crate::real::{Real, Spot};
use crate::row::STROKE;
use crate::style::*;

/// Those that hang belong to a row that goes on there, so they grow first and all of them only then.
/// With every round more it takes less of a turn until a stroke is long, because each one is told by the others.
const ROUNDS: usize = 2;
/// How far apart the places are where it is looked for room, which is less than a stroke is wide, and how many of them there are at most.
const STEP: f64 = 2.4;
const STEPS: usize = 200;
/// How many of them are looked at together first.
const BUNDLE: usize = 8;
/// In how many places it is looked at how thin it has to be.
const LOOKS: usize = 8;
/// How much room counts, so that a little of it is enough to go on.
const SHARP: f64 = 2.0;
/// How fast a stroke that is just long enough to be seen gets as long as there is room.
const BORN: f64 = 2.0;

/// A straight piece of the line, or of a stroke with half of its width.
#[derive(Clone, Copy)]
struct Strand {
    from: Spot,
    to: Spot,
    wide: Real,
}

impl Strand {
    fn away(&self, p: Spot) -> Real {
        let run = self.to - self.from;
        let share = (p - self.from).dot(run).over(run.dot(run), 1e-9).ramp();
        (p - self.from.go(run, share)).norm() - self.wide
    }

    /// Whether it may matter to what stays in an upright box.
    fn is_near(&self, zone: &Strand) -> bool {
        let aside = |from: Real, to: Real, low: Real, high: Real| (from.min(to) - high).max(low - from.max(to));
        let aside = aside(self.from.x, self.to.x, zone.from.x, zone.to.x).max(aside(self.from.y, self.to.y, zone.from.y, zone.to.y));
        (self.wide + zone.wide + NEAR - aside).is_too_close()
    }

    /// The upright box around two of them.
    fn with(self, other: Strand) -> Strand {
        let low = |one: Spot, two: Spot| Spot { x: one.x.min(two.x), y: one.y.min(two.y) };
        let high = |one: Spot, two: Spot| Spot { x: one.x.max(two.x), y: one.y.max(two.y) };
        Strand { from: low(low(self.from, self.to), low(other.from, other.to)), to: high(high(self.from, self.to), high(other.from, other.to)), wide: self.wide.max(other.wide) }
    }
}

/// Many strands in the order of the way, so that those next to each other are near each other, and boxes around a few of them at once.
struct Crowd {
    strands: Vec<Strand>,
    bundles: Vec<Strand>,
}

impl Crowd {
    fn new(strands: Vec<Strand>) -> Self {
        let bundles = strands.chunks(BUNDLE).map(|bundle| bundle.iter().fold(bundle[0], |all, strand| all.with(*strand))).collect();
        Crowd { strands, bundles }
    }

    /// Which of them may matter to what stays in an upright box, except `own`.
    fn near(&self, zone: &Strand, own: usize) -> Vec<usize> {
        let bundles = self.strands.chunks(BUNDLE).zip(&self.bundles).enumerate().filter(|(_, (_, bundle))| bundle.is_near(zone));
        let strands = bundles.flat_map(|(at, (strands, _))| strands.iter().enumerate().map(move |(n, strand)| (at * BUNDLE + n, strand)));
        strands.filter(|(n, strand)| *n != own && strand.is_near(zone)).map(|(n, _)| n).collect()
    }
}

/// A stroke as it is drawn when it is so long.
#[derive(Clone, Copy)]
struct Drawn {
    long: Real,
    /// Each with how far from the foot it begins and ends.
    strands: [([Real; 2], Strand); STROKE / 2 - 1],
    /// From one corner to the other of an upright box around it.
    zone: Strand,
}

impl Drawn {
    fn new(long: Real, strands: [([Real; 2], Strand); STROKE / 2 - 1]) -> Self {
        Drawn { long, strands, zone: strands.iter().fold(strands[0].1, |zone, (_, strand)| zone.with(*strand)) }
    }

    /// No less than this is a place away from it, and this is quickly told.
    fn least_away(&self, p: Spot) -> Real {
        let Strand { from, to, wide } = self.zone;
        (from.x - p.x).max(p.x - to.x).max((from.y - p.y).max(p.y - to.y)) - wide
    }

    /// How far a place is from what is drawn of it up to some height. While that is nothing it is in nobody's way.
    fn away(&self, high: Real, p: Spot) -> Real {
        let long = self.long.min(high);
        let (_, least) = self.strands.iter().fold((self.strands[0].1.from, Real::new(FAR)), |(from, least), ([begin, end], strand)| {
            let to = from.go(strand.to - strand.from, (long - *begin).over(*end - *begin, 1e-9).ramp());
            (to, least.min(Strand { from, to, ..*strand }.away(p)))
        });
        least + (-long + 1.0).max(0.0) * NEAR
    }
}

impl Stroke {
    /// Half of its width where it goes along `run`. The more a stroke leans there, the thinner it is.
    fn half(&self, run: Spot) -> Real {
        run.cross(self.row.run).abs().over(run.norm(), 1.0) * self.row.pitch * 0.25
    }

    fn spot(&self, far: Real) -> Spot {
        let high = self.up(far);
        self.row.place(self.x + self.row.sway(high), high)
    }

    fn drawn(&self, long: Real) -> Drawn {
        let far = self.row.heights(self.foot, self.up(long)).map(|high| (high - self.foot).abs());
        let spots = far.map(|far| self.spot(far));
        Drawn::new(long, std::array::from_fn(|n| ([far[n], far[n + 1]], Strand { from: spots[n], to: spots[n + 1], wide: self.half(spots[n + 1] - spots[n]) })))
    }

    /// How long it gets when it grows on from `long` while there is room, next to `sides` and to others.
    /// These are `away` from it at each height, if that is less than what `away` is told.
    fn grown(&self, long: Real, most: Real, bars: &[Bar], sides: &[Strand], away: impl Fn(Real, Spot, Real) -> Real) -> Real {
        // The way to what is a bit outside of the figure may begin there.
        let outside = Bar::beyond(bars, self.spot(Real::ZERO)).max(if self.hangs { SPAN } else { 0.0 });
        let room = |more: Real| {
            let high = long + more;
            let p = self.spot(high);
            let inside = -Bar::beyond(bars, p) + (outside - high * 0.5).max(0.0) + EDGE;
            let least = self.half_at(high) * THINNEST;
            inside.min(self.gap(high, p, least, inside + least, sides, |most| away(high, p, most)) - least)
        };
        long + (most - long).up_to(|more| free(Real::new(STEP * STEPS as f64), STEPS, more, |far| room(far) * SHARP))
    }

    fn half_at(&self, high: Real) -> Real {
        self.half(self.spot(high) - self.spot(high - 1.0))
    }

    /// How wide half of it may be at some height, between `sides` and what is `away` from it, from the `least` that it has to be up to the `most` that matters.
    fn gap(&self, high: Real, p: Spot, least: Real, most: Real, sides: &[Strand], away: impl Fn(Real) -> Real) -> Real {
        // Near its foot it is close to what is next to it on the way.
        let near = (-high * 0.5 + least + GAPS + 0.5).max(0.0);
        away(sides.iter().map(|side| side.away(p) + near).fold(most + GAPS, Real::min)) - GAPS
    }
}

/// How a stroke gets thinner where it has grown into a narrow place: from which length on, and how much of its width is left.
#[derive(Clone, Copy)]
pub struct Slim {
    from: Real,
    share: Real,
}

impl Slim {
    pub fn at(&self, far: Real) -> Real {
        Real::new(1.0).mix(self.share, ((far - self.from) * (1.0 / FREE)).ramp())
    }
}

/// Makes strokes longer where there is place for that. A stroke of no length may become one, but only if it gets long enough to be seen as one.
/// Tells how thin each of them gets by that.
pub fn fill(steps: &[Step], long: &mut [Real], bars: &[Bar]) -> Vec<Slim> {
    let mut sides: Vec<Strand> = Vec::new();
    let mut strokes: Vec<(usize, usize, &Stroke)> = Vec::new();
    let mut from = None;
    for (at, step) in steps.iter().enumerate() {
        match step {
            Step::Go(to) => {
                sides.extend(from.map(|from| Strand { from, to: *to, wide: Real::ZERO }));
                from = Some(*to);
            }
            Step::Stroke(stroke) => strokes.push((at, sides.len(), stroke)),
        }
    }
    // Inside of the figure is all that has to be looked at any closer.
    let most: Vec<Real> = strokes.iter().map(|(at, _, stroke)| stroke.grown(long[*at], stroke.most, bars, &[], |_, _, most| most)).collect();
    let zones = Crowd::new(strokes.iter().zip(&most).map(|((_, _, stroke), most)| stroke.drawn(*most).zone).collect());
    let sides = Crowd::new(sides);
    let around = |n: usize| {
        let zone = &zones.strands[n];
        let near: Vec<Strand> = sides.near(zone, strokes[n].1).into_iter().map(|side| sides.strands[side]).collect();
        (near, zones.near(zone, n))
    };
    let growing: Vec<_> = (0..strokes.len()).filter(|&n| (most[n] - long[strokes[n].0]).is_too_close()).map(|n| (n, around(n))).collect();
    let mut slims: Vec<Slim> = long.iter().map(|long| Slim { from: *long, share: Real::new(1.0) }).collect();
    let drawn = |now: &[Real]| -> Vec<Drawn> { strokes.iter().zip(now).map(|((_, _, stroke), long)| stroke.drawn(*long)).collect() };
    let nearest = |drawn: &[Drawn], others: &[usize], p: Spot, most: Real, high: &dyn Fn(usize) -> Real| {
        others.iter().fold(most, |most, &m| most.least(1, |_| drawn[m].least_away(p), |_| drawn[m].away(high(m), p)))
    };
    for round in 0..ROUNDS {
        let growing: Vec<_> = growing.iter().filter(|(n, _)| round > 0 || strokes[*n].2.hangs).collect();
        let now: Vec<Real> = strokes.iter().map(|(at, _, _)| long[*at]).collect();
        let mut drawn = drawn(&now);
        let alone: Vec<Real> = growing.iter().map(|(n, (sides, others))| strokes[*n].2.grown(now[*n], most[*n], bars, sides, |_, p, most| nearest(&drawn, others, p, most, &|m| now[m]))).collect();
        for ((n, _), alone) in growing.iter().zip(&alone) {
            drawn[*n] = strokes[*n].2.drawn(*alone);
        }
        for ((n, (sides, others)), alone) in growing.iter().zip(&alone) {
            let together = strokes[*n].2.grown(now[*n], *alone, bars, sides, |high, p, most| nearest(&drawn, others, p, most, &|m| now[m].max(high)));
            long[strokes[*n].0] = now[*n].max(((together - SEEN) * BORN).min(together));
        }
    }
    let now: Vec<Real> = strokes.iter().map(|(at, _, _)| long[*at]).collect();
    let drawn = drawn(&now);
    for (n, (sides, others)) in &growing {
        let (at, _, stroke) = strokes[*n];
        let share = |part: usize| {
            let high = slims[at].from.mix(now[*n], Real::new(part as f64 / LOOKS as f64));
            let p = stroke.spot(high);
            let whole = stroke.half_at(high);
            stroke.gap(high, p, whole * THINNEST, whole, sides, |most| nearest(&drawn, others, p, most, &|m| now[m])).over(whole, 0.1)
        };
        slims[at].share = (1..=LOOKS).map(share).fold(Real::new(1.0), Real::min).max(THINNEST);
    }
    slims
}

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

/// How often all of them grow. What gives way to one that then stops early gets its place the next time.
const ROUNDS: usize = 2;
/// How far apart the places are where it is looked for room, which is less than a stroke is wide, and how many of them there are at most.
const STEP: f64 = 2.4;
const STEPS: usize = 200;
/// In how many places it is looked at how thin it has to be.
const LOOKS: usize = 8;
/// How much room counts, so that a little of it is enough to go on.
const SHARP: f64 = 4.0;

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
}

/// A stroke as it is drawn when it is so long.
#[derive(Clone, Copy)]
struct Drawn {
    long: Real,
    /// Each with how far from the foot it begins and ends.
    strands: [([Real; 2], Strand); STROKE / 2 - 1],
}

impl Drawn {
    /// From one corner to the other of an upright box around it.
    fn zone(&self) -> Strand {
        let (_, first) = self.strands[0];
        self.strands.iter().fold(first, |zone, (_, strand)| {
            let low = |one: Spot, two: Spot| Spot { x: one.x.min(two.x), y: one.y.min(two.y) };
            let high = |one: Spot, two: Spot| Spot { x: one.x.max(two.x), y: one.y.max(two.y) };
            Strand { from: low(low(zone.from, zone.to), low(strand.from, strand.to)), to: high(high(zone.from, zone.to), high(strand.from, strand.to)), wide: zone.wide.max(strand.wide) }
        })
    }

    /// How far a place is from what is drawn of it up to some height. While that is nothing it is in nobody's way.
    fn away(&self, high: Real, p: Spot) -> Real {
        let long = self.long.min(high);
        let part = |([begin, end], strand): &([Real; 2], Strand)| {
            let share = (long - *begin).over(*end - *begin, 1e-9).ramp();
            Strand { to: strand.from.mix(strand.to, share), ..*strand }.away(p).max((*begin - long) * NEAR)
        };
        self.strands.iter().map(part).fold(Real::new(FAR), Real::min) + (-long * (1.0 / FREE) + 1.0).max(0.0) * NEAR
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
        Drawn { long, strands: std::array::from_fn(|n| ([far[n], far[n + 1]], Strand { from: spots[n], to: spots[n + 1], wide: self.half(spots[n + 1] - spots[n]) })) }
    }

    /// How long it gets when it grows on from `long` while there is room, next to `sides` and to others that are `away` from it at each height.
    fn grown(&self, long: Real, most: Real, bars: &[Bar], sides: &[Strand], away: impl Fn(Real, Spot) -> Real) -> Real {
        // The way to what is a bit outside of the figure may begin there.
        let outside = Bar::beyond(bars, self.spot(Real::ZERO)).max(if self.hangs { SPAN } else { 0.0 });
        let room = |more: Real| {
            let high = long + more;
            let p = self.spot(high);
            let inside = -Bar::beyond(bars, p) + (outside - high * 0.5).max(0.0) + EDGE;
            inside.min(self.gap(high, p, sides, away(high, p)) - self.half_at(high) * THINNEST)
        };
        long + (most - long).up_to(|more| free(Real::new(STEP * STEPS as f64), STEPS, more, |far| room(far) * SHARP))
    }

    fn half_at(&self, high: Real) -> Real {
        self.half(self.spot(high) - self.spot(high - 1.0))
    }

    /// How wide half of it may be at some height, between `sides` and what is `away` from it.
    fn gap(&self, high: Real, p: Spot, sides: &[Strand], away: Real) -> Real {
        // Near its foot it is close to what is next to it on the way.
        let near = (-high * 0.5 + self.half_at(high) * THINNEST + GAPS + 0.5).max(0.0);
        away.min(sides.iter().map(|side| side.away(p)).fold(Real::new(NEAR), Real::min) + near) - GAPS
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
    let most: Vec<Real> = strokes.iter().map(|(at, _, stroke)| stroke.grown(long[*at], stroke.most, bars, &[], |_, _| Real::new(FAR))).collect();
    let zones: Vec<Strand> = strokes.iter().zip(&most).map(|((_, _, stroke), most)| stroke.drawn(*most).zone()).collect();
    let around = |n: usize| {
        let own = strokes[n].1;
        let near = |strand: &Strand| strand.is_near(&zones[n]);
        let sides: Vec<Strand> = sides.iter().enumerate().filter(|(side, strand)| *side != own && near(strand)).map(|(_, strand)| *strand).collect();
        let others: Vec<usize> = (0..strokes.len()).filter(|&m| m != n && near(&zones[m])).collect();
        (sides, others)
    };
    let growing: Vec<_> = (0..strokes.len()).filter(|&n| (most[n] - long[strokes[n].0]).is_too_close()).map(|n| (n, around(n))).collect();
    let mut slims: Vec<Slim> = long.iter().map(|long| Slim { from: *long, share: Real::new(1.0) }).collect();
    let drawn = |now: &[Real]| -> Vec<Drawn> { strokes.iter().zip(now).map(|((_, _, stroke), long)| stroke.drawn(*long)).collect() };
    let nearest = |drawn: &[Drawn], others: &[usize], p: Spot, high: &dyn Fn(usize) -> Real| others.iter().map(|&m| drawn[m].away(high(m), p)).fold(Real::new(FAR), Real::min);
    for _ in 0..ROUNDS {
        let now: Vec<Real> = strokes.iter().map(|(at, _, _)| long[*at]).collect();
        let mut drawn = drawn(&now);
        let alone: Vec<Real> = growing.iter().map(|(n, (sides, others))| strokes[*n].2.grown(now[*n], most[*n], bars, sides, |_, p| nearest(&drawn, others, p, &|m| now[m]))).collect();
        for ((n, _), alone) in growing.iter().zip(&alone) {
            drawn[*n] = strokes[*n].2.drawn(*alone);
        }
        for ((n, (sides, others)), alone) in growing.iter().zip(&alone) {
            let together = strokes[*n].2.grown(now[*n], *alone, bars, sides, |high, p| nearest(&drawn, others, p, &|m| now[m].max(high)));
            long[strokes[*n].0] = now[*n].max(((together - SEEN) * 3.0).min(together));
        }
    }
    let now: Vec<Real> = strokes.iter().map(|(at, _, _)| long[*at]).collect();
    let drawn = drawn(&now);
    for (n, (sides, others)) in &growing {
        let (at, _, stroke) = strokes[*n];
        let share = |part: usize| {
            let high = slims[at].from.mix(now[*n], Real::new(part as f64 / LOOKS as f64));
            let p = stroke.spot(high);
            stroke.gap(high, p, sides, nearest(&drawn, others, p, &|m| now[m])).over(stroke.half_at(high), 0.1)
        };
        slims[at].share = (1..=LOOKS).map(share).fold(Real::new(1.0), Real::min).max(THINNEST);
    }
    slims
}

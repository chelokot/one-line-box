//! Which pieces of the line are near each other.
use crate::hand::Dot;
use crate::vector::*;
use std::ops::Range;

/// How wide the squares are in which pieces look for each other.
const SQUARE: f64 = 12.0;
/// How many pieces are looked at together at most.
const BUNDLE: usize = 8;

pub fn away(from: Dot, to: Dot) -> Point {
    [to[0] - from[0], to[1] - from[1]]
}

pub fn between(from: Dot, to: Dot, share: f64) -> Dot {
    [0, 1, 2].map(|axis| mix(from[axis], to[axis], share))
}

/// Where a piece begins and ends.
pub fn piece(line: &[Dot], n: usize) -> [Dot; 2] {
    [line[n], line[(n + 1) % line.len()]]
}

/// How far along a piece the place is that is closest to `p`, as a part of it.
pub fn closest([from, to]: [Dot; 2], p: Dot) -> f64 {
    let run = away(from, to);
    clamp(dot(run, away(from, p)) / dot(run, run).max(1e-12), 0.0, 1.0)
}

/// How far along the closed line each piece begins, and at last how long it is.
pub fn ways(line: &[Dot]) -> Vec<f64> {
    (0..line.len()).fold(vec![0.0], |mut ways, n| {
        let [a, b] = piece(line, n);
        ways.push(ways[n] + norm(away(a, b)));
        ways
    })
}

/// An upright box around some pieces.
#[derive(Clone, Copy)]
struct Zone {
    low: Point,
    high: Point,
}

impl Zone {
    fn new([a, b]: [Dot; 2], reach: f64) -> Self {
        Zone { low: [0, 1].map(|axis| a[axis].min(b[axis]) - reach), high: [0, 1].map(|axis| a[axis].max(b[axis]) + reach) }
    }

    fn with(self, other: Zone) -> Self {
        Zone { low: [0, 1].map(|axis| self.low[axis].min(other.low[axis])), high: [0, 1].map(|axis| self.high[axis].max(other.high[axis])) }
    }

    fn meets(&self, other: &Zone) -> bool {
        (0..2).all(|axis| self.low[axis] <= other.high[axis] && other.low[axis] <= self.high[axis])
    }
}

/// Calls `found` with all pairs of these pieces that may be no farther than `reach` from each other, each of them once and the earlier one first.
pub fn neighbours(line: &[Dot], pieces: impl IntoIterator<Item = usize>, reach: f64, mut found: impl FnMut(usize, usize)) {
    let (pieces, zones): (Vec<usize>, Vec<Zone>) = pieces.into_iter().map(|n| (n, Zone::new(piece(line, n), reach / 2.0))).unzip();
    let mut found = |one: usize, two: usize| found(pieces[one], pieces[two]);
    // Those next to each other on the line stay together until they are about as large as a square.
    let mut bundles: Vec<(Range<usize>, Zone)> = Vec::new();
    for (n, zone) in zones.iter().enumerate() {
        match bundles.last_mut().map(|(all, together)| (all, together.with(*zone), together)) {
            Some((all, more, together)) if all.len() < BUNDLE && (0..2).all(|axis| more.high[axis] - more.low[axis] < SQUARE + reach) => (all.end, *together) = (n + 1, more),
            _ => bundles.push((n..n + 1, *zone)),
        }
    }
    let Some(page) = bundles.iter().map(|(_, zone)| *zone).reduce(Zone::with) else { return };
    let square = |place: Point| [0, 1].map(|axis| ((place[axis] - page.low[axis]) / SQUARE) as usize);
    let wide = square(page.high)[0] + 1;
    let mut squares = vec![Vec::new(); (square(page.high)[1] + 1) * wide];
    for (n, (one, zone)) in bundles.iter().enumerate() {
        for first in one.clone() {
            (first + 1..one.end).filter(|&second| zones[first].meets(&zones[second])).for_each(|second| found(first, second));
        }
        let ([left, low], [right, high]) = (square(zone.low), square(zone.high));
        for (x, y) in (low..=high).flat_map(|y| (left..=right).map(move |x| (x, y))) {
            let there = &mut squares[y * wide + x];
            for (before, other) in there.iter().map(|&before: &usize| &bundles[before]).filter(|(_, other)| other.meets(zone)) {
                // Two bundles may share many squares, and only in the first one they are looked at.
                if square([0, 1].map(|axis| zone.low[axis].max(other.low[axis]))) == [x, y] {
                    for first in before.clone().filter(|&first| zones[first].meets(zone)) {
                        one.clone().filter(|&second| zones[first].meets(&zones[second])).for_each(|second| found(first, second));
                    }
                }
            }
            there.push(n);
        }
    }
}

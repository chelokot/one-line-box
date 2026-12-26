//! Round corners.
use crate::vector::*;

/// How far the points of a round corner may lie from the exact curve, halfway between two of them.
const NEAR: f64 = 0.04;

/// The closed line through these places with round corners:
/// every place becomes the middle of all places up to `reach` before and after it on the line.
///
/// Take two lines and walk along both at the same speed. If you are never farther than some distance from the other
/// walker, then this is also true on the round lines, because a middle of short ways is a short way.
/// So this never makes a jump, and pieces without length change nothing.
pub fn rounded(line: &[Point], reach: f64) -> Vec<Point> {
    let count = line.len();
    let place = |n: usize| line[n % count];
    // Three times around, so that nothing ends inside of the middle one.
    let mut ways = Vec::with_capacity(3 * count + 1);
    let mut sums = Vec::with_capacity(3 * count + 1);
    let (mut way, mut sum) = (0.0, [0.0; 2]);
    for n in 0..=3 * count {
        ways.push(way);
        sums.push(sum);
        let (p, q) = (place(n), place(n + 1));
        let long = norm(minus(q, p));
        way += long;
        sum = [0, 1].map(|axis| sum[axis] + (p[axis] + q[axis]) / 2.0 * long);
    }
    // The sum of all places before some way, and the place there.
    let up_to = |way: f64, n: &mut usize| {
        while ways[*n + 1] <= way {
            *n += 1;
        }
        let (p, far) = (place(*n), way - ways[*n]);
        let end = mix_point(p, place(*n + 1), far / (ways[*n + 1] - ways[*n]));
        ([0, 1].map(|axis| sums[*n][axis] + (p[axis] + end[axis]) / 2.0 * far), end)
    };
    let (begin, end) = (ways[count], ways[2 * count]);
    // The curve changes where its middle, its beginning or its end passes a place. Each of the three is in order already.
    let shifts = [0.0, reach, -reach];
    let mut next = shifts.map(|shift| ways.partition_point(|way| way + shift < begin));
    let mut stops = Vec::with_capacity(3 * count + 1);
    loop {
        let [middle, first, last] = [0, 1, 2].map(|n| ways[next[n]] + shifts[n]);
        let stop = middle.min(first).min(last);
        if stop >= end {
            break;
        }
        stops.push(stop);
        next[if stop == middle { 0 } else if stop == first { 1 } else { 2 }] += 1;
    }
    stops.push(end);
    let (mut low, mut high) = (0, 0);
    let mut at = |way: f64| {
        let (before, first) = up_to(way - reach, &mut low);
        let (after, last) = up_to(way + reach, &mut high);
        [minus(after, before), minus(last, first)].map(|sum| sum.map(|sum| sum / (2.0 * reach)))
    };
    let mut round = Vec::with_capacity(2 * stops.len());
    let [mut p, mut speed] = at(begin);
    for ends in stops.windows(2).filter(|ends| ends[1] - ends[0] > 1e-9) {
        // Between two stops the curve is a parabola.
        let long = ends[1] - ends[0];
        let [next, next_speed] = at(ends[1]);
        let turn = minus(next_speed, speed);
        let parts = (norm(turn) * long / 8.0 / NEAR).sqrt().ceil().max(1.0);
        for part in 0..parts as usize {
            let share = part as f64 / parts;
            round.push([0, 1].map(|axis| p[axis] + (speed[axis] + turn[axis] * share / 2.0) * share * long));
        }
        (p, speed) = (next, next_speed);
    }
    round
}

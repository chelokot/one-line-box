//! Makes sure that the line never crosses itself, and that no two pieces of it run into each other.
//!
//! The rows and channels are laid out so that it does not, and nearly always that is enough. Where two pieces of the line still cross,
//! their ends change partners, so that both pieces turn away from each other instead: `a`-`b` and `c`-`d` become `a`-`c` and `b`-`d`,
//! and everything from `b` to `c` is walked the other way around. It stays one closed line through the same dots, and it looks the same except for a small gap.
//! Two sides of a square are shorter than its diagonals, so the line gets shorter each time. There are only so many ways
//! through the same dots, so this ends, and it only ends when nothing crosses.
//!
//! In between, pieces that are so close that their ink would touch push each other away.
use crate::hand::Dot;
use crate::near::*;
use crate::vector::*;

/// How far apart two pieces of the line should be at least, and how far along the line from each other they have to be to mind that.
const APART: f64 = 2.0;
const ALONG: [f64; 2] = [7.0, 10.0];
/// How long a piece is at most that is pushed, how often it is, and how much farther away the others are that it looks at.
const FINE: f64 = 1.0;
const PUSHES: usize = 10;
const AROUND: f64 = 2.0;

/// On which side of the way from `a` to `b` a place is.
fn side(a: Dot, b: Dot, p: Dot) -> f64 {
    let ([x, y], [along, down]) = (away(a, b), away(a, p));
    x * down - y * along
}

pub fn crosses([a, b]: [Dot; 2], [c, d]: [Dot; 2]) -> bool {
    side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0
}

/// The way to a place from the nearest one on a piece.
fn from_piece([a, b]: [Dot; 2], p: Dot) -> Point {
    away(between(a, b, closest([a, b], p)), p)
}

/// The first two pieces that cross, each told by the dot it begins with. All pairs that may be no farther than `reach` from each other are told to `near`.
pub fn crossing(line: &[Dot], reach: f64, mut near: impl FnMut(usize, usize)) -> Option<(usize, usize)> {
    let long = |a: Dot, b: Dot| norm(away(a, b));
    let mut first: Option<(usize, usize)> = None;
    neighbours(line, 0..line.len(), reach, |one, two| {
        near(one, two);
        let ([a, b], [c, d]) = (piece(line, one), piece(line, two));
        if crosses([a, b], [c, d]) && long(a, c) + long(b, d) < long(a, b) + long(c, d) {
            first = Some(first.map_or((one, two), |first| first.min((one, two))));
        }
    });
    first
}

/// The same line, but where two pieces of it cross they turn away from each other.
pub fn untied(mut line: Vec<Dot>) -> Vec<Dot> {
    while let Some((one, two)) = crossing(&line, 0.0, |_, _| ()) {
        line[one + 1..=two].reverse();
    }
    line
}

/// How much two places mind each other. Next to each other on the line they do not.
fn minds(ways: &[f64], one: usize, two: usize) -> f64 {
    let far = (ways[one] - ways[two]).abs();
    clamp((far.min(ways[ways.len() - 1] - far) - ALONG[0]) / (ALONG[1] - ALONG[0]), 0.0, 1.0)
}

/// The same line, but where two pieces of it come too close they push each other away.
fn spread(line: Vec<Dot>) -> Vec<Dot> {
    let count = line.len();
    let is_near = |one: [Dot; 2], two: [Dot; 2]| {
        let near = |piece: [Dot; 2], p: Dot| norm(from_piece(piece, p)) < APART;
        two.iter().any(|&p| near(one, p)) || one.iter().any(|&p| near(two, p))
    };
    let way = ways(&line);
    let mut is_close = vec![false; count];
    let crossing = crossing(&line, APART, |one, two| {
        if !(is_close[one] && is_close[two]) && minds(&way, one, two) > 0.0 && is_near(piece(&line, one), piece(&line, two)) {
            (is_close[one], is_close[two]) = (true, true);
        }
    });
    if crossing.is_some() {
        return spread(untied(line));
    }
    // Only what is close is cut into short pieces, and only that moves.
    let mut fine = Vec::with_capacity(2 * count);
    let mut moves = Vec::new();
    for n in 0..count {
        let [a, b] = piece(&line, n);
        let parts = if is_close[n] { (norm(away(a, b)) / FINE).ceil().max(1.0) as usize } else { 1 };
        if is_close[n] || is_close[(n + count - 1) % count] {
            moves.push(fine.len());
        }
        fine.push(a);
        moves.extend((1..parts).map(|part| fine.len() - 1 + part));
        fine.extend((1..parts).map(|part| between(a, b, part as f64 / parts as f64)));
    }
    if moves.is_empty() {
        return line;
    }
    let way = ways(&fine);
    let mut others = vec![Vec::new(); fine.len()];
    neighbours(&fine, moves.iter().copied(), APART + AROUND, |one, two| {
        for (dot, other) in [(one, two), (two, one)] {
            if minds(&way, dot, other) > 0.0 && norm(from_piece(piece(&fine, other), fine[dot])) < APART + AROUND {
                others[dot].push(other);
            }
        }
    });
    for _ in 0..PUSHES {
        let pushes: Vec<Point> = moves.iter().map(|&n| {
            let (push, all) = others[n].iter().fold(([0.0; 2], 1e-3), |(push, all), &other| {
                let ends = piece(&fine, other);
                let from = from_piece(ends, fine[n]);
                let far = norm(from);
                let close = (APART - far).max(0.0);
                let counts = close * norm(away(ends[0], ends[1])) * minds(&way, n, other);
                ([0, 1].map(|axis| push[axis] + from[axis] / far.max(1e-9) * close * counts), all + counts)
            });
            push.map(|push| push / all * 0.5)
        }).collect();
        for (&n, push) in moves.iter().zip(pushes) {
            fine[n] = [fine[n][0] + push[0], fine[n][1] + push[1], fine[n][2]];
        }
    }
    fine
}

/// The same line, but no two pieces of it cross, and those that nearly do keep a small distance.
pub fn clear(line: Vec<Dot>) -> Vec<Dot> {
    untied(spread(line))
}

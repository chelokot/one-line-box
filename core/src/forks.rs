//! Why the line never jumps.
//!
//! Everything that depends on the angle is a `Real`, and all that the program can do with a `Real` is continuous,
//! except for one decision, whether a face is turned to the eye, and for leaving out what has shrunk to nothing.
//! So the line can jump nowhere but at such a [`Fork`]. Below is for each kind why both ways draw the same line right where they part,
//! and a test that looks for places of every kind, goes as close to them as numbers can, and compares both lines.
use crate::hand::Dot;
use crate::measure::{apart, between, compose, on_all_processors, random, random_view, rotation};
use crate::outline::sharp;
use crate::real::{Fork, TAKEN};
use crate::vector::Matrix;
use std::collections::BTreeMap;

const FORKS: [Fork; 8] = [
    // The face looks like a piece of a line, with all of its corners on it. The silhouette is the same line on both sides,
    // no channel is next to so thin a face, and the strokes on that line are told by the line and not by its edges.
    Fork::Face,
    // What is done for the first one shrinks to nothing while the next one comes up to it.
    Fork::First,
    // The channel has no length and no width yet, so its way in and out is a single place on the way around the silhouette.
    Fork::Opens,
    // The way out has turned until it goes straight on along the edge that tells it from now on.
    Fork::Turns,
    // They begin to give way at this distance, and it is told by where they are and nothing else.
    Fork::Meets,
    // Nothing makes room for it yet, and a stroke that begins to grow is a part of its side.
    Fork::Grows,
    // It is mixed in by its weight, and that is zero.
    Fork::Counts,
    // The stroke has no length.
    Fork::Detour,
];

/// How many forks are looked for, unless the variable `COUNT` says otherwise.
const COUNT: usize = 3000;
/// How far the box turns at most between the two views of a pair, in radians.
const TURN: f64 = 0.5;
/// How many forks it visits on the way to a place where two of them meet, how much shorter every turn is than the one before,
/// and how often it tries another direction when there is no fork.
const ROUNDS: usize = 12;
const NEARER: f64 = 0.6;
const TRIES: usize = 10;
const HALVINGS: usize = 44;
/// A turn that takes a ten billionth of a second when the box turns once in six seconds, in radians.
const MOMENT: f64 = 1e-10;
/// The most units per degree. A jump by a hundredth of a unit within a [`MOMENT`] would be faster.
const LIGHTNING: f64 = 1.5e6;

fn decided(m: &Matrix) -> (Vec<Dot>,Vec<(Fork, usize)>) {
    TAKEN.take();
    let line = sharp(m);
    (line, TAKEN.take())
}

/// Looks for a place where forks of two kinds meet: from one to the other and back, with smaller and smaller turns.
/// The rarest jumps are there, where one fork is right only as long as the other one is far.
fn at_forks(seed: usize) -> Vec<(Matrix, Fork, f64)> {
    let only = std::env::var("FORK").unwrap_or_default();
    let forks: Vec<Fork> = FORKS.into_iter().filter(|fork| format!("{fork:?}").starts_with(&only)).collect();
    let pair = [seed, seed / forks.len()].map(|n| forks[n % forks.len()]);
    let mut from = random_view(seed);
    let mut found = Vec::new();
    for round in 0..ROUNDS {
        let most = TURN * NEARER.powi(round as i32);
        let mut tries = (0..TRIES).map(|n| seed + (1 + round * TRIES + n) * 1_000_000_000);
        let Some(fork) = tries.find_map(|seed| at_a_fork(from, pair[round % 2], most, seed)) else { break };
        from = fork.0;
        found.push(fork);
    }
    found
}

/// Turns the box a bit, finds a place in between where a decision of one kind changes, and compares the lines on both sides.
fn at_a_fork(from: Matrix, wanted: Fork, most: f64, seed: usize) -> Option<(Matrix, Fork, f64)> {
    let [.., far, side] = random(seed);
    let angle = side * std::f64::consts::TAU;
    let view = |turn: f64| compose(rotation([angle.cos(), angle.sin(), 0.0], turn), from);
    let is_same = |one: &[(Fork, usize)], two: &[(Fork, usize)]| {
        let [one, two] = [one, two].map(|all| all.iter().filter(|(fork, _)| *fork == wanted));
        one.eq(two)
    };
    let (mut low, mut high) = (0.0, far * most);
    let (mut before, mut after) = (decided(&view(low)), decided(&view(high)));
    if is_same(&before.1, &after.1) {
        return None;
    }
    for _ in 0..HALVINGS {
        let middle = (low + high) / 2.0;
        let found = decided(&view(middle));
        if is_same(&found.1, &before.1) {
            (low, before) = (middle, found);
        } else {
            (high, after) = (middle, found);
        }
    }
    let fork = before.1.iter().zip(&after.1).find(|(one, two)| one != two).unwrap().0.0;
    Some((view(low), fork, apart(&before.0, &after.0)))
}

/// Looks for the place on a short turn where the line moves fastest, always in the half where it moves more.
/// Returns how far a corner of it moves there, for a turn by one degree at this speed.
fn fastest(seed: usize) -> (f64, String) {
    let from = random_view(seed + 2_000_000_000);
    let [.., side, _] = random(seed + 3_000_000_000);
    let angle = side * std::f64::consts::TAU;
    let view = |turn: f64| compose(rotation([angle.cos(), angle.sin(), 0.0], turn), from);
    let look = |turn: f64| (turn, sharp(&view(turn)));
    let moved = |one: &[Dot], two: &[Dot]| {
        let corners = if one.len() == two.len() { one.iter().zip(two).map(|(p, q)| between(*p, *q)).fold(0.0, f64::max) } else { f64::MAX };
        // Corners without counterparts are born and die where they change nothing.
        if corners < 1e-3 { corners } else { corners.min(apart(one, two)) }
    };
    let (mut low, mut high) = (look(0.0), look(TURN / 100.0));
    while high.0 - low.0 > MOMENT {
        let middle = look((low.0 + high.0) / 2.0);
        if moved(&low.1, &middle.1) > moved(&middle.1, &high.1) {
            high = middle;
        } else {
            low = middle;
        }
    }
    (moved(&low.1, &high.1) / (high.0 - low.0).to_degrees(), format!("{:?}", view(low.0)))
}

/// Nothing is so steep that it only looks like a jump.
#[test]
fn nothing_moves_like_lightning() {
    let count = std::env::var("COUNT").map_or(COUNT, |count| count.parse().unwrap());
    let mut speeds = on_all_processors(count, fastest);
    speeds.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("units per degree, all but one in 1000, 100, 10, 2: {:.0?}", [1000, 100, 10, 2].map(|part| speeds[count / part].0));
    println!("the fastest: {:.0} at {}", speeds[0].0, speeds[0].1);
    assert!(speeds[0].0 < LIGHTNING);
}

#[test]
fn both_ways_draw_the_same_line_where_they_part() {
    let count = std::env::var("COUNT").map_or(COUNT, |count| count.parse().unwrap());
    let mut worst: BTreeMap<Fork, (usize, f64, Matrix)> = BTreeMap::new();
    for (at, fork, jump) in on_all_processors(count / ROUNDS, at_forks).into_iter().flatten() {
        let entry = worst.entry(fork).or_insert((0, 0.0, at));
        entry.0 += 1;
        if jump > entry.1 {
            (entry.1, entry.2) = (jump, at);
        }
    }
    for (fork, (count, jump, at)) in &worst {
        println!("{fork:?}: met {count} times, the line moved by {jump:.9} at most, at {at:?}");
    }
    assert!(worst.values().all(|(_, jump, _)| *jump < 1e-5));
}

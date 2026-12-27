//! Why the line never jumps.
//!
//! Everything that depends on the angle is a `Real`, and all that the program can do with a `Real` is continuous,
//! except for one decision, whether a face is turned to the eye, and for leaving out what has shrunk to nothing.
//! So the line can jump nowhere but at such a [`Fork`]. Below is for each kind why both ways draw the same line right where they part,
//! and a test that looks for places of every kind, goes as close to them as numbers can, and compares both lines.
use crate::frame::View;
use crate::hand::Dot;
use crate::measure::{apart, between, moved, on_all_processors, random, random_view, seen_apart};
use crate::outline::{outline, sharp};
use crate::real::{Fork, TAKEN};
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
/// How far a line that is drawn may lie from the exact one, because its curves are made of short straight pieces. The pen is more than ten times as wide.
const SEEN: f64 = 0.1;
/// How far the box turns at most between the two views of a pair, in radians.
const TURN: f64 = 0.5;
/// How many forks it visits on the way to a place where two of them meet, how much shorter every turn is than the one before,
/// and how often it tries another direction when there is no fork.
const ROUNDS: usize = 12;
const NEARER: f64 = 0.6;
const TRIES: usize = 10;
const HALVINGS: usize = 44;
/// A turn that takes a ten trillionth of a second when the box turns once in six seconds, in radians.
const MOMENT: f64 = 1e-13;
/// The most units per degree. A jump by a hundredth of a unit within a [`MOMENT`] would be faster.
const LIGHTNING: f64 = 1.5e9;

/// A fork, a view right next to it, and how far the line moves there: before it is made round, and as it is drawn.
type Found = (View, Fork, [f64; 2]);

fn decided(view: &View) -> (Vec<Dot>, Vec<(Fork, usize)>) {
    TAKEN.take();
    let line = sharp(view);
    (line, TAKEN.take())
}

/// Looks for a place where forks of two kinds meet: from one to the other and back, with smaller and smaller turns.
/// The rarest jumps are there, where one fork is right only as long as the other one is far.
fn at_forks(seed: usize) -> Vec<Found> {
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
fn at_a_fork(from: View, wanted: Fork, most: f64, seed: usize) -> Option<Found> {
    let [.., far, side] = random(seed);
    let view = |turn: f64| moved(from, side, turn);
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
    Some((view(low), fork, [apart(&before.0, &after.0), apart(&outline(&view(low)), &outline(&view(high)))]))
}

/// Looks for the place on a short turn where the line moves fastest, always in the half where it moves more.
/// Returns how far a corner of it moves there, for a turn by one degree at this speed.
fn fastest(seed: usize) -> (f64, String) {
    let from = random_view(seed + 2_000_000_000);
    let [.., side, _] = random(seed + 3_000_000_000);
    let view = |turn: f64| moved(from, side, turn);
    let look = |turn: f64| (turn, decided(&view(turn)).0);
    let away = |one: &[Dot], two: &[Dot]| {
        let corners = if one.len() == two.len() { one.iter().zip(two).map(|(p, q)| between(*p, *q)).fold(0.0, f64::max) } else { f64::MAX };
        // Corners without counterparts are born and die where they change nothing.
        if corners < 1e-3 { corners } else { corners.min(seen_apart(one, two)) }
    };
    let (mut low, mut high) = (look(0.0), look(TURN / 100.0));
    while high.0 - low.0 > MOMENT {
        let middle = look((low.0 + high.0) / 2.0);
        if away(&low.1, &middle.1) > away(&middle.1, &high.1) {
            high = middle;
        } else {
            low = middle;
        }
    }
    (away(&low.1, &high.1) / (high.0 - low.0).to_degrees(), format!("{:?}", view(low.0)))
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
    let mut worst: BTreeMap<Fork, (usize, [(f64, View); 2])> = BTreeMap::new();
    for (at, fork, jumps) in on_all_processors(count / ROUNDS, at_forks).into_iter().flatten() {
        let entry = worst.entry(fork).or_insert((0, [(0.0, at); 2]));
        entry.0 += 1;
        for (most, jump) in entry.1.iter_mut().zip(jumps).filter(|(most, jump)| jump > &most.0) {
            *most = (jump, at);
        }
    }
    for (fork, (count, [(jump, at), (seen, place)])) in &worst {
        println!("{fork:?}: met {count} times, the line moved by {jump:.9} at most, at {at:?}, and as it is drawn by {seen:.9}, at {place:?}");
    }
    assert!(worst.values().all(|(_, [(jump, _), (seen, _)])| *jump < 1e-5 && *seen < SEEN));
}

//! Why the line never jumps.
//!
//! Everything that depends on the angle is a `Real`, and all that the program can do with a `Real` is continuous,
//! except to ask on which side of a [`Wall`] it is. So the line can jump nowhere but at the walls.
//! Below is for each of them why both sides draw the same line right at the wall,
//! and a test that looks for walls of every kind, goes as close to them as numbers can, and compares both lines.
use crate::measure::{apart, on_all_processors, random, random_view};
use crate::outline::sharp;
use crate::real::{DECIDED, Wall};
use crate::vector::{Matrix, Point, compose, minus, norm, rotation};
use std::collections::BTreeMap;

const WALLS: [Wall; 14] = [
    // The face looks like a piece of a line, with all of its corners on it. The silhouette is the same line on both sides,
    // no channel is next to so thin a face, and the strokes on that line are told by the line and not by its edges.
    Wall::Face,
    // The far corner is right behind an edge in front. Then all channels in front are closed next to the near corner,
    // and the one that opens is as long as the one that is about to open instead, and makes as much room for itself.
    Wall::Trunk,
    // Both edges behind begin in the same place, and that is where they cross the edge in front.
    Wall::Arm,
    // The ray never reaches a side that it is parallel to, so it leaves through another one.
    Wall::Exit,
    // The corner belongs to both sides.
    Wall::ExitSide,
    // Its weight is still zero.
    Wall::Weight,
    // The channel has no length and no width, and nothing makes room for it yet.
    Wall::Grown,
    // A branch turns to the other side of its channel only while it has no length.
    Wall::Turn,
    // Channels are apart from each other, so two of them begin in one place only when they have no width.
    Wall::Mouth,
    // The side has no length.
    Wall::Side,
    // The stroke has no length.
    Wall::Stroke,
    // Both edges stop the channel in the same place, and there it reaches for neither of them.
    Wall::Blocker,
    // The walls reach zero further.
    Wall::Hem,
    // The channel is as far as can be from reaching for this row.
    Wall::RowSide,
];

/// How many walls are looked for, unless the variable `COUNT` says otherwise.
const COUNT: usize = 3000;
/// How far the box turns at most between the two views of a pair, in radians.
const TURN: f64 = 0.5;
/// How many walls it visits on the way to a place where two of them meet, how much shorter every turn is than the one before,
/// and how often it tries another direction when there is no wall.
const ROUNDS: usize = 12;
const NEARER: f64 = 0.6;
const TRIES: usize = 10;
const HALVINGS: usize = 44;
/// A turn that takes a ten billionth of a second when the box turns once in six seconds, in radians.
const MOMENT: f64 = 1e-10;
/// The most units per degree. A jump by a hundredth of a unit within a [`MOMENT`] would be faster.
const LIGHTNING: f64 = 1.5e6;

fn decided(m: &Matrix) -> (Vec<Point>, Vec<(Wall, bool)>) {
    DECIDED.take();
    let line = sharp(m);
    (line, DECIDED.take())
}

/// Looks for a place where walls of two kinds meet: from one to the other and back, with smaller and smaller turns.
/// The rarest jumps are there, where one wall is right only as long as the other one is far.
fn at_walls(seed: usize) -> Vec<(Matrix, Wall, f64)> {
    let only = std::env::var("WALL").unwrap_or_default();
    let walls: Vec<Wall> = WALLS.into_iter().filter(|wall| format!("{wall:?}").starts_with(&only)).collect();
    let pair = [seed, seed / walls.len()].map(|n| walls[n % walls.len()]);
    let mut from = random_view(seed);
    let mut found = Vec::new();
    for round in 0..ROUNDS {
        let most = TURN * NEARER.powi(round as i32);
        let mut tries = (0..TRIES).map(|n| seed + (1 + round * TRIES + n) * 1_000_000_000);
        let Some(wall) = tries.find_map(|seed| at_a_wall(from, pair[round % 2], most, seed)) else { break };
        from = wall.0;
        found.push(wall);
    }
    found
}

/// Turns the box a bit, finds a place in between where a decision of one kind changes, and compares the lines on both sides.
fn at_a_wall(from: Matrix, wanted: Wall, most: f64, seed: usize) -> Option<(Matrix, Wall, f64)> {
    let [.., far, side] = random(seed);
    let angle = side * std::f64::consts::TAU;
    let view = |turn: f64| compose(rotation([angle.cos(), angle.sin(), 0.0], turn), from);
    let is_same = |one: &[(Wall, bool)], two: &[(Wall, bool)]| {
        let [one, two] = [one, two].map(|all| all.iter().filter(|(wall, _)| *wall == wanted));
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
    let wall = before.1.iter().zip(&after.1).find(|(one, two)| one != two).unwrap().0.0;
    Some((view(low), wall, apart(&before.0, &after.0)))
}

/// Looks for the place on a short turn where the line moves fastest, always in the half where it moves more.
/// Returns how far a corner of it moves there, for a turn by one degree at this speed.
fn fastest(seed: usize) -> (f64, String) {
    let from = random_view(seed + 2_000_000_000);
    let [.., side, _] = random(seed + 3_000_000_000);
    let angle = side * std::f64::consts::TAU;
    let view = |turn: f64| compose(rotation([angle.cos(), angle.sin(), 0.0], turn), from);
    let look = |turn: f64| (turn, sharp(&view(turn)));
    let moved = |one: &[Point], two: &[Point]| {
        let corners = if one.len() == two.len() { one.iter().zip(two).map(|(p, q)| norm(minus(*p, *q))).fold(0.0, f64::max) } else { f64::MAX };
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
fn both_sides_of_every_wall_draw_the_same_line() {
    let count = std::env::var("COUNT").map_or(COUNT, |count| count.parse().unwrap());
    let mut worst: BTreeMap<Wall, (usize, f64, Matrix)> = BTreeMap::new();
    for (at, wall, jump) in on_all_processors(count / ROUNDS, at_walls).into_iter().flatten() {
        let entry = worst.entry(wall).or_insert((0, 0.0, at));
        entry.0 += 1;
        if jump > entry.1 {
            (entry.1, entry.2) = (jump, at);
        }
    }
    for (wall, (count, jump, at)) in &worst {
        println!("{wall:?}: met {count} times, the line moved by {jump:.9} at most, at {at:?}");
    }
    assert!(worst.values().all(|(_, jump, _)| *jump < 1e-5));
}

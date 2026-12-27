//! What has to be true for every shape: it is one line that never crosses itself, and nothing of it is left out. And how much it jumps while it turns.
use crate::frame::View;
use crate::hand::Dot;
use crate::measure::{compose, on_all_processors, random_view, rotation};
use crate::outline::shape;
use crate::real::TAKEN;
use crate::solid;
use crate::untie::crossing;
use crate::vector::*;
use std::collections::HashMap;

/// The shapes and how large they are when one chooses them.
const SHAPES: [(usize, [f64; 3]); 6] = [(0, [255.0, 147.0, 443.0]), (1, [400.0, 335.0, 55.0]), (2, [360.0, 320.0, 85.0]), (3, [400.0, 385.0, 50.0]), (4, [230.0, 390.0, 230.0]), (5, [330.0, 330.0, 330.0])];
/// Ink that is farther than this from all ink before is somewhere else.
const ELSEWHERE: f64 = 2.0;
const HALVINGS: usize = 9;

/// How much of a line lies elsewhere than another one, and where the middle of that is.
fn elsewhere(line: &[Dot], other: &[Dot]) -> (f64, Point) {
    let places = |line: &[Dot]| -> Vec<Point> {
        let pairs = (0..line.len()).map(|n| (line[n], line[(n + 1) % line.len()]));
        pairs.flat_map(|(p, q)| {
            let parts = norm(minus([q[0], q[1]], [p[0], p[1]])).ceil().max(1.0);
            (0..parts as usize).map(move |n| [mix(p[0], q[0], n as f64 / parts), mix(p[1], q[1], n as f64 / parts)])
        }).collect()
    };
    let square = |p: Point| p.map(|v| (v / ELSEWHERE).floor() as i32);
    let mut known: HashMap<[i32; 2], Vec<Point>> = HashMap::new();
    places(other).into_iter().for_each(|p| known.entry(square(p)).or_default().push(p));
    let is_new = |p: &Point| {
        let [x, y] = square(*p);
        !(x - 1..=x + 1).flat_map(|x| (y - 1..=y + 1).map(move |y| [x, y])).filter_map(|square| known.get(&square)).flatten().any(|q| norm(minus(*p, *q)) < ELSEWHERE)
    };
    let new: Vec<Point> = places(line).into_iter().filter(is_new).collect();
    let middle = [0, 1].map(|n| new.iter().map(|p| p[n]).sum::<f64>() / new.len().max(1) as f64);
    (new.len() as f64, middle)
}

#[test]
fn no_shape_crosses_itself_or_leaves_anything_out() {
    let count = std::env::var("COUNT").map_or(200, |count| count.parse().unwrap());
    on_all_processors(count * SHAPES.len(), |n| {
        TAKEN.take();
        let (number, sides) = SHAPES[1 + n % (SHAPES.len() - 1)];
        for view in [random_view(n), View { sides, ..random_view(n) }] {
            assert!(solid::is_whole(number, &view), "something is left out of shape {number} at {view:?}");
            let line = shape(number, &view);
            assert!(line.iter().flatten().all(|number| number.is_finite()), "shape {number} is somewhere nowhere at {view:?}");
            assert!(crossing(&line, 0.0, |_, _| ()).is_none(), "shape {number} crosses itself at {view:?}");
        }
    });
}

/// Turns every shape once around and tells the places where ink is suddenly elsewhere.
#[test]
#[ignore = "it only measures"]
fn how_much_shapes_jump() {
    let tilt: f64 = std::env::var("TILT").map_or(-34.0, |tilt| tilt.parse().unwrap());
    let only = std::env::var("SHAPE").ok().map(|shape| shape.parse::<usize>().unwrap());
    let shapes: Vec<(usize, [f64; 3])> = SHAPES.into_iter().filter(|(number, _)| only.is_none_or(|only| only == *number)).collect();
    let line = |(number, sides): (usize, [f64; 3]), yaw: f64| {
        let turn = compose(rotation([1.0, 0.0, 0.0], tilt.to_radians()), rotation([0.0, 1.0, 0.0], yaw.to_radians()));
        TAKEN.take();
        shape(number, &View { turn, zoom: 1.1, bold: 0.94, sides })
    };
    let found = on_all_processors(shapes.len() * 360, |n| {
        let shape = shapes[n / 360];
        let (mut low, mut high) = ((n % 360) as f64, (n % 360 + 1) as f64);
        let (mut before, mut after) = (line(shape, low), line(shape, high));
        for _ in 0..HALVINGS {
            let yaw = (low + high) / 2.0;
            let middle = line(shape, yaw);
            let ink = |one: &[Dot], two: &[Dot]| elsewhere(one, two).0.max(elsewhere(two, one).0);
            if ink(&before, &middle) > ink(&middle, &after) {
                (high, after) = (yaw, middle);
            } else {
                (low, before) = (yaw, middle);
            }
        }
        [elsewhere(&before, &after), elsewhere(&after, &before)].into_iter().max_by(|one, two| one.0.total_cmp(&two.0)).map(|(ink, place)| (ink, low, place)).unwrap()
    });
    for (shape, found) in shapes.iter().zip(found.chunks(360)) {
        let mut jumps: Vec<_> = found.iter().filter(|(ink, ..)| *ink > 5.0).collect();
        jumps.sort_by(|one, two| two.0.total_cmp(&one.0));
        let ink: f64 = jumps.iter().map(|(ink, ..)| ink).sum();
        println!("shape {}: {} jumps in one turn, {ink:.0} of ink in all, larger than 20, 50, 100, 300: {:?}", shape.0, jumps.len(), [20.0, 50.0, 100.0, 300.0].map(|least| jumps.iter().filter(|(ink, ..)| *ink > least).count()));
        jumps.iter().take(8).for_each(|(ink, yaw, [x, y])| println!("   {ink:.0} at {yaw:.4} around {x:.0},{y:.0}"));
    }
}

//! What the tests need: random views, and how far apart two lines are.
use crate::frame::View;
use crate::hand::Dot;
use crate::vector::*;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::thread::{available_parallelism, scope};

/// Between which values the page lets one choose the zoom, the width of the sides and how long the box is along each axis.
const ZOOM: [f64; 2] = [0.5, 2.5];
const BOLD: [f64; 2] = [0.5, 1.5];
const SIDES: [f64; 2] = [100.0, 500.0];
const OTHER: usize = 1_000_000_000_000;
const AROUND: usize = 30;

pub fn compose(m: Matrix, n: Matrix) -> Matrix {
    std::array::from_fn(|at| (0..3).map(|k| m[at / 3 * 3 + k] * n[k * 3 + at % 3]).sum())
}

pub fn rotation(axis: [f64; 3], angle: f64) -> Matrix {
    let length = axis.iter().map(|v| v * v).sum::<f64>().sqrt();
    let [x, y, z] = axis.map(|v| v / length);
    let (s, c) = angle.sin_cos();
    let k = 1.0 - c;
    [
        c + x * x * k, x * y * k - z * s, x * z * k + y * s,
        y * x * k + z * s, c + y * y * k, y * z * k - x * s,
        z * x * k - y * s, z * y * k + x * s, c + z * z * k,
    ]
}

fn place([x, y, _]: Dot) -> Point {
    [x, y]
}

/// How different two places of lines are. The ink counts like a third direction.
pub fn between(p: Dot, q: Dot) -> f64 {
    norm([norm(minus(place(p), place(q))), p[2] - q[2]])
}

fn mix_dot(p: Dot, q: Dot, share: f64) -> Dot {
    std::array::from_fn(|axis| mix(p[axis], q[axis], share))
}

/// How far a place is from a piece of a line, and at which part of this piece it is nearest.
fn far(p: Dot, [a, b]: [Dot; 2]) -> (f64, f64) {
    let d = minus(place(b), place(a));
    let share = clamp(dot(minus(place(p), place(a)), d) / dot(d, d).max(1e-300), 0.0, 1.0);
    (between(p, mix_dot(a, b, share)), share)
}

/// A closed line as a way: where one is after walking so far along it.
struct Walk<'a> {
    line: &'a [Dot],
    ways: Vec<f64>,
}

impl<'a> Walk<'a> {
    fn new(line: &'a [Dot]) -> Self {
        let mut ways = vec![0.0];
        for n in 0..line.len() {
            ways.push(ways[n] + norm(minus(place(line[(n + 1) % line.len()]), place(line[n]))));
        }
        Walk { line, ways }
    }

    fn at(&self, way: f64) -> Dot {
        let way = way.rem_euclid(self.ways[self.line.len()]);
        let n = self.ways.partition_point(|&before| before <= way).clamp(1, self.line.len()) - 1;
        mix_dot(self.line[n], self.line[(n + 1) % self.line.len()], (way - self.ways[n]) / (self.ways[n + 1] - self.ways[n]).max(1e-300))
    }
}

/// How far a place of one line is from the other line at most, or the other way around. It does not matter how one walks along them.
pub fn seen_apart(one: &[Dot], two: &[Dot]) -> f64 {
    let most = |one: &[Dot], two: &[Dot]| {
        let piece = |n: usize| [two[n % two.len()], two[(n + 1) % two.len()]];
        one.iter().enumerate().fold(0.0, |most: f64, (n, dot)| {
            // Nearly always it is close to where it has been, and the whole line is not worth a look.
            let beside = (0..2 * AROUND).map(|k| far(*dot, piece(n + two.len() + k - AROUND)).0);
            if beside.fold(f64::MAX, f64::min) <= most { most } else { most.max((0..two.len()).map(|n| far(*dot, piece(n)).0).fold(f64::MAX, f64::min)) }
        })
    };
    most(one, two).max(most(two, one))
}

/// How far from each other two walkers get that walk along two closed lines at the same speed,
/// when they start where the lines are closest to each other.
pub fn apart(one: &[Dot], two: &[Dot]) -> f64 {
    let [from, to] = [one, two].map(Walk::new);
    let near = |n: usize| {
        let (away, share) = far(from.line[0], [two[n], two[(n + 1) % two.len()]]);
        (away, to.ways[n] + share * (to.ways[n + 1] - to.ways[n]))
    };
    let starts: Vec<(f64, f64)> = (0..two.len()).map(near).collect();
    let least = starts.iter().map(|start| start.0).fold(f64::MAX, f64::min);
    // Both walk straight between these places, so nowhere else they are farther from each other.
    let farthest = |ahead: f64| {
        let ways = from.ways.iter().copied().chain(to.ways.iter().map(|way| way - ahead));
        ways.map(|way| between(from.at(way), to.at(way + ahead))).fold(0.0, f64::max)
    };
    starts.iter().filter(|start| start.0 < least + 1e-6).map(|start| farthest(start.1)).fold(f64::MAX, f64::min)
}

/// Four numbers from zero to one that look random, always the same for the same `seed`.
pub fn random(seed: usize) -> [f64; 4] {
    let mut state = (seed as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    std::array::from_fn(|_| {
        state ^= state >> 12;
        state ^= state << 25;
        state ^= state >> 27;
        (state.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 / (1u64 << 53) as f64
    })
}

/// A view from a random side, every direction equally likely, of a box that the page allows.
pub fn random_view(seed: usize) -> View {
    let [yaw, height, zoom, bold] = random(seed);
    let turn = compose(rotation([1.0, 0.0, 0.0], (2.0 * height - 1.0).asin()), rotation([0.0, 1.0, 0.0], yaw * std::f64::consts::TAU));
    let [long, high, deep, _] = random(seed + OTHER);
    View { turn, zoom: mix(ZOOM[0], ZOOM[1], zoom), bold: mix(BOLD[0], BOLD[1], bold), sides: [long, high, deep].map(|share| mix(SIDES[0], SIDES[1], share)) }
}

/// The view after turning the box by so many radians, while everything else about it changes as well.
pub fn moved(View { turn, zoom, bold, sides: [long, high, deep] }: View, direction: f64, far: f64) -> View {
    let (s, c) = (direction * std::f64::consts::TAU).sin_cos();
    let change = |share: f64| 1.0 + far * share * 0.5;
    let sides = [long * change(c), high * change(s), deep * change(-c)];
    View { turn: compose(rotation([c, s, 0.0], far), turn), zoom: zoom * change(s), bold: bold * change(c), sides }
}

/// Does `count` jobs on all processors and returns what they found, in order.
pub fn on_all_processors<T: Send>(count: usize, job: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let workers = available_parallelism().map_or(1, |workers| workers.get());
    let mut found: Vec<(usize, T)> = scope(|threads| {
        let work = || std::iter::from_fn(|| Some(next.fetch_add(1, Relaxed)).filter(|&n| n < count)).map(|n| (n, job(n))).collect::<Vec<_>>();
        let all: Vec<_> = (0..workers).map(|_| threads.spawn(work)).collect();
        all.into_iter().flat_map(|thread| thread.join().unwrap()).collect()
    });
    found.sort_by_key(|found| found.0);
    found.into_iter().map(|found| found.1).collect()
}

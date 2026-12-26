//! What can be measured on finished lines.
use crate::outline::outline;
use crate::style::SIDE;
use crate::vector::*;
use crate::view::orient;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::thread::{available_parallelism, scope};

const SQUARE: f64 = 5.0;
const ACROSS: usize = SIDE / SQUARE as usize + 20;
/// Two places on the line count as two strands when there is more line than this between them.
const LOOP: f64 = 10.0;

/// The pieces of a line, sorted into squares of the page.
struct Pieces<'a> {
    line: &'a [Point],
    starts: Vec<usize>,
    order: Vec<usize>,
}

fn square(v: f64) -> usize {
    ((v / SQUARE + ACROSS as f64 / 2.0).max(0.0) as usize).min(ACROSS - 1)
}

/// How far a place is from a piece of a line.
fn far(p: Point, [a, b]: [Point; 2]) -> f64 {
    let d = minus(b, a);
    let share = clamp(dot(minus(p, a), d) / dot(d, d).max(1e-12), 0.0, 1.0);
    norm(minus(p, mix_point(a, b, share)))
}

fn cross_each_other([a, b]: [Point; 2], [c, d]: [Point; 2]) -> bool {
    let side = |a: Point, b: Point, p: Point| cross(minus(b, a), minus(p, a));
    side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0
}

impl<'a> Pieces<'a> {
    fn new(line: &'a [Point]) -> Self {
        let mut pieces = Pieces { line, starts: vec![0; ACROSS * ACROSS + 1], order: Vec::new() };
        let squares: Vec<(usize, usize)> = (0..line.len()).flat_map(|n| pieces.squares(n, 0.0).map(move |at| (at, n))).collect();
        squares.iter().for_each(|(at, _)| pieces.starts[at + 1] += 1);
        (0..ACROSS * ACROSS).for_each(|at| pieces.starts[at + 1] += pieces.starts[at]);
        let mut next = pieces.starts.clone();
        pieces.order = vec![0; squares.len()];
        for (at, n) in squares {
            pieces.order[next[at]] = n;
            next[at] += 1;
        }
        pieces
    }

    fn piece(&self, n: usize) -> [Point; 2] {
        [self.line[n], self.line[(n + 1) % self.line.len()]]
    }

    /// The squares that a piece may touch when it is wider by some margin.
    fn squares(&self, n: usize, margin: f64) -> impl Iterator<Item = usize> + use<> {
        let [a, b] = self.piece(n);
        let range = |axis: usize| square(a[axis].min(b[axis]) - margin)..=square(a[axis].max(b[axis]) + margin);
        let columns = range(0);
        range(1).flat_map(move |y| columns.clone().map(move |x| y * ACROSS + x))
    }

    fn in_square(&self, at: usize) -> &[usize] {
        &self.order[self.starts[at]..self.starts[at + 1]]
    }
}

/// How a line keeps to itself.
#[derive(Clone, Copy, Debug)]
pub struct Order {
    /// How many pairs of its pieces cross.
    pub crossings: usize,
    /// The least distance between the middles of two strands, five at most.
    pub gap: f64,
}

pub fn order(line: &[Point]) -> Order {
    let pieces = Pieces::new(line);
    let count = line.len();
    let mut ways = vec![0.0];
    for n in 0..count {
        ways.push(ways[n] + norm(minus(pieces.piece(n)[1], pieces.piece(n)[0])));
    }
    let between = |one: usize, two: usize| {
        let (one, two) = (one.min(two), one.max(two));
        (ways[two] - ways[one + 1]).min(ways[count] - ways[two + 1] + ways[one])
    };
    let mut found = Order { crossings: 0, gap: SQUARE };
    let mut seen = vec![usize::MAX; count];
    for n in 0..count {
        let own = pieces.piece(n);
        for at in pieces.squares(n, SQUARE) {
            for &other in pieces.in_square(at).iter().filter(|&&other| other > n) {
                if std::mem::replace(&mut seen[other], n) == n {
                    continue;
                }
                let piece = pieces.piece(other);
                found.crossings += usize::from(cross_each_other(own, piece));
                if between(n, other) > LOOP {
                    found.gap = found.gap.min(far(own[0], piece)).min(far(own[1], piece)).min(far(piece[0], own)).min(far(piece[1], own));
                }
            }
        }
    }
    found
}

/// A closed line as a way: where one is after walking so far along it.
struct Walk<'a> {
    line: &'a [Point],
    ways: Vec<f64>,
}

impl<'a> Walk<'a> {
    fn new(line: &'a [Point]) -> Self {
        let mut ways = vec![0.0];
        for n in 0..line.len() {
            ways.push(ways[n] + norm(minus(line[(n + 1) % line.len()], line[n])));
        }
        Walk { line, ways }
    }

    fn at(&self, way: f64) -> Point {
        let way = way.rem_euclid(self.ways[self.line.len()]);
        let n = self.ways.partition_point(|&before| before <= way).clamp(1, self.line.len()) - 1;
        mix_point(self.line[n], self.line[(n + 1) % self.line.len()], (way - self.ways[n]) / (self.ways[n + 1] - self.ways[n]).max(1e-300))
    }
}

/// How far from each other two walkers get that walk along two closed lines at the same speed,
/// when they start where the lines are closest to each other.
pub fn apart(one: &[Point], two: &[Point]) -> f64 {
    let [from, to] = [one, two].map(Walk::new);
    let start = from.line[0];
    let near = |n: usize| {
        let ends = [two[n], two[(n + 1) % two.len()]];
        let along = minus(ends[1], ends[0]);
        let share = clamp(dot(minus(start, ends[0]), along) / dot(along, along).max(1e-300), 0.0, 1.0);
        (far(start, ends), to.ways[n] + share * (to.ways[n + 1] - to.ways[n]))
    };
    let starts: Vec<(f64, f64)> = (0..two.len()).map(near).collect();
    let least = starts.iter().map(|start| start.0).fold(f64::MAX, f64::min);
    // Both walk straight between these places, so nowhere else they are farther from each other.
    let farthest = |ahead: f64| {
        let ways = from.ways.iter().copied().chain(to.ways.iter().map(|way| way - ahead));
        ways.map(|way| norm(minus(from.at(way), to.at(way + ahead)))).fold(0.0, f64::max)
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

/// A view from a random side, every direction equally likely.
pub fn random_view(seed: usize) -> Matrix {
    let [yaw, height, ..] = random(seed);
    orient(yaw * std::f64::consts::TAU, (2.0 * height - 1.0).asin(), 0.0)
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

/// How the lines keep to themselves that are drawn from `count` random sides, beginning with the seed `first`.
pub fn orders(first: usize, count: usize) -> Vec<Order> {
    on_all_processors(count, |n| order(&outline(&random_view(first + n))))
}

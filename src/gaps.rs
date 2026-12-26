use crate::field::{CELLS, SIDE, place};
use crate::frame::FAR;
use crate::lanes::{LANES, above_zero};
use crate::vector::{Point, minus, norm};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

const WORDS: usize = SIDE / 64;
const FILLS: usize = 6;
const ROUNDS: usize = 12;
const SHIFTED: f32 = 0.5;
const CORNERS: [usize; 4] = [0, SIDE - 1, CELLS - SIDE, CELLS - 1];
const CRUMB: usize = 150;
const DETOUR: u32 = 200;
const ASTRAY: u32 = 10;
const NEAR: usize = 14;
const UNSEEN: u32 = u32::MAX;

type Row = [u64; WORDS];

/// A set of cells, one bit each.
struct Cells(Box<[Row; SIDE]>);

/// Leaves no part of the ink and no part of the paper too thin for the thickness of the line.
pub struct Gaps {
    drawn: Cells,
    ink: Cells,
    paper: Cells,
    core: Cells,
    ways: Ways,
}

/// The ways through thin passages from the largest part of a colour to the parts that hang on it.
struct Ways {
    kept: Cells,
    part: Cells,
    near: Cells,
    came: Box<[u32; CELLS]>,
    visited: Vec<usize>,
    front: BinaryHeap<(Reverse<u32>, usize, usize)>,
}

fn later(row: &Row, by: u32) -> Row {
    std::array::from_fn(|n| row[n] << by | if n == 0 { 0 } else { row[n - 1] >> (64 - by) })
}

fn sooner(row: &Row, by: u32) -> Row {
    std::array::from_fn(|n| row[n] >> by | if n + 1 == WORDS { 0 } else { row[n + 1] << (64 - by) })
}

fn both(a: &Row, b: &Row) -> Row {
    std::array::from_fn(|n| a[n] & b[n])
}

fn either(a: &Row, b: &Row) -> Row {
    std::array::from_fn(|n| a[n] | b[n])
}

/// All cells of `room` that a run of its cells joins to `row`.
fn along(row: &Row, room: &Row) -> Row {
    let mut reached = both(row, room);
    let (mut forth, mut back) = (*room, *room);
    for n in 0..FILLS {
        reached = either(&reached, &either(&both(&forth, &later(&reached, 1 << n)), &both(&back, &sooner(&reached, 1 << n))));
        forth = both(&forth, &later(&forth, 1 << n));
        back = both(&back, &sooner(&back, 1 << n));
    }
    reached
}

fn around(at: usize) -> impl Iterator<Item = usize> {
    let (x, y) = (at % SIDE, at / SIDE);
    [(x + 1 < SIDE, at + 1), (y + 1 < SIDE, at + SIDE), (x > 0, at.wrapping_sub(1)), (y > 0, at.wrapping_sub(SIDE))].into_iter().filter_map(|(is_within, next)| is_within.then_some(next))
}

/// The least shape that a colour may have: a square of four by four without its corners.
fn spot(at: usize) -> impl Iterator<Item = usize> {
    let (x, y) = ((at % SIDE).clamp(1, SIDE - 3), (at / SIDE).clamp(1, SIDE - 3));
    [(y - 1, x, 2), (y, x - 1, 4), (y + 1, x - 1, 4), (y + 2, x, 2)].into_iter().flat_map(|(row, from, wide)| (0..wide).map(move |n| row * SIDE + from + n))
}

impl Cells {
    fn new() -> Self {
        Cells(vec![[0; WORDS]; SIDE].into_boxed_slice().try_into().unwrap())
    }

    fn has(&self, at: usize) -> bool {
        self.0[at / SIDE][at % SIDE / 64] >> (at % 64) & 1 == 1
    }

    fn add(&mut self, at: usize) {
        self.0[at / SIDE][at % SIDE / 64] |= 1 << (at % 64);
    }

    fn remove(&mut self, at: usize) {
        self.0[at / SIDE][at % SIDE / 64] &= !(1 << (at % 64));
    }

    fn become_rest_of(&mut self, other: &Cells) {
        for (row, other) in self.0.iter_mut().zip(other.0.iter()) {
            *row = other.map(|word| !word);
        }
    }

    /// The cells where `pick` leaves bits of the given row.
    fn each(pick: impl Fn(usize, usize) -> u64) -> Vec<usize> {
        let mut found = Vec::new();
        for y in 0..SIDE {
            for n in 0..WORDS {
                let mut left = pick(y, n);
                while left != 0 {
                    found.push(y * SIDE + n * 64 + left.trailing_zeros() as usize);
                    left &= left - 1;
                }
            }
        }
        found
    }

    /// Adds all cells next to its own.
    fn swell(&mut self) {
        let mut above = [0; WORDS];
        for y in 0..SIDE {
            let row = self.0[y];
            let below = if y + 1 == SIDE { [0; WORDS] } else { self.0[y + 1] };
            self.0[y] = either(&either(&row, &either(&above, &below)), &either(&later(&row, 1), &sooner(&row, 1)));
            above = row;
        }
    }

    /// The cells of `near` outside `core` that are next to its own.
    fn beside(&self, core: &Cells, near: &Cells) -> Vec<usize> {
        let mut around = Cells(self.0.clone());
        around.swell();
        Self::each(|y, n| around.0[y][n] & !core.0[y][n] & near.0[y][n])
    }

    /// Keeps only what copies of the least shape cover from inside `whole`.
    fn open(&mut self, whole: &Cells) {
        let mut fits = [[0; WORDS]; 3];
        for y in 0..SIDE {
            let now = if y + 3 < SIDE {
                let wide = |row: &Row| both(&both(row, &sooner(row, 1)), &both(&sooner(row, 2), &sooner(row, 3)));
                let slim = |row: &Row| both(&sooner(row, 1), &sooner(row, 2));
                let [first, second, third, last] = [0, 1, 2, 3].map(|n| &whole.0[y + n]);
                both(&both(&slim(first), &wide(second)), &both(&wide(third), &slim(last)))
            } else {
                [0; WORDS]
            };
            let middle = either(&fits[1], &fits[2]);
            let ends = either(&now, &fits[0]);
            let wide = either(&either(&middle, &later(&middle, 1)), &either(&later(&middle, 2), &later(&middle, 3)));
            self.0[y] = either(&wide, &either(&later(&ends, 1), &later(&ends, 2)));
            fits = [fits[1], fits[2], now];
        }
    }

    /// Where two cells meet only at a corner, takes away everything around that corner.
    fn part(&mut self) {
        let met = Self::each(|y, n| {
            if y + 1 == SIDE {
                return 0;
            }
            let [upper, lower] = [&self.0[y], &self.0[y + 1]];
            let next = |row: &Row| row[n] >> 1 | if n + 1 == WORDS { 0 } else { row[n + 1] << 63 };
            let [upper_next, lower_next] = [next(upper), next(lower)];
            (upper[n] ^ lower[n]) & (upper_next ^ lower_next) & (upper[n] ^ upper_next)
        });
        met.into_iter().flat_map(spot).for_each(|at| self.remove(at));
    }

    /// Becomes the part of `room` that hangs together with the cell `seed`.
    fn flood(&mut self, room: &Cells, seed: usize) {
        self.0.fill([0; WORDS]);
        self.add(seed);
        self.0[seed / SIDE] = along(&self.0[seed / SIDE], &room.0[seed / SIDE]);
        let mut left = vec![(seed / SIDE, true), (seed / SIDE, false)];
        while let Some((mut from, is_down)) = left.pop() {
            while from != if is_down { SIDE - 1 } else { 0 } {
                let y = if is_down { from + 1 } else { from - 1 };
                let fresh: Row = std::array::from_fn(|n| self.0[from][n] & room.0[y][n] & !self.0[y][n]);
                if fresh == [0; WORDS] {
                    break;
                }
                self.0[y] = either(&self.0[y], &along(&fresh, &room.0[y]));
                left.push((y, !is_down));
                from = y;
            }
        }
    }
}

impl Ways {
    fn new() -> Self {
        Ways { kept: Cells::new(), part: Cells::new(), near: Cells::new(), came: Box::new([UNSEEN; CELLS]), visited: Vec::new(), front: BinaryHeap::new() }
    }

    /// Joins all large parts of `core` by passages of the least shape, inside `whole` as far as it leads,
    /// and where it does not, close to where one edge passes behind another.
    fn join(&mut self, core: &mut Cells, whole: &Cells, seed: usize, depth: impl Fn(usize) -> f32, away: impl Fn(usize) -> u32) {
        let Ways { kept, part, near, came, visited, front } = self;
        kept.flood(core, seed);
        let mut are_left = 0;
        near.0.fill([0; WORDS]);
        for (y, n) in (0..SIDE).flat_map(|y| (0..WORDS).map(move |n| (y, n))) {
            loop {
                let left = core.0[y][n] & !kept.0[y][n] & !near.0[y][n];
                if left == 0 {
                    break;
                }
                let start = y * SIDE + n * 64 + left.trailing_zeros() as usize;
                core.remove(start);
                visited.push(start);
                let mut n = 0;
                while n < visited.len() && visited.len() < CRUMB {
                    for next in around(visited[n]) {
                        if core.has(next) {
                            core.remove(next);
                            visited.push(next);
                        }
                    }
                    n += 1;
                }
                if visited.len() >= CRUMB {
                    visited.iter().for_each(|&at| core.add(at));
                    part.flood(core, start);
                    near.0.iter_mut().zip(part.0.iter()).for_each(|(near, part)| *near = either(near, part));
                    are_left += 1;
                }
                visited.clear();
            }
        }
        if are_left == 0 {
            std::mem::swap(core, kept);
            return;
        }

        (0..NEAR).for_each(|_| near.swell());
        let cost = |at: usize| (8.0 * (4.0 - depth(at)).max(0.5)) as u32 + if whole.has(at) { 0 } else { DETOUR + ASTRAY * away(at) };
        front.extend(kept.beside(core, near).into_iter().map(|at| (Reverse(cost(at)), at, at)));
        while are_left > 0 {
            let Some((Reverse(far), at, from)) = front.pop() else {
                near.0.fill([u64::MAX; WORDS]);
                visited.drain(..).for_each(|at| came[at] = UNSEEN);
                front.extend(kept.beside(core, near).into_iter().map(|at| (Reverse(cost(at)), at, at)));
                continue;
            };
            if came[at] != UNSEEN || kept.has(at) {
                continue;
            }
            came[at] = from as u32;
            visited.push(at);
            if !core.has(at) {
                for next in around(at).filter(|&next| came[next] == UNSEEN && near.has(next)) {
                    front.push((Reverse(far + cost(next)), next, at));
                }
                continue;
            }
            are_left -= 1;
            part.flood(core, at);
            kept.0.iter_mut().zip(part.0.iter()).for_each(|(kept, part)| *kept = either(kept, part));
            front.extend(part.beside(core, near).into_iter().map(|at| (Reverse(cost(at)), at, at)));
            let mut back = at;
            while came[back] as usize != back {
                back = came[back] as usize;
                spot(back).for_each(|at| kept.add(at));
            }
        }
        front.clear();
        visited.drain(..).for_each(|at| came[at] = UNSEEN);
        std::mem::swap(core, kept);
    }
}

impl Gaps {
    pub fn new() -> Self {
        Gaps { drawn: Cells::new(), ink: Cells::new(), paper: Cells::new(), core: Cells::new(), ways: Ways::new() }
    }

    /// Returns the deepest cell of the ink.
    pub fn widen(&mut self, ink: &mut [f32; CELLS], crossings: &[Point]) -> usize {
        let away = |at: usize| {
            let p = [place(at % SIDE), place(at / SIDE)];
            crossings.iter().map(|&crossing| norm(minus(p, crossing))).fold(FAR, f64::min) as u32
        };
        let Gaps { drawn, ink: inked, paper, core, ways } = self;
        for (word, values) in drawn.0.as_flattened_mut().iter_mut().zip(ink.as_chunks::<64>().0) {
            let parts = values.as_chunks::<LANES>().0;
            *word = u64::from_le_bytes(std::array::from_fn(|n| above_zero(parts[n])));
        }
        inked.0.copy_from_slice(&*drawn.0);
        let highest = ink.as_chunks::<LANES>().0.iter().fold([0.0f32; LANES], |most, values| std::array::from_fn(|n| if values[n] > most[n] { values[n] } else { most[n] }));
        let highest = highest.into_iter().fold(0.0, f32::max);
        let deepest = ink.iter().position(|&value| value == highest).unwrap();
        for _ in 0..ROUNDS {
            core.open(inked);
            core.part();
            ways.join(core, inked, deepest, |at| ink[at], away);
            paper.become_rest_of(core);
            core.open(paper);
            CORNERS.into_iter().for_each(|at| core.add(at));
            ways.join(core, paper, CORNERS[0], |at| -ink[at], away);
            std::mem::swap(core, paper);
            core.become_rest_of(paper);
            let is_settled = core.0 == inked.0;
            std::mem::swap(core, inked);
            if is_settled {
                break;
            }
        }
        for at in Cells::each(|y, n| !(drawn.0[y][n] ^ paper.0[y][n])) {
            ink[at] = if paper.has(at) { -SHIFTED } else { SHIFTED };
        }
        deepest
    }
}

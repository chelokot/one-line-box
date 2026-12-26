use crate::field::{CELLS, SIDE};
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::f32::consts::SQRT_2;

const CRUMB: u32 = 600;
const FILLED: f32 = 0.6;
const PINHOLE: f32 = 0.3;
const RETREAT: f32 = 1.0;
const SHUT: f32 = 2.0;
const UNSEEN: f32 = -1.0;
const AROUND: [usize; 8] = [
    1,
    SIDE,
    1usize.wrapping_neg(),
    SIDE.wrapping_neg(),
    SIDE + 1,
    SIDE - 1,
    (SIDE + 1).wrapping_neg(),
    (SIDE - 1).wrapping_neg(),
];

/// Small patches of ink or paper that are cut off from the rest of their colour.
pub struct Pockets {
    runs: Vec<Run>,
    rows: Vec<u32>,
    basin: Box<[f32; CELLS]>,
    left: Box<[f32; CELLS]>,
    visited: Vec<usize>,
    front: BinaryHeap<(Reverse<u32>, usize)>,
    changes: Vec<(usize, f32)>,
}

struct Run {
    from: u16,
    to: u16,
    ink: bool,
    parent: u32,
    area: u32,
    depth: f32,
}

fn root(runs: &mut [Run], mut n: u32) -> u32 {
    while runs[n as usize].parent != n {
        let above = runs[runs[n as usize].parent as usize].parent;
        runs[n as usize].parent = above;
        n = above;
    }
    n
}

fn join(runs: &mut [Run], a: u32, b: u32) {
    let (a, b) = (root(runs, a), root(runs, b));
    if a != b {
        runs[b as usize].parent = a;
        runs[a as usize].area += runs[b as usize].area;
    }
}

fn around(at: usize, is_ink: bool) -> impl Iterator<Item = (usize, f32)> {
    let count = if is_ink { 4 } else { 8 };
    AROUND[..count].iter().enumerate().map(move |(n, by)| (at.wrapping_add(*by), if n < 4 { 1.0 } else { SQRT_2 }))
}

impl Pockets {
    pub fn new() -> Self {
        Pockets {
            runs: Vec::new(),
            rows: Vec::new(),
            basin: Box::new([UNSEEN; CELLS]),
            left: Box::new([f32::INFINITY; CELLS]),
            visited: Vec::new(),
            front: BinaryHeap::new(),
            changes: Vec::new(),
        }
    }

    pub fn close(&mut self, ink: &mut [f32; CELLS]) {
        self.find(ink);
        self.sound(ink);
        let mut patches = Vec::new();
        for y in 0..SIDE {
            for n in self.rows[y] as usize..self.rows[y + 1] as usize {
                let Run { from, parent, depth, .. } = self.runs[n];
                if parent as usize == n && depth.is_finite() {
                    patches.push((depth, y * SIDE + usize::from(from)));
                }
            }
        }
        patches.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, start) in patches {
            self.retract(ink, start);
        }
        for (at, value) in self.changes.drain(..) {
            self.left[at] = f32::INFINITY;
            ink[at] = value;
        }
    }

    fn find(&mut self, ink: &[f32; CELLS]) {
        let Pockets { runs, rows, .. } = self;
        runs.clear();
        rows.clear();
        rows.push(0);
        for y in 0..SIDE {
            let row = &ink[y * SIDE..][..SIDE];
            let above = if y == 0 { 0..0 } else { rows[y - 1] as usize..rows[y] as usize };
            let mut over = above.start;
            let mut from = 0;
            while from < SIDE {
                let is_ink = row[from] > 0.0;
                let to = row[from..].iter().position(|v| (*v > 0.0) != is_ink).map_or(SIDE, |n| from + n);
                let at = runs.len() as u32;
                runs.push(Run { from: from as u16, to: to as u16, ink: is_ink, parent: at, area: (to - from) as u32, depth: 0.0 });
                let slack = usize::from(!is_ink);
                while over < above.end && usize::from(runs[over].to) + slack <= from {
                    over += 1;
                }
                let mut touching = over;
                while touching < above.end && usize::from(runs[touching].from) < to + slack {
                    if runs[touching].ink == is_ink {
                        join(runs, touching as u32, at);
                    }
                    touching += 1;
                }
                from = to;
            }
            rows.push(runs.len() as u32);
        }
    }

    fn sound(&mut self, ink: &[f32; CELLS]) {
        for y in 0..SIDE {
            for n in self.rows[y]..self.rows[y + 1] {
                let top = root(&mut self.runs, n) as usize;
                let Run { from, to, .. } = self.runs[n as usize];
                let depth = if self.runs[top].area < CRUMB {
                    ink[y * SIDE + usize::from(from)..y * SIDE + usize::from(to)].iter().fold(0.0, |depth, value| value.abs().max(depth))
                } else {
                    f32::INFINITY
                };
                self.runs[top].depth = self.runs[top].depth.max(depth);
            }
        }
    }

    fn patch_of(&mut self, at: usize) -> usize {
        let row = self.rows[at / SIDE] as usize..self.rows[at / SIDE + 1] as usize;
        let run = row.start + self.runs[row].partition_point(|run| usize::from(run.to) <= at % SIDE);
        root(&mut self.runs, run as u32) as usize
    }

    /// A patch and the way from it to the nearest deeper patch of its colour are one inlet.
    /// The higher the barrier on that way, the shorter the inlet, so that it never appears or vanishes at once.
    fn retract(&mut self, ink: &[f32; CELLS], start: usize) {
        let is_ink = ink[start] > 0.0;
        let sign = if is_ink { -1.0 } else { 1.0 };
        let home = self.patch_of(start);
        let depth = self.runs[home].depth;
        let mut barrier = 0.0;
        let mut mouth = start;
        self.front.push((Reverse(0), start));
        while let Some((Reverse(pass), at)) = self.front.pop() {
            if self.basin[at] != UNSEEN {
                continue;
            }
            self.basin[at] = f32::INFINITY;
            self.visited.push(at);
            mouth = at;
            barrier = f32::from_bits(pass);
            if SHUT * barrier > RETREAT * depth {
                break;
            }
            if (ink[at] > 0.0) == is_ink {
                let patch = self.patch_of(at);
                if self.runs[patch].depth > depth {
                    break;
                }
            }
            for (next, _) in around(at, is_ink) {
                self.front.push((Reverse(barrier.max(sign * ink[next]).to_bits()), next));
            }
        }
        self.front.clear();

        let length = (RETREAT * depth / barrier - SHUT).min(self.left[mouth]);
        let mut nearest = None;
        self.front.push((Reverse(0), mouth));
        while let Some((Reverse(far), at)) = self.front.pop() {
            let far = f32::from_bits(far);
            if far >= self.basin[at] {
                continue;
            }
            self.basin[at] = far;
            if (ink[at] > 0.0) == is_ink && self.patch_of(at) == home {
                nearest.get_or_insert(at);
                self.left[at] = length - far;
                self.changes.push((at, sign * (sign * ink[at]).max((far - length).min(FILLED))));
            }
            for (next, by) in around(at, is_ink) {
                if far + by < self.basin[next] {
                    self.front.push((Reverse((far + by).to_bits()), next));
                }
            }
        }
        if length > 0.0 {
            let mut end = nearest.unwrap();
            while self.basin[end] > length {
                let seen = around(end, is_ink).map(|(next, _)| next).filter(|&next| self.basin[next] != UNSEEN);
                end = seen.min_by(|&a, &b| self.basin[a].total_cmp(&self.basin[b])).unwrap();
            }
            self.changes.push((end, sign * (sign * ink[end]).min(-PINHOLE)));
        }
        for at in self.visited.drain(..) {
            self.basin[at] = UNSEEN;
        }
    }
}

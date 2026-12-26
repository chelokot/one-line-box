use crate::frame::Outside;
use crate::ribbons::Capsule;
use crate::style::SWELL;

pub const SIDE: usize = 640;
pub const CELLS: usize = SIDE * SIDE;
const BLOCK: usize = 8;
const REACH: f32 = 6.0;
const BLEND: f32 = 2.4;
const CRUMB: u32 = 600;
const FILLED: f32 = 0.6;

pub struct Field {
    pub ink: Box<[f32; CELLS]>,
    runs: Vec<Run>,
    rows: Vec<u32>,
}

struct Run {
    from: u16,
    to: u16,
    ink: bool,
    parent: u32,
    area: u32,
}

pub fn place(n: usize) -> f64 {
    n as f64 + 0.5 - SIDE as f64 / 2.0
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

impl Field {
    pub fn new() -> Self {
        Field { ink: Box::new([0.0; CELLS]), runs: Vec::new(), rows: Vec::new() }
    }

    pub fn draw(&mut self, outside: &Outside, capsules: &[Capsule]) {
        self.lay_box(outside);
        for capsule in capsules {
            self.stamp(capsule);
        }
        self.sweep();
    }

    fn lay_box(&mut self, outside: &Outside) {
        for y in (0..SIDE).step_by(BLOCK) {
            for x in (0..SIDE).step_by(BLOCK) {
                let half = (BLOCK as f64 - 1.0) / 2.0;
                let middle = -outside.beyond([place(x) + half, place(y) + half], SWELL) as f32;
                let far = middle.abs() > BLOCK as f32 + REACH;
                for row in y..y + BLOCK {
                    let cells = &mut self.ink[row * SIDE + x..][..BLOCK];
                    if far {
                        cells.fill(middle);
                    } else {
                        cells.iter_mut().enumerate().for_each(|(n, cell)| *cell = -outside.beyond([place(x + n), place(row)], SWELL) as f32);
                    }
                }
            }
        }
    }

    fn stamp(&mut self, capsule: &Capsule) {
        let Capsule { from, to, start, end } = *capsule;
        let middle = SIDE as f64 / 2.0 - 0.5;
        let [ax, ay] = from.map(|v| (v + middle) as f32);
        let [bx, by] = to.map(|v| (v + middle) as f32);
        let (start, end) = (start as f32, end as f32);
        let reach = start.max(end) + REACH;
        if reach <= 0.0 {
            return;
        }
        let (dx, dy) = (bx - ax, by - ay);
        let squared = (dx * dx + dy * dy).max(1e-12);
        let inverse = 1.0 / squared;
        let share = (squared.sqrt() / BLEND).min(1.0) / (4.0 * BLEND);
        let low = |a: f32, b: f32| (a.min(b) - reach).ceil().max(0.0) as usize;
        let high = |a: f32, b: f32| ((a.max(b) + reach).floor() as usize + 1).min(SIDE);
        let (left, right) = (low(ax, bx), high(ax, bx));
        for y in low(ay, by)..high(ay, by) {
            let py = y as f32 - ay;
            for x in (left..right).step_by(BLOCK) {
                let x = x.min(SIDE - BLOCK);
                let values: &mut [f32; BLOCK] = (&mut self.ink[y * SIDE + x..][..BLOCK]).try_into().unwrap();
                *values = std::array::from_fn(|n| {
                    let px = x as f32 + n as f32 - ax;
                    let t = ((px * dx + py * dy) * inverse).max(0.0).min(1.0);
                    let (ex, ey) = (px - dx * t, py - dy * t);
                    let d = (ex * ex + ey * ey).sqrt() - start - (end - start) * t;
                    let blend = (BLEND - (d - values[n]).abs()).max(0.0);
                    values[n].min(d) - share * blend * blend
                });
            }
        }
    }

    fn sweep(&mut self) {
        let Field { ink, runs, rows } = self;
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
                runs.push(Run { from: from as u16, to: to as u16, ink: is_ink, parent: at, area: (to - from) as u32 });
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
        for y in 0..SIDE {
            for n in rows[y]..rows[y + 1] {
                let top = root(runs, n);
                if runs[top as usize].area < CRUMB {
                    let run = &runs[n as usize];
                    ink[y * SIDE + usize::from(run.from)..y * SIDE + usize::from(run.to)].fill(if run.ink { -FILLED } else { FILLED });
                }
            }
        }
    }
}

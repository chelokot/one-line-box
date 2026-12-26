use crate::frame::Outside;
use crate::gaps::Gaps;
use crate::pockets::Pockets;
use crate::ribbons::Capsule;
use crate::strokes::Scene;
use crate::style::SWELL;

pub const SIDE: usize = 640;
pub const CELLS: usize = SIDE * SIDE;
const BLOCK: usize = 8;
const REACH: f32 = 6.0;
const BLEND: f32 = 2.4;

pub struct Field {
    pub ink: Box<[f32; CELLS]>,
    pub deepest: usize,
    pockets: Pockets,
    gaps: Gaps,
}

pub fn place(n: usize) -> f64 {
    n as f64 + 0.5 - SIDE as f64 / 2.0
}

/// Unlike `f32::max` and `f32::min`, these compile to a single instruction on every processor.
fn larger(a: f32, b: f32) -> f32 {
    if a > b { a } else { b }
}

fn smaller(a: f32, b: f32) -> f32 {
    if a < b { a } else { b }
}

impl Field {
    pub fn new() -> Self {
        Field { ink: Box::new([0.0; CELLS]), deepest: 0, pockets: Pockets::new(), gaps: Gaps::new() }
    }

    pub fn draw(&mut self, scene: &Scene) {
        self.lay(scene);
        self.pockets.close(&mut self.ink);
        self.deepest = self.gaps.widen(&mut self.ink, &scene.crossings);
    }

    pub fn lay(&mut self, scene: &Scene) {
        self.lay_box(&scene.outside);
        for capsule in &scene.capsules {
            self.stamp(capsule);
        }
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
                    let t = smaller(larger((px * dx + py * dy) * inverse, 0.0), 1.0);
                    let (ex, ey) = (px - dx * t, py - dy * t);
                    let d = (ex * ex + ey * ey).sqrt() - start - (end - start) * t;
                    let blend = larger(BLEND - (d - values[n]).abs(), 0.0);
                    smaller(values[n], d) - share * blend * blend
                });
            }
        }
    }
}

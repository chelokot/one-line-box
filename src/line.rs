use crate::field::CELLS;

const EDGES: usize = 4 * CELLS;

/// The source of the proven kernel without its contracts, for processors that cannot run `src/draw.bin`.
#[cfg(any(test, not(target_arch = "x86_64")))]
#[allow(unused)]
mod source {
    include!(concat!(env!("OUT_DIR"), "/kernel.rs"));
}

#[cfg(target_arch = "x86_64")]
std::arch::global_asm!(".p2align 5", "proven_draw:", concat!(".incbin \"", env!("CARGO_MANIFEST_DIR"), "/src/draw.bin\""));

#[cfg(target_arch = "x86_64")]
unsafe extern "C" {
    fn proven_draw(
        order: *const u32, order_length: usize,
        levels: *const u8, levels_length: usize,
        ink: *mut bool, ink_length: usize,
        edges: *mut u32, edges_length: usize,
        xs: *mut u32, xs_length: usize,
        ys: *mut u32, ys_length: usize,
    ) -> usize;
}

pub struct Line {
    pub ink: Box<[bool; CELLS]>,
    edges: Box<[u32; EDGES]>,
    xs: Box<[u32; EDGES]>,
    ys: Box<[u32; EDGES]>,
    count: usize,
}

fn blank<T: Copy + Default, const LENGTH: usize>() -> Box<[T; LENGTH]> {
    vec![T::default(); LENGTH].into_boxed_slice().try_into().ok().unwrap()
}

impl Line {
    pub fn new() -> Self {
        Line { ink: blank(), edges: blank(), xs: blank(), ys: blank(), count: 0 }
    }

    #[cfg(not(target_arch = "x86_64"))]
    pub fn draw(&mut self, order: &[u32], levels: &[u8; CELLS]) {
        self.draw_from_source(order, levels);
    }

    #[cfg(any(test, not(target_arch = "x86_64")))]
    fn draw_from_source(&mut self, order: &[u32], levels: &[u8; CELLS]) {
        let Line { ink, edges, xs, ys, count } = self;
        *count = source::draw(order, &levels[..], &mut ink[..], &mut edges[..], &mut xs[..], &mut ys[..]);
    }

    #[cfg(target_arch = "x86_64")]
    pub fn draw(&mut self, order: &[u32], levels: &[u8; CELLS]) {
        let Line { ink, edges, xs, ys, count } = self;
        // SAFETY: src/draw.bin is `draw` of kernel/src/main.rt, whose contract asks only for these lengths.
        *count = unsafe {
            proven_draw(
                order.as_ptr(), order.len(),
                levels.as_ptr(), CELLS,
                ink.as_mut_ptr(), CELLS,
                edges.as_mut_ptr(), EDGES,
                xs.as_mut_ptr(), EDGES,
                ys.as_mut_ptr(), EDGES,
            )
        };
    }

    pub fn points(&self) -> impl ExactSizeIterator<Item = [u32; 2]> + '_ {
        self.xs[..self.count].iter().zip(&self.ys[..self.count]).map(|(&x, &y)| [x, y])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::{Field, SIDE};
    use crate::strokes::scene_at;
    use crate::studio::Studio;
    use crate::view::orient;
    use std::collections::HashMap;

    type Spot = [i64; 2];

    const THICK: f64 = 1.56;
    const WHITE: f64 = 0.4;
    const WANTED: f64 = 3.0;

    fn side_of(a: Spot, b: Spot, p: Spot) -> i64 {
        ((b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])).signum()
    }

    fn within(a: Spot, b: Spot, p: Spot) -> bool {
        (0..2).all(|n| a[n].min(b[n]) <= p[n] && p[n] <= a[n].max(b[n]))
    }

    fn touch([a, b]: [Spot; 2], [c, d]: [Spot; 2]) -> bool {
        let (p, q, r, s) = (side_of(a, b, c), side_of(a, b, d), side_of(c, d, a), side_of(c, d, b));
        p * q < 0 && r * s < 0 || p == 0 && within(a, b, c) || q == 0 && within(a, b, d) || r == 0 && within(c, d, a) || s == 0 && within(c, d, b)
    }

    fn assert_one_line(line: &Line) {
        let points: Vec<Spot> = line.points().map(|p| p.map(i64::from)).collect();
        let count = points.len();
        assert!(count >= 4);
        let piece = |n: usize| [points[n], points[(n + 1) % count]];
        let mut squares: HashMap<Spot, Vec<usize>> = HashMap::new();
        for n in 0..count {
            let [a, b] = piece(n);
            let [low, high] = [0, 1].map(|axis| [a[axis].min(b[axis]) / 64, a[axis].max(b[axis]) / 64]);
            for x in low[0]..=low[1] {
                for y in high[0]..=high[1] {
                    squares.entry([x, y]).or_default().push(n);
                }
            }
        }
        for near in squares.values() {
            for (at, &m) in near.iter().enumerate() {
                for &n in &near[..at] {
                    let are_joined = (m + 1) % count == n || (n + 1) % count == m;
                    assert!(are_joined || !touch(piece(m), piece(n)), "pieces {m} and {n} touch");
                }
            }
        }
    }

    fn assert_source_agrees(proven: &Line, order: &[u32], levels: &[u8; CELLS]) {
        let mut line = Line::new();
        line.draw_from_source(order, levels);
        assert!(line.points().eq(proven.points()), "the kernel's source and its machine code draw different lines");
    }

    #[test]
    fn any_bytes_give_one_line() {
        let mut line = Line::new();
        let mut state = 1u64;
        let mut random = move |below: usize| {
            state = state.wrapping_mul(0x5851_f42d_4c95_7f2d).wrapping_add(0x1405_7b7e_f767_814f);
            (state >> 33) as usize % below
        };
        for wide in [2, 9, 40, 300, SIDE] {
            for _ in 0..12 {
                let levels: Box<[u8; CELLS]> = Box::new(std::array::from_fn(|_| random(256) as u8));
                let order: Vec<u32> = (0..random(4 * wide * wide)).map(|_| (random(wide) * SIDE + random(wide) + random(2) * CELLS) as u32).collect();
                line.draw(&order, &levels);
                assert_one_line(&line);
                assert_source_agrees(&line, &order, &levels);
            }
        }
        line.draw(&[], &[0; CELLS]);
        assert_one_line(&line);
    }

    /// The least distance between two places of the line that are not next to each other along it.
    fn narrowest(line: &Line) -> (f64, [f64; 2]) {
        let points: Vec<[f64; 2]> = line.points().map(|p| p.map(|v| f64::from(v) / 64.0)).collect();
        let count = points.len();
        let far = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
        let mut passed = vec![0.0; count + 1];
        for n in 0..count {
            passed[n + 1] = passed[n] + far(points[n], points[(n + 1) % count]);
        }
        let square = |p: [f64; 2]| p.map(|v| (v / WANTED) as i32);
        let mut squares: HashMap<[i32; 2], Vec<usize>> = HashMap::new();
        for (n, &p) in points.iter().enumerate() {
            squares.entry(square(p)).or_default().push(n);
        }
        let mut least = (WANTED, [0.0; 2]);
        for (n, &p) in points.iter().enumerate() {
            let [x, y] = square(p);
            for near in (x - 1..=x + 1).flat_map(|x| (y - 1..=y + 1).map(move |y| [x, y])).filter_map(|at| squares.get(&at)).flatten() {
                let way = (passed[n] - passed[*near]).abs();
                if way.min(passed[count] - way) > 3.0 * WANTED && far(p, points[*near]) < least.0 {
                    least = (far(p, points[*near]), p);
                }
            }
        }
        least
    }

    #[test]
    fn every_view_is_one_line_with_true_gaps_that_keeps_the_whole_box() {
        let mut studio = Studio::new(64, 1.0);
        let mut field = Field::new();
        for n in 0..200 {
            let [yaw, pitch, roll] = [n as f64 * 2.399, n as f64 * 0.7, n as f64 * 1.13];
            let matrix = orient(yaw, pitch.sin() * 1.5, roll);
            studio.draw(matrix);
            assert_one_line(&studio.line);
            assert_source_agrees(&studio.line, &studio.order.cells, &studio.order.levels);

            let (between, [x, y]) = narrowest(&studio.line);
            assert!(between > THICK + WHITE, "view {n} has strands {between:.2} apart at {x:.0}, {y:.0}");

            field.lay(&scene_at(matrix));
            let changed = field.ink.iter().zip(studio.line.ink.iter()).filter(|&(&was, &is_ink)| (was > 0.0) != is_ink).count();
            assert!(changed < 6000, "view {n} differs from the box in {changed} cells");
        }
    }
}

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
    use crate::field::SIDE;
    use crate::studio::Studio;
    use crate::view::orient;
    use std::collections::{BTreeMap, HashMap};

    type Spot = [i64; 2];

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

    #[test]
    fn every_view_is_one_line_that_keeps_the_whole_box() {
        let mut studio = Studio::new(64, 1.0);
        let mut worst = BTreeMap::new();
        for n in 0..200 {
            let [yaw, pitch, roll] = [n as f64 * 2.399, n as f64 * 0.7, n as f64 * 1.13];
            studio.draw(orient(yaw, pitch.sin() * 1.5, roll));
            assert_one_line(&studio.line);
            assert_source_agrees(&studio.line, &studio.order.cells, &studio.order.levels);
            let inked = studio.line.ink.iter().filter(|&&is_ink| is_ink).count();
            worst.insert(studio.order.cells.len() - inked, n);
        }
        let (&lost, view) = worst.last_key_value().unwrap();
        assert!(lost < 400, "view {view} loses {lost} cells");
    }
}

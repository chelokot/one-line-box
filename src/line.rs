use crate::field::CELLS;
use std::arch::global_asm;

const EDGES: usize = 4 * CELLS;

global_asm!(".p2align 5", "proven_draw:", concat!(".incbin \"", env!("CARGO_MANIFEST_DIR"), "/src/draw.bin\""));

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

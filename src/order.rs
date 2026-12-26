use crate::field::{CELLS, SIDE};
use crate::lanes::{LANES, levels_of};

const EVEN: u8 = 128;
const PER_LEVEL: f32 = 16.0;

/// The ink in the order in which it spreads from its deepest cell.
pub struct Order {
    pub cells: Vec<u32>,
    pub levels: Box<[u8; CELLS]>,
    is_left: Box<[bool; CELLS]>,
}

impl Order {
    pub fn new() -> Self {
        Order { cells: Vec::with_capacity(CELLS), levels: Box::new([0; CELLS]), is_left: Box::new([false; CELLS]) }
    }

    pub fn plan(&mut self, ink: &[f32; CELLS], deepest: usize) {
        let Order { cells, levels, is_left } = self;
        for (levels, values) in levels.as_chunks_mut::<LANES>().0.iter_mut().zip(ink.as_chunks::<LANES>().0) {
            *levels = levels_of(values.map(|value| f32::from(EVEN) - 0.5 + PER_LEVEL * value));
        }
        for (is_left, &value) in is_left.iter_mut().zip(ink) {
            *is_left = value > 0.0;
        }
        cells.clear();
        cells.push(deepest as u32);
        is_left[deepest] = false;
        let mut n = 0;
        while n < cells.len() {
            let at = cells[n] as usize;
            for next in [at + 1, at + SIDE, at - 1, at - SIDE] {
                if is_left[next] {
                    is_left[next] = false;
                    cells.push(next as u32);
                }
            }
            n += 1;
        }
    }
}

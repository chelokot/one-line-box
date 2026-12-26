use crate::field::{CELLS, SIDE};
use crate::lanes::{LANES, rounded};
use std::arch::x86_64::__m256;

const EVEN: u8 = 128;
const PER_LEVEL: f32 = 16.0;
const PER_BUCKET: u8 = 2;
const BUCKETS: usize = 128;
const AROUND: [usize; 4] = [1, SIDE, 1usize.wrapping_neg(), SIDE.wrapping_neg()];
const OPENED: u8 = EVEN + 11;
const UNSEEN: u8 = 4;
const BORDER: u8 = 5;

pub struct Order {
    pub cells: Vec<u32>,
    pub levels: Box<[u8; CELLS]>,
    came: Box<[u8; CELLS]>,
    untouched: Box<[u8; CELLS]>,
    waiting: Box<[u32; CELLS + BUCKETS]>,
}

fn bucket_of(level: u8) -> usize {
    usize::from(level / PER_BUCKET)
}

impl Order {
    pub fn new() -> Self {
        let is_border = |at: usize| [at % SIDE, at / SIDE].iter().any(|&n| n == 0 || n == SIDE - 1);
        Order {
            cells: Vec::new(),
            levels: Box::new([0; CELLS]),
            came: Box::new([0; CELLS]),
            untouched: Box::new(std::array::from_fn(|at| if is_border(at) { BORDER } else { UNSEEN })),
            waiting: Box::new([0; CELLS + BUCKETS]),
        }
    }

    pub fn plan(&mut self, ink: &[f32; CELLS]) {
        let Order { cells, levels, came, untouched, waiting } = self;
        cells.clear();
        came.copy_from_slice(&**untouched);
        for (levels, values) in levels.as_chunks_mut::<LANES>().0.iter_mut().zip(ink.as_chunks::<LANES>().0) {
            let raised = values.map(|value| f32::from(EVEN) - 0.5 + PER_LEVEL * value);
            // SAFETY: eight floats have the size of one register.
            *levels = rounded(unsafe { std::mem::transmute::<[f32; LANES], __m256>(raised) });
        }
        let mut parts = [[0u32; BUCKETS]; 4];
        for four in levels.as_chunks::<4>().0 {
            (0..4).for_each(|n| parts[n][bucket_of(four[n])] += 1);
        }
        let sizes: [usize; BUCKETS] = std::array::from_fn(|n| parts.iter().map(|part| part[n] as usize).sum());
        let mut left: usize = sizes[bucket_of(EVEN)..].iter().sum();
        let mut floors = [0; BUCKETS];
        for n in 1..BUCKETS {
            floors[n] = floors[n - 1] + sizes[n - 1] + 1;
        }
        let mut tops = floors;

        let highest = levels.iter().copied().fold(0, u8::max);
        let seed = levels.iter().position(|&level| level == highest).unwrap();
        let mut now = bucket_of(highest);
        waiting[tops[now]] = seed as u32;
        tops[now] += 1;
        came[seed] = 0;
        while left > 0 {
            if tops[now] == floors[now] {
                if now == 0 {
                    break;
                }
                now -= 1;
                continue;
            }
            tops[now] -= 1;
            let cell = waiting[tops[now]];
            let at = cell as usize;
            let is_dry = levels[at] >= EVEN;
            if is_dry {
                cells.push(cell);
                left -= 1;
            }
            let mut fresh = (0..4).fold(0, |mask, turn| mask | u32::from(came[at.wrapping_add(AROUND[turn])] == UNSEEN) << turn);
            while fresh != 0 {
                let turn = fresh.trailing_zeros() as usize;
                fresh &= fresh - 1;
                let next = at.wrapping_add(AROUND[turn]);
                came[next] = turn as u8;
                let level = levels[next];
                if !is_dry && level >= EVEN {
                    tunnel(cells, levels, came, at);
                }
                let bucket = bucket_of(level);
                waiting[tops[bucket]] = next as u32;
                tops[bucket] += 1;
                now = now.max(bucket);
            }
        }
    }
}

fn tunnel(cells: &mut Vec<u32>, levels: &mut [u8; CELLS], came: &[u8; CELLS], end: usize) {
    let begun = cells.len();
    let mut at = end;
    while levels[at] < EVEN {
        levels[at] = OPENED;
        cells.push(at as u32);
        at = at.wrapping_sub(AROUND[usize::from(came[at])]);
    }
    cells[begun..].reverse();
}

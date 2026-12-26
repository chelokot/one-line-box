use crate::field::{CELLS, SIDE};

const LEVELS: usize = 96;
const SHORE: usize = 32;
const PER_LEVEL: f32 = 8.0;
const AROUND: [usize; 4] = [1, SIDE, 1usize.wrapping_neg(), SIDE.wrapping_neg()];
const OPENED: f32 = 0.7;

pub struct Order {
    pub cells: Vec<u32>,
    pub levels: Box<[u8; CELLS]>,
    seen: Vec<bool>,
    came: Vec<u32>,
    waiting: Vec<Vec<u32>>,
}

fn level_of(ink: f32) -> usize {
    if ink > 0.0 { SHORE + ((ink * PER_LEVEL) as usize).min(LEVELS - 1 - SHORE) } else { (SHORE as f32 + (ink * PER_LEVEL).floor()).max(0.0) as usize }
}

impl Order {
    pub fn new() -> Self {
        Order { cells: Vec::new(), levels: Box::new([0; CELLS]), seen: vec![false; CELLS], came: vec![0; CELLS], waiting: vec![Vec::new(); LEVELS] }
    }

    pub fn plan(&mut self, ink: &mut [f32]) {
        let Order { cells, levels, seen, came, waiting } = self;
        cells.clear();
        waiting.iter_mut().for_each(Vec::clear);
        let mut left = 0;
        let mut seed = 0;
        for (at, (seen, value)) in seen.iter_mut().zip(ink.iter()).enumerate() {
            let (x, y) = (at % SIDE, at / SIDE);
            *seen = x == 0 || y == 0 || x == SIDE - 1 || y == SIDE - 1;
            left += usize::from(*value > 0.0);
            if *value > ink[seed] {
                seed = at;
            }
        }
        let mut top = level_of(ink[seed]);
        waiting[top].push(seed as u32);
        seen[seed] = true;
        while left > 0 {
            let Some(cell) = waiting[top].pop() else {
                if top <= 1 {
                    break;
                }
                top -= 1;
                continue;
            };
            let at = cell as usize;
            let dry = ink[at] > 0.0;
            if dry {
                cells.push(cell);
                left -= 1;
            }
            for by in AROUND {
                let next = at.wrapping_add(by);
                if seen[next] {
                    continue;
                }
                seen[next] = true;
                came[next] = cell;
                let level = level_of(ink[next]);
                if !dry && level >= SHORE {
                    tunnel(cells, ink, came, at);
                }
                waiting[level].push(next as u32);
                top = top.max(level);
            }
        }
        for (level, value) in levels.iter_mut().zip(ink.iter()) {
            *level = (128.0 + 16.0 * value).clamp(1.0, 255.0) as u8;
        }
    }
}

fn tunnel(cells: &mut Vec<u32>, ink: &mut [f32], came: &[u32], end: usize) {
    let mut path = Vec::new();
    let mut at = end;
    while ink[at] <= 0.0 {
        path.push(at);
        at = came[at] as usize;
    }
    for &at in path.iter().rev() {
        ink[at] = OPENED;
        cells.push(at as u32);
    }
}

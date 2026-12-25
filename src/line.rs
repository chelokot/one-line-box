use crate::field::{CELLS, SIDE};

const TURNS: [usize; 4] = [1, SIDE, 1usize.wrapping_neg(), SIDE.wrapping_neg()];
const PARTS: i32 = 64;
const EVEN: i32 = 128;
const SOFTEN: usize = 3;

pub struct Line {
    ink: Vec<bool>,
    blocked: Vec<u32>,
    darts: Vec<u32>,
    parts: Vec<i32>,
    pub points: Vec<[u16; 2]>,
}

fn step(at: usize, turn: usize) -> usize {
    at.wrapping_add(TURNS[turn & 3])
}

impl Line {
    pub fn new() -> Self {
        Line { ink: vec![false; CELLS], blocked: Vec::new(), darts: Vec::new(), parts: Vec::new(), points: Vec::new() }
    }

    fn grow(&mut self, at: usize) -> bool {
        let ends = (0..4)
            .filter(|&turn| {
                let near = step(at, turn);
                self.ink[near] && !(self.ink[step(at, turn + 1)] && self.ink[step(near, turn + 1)])
            })
            .count();
        self.ink[at] |= ends == 1;
        ends == 1
    }

    fn next(&self, at: usize, turn: usize) -> (usize, usize) {
        let aside = step(at, turn + 1);
        if !self.ink[aside] {
            (at, (turn + 1) & 3)
        } else if !self.ink[step(aside, turn)] {
            (aside, turn)
        } else {
            (step(aside, turn), (turn + 3) & 3)
        }
    }

    pub fn trace(&mut self, order: &[u32], levels: &[u8]) {
        self.ink.fill(false);
        let Some((&seed, rest)) = order.split_first() else { return };
        self.ink[seed as usize] = true;
        let mut waiting = std::mem::take(&mut self.blocked);
        waiting.clear();
        waiting.extend(rest.iter().filter(|&&at| !self.grow(at as usize)));
        loop {
            let before = waiting.len();
            waiting.retain(|&at| !self.grow(at as usize));
            if waiting.len() == before {
                break;
            }
        }
        self.blocked = waiting;

        let mut at = seed as usize;
        while self.ink[at] {
            at -= 1;
        }
        let start = (at + 1, 2);
        let mut here = start;
        self.darts.clear();
        self.parts.clear();
        loop {
            let (at, turn) = here;
            let (inner, outer) = (i32::from(levels[at]), i32::from(levels[step(at, turn)]));
            let part = if inner > EVEN && outer < EVEN { (inner - EVEN) * PARTS / (inner - outer) } else { PARTS / 2 };
            self.darts.push((at * 4 + turn) as u32);
            self.parts.push(part.clamp(1, PARTS - 1));
            here = self.next(at, turn);
            if here == start {
                break;
            }
        }
        self.soften();
    }

    fn soften(&mut self) {
        let place = |dart: u32, part: i32| {
            let (at, turn) = (dart as usize / 4, dart & 3);
            let (x, y) = ((at % SIDE) as i32 * PARTS, (at / SIDE) as i32 * PARTS);
            match turn {
                0 => [x + part, y],
                1 => [x, y + part],
                2 => [x - part, y],
                _ => [x, y - part],
            }
        };
        let count = self.darts.len();
        let mut spots: Vec<[i32; 2]> = self.darts.iter().zip(&self.parts).map(|(&dart, &part)| place(dart, part)).collect();
        for _ in 0..SOFTEN {
            let mut before = spots[count - 1];
            for n in 0..count {
                let after = spots[if n + 1 == count { 0 } else { n + 1 }];
                let turn = self.darts[n] & 3;
                let axis = (turn & 1) as usize;
                let (here, across) = (spots[n], 1 - axis);
                let (from, to) = ((here[across] - before[across]).abs(), (after[across] - here[across]).abs());
                let between = (here[across] - before[across]) * (after[across] - here[across]) >= 0;
                let chord = if between && from + to > 0 { (before[axis] * to + after[axis] * from + (from + to) / 2) / (from + to) } else { (before[axis] + after[axis]) / 2 };
                let middle = (here[axis] + chord) / 2;
                let moved = if turn < 2 { middle - spots[n][axis] } else { spots[n][axis] - middle };
                self.parts[n] = (self.parts[n] + moved).clamp(1, PARTS - 1);
                before = spots[n];
                spots[n] = place(self.darts[n], self.parts[n]);
            }
        }
        self.points.clear();
        self.points.extend(spots.iter().map(|p| p.map(|v| v as u16)));
    }
}

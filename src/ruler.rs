use crate::bends::Flank;
use crate::frame::Edge;
use crate::style::*;
use crate::vector::*;

const SLICES: usize = 60;
const ROOM: [f64; 2] = [0.8, 1.3];
const STICKY: [f64; 2] = [0.3, 0.7];

/// Where the strokes of one row stand, counted from the end where its edge starts.
pub struct Ruler {
    from: f64,
    slice: f64,
    passed: [f64; SLICES + 1],
    forward: bool,
}

impl Ruler {
    pub fn new(edge: &Edge, flank: &Flank) -> Self {
        let [from, to] = flank.span;
        let slice = (to - from) / SLICES as f64;
        let mut passed = [0.0; SLICES + 1];
        let mut before = flank.bend(edge, from);
        for n in 0..SLICES {
            let after = flank.bend(edge, from + (n + 1) as f64 * slice);
            let density: f64 = (0..2)
                .map(|half| clamp(1.0 + SPREAD * edge.beam * (after[half] - before[half]) / slice, 0.4, 2.0) / 1f64.hypot(LEAN * (before[half] + after[half]) / 2.0))
                .fold(f64::MAX, f64::min);
            passed[n + 1] = passed[n] + slice * density / edge.pitch;
            before = after;
        }
        Ruler { from, slice, passed, forward: edge.heading > 0.0 }
    }
    fn flip(&self, count: f64) -> f64 {
        if self.forward { count } else { self.passed[SLICES] - count }
    }
    fn count_at(&self, x: f64) -> f64 {
        let along = (x - self.from) / self.slice;
        let n = along.floor().clamp(0.0, (SLICES - 1) as f64) as usize;
        self.flip(mix(self.passed[n], self.passed[n + 1], along - n as f64))
    }
    fn place_of(&self, count: f64) -> f64 {
        let sought = self.flip(count);
        let n = self.passed.partition_point(|&p| p < sought - 1e-9).clamp(1, SLICES);
        self.from + self.slice * ((n - 1) as f64 + (sought - self.passed[n - 1]) / (self.passed[n] - self.passed[n - 1]))
    }
    /// The nearest stroke for a `phase` of 0, the nearest gap between two strokes for 0.5.
    pub fn snap(&self, x: f64, phase: f64) -> f64 {
        let count = self.count_at(x) - phase;
        self.place_of(count.floor() + smoothstep(STICKY[0], STICKY[1], count - count.floor()) + phase)
    }
    /// All strokes between two that are fixed. A new one grows once there is room for a gap next to the fixed one.
    pub fn spread(&self, ends: [f64; 2], mut pen: impl FnMut(f64, f64)) {
        let [a, b] = ends.map(|x| self.count_at(x));
        let (low, high) = (a.min(b), a.max(b));
        let grown = |far: f64| smoothstep(ROOM[0], ROOM[1], far);
        let mut n = low.ceil();
        while n <= high {
            pen(self.place_of(n), grown(n - low) * grown(high - n));
            n += 1.0;
        }
    }
}

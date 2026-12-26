use crate::bends::Flank;
use crate::frame::Edge;
use crate::style::*;
use crate::vector::*;

const SLICES: usize = 60;
const HIDDEN: f64 = 0.3;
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
                .sum();
            passed[n + 1] = passed[n] + slice * density / (2.0 * edge.pitch);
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
    pub fn spread(&self, ends: [(f64, f64); 2], mut pen: impl FnMut(f64, f64)) {
        let mut ends = ends.map(|(x, held)| (self.count_at(x), held));
        if ends[0].0 > ends[1].0 {
            ends.swap(0, 1);
        }
        let [low, high] = ends;
        let mut n = (low.0 - 1e-6).ceil();
        while n <= (high.0 + 1e-6).floor() {
            let (early, late) = (n - low.0, high.0 - n);
            let grown = |far: f64, held: f64| mix(far.min(1.0), smoothstep(0.0, HIDDEN, far), held);
            pen(self.place_of(n), grown(early, low.1) * grown(late, high.1));
            n += 1.0;
        }
    }
}

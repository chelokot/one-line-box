use crate::style::{PEN, SIDE};
use crate::vector::Point;
use std::arch::x86_64::*;

const LANES: usize = 8;

const INK: [f32; 3] = [22.0, 22.0, 26.0];
const PAPER: [f32; 3] = [253.0, 252.0, 249.0];
const HALF_WIDTH: f32 = PEN as f32 / 2.0;
const FULL: f32 = 255.0;

pub struct Picture {
    size: usize,
    zoom: f32,
    cover: Vec<u8>,
}

struct Tone {
    paper: i32,
    slope: i32,
}

impl Tone {
    fn new(paper: f32, ink: f32) -> Self {
        let scale = (1 << 16) as f32;
        Tone { paper: ((paper + 0.5) * scale) as i32, slope: ((ink - paper) * scale / FULL) as i32 }
    }
    fn at(&self, cover: i32) -> u8 {
        ((self.paper + self.slope * cover) >> 16) as u8
    }
}

struct Near {
    a: [f32; 2],
    d: [f32; 2],
    share: f32,
    reach: f32,
}

fn rounded(values: __m256) -> [u8; LANES] {
    // SAFETY: .cargo/config.toml builds for a processor with AVX2.
    unsafe {
        let words = _mm256_cvtps_epi32(values);
        let halves = _mm_packus_epi32(_mm256_castsi256_si128(words), _mm256_extracti128_si256(words, 1));
        _mm_cvtsi128_si64(_mm_packus_epi16(halves, halves)).to_le_bytes()
    }
}

impl Near {
    fn darken(&self, cells: &mut [u8; LANES], x: f32, y: f32) {
        let Near { a, d, share, reach } = *self;
        // SAFETY: .cargo/config.toml builds for a processor with AVX2, and `cells` holds the eight bytes.
        unsafe {
            let all = |v: f32| _mm256_set1_ps(v);
            let (none, one) = (_mm256_setzero_ps(), all(1.0));
            let px = _mm256_add_ps(all(x - a[0]), _mm256_setr_ps(0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0));
            let py = all(y - a[1]);
            let t = _mm256_mul_ps(_mm256_fmadd_ps(px, all(d[0]), _mm256_mul_ps(py, all(d[1]))), all(share));
            let t = _mm256_min_ps(_mm256_max_ps(t, none), one);
            let ex = _mm256_fnmadd_ps(all(d[0]), t, px);
            let ey = _mm256_fnmadd_ps(all(d[1]), t, py);
            let away = _mm256_sqrt_ps(_mm256_fmadd_ps(ex, ex, _mm256_mul_ps(ey, ey)));
            let near = _mm256_min_ps(_mm256_max_ps(_mm256_sub_ps(all(reach), away), none), one);
            let new = rounded(_mm256_mul_ps(near, all(FULL)));
            (0..LANES).for_each(|n| cells[n] = cells[n].max(new[n]));
        }
    }
}

impl Picture {
    pub fn new(size: usize, margin: f32) -> Self {
        Picture { size, zoom: size as f32 / (SIDE as f32 * margin), cover: vec![0; size * size] }
    }

    /// Draws the closed line through these places. The middle of the page is at zero.
    pub fn draw(&mut self, line: &[Point]) {
        self.cover.fill(0);
        let (zoom, shift) = (self.zoom, self.size as f32 / 2.0 - 0.5);
        let mut points = line.iter().map(|p| p.map(|v| v as f32 * zoom + shift));
        let Some(first) = points.next() else { return };
        let mut from = first;
        for to in points.chain([first]) {
            self.lay(from, to);
            from = to;
        }
    }

    fn lay(&mut self, a: [f32; 2], b: [f32; 2]) {
        let reach = HALF_WIDTH * self.zoom + 0.5;
        let d = [b[0] - a[0], b[1] - a[1]];
        let share = 1.0 / (d[0] * d[0] + d[1] * d[1]).max(1e-12);
        let low = |n: usize| (a[n].min(b[n]) - reach).max(0.0) as usize;
        let high = |n: usize| ((a[n].max(b[n]) + reach) as usize + 1).min(self.size);
        let (left, right) = (low(0), high(0));
        let near = Near { a, d, share, reach };
        for y in low(1)..high(1) {
            for x in (left..right).step_by(LANES) {
                let x = x.min(self.size - LANES);
                let cells: &mut [u8; LANES] = (&mut self.cover[y * self.size + x..][..LANES]).try_into().unwrap();
                near.darken(cells, x as f32, y as f32);
            }
        }
    }

    pub fn rgb(&self) -> Vec<u8> {
        let tones: [Tone; 3] = std::array::from_fn(|n| Tone::new(PAPER[n], INK[n]));
        self.cover.iter().flat_map(|&cover| tones.each_ref().map(|tone| tone.at(i32::from(cover)))).collect()
    }

    pub fn yuv(&self) -> Vec<u8> {
        let shade = |[r, g, b]: [f32; 3]| {
            [16.0 + (65.481 * r + 128.553 * g + 24.966 * b) / 255.0, 128.0 + (-37.797 * r - 74.203 * g + 112.0 * b) / 255.0, 128.0 + (112.0 * r - 93.786 * g - 18.214 * b) / 255.0]
        };
        let (ink, paper) = (shade(INK), shade(PAPER));
        let [light, blue, red] = std::array::from_fn(|n| Tone::new(paper[n], ink[n]));
        let mut out = Vec::with_capacity(self.cover.len() * 3 / 2);
        out.extend(self.cover.iter().map(|&cover| light.at(i32::from(cover))));
        for tone in [blue, red] {
            for rows in self.cover.chunks_exact(2 * self.size) {
                let (upper, lower) = rows.split_at(self.size);
                let sum = |p: &[u8]| i32::from(p[0]) + i32::from(p[1]);
                out.extend(upper.chunks_exact(2).zip(lower.chunks_exact(2)).map(|(p, q)| tone.at((sum(p) + sum(q)) / 4)));
            }
        }
        out
    }
}

use crate::field::SIDE;

const INK: [f32; 3] = [22.0, 22.0, 26.0];
const PAPER: [f32; 3] = [253.0, 252.0, 249.0];
const HALF_WIDTH: f32 = 0.78;
const PARTS: f32 = 64.0;

pub struct Picture {
    size: usize,
    zoom: f32,
    cover: Vec<f32>,
}

impl Picture {
    pub fn new(size: usize, margin: f32) -> Self {
        Picture { size, zoom: size as f32 / (SIDE as f32 * margin), cover: vec![0.0; size * size] }
    }

    pub fn draw(&mut self, points: impl ExactSizeIterator<Item = [u32; 2]>) {
        self.cover.fill(0.0);
        let shift = self.size as f32 / 2.0 - self.zoom * (SIDE as f32 / 2.0 - 0.5);
        let on_paper = |p: [u32; 2]| p.map(|v| v as f32 / PARTS * self.zoom + shift);
        let half = HALF_WIDTH * self.zoom;
        let reach = half + 0.5;
        let mut points = points.map(on_paper);
        let Some(first) = points.next() else { return };
        let mut a = first;
        for b in points.chain([first]) {
            let d = [b[0] - a[0], b[1] - a[1]];
            let scale = 1.0 / (d[0] * d[0] + d[1] * d[1]).max(1e-12);
            let low = |n: usize| (a[n].min(b[n]) - reach - 0.5).ceil().max(0.0) as usize;
            let high = |n: usize| ((a[n].max(b[n]) + reach - 0.5).floor() as usize + 1).min(self.size);
            let (left, right) = (low(0), high(0));
            for y in low(1)..high(1) {
                let py = y as f32 + 0.5 - a[1];
                for (n, cover) in self.cover[y * self.size + left..y * self.size + right].iter_mut().enumerate() {
                    let px = (left + n) as f32 + 0.5 - a[0];
                    let t = ((px * d[0] + py * d[1]) * scale).clamp(0.0, 1.0);
                    let (ex, ey) = (px - d[0] * t, py - d[1] * t);
                    *cover = cover.max((reach - (ex * ex + ey * ey).sqrt()).min(1.0));
                }
            }
            a = b;
        }
    }

    pub fn rgb(&self) -> Vec<u8> {
        self.cover.iter().flat_map(|&cover| std::array::from_fn::<u8, 3, _>(|n| (PAPER[n] + (INK[n] - PAPER[n]) * cover + 0.5) as u8)).collect()
    }

    pub fn yuv(&self) -> Vec<u8> {
        let shade = |[r, g, b]: [f32; 3]| {
            [16.0 + (65.481 * r + 128.553 * g + 24.966 * b) / 255.0, 128.0 + (-37.797 * r - 74.203 * g + 112.0 * b) / 255.0, 128.0 + (112.0 * r - 93.786 * g - 18.214 * b) / 255.0]
        };
        let (ink, paper) = (shade(INK), shade(PAPER));
        let tone = |n: usize, cover: f32| (paper[n] + (ink[n] - paper[n]) * cover + 0.5) as u8;
        let mut out: Vec<u8> = self.cover.iter().map(|&cover| tone(0, cover)).collect();
        for n in 1..3 {
            for rows in self.cover.chunks_exact(2 * self.size) {
                let (upper, lower) = rows.split_at(self.size);
                out.extend(upper.chunks_exact(2).zip(lower.chunks_exact(2)).map(|(p, q)| tone(n, (p[0] + p[1] + q[0] + q[1]) / 4.0)));
            }
        }
        out
    }
}

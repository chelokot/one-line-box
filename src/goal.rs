//! The figure that the line draws, in pure black, and how well the line covers it once its short gaps are filled.
//!
//! Every face of the box carries a frame of four square bars. An edge whose two faces turn to the same side has a gap
//! between their frames, and on the outline the two frames lie on each other. The gaps open slowly, so the figure never jumps.
use crate::outline::outline;
use crate::style::{AJAR, BAR, CAMERA, GAP, HALF, PEN};
use crate::vector::*;

/// How many pixels of one unit the page has on each side.
pub const PAGE: usize = 720;
/// In how many directions the ways between two black places are looked for, within a quarter turn.
const WAYS: usize = 60;
/// In how many steps of a unit lengths are measured, and up to how many units.
const STEPS: f64 = 16.0;
const LONGEST: usize = 80;

type Page = Vec<bool>;

/// How well a line covers the figure.
#[derive(Clone, Copy, Debug)]
pub struct Fit {
    /// The black that both have, as a part of the black that any of them has.
    pub share: f64,
    /// All gaps shorter than this are filled.
    pub long: f64,
}

fn put(m: &Matrix, p: [f64; 3]) -> Point {
    let [x, y, z] = std::array::from_fn(|row| (0..3).map(|i| m[row * 3 + i] * p[i]).sum::<f64>());
    let zoom = CAMERA / (CAMERA - z);
    [x * zoom, y * zoom]
}

/// Paints everything between these places.
fn paint_between(page: &mut Page, places: &[Point]) {
    let middle = PAGE as f64 / 2.0;
    let pixel = |v: f64| clamp((v + middle - 0.5).ceil(), 0.0, PAGE as f64) as usize;
    let range = |axis: usize| places.iter().map(|p| p[axis]).fold((f64::MAX, f64::MIN), |(low, high), v| (low.min(v), high.max(v)));
    let (top, bottom) = range(1);
    for row in pixel(top)..pixel(bottom) {
        let y = row as f64 + 0.5 - middle;
        let (mut from, mut to) = (f64::MAX, f64::MIN);
        for (n, p) in places.iter().enumerate() {
            for q in places[n + 1..].iter().filter(|q| (p[1] < y) != (q[1] < y)) {
                let x = mix(p[0], q[0], (y - p[1]) / (q[1] - p[1]));
                (from, to) = (from.min(x), to.max(x));
            }
        }
        page[row * PAGE..][pixel(from)..pixel(to).max(pixel(from))].fill(true);
    }
}

/// The figure at some rotation.
pub fn figure(m: &Matrix) -> Page {
    let seen = |axis: usize, side: usize| {
        let [j, k] = [(axis + 1) % 3, (axis + 2) % 3];
        let ring = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(a, b)| {
            let mut p = [0.0; 3];
            [(axis, side), (j, a), (k, b)].iter().for_each(|&(i, end)| p[i] = if end == 1 { HALF[i] } else { -HALF[i] });
            put(m, p)
        });
        let around: f64 = (0..4).map(|n| norm(minus(ring[(n + 1) % 4], ring[n]))).sum();
        cross(minus(ring[2], ring[0]), minus(ring[3], ring[1])) / around * if side == 1 { 1.0 } else { -1.0 }
    };
    let seen: [[f64; 2]; 3] = std::array::from_fn(|axis| [seen(axis, 0), seen(axis, 1)]);
    let gap = |one: (usize, usize), two: (usize, usize)| {
        let [one, two] = [one, two].map(|(axis, side)| seen[axis][side]);
        if one * two > 0.0 { GAP * smoothstep(0.0, AJAR, one.abs().min(two.abs())) } else { 0.0 }
    };
    let mut page = vec![false; PAGE * PAGE];
    let faces = || (0..3).flat_map(|axis| [(axis, 0), (axis, 1)]);
    for face in faces() {
        for to in faces().filter(|to| to.0 != face.0) {
            let along = 3 - face.0 - to.0;
            let begin = gap(face, to);
            let places: [Point; 8] = std::array::from_fn(|n| {
                let end = (along, n & 1);
                let sign = |side: usize| if side == 1 { 1.0 } else { -1.0 };
                let mut p = [0.0; 3];
                p[along] = sign(end.1) * (HALF[along] - gap(face, end).max(gap(to, end)));
                p[to.0] = sign(to.1) * (HALF[to.0] - begin - BAR * (n >> 1 & 1) as f64);
                p[face.0] = sign(face.1) * (HALF[face.0] + BAR * ((n >> 2) as f64 - 0.5));
                put(m, p)
            });
            paint_between(&mut page, &places);
        }
    }
    page
}

fn painted(line: &[Point]) -> Page {
    let mut page = vec![false; PAGE * PAGE];
    let middle = PAGE as f64 / 2.0;
    let pixel = |v: f64| clamp(v + middle, 0.0, PAGE as f64 - 1.0) as usize;
    for (n, &p) in line.iter().enumerate() {
        let q = line[(n + 1) % line.len()];
        let along = minus(q, p);
        for row in pixel(p[1].min(q[1]) - PEN)..=pixel(p[1].max(q[1]) + PEN) {
            for column in pixel(p[0].min(q[0]) - PEN)..=pixel(p[0].max(q[0]) + PEN) {
                let at = [column as f64 + 0.5 - middle, row as f64 + 0.5 - middle];
                let share = clamp(dot(minus(at, p), along) / dot(along, along).max(1e-12), 0.0, 1.0);
                page[row * PAGE + column] |= norm(minus(at, mix_point(p, q, share))) < PEN / 2.0;
            }
        }
    }
    page
}

fn turned<T: Copy>(page: &[T]) -> Vec<T> {
    (0..PAGE * PAGE).map(|at| page[at % PAGE * PAGE + at / PAGE]).collect()
}

/// Makes `least` the length of the shortest way through each pixel from black to black that runs `slope` pixels aside per row.
fn shorten(black: &[bool], slope: f64, least: &mut [u16], before: &mut [u8]) {
    let shifts: Vec<usize> = (0..PAGE).map(|row| (((row as f64) - if slope < 0.0 { PAGE as f64 - 1.0 } else { 0.0 }) * slope).round() as usize).collect();
    let most = *shifts.iter().max().unwrap();
    let long = (1f64.hypot(slope) * STEPS).round() as u16;
    // How many rows ago each of the slanted ways was at something black.
    let mut since = vec![u8::MAX; PAGE + most];
    for (row, shift) in shifts.iter().enumerate() {
        let places = black[row * PAGE..][..PAGE].iter().zip(&mut before[row * PAGE..][..PAGE]);
        for (since, (black, before)) in since[most - shift..][..PAGE].iter_mut().zip(places) {
            *since = if *black { 0 } else { since.saturating_add(1) };
            *before = *since;
        }
    }
    since.fill(u8::MAX);
    for (row, shift) in shifts.iter().enumerate().rev() {
        let places = black[row * PAGE..][..PAGE].iter().zip(&before[row * PAGE..][..PAGE]).zip(&mut least[row * PAGE..][..PAGE]);
        for (since, ((black, before), least)) in since[most - shift..][..PAGE].iter_mut().zip(places) {
            *since = if *black { 0 } else { since.saturating_add(1) };
            *least = (*least).min(since.saturating_add(*before) as u16 * long);
        }
    }
}

/// For every pixel how long the shortest straight way through it is from black to black, in steps.
fn gaps(black: &Page) -> Vec<u16> {
    let mut before = vec![0; PAGE * PAGE];
    let mut both = [black.clone(), turned(black)].map(|black| {
        let mut least = vec![u16::MAX; PAGE * PAGE];
        for way in 0..WAYS {
            let angle = ((way as f64 + 0.5) / WAYS as f64 - 0.5) * std::f64::consts::FRAC_PI_2;
            shorten(&black, angle.tan(), &mut least, &mut before);
        }
        least
    });
    both[1] = turned(&both[1]);
    both[0].iter().zip(&both[1]).map(|(one, two)| *one.min(two)).collect()
}

/// The filled line on top of the figure, in red, green and blue: black where both are, red where the line lacks black, blue where it has too much.
pub fn compared(m: &Matrix) -> Vec<u8> {
    let long = (fit(m).long * STEPS) as u16;
    let colour = |(gap, wanted): (&u16, &bool)| match (*gap < long, wanted) {
        (true, true) => [30, 30, 30],
        (false, true) => [230, 60, 50],
        (true, false) => [50, 110, 230],
        (false, false) => [255; 3],
    };
    gaps(&painted(&outline(m))).iter().zip(&figure(m)).flat_map(colour).collect()
}

/// How well the line covers the figure at some rotation, with the best length to fill.
pub fn fit(m: &Matrix) -> Fit {
    let figure = figure(m);
    let mut filled = [vec![0usize; LONGEST * STEPS as usize], vec![0; LONGEST * STEPS as usize]];
    for (gap, &wanted) in gaps(&painted(&outline(m))).iter().zip(&figure) {
        if let Some(count) = filled[usize::from(wanted)].get_mut(*gap as usize) {
            *count += 1;
        }
    }
    let wanted = figure.iter().filter(|&&wanted| wanted).count();
    let (mut much, mut right) = (0, 0);
    let fits = filled[0].iter().zip(&filled[1]).enumerate().map(|(n, (more, good))| {
        (much, right) = (much + more, right + good);
        Fit { share: right as f64 / (wanted + much) as f64, long: (n + 1) as f64 / STEPS }
    });
    fits.max_by(|a, b| a.share.total_cmp(&b.share)).unwrap()
}

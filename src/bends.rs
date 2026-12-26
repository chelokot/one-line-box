use crate::frame::*;
use crate::style::*;
use crate::vector::*;

#[derive(Clone, Copy)]
pub struct Tie {
    pub face: Option<usize>,
    pub end: Option<f64>,
    pub sharp: f64,
}

#[derive(Clone, Copy)]
pub struct End {
    pub veil: f64,
    pub held: f64,
    pub step: f64,
    pub turned: [f64; 2],
    pub bend: [f64; 2],
}

pub struct Flank {
    pub edge: usize,
    pub side: f64,
    pub beds: Vec<usize>,
    skew: [f64; 2],
    pub ends: [End; 2],
    pub span: [f64; 2],
}

pub struct Bends {
    pub flanks: Vec<Flank>,
    pub ties: Vec<Vec<Tie>>,
}

struct Corner {
    held: f64,
    step: f64,
    turned: [f64; 2],
    bend: [f64; 2],
}

pub fn wheel_of(face: &Face, edge: &Edge) -> f64 {
    let across = |n: usize| if edge.j == n { edge.tj } else { edge.tk };
    if edge.i == face.j { -across(face.k) } else { across(face.j) }
}

fn look(face: &Face) -> f64 {
    let turned = smoothstep(0.0, TURN, face.thickness);
    if face.seen { turned } else { -turned }
}

pub fn dominance(faces: &[Face], edge: &Edge, other: &Edge, face: usize) -> f64 {
    clamp(look(&faces[edge.beyond(face)]) - look(&faces[other.beyond(face)]), -1.0, 1.0)
}

fn tie(edge: &Edge, other: &Edge) -> Tie {
    let met = [other.corner(-1.0), other.corner(1.0)];
    Tie {
        face: [edge.fj, edge.fk].into_iter().find(|&face| face == other.fj || face == other.fk),
        end: [-1.0, 1.0].into_iter().find(|&end| met.contains(&edge.corner(end))),
        sharp: smoothstep(0.8, 0.45, cross(edge.direction, other.direction).abs()),
    }
}

struct Way {
    side: f64,
    bed: usize,
    into: f64,
    plane: f64,
}

fn ways_of(camera: &Camera, edge: &Edge) -> [Way; 2] {
    let across = |n: usize| if n == edge.j { edge.tj } else { edge.tk };
    let skew = |n: usize| {
        let mut c = spot(edge.i, 0.0, edge.j, edge.tj, edge.k, edge.tk);
        let p = camera.at(c);
        c[n] *= 0.9;
        let d = minus(p, camera.at(c)).map(|v| v * 10.0 / HALF[n]);
        let (a, b) = (dot(d, edge.direction), dot(d, edge.normal));
        a * b / (b * b + SKEW_SOFTNESS / 2.0 * (a * a + b * b) + 0.015)
    };
    let inward = |n: usize, o: usize| {
        let t = across(o);
        let mut c = spot(edge.i, 0.0, n, across(n), o, t);
        let p = camera.at(c);
        c[o] = t * 0.9;
        if dot(minus(camera.at(c), p), edge.normal) < 0.0 { -1.0 } else { 1.0 }
    };
    [(edge.j, edge.k, edge.fj), (edge.k, edge.j, edge.fk)].map(|(into, plane, bed)| Way { side: inward(into, plane), bed, into: skew(into), plane: skew(plane) })
}

impl Bends {
    pub fn new(Frame { camera, faces, edges, .. }: &Frame) -> Self {
        let ties = edges.iter().map(|edge| edges.iter().map(|other| tie(edge, other)).collect()).collect();
        let mut flanks: Vec<Flank> = Vec::with_capacity(24);
        for (at, edge) in edges.iter().enumerate() {
            let calm = |[inner, outer]: [f64; 2]| {
                let (hook, tilt) = ((inner + outer) / 2.0, (outer - inner) / 2.0);
                let bent = HOOK * (4.0 * hook).tanh() + (1.0 - HOOK) * hook;
                [bent - tilt * (1.0 - UPRIGHT), bent + tilt * (1.0 - UPRIGHT)]
            };
            let ways = ways_of(camera, edge);
            let blank = End { veil: 0.0, held: 0.0, step: 0.0, turned: [0.0; 2], bend: [0.0; 2] };
            let mut lay = |side: f64, beds: Vec<usize>, skew: [f64; 2]| {
                let mut flank = Flank { edge: at, side, beds, skew: calm(skew), ends: [blank; 2], span: [0.0; 2] };
                flank.ends = [-edge.heading, edge.heading].map(|end| end_of(camera, faces, edges, edge, &flank, end));
                let steps = flank.ends.map(|end| end.step);
                let total = steps[0] + steps[1];
                let squeeze = (edge.length / if total == 0.0 { 1.0 } else { total }).min(1.0);
                flank.span = [steps[0] * squeeze, edge.length - steps[1] * squeeze];
                flanks.push(flank);
            };
            if edge.kind == Kind::Rim {
                let [first, second] = &ways;
                let (shown, hidden) = if faces[edge.fj].seen { (first, second) } else { (second, first) };
                lay(shown.side, vec![shown.bed, hidden.bed], [-shown.side * shown.plane, shown.side * shown.into]);
            } else {
                for way in &ways {
                    let last = if way.side == ways[1].side { &ways[1] } else { way };
                    lay(way.side, vec![way.bed], [-way.side * last.into, way.side * last.plane]);
                }
            }
        }
        Bends { flanks, ties }
    }

    pub fn of(&self, edge: usize) -> impl Iterator<Item = &Flank> {
        self.flanks.iter().filter(move |flank| flank.edge == edge)
    }
}

fn corner_at(camera: &Camera, faces: &[Face], edges: &[Edge], edge: &Edge, flank: &Flank, end: f64, face: &Face) -> Corner {
    let inward = if end == edge.heading { -1.0 } else { 1.0 };
    let inner = flank.skew[0] * inward;
    let n = if face.i == edge.j { edge.k } else { edge.j };
    let mut c = spot(edge.i, end, edge.j, edge.tj, edge.k, edge.tk);
    let p = camera.at(c);
    c[n] = -c[n];
    let q = camera.at(c);
    let d = minus(q, p);
    let l = norm(d);
    let same = |a: Point, b: Point| (a[0] - b[0]).abs() + (a[1] - b[1]).abs() < 1e-6;
    let other = edges.iter().find(|e| e.i == n && ((same(e.hub, p) && same(e.tail, q)) || (same(e.tail, p) && same(e.hub, q))));
    let (a, b) = if l < 1.0 { (0.0, 1.0) } else { (inward * dot(d, edge.direction) / l, dot(d, edge.normal).abs() / l) };
    let slope = a * b / (b * b + 0.02);
    let arm = clamp(slope, -SPLAY, SPLAY);
    let margin = (other.map_or(0.0, |other| other.width) + GAP + BRIM) / b.max(0.25);
    let reach = [(0.0, inner), (1.0, 0.0), (2.0, arm)]
        .into_iter()
        .map(|(beams, shift)| (edge.width + beams * edge.beam).min(0.5 * l * b) * slope - shift * edge.beam)
        .fold(f64::MIN, f64::max);
    let calm = smoothstep(15.0, 60.0, face.thickness);
    let won = other.map_or(1.0, |other| dominance(faces, edge, other, face_at(face.i, face.side)));
    let half = clamp((1.0 + a) / b.max(0.1), 0.0, 2.0);
    let held = 1.0 + won.min(0.0);
    let wins = won.max(0.0);
    let met = (0.5 * edge.pitch).max((edge.width + edge.beam) * half);
    let marched = mix(0.5 * edge.pitch, clamp(margin + reach, 0.5 * edge.pitch, BLUNT * edge.pitch), calm);
    Corner {
        held,
        turned: [held * calm * (1.0 - wins), held * calm],
        bend: [-inward * half, inward * mix(half, arm, wins)],
        step: held * mix(met, marched, wins),
    }
}

fn end_of(camera: &Camera, faces: &[Face], edges: &[Edge], edge: &Edge, flank: &Flank, end: f64) -> End {
    let near = (1.0 + look(&faces[face_at(edge.i, end)])) / 2.0;
    let wide: Vec<f64> = flank.beds.iter().map(|&bed| look(&faces[bed]).abs().max(1e-6)).collect();
    let weights: Vec<f64> = match wide[..] {
        [first, second] => vec![first * (near + (1.0 - near) * (1.0 - second)), second * (1.0 - near + near * (1.0 - first))],
        _ => vec![1.0],
    };
    let total: f64 = weights.iter().sum();
    let corners: Vec<(f64, Corner)> = flank
        .beds
        .iter()
        .zip(&weights)
        .map(|(&bed, weight)| (weight / total, corner_at(camera, faces, edges, edge, flank, end, &faces[bed])))
        .collect();
    let blend = |value: &dyn Fn(&Corner) -> f64| corners.iter().map(|(share, corner)| share * value(corner)).sum::<f64>();
    let turned = [0, 1].map(|half| blend(&|corner| corner.turned[half]));
    End {
        veil: flank.beds.iter().zip(&corners).map(|(&bed, (share, _))| if faces[bed].seen { 0.0 } else { *share }).sum(),
        held: blend(&|corner| corner.held),
        step: blend(&|corner| corner.step),
        turned,
        bend: [0, 1].map(|half| if turned[half] == 0.0 { 0.0 } else { blend(&|corner| corner.turned[half] * corner.bend[half]) / turned[half] }),
    }
}

pub fn drift(edge: &Edge, x: f64, voice: f64) -> f64 {
    let phase = edge.i as f64 * 2.1 + edge.tj * 1.3 + edge.tk * 0.7 + voice * edge.heading * 2.9;
    let place = edge.heading * (2.0 * x / edge.length - 1.0) * HALF[edge.i];
    ((place / 13.0 + phase).sin() + (place / 31.0 + 1.7 * phase).sin() + (place / 7.3 - phase).sin()) / 3.0
}

pub fn tremor(edge: &Edge, x: f64, voice: f64) -> f64 {
    let place = edge.heading * (2.0 * x / edge.length - 1.0) * HALF[edge.i];
    ((place / 1.9 + voice).sin() + (place / 3.1 - 2.0 * voice).sin()) / 2.0
}

impl Flank {
    pub fn bend(&self, edge: &Edge, x: f64) -> [f64; 2] {
        let fade = |n: usize| {
            let from = if n == 0 { x } else { edge.length - x };
            1.0 - smoothstep(0.0, FAN * edge.pitch, from - self.ends[n].step)
        };
        let fades = [fade(0), fade(1)];
        [0, 1].map(|half| {
            let wandering = self.skew[half] + edge.heading * WANDER * drift(edge, x, self.side * (1.0 + half as f64));
            (0..2).fold(wandering, |skew, n| mix(skew, self.ends[n].bend[half], self.ends[n].turned[half] * fades[n]))
        })
    }
}

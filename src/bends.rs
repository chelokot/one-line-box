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
    pub trim: f64,
    pub step: f64,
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
    trim: f64,
    step: f64,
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

/// One half of a chevron. It runs along the box, away from the corner nearest to the eye.
struct Arm {
    rise: f64,
    lean: f64,
    side: f64,
    bed: usize,
}

fn arms_of(camera: &Camera, edge: &Edge) -> [Arm; 2] {
    [(edge.k, edge.tk, edge.fj), (edge.j, edge.tj, edge.fk)].map(|(n, t, bed)| {
        let mut c = spot(edge.i, 0.0, edge.j, edge.tj, edge.k, edge.tk);
        let p = camera.at(c);
        c[n] *= 0.9;
        let d = minus(camera.at(c), p).map(|v| v * 10.0 / HALF[n]);
        let (a, b) = (dot(d, edge.direction), dot(d, edge.normal));
        Arm {
            rise: if camera.eye[n] * t < 0.0 { -b } else { b },
            lean: a * b / (b * b + SKEW_SOFTNESS / 2.0 * (a * a + b * b) + 0.015),
            side: if b < 0.0 { -1.0 } else { 1.0 },
            bed,
        }
    })
}

impl Bends {
    pub fn new(Frame { camera, faces, edges, .. }: &Frame) -> Self {
        let ties = edges.iter().map(|edge| edges.iter().map(|other| tie(edge, other)).collect()).collect();
        let mut flanks: Vec<Flank> = Vec::with_capacity(24);
        for (at, edge) in edges.iter().enumerate() {
            let arms = arms_of(camera, edge);
            let blank = End { veil: 0.0, held: 0.0, trim: 0.0, step: 0.0 };
            let mut lay = |side: f64, beds: Vec<usize>| {
                let [first, second] = &arms;
                let (inner, outer) = if side * first.rise > side * second.rise { (second, first) } else { (first, second) };
                let [inward, outward] = match edge.kind {
                    Kind::Front => FRONT_LEAN,
                    Kind::Rim => RIM_LEAN,
                    Kind::Back => BACK_LEAN,
                };
                let mut flank = Flank { edge: at, side, beds, skew: [-side * inward * inner.lean, side * outward * outer.lean], ends: [blank; 2], span: [0.0; 2] };
                flank.ends = [-edge.heading, edge.heading].map(|end| end_of(camera, faces, edges, edge, &flank, end));
                let steps = flank.ends.map(|end| end.step);
                let total = steps[0] + steps[1];
                let squeeze = (edge.length / if total == 0.0 { 1.0 } else { total }).min(1.0);
                flank.span = [steps[0] * squeeze, edge.length - steps[1] * squeeze];
                flanks.push(flank);
            };
            if edge.kind == Kind::Rim {
                let [first, second] = &arms;
                let (shown, hidden) = if faces[edge.fj].seen { (first, second) } else { (second, first) };
                lay(shown.side, vec![shown.bed, hidden.bed]);
            } else {
                for arm in &arms {
                    lay(arm.side, vec![arm.bed]);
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
    let margin = (other.map_or(0.0, |other| other.width) + BRIM) / b.max(0.25);
    let calm = smoothstep(15.0, 60.0, face.thickness);
    let first = |beams: f64| {
        let shift = flank.skew[0] * (1.0 - beams).max(0.0) + flank.skew[1] * (beams - 1.0).max(0.0);
        let reach = (edge.width + beams * edge.beam).min(0.5 * l * b) * slope - inward * shift * edge.beam;
        mix(0.5 * edge.pitch, clamp(margin + reach, 0.5 * edge.pitch, BLUNT * edge.pitch), calm)
    };
    let won = other.map_or(1.0, |other| dominance(faces, edge, other, face_at(face.i, face.side)));
    let held = 1.0 + won.min(0.0);
    let wins = won.max(0.0);
    let marched = first(SHY);
    let look = look(&faces[face_at(edge.i, end)]);
    let bare = match edge.kind {
        Kind::Front => (-look).max(0.0),
        Kind::Rim => 0.0,
        Kind::Back => look.max(0.0),
    };
    Corner {
        held,
        trim: mix(-2.0 * edge.beam, marched - 0.75 * edge.pitch, wins * calm * bare),
        step: held * mix(first(TIED), marched, wins),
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
    End {
        veil: flank.beds.iter().zip(&corners).map(|(&bed, (share, _))| if faces[bed].seen { 0.0 } else { *share }).sum(),
        held: blend(&|corner| corner.held),
        trim: blend(&|corner| corner.trim),
        step: blend(&|corner| corner.step),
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
        [0, 1].map(|half| self.skew[half] + edge.heading * WANDER * drift(edge, x, self.side * (1.0 + half as f64)))
    }
}

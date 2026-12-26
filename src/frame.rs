use crate::style::*;
use crate::vector::*;

pub const FAR: f64 = 1e3;
const NEAR: f64 = 24.0;
pub const SIDES: [f64; 2] = [1.0, -1.0];

pub type Spot = [f64; 3];
pub type Plane = [f64; 3];

pub fn others(i: usize) -> [usize; 2] {
    [(i + 1) % 3, (i + 2) % 3]
}

pub fn spot(i: usize, t: f64, j: usize, tj: f64, k: usize, tk: f64) -> Spot {
    let mut c = [0.0; 3];
    c[i] = t;
    c[j] = tj;
    c[k] = tk;
    c
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Front,
    Rim,
    Back,
}

pub struct Camera {
    matrix: Matrix,
    pub eye: [f64; 3],
}

impl Camera {
    pub fn at(&self, c: Spot) -> Point {
        let v: [f64; 3] = std::array::from_fn(|i| c[i] * HALF[i]);
        let toward = |row: usize| (0..3).map(|i| self.matrix[row * 3 + i] * v[i]).sum::<f64>();
        let zoom = CAMERA / (CAMERA - toward(2));
        [toward(0) * zoom, toward(1) * zoom]
    }
}

pub struct Face {
    pub i: usize,
    pub j: usize,
    pub k: usize,
    pub side: f64,
    ring: [Point; 4],
    pub thickness: f64,
    pub seen: bool,
    pub open: f64,
}

pub struct Edge {
    pub i: usize,
    pub j: usize,
    pub k: usize,
    pub tj: f64,
    pub tk: f64,
    pub fj: usize,
    pub fk: usize,
    pub kind: Kind,
    pub heading: f64,
    pub hub: Point,
    pub tail: Point,
    pub length: f64,
    pub direction: Point,
    pub normal: Point,
    pub shut: f64,
    pub firm: f64,
    pub cut: f64,
    pub beam: f64,
    pub pitch: f64,
    pub width: f64,
    pub cap: f64,
}

impl Edge {
    pub fn along(&self, x: f64) -> Point {
        [self.tail[0] + self.direction[0] * x, self.tail[1] + self.direction[1] * x]
    }
    pub fn beside(&self, side: f64, x: f64, height: f64) -> Point {
        std::array::from_fn(|n| self.tail[n] + self.direction[n] * x + self.normal[n] * side * height)
    }
    pub fn distance(&self, p: Point) -> f64 {
        norm(minus(p, self.along(self.share(p))))
    }
    pub fn share(&self, p: Point) -> f64 {
        clamp(dot(minus(p, self.tail), self.direction), 0.0, self.length)
    }
    pub fn corner(&self, end: f64) -> usize {
        let c = spot(self.i, end, self.j, self.tj, self.k, self.tk);
        (0..3).map(|n| usize::from(c[n] > 0.0) << n).sum()
    }
    pub fn beyond(&self, face: usize) -> usize {
        if self.fj == face { self.fk } else { self.fj }
    }
}

pub struct Window {
    planes: Vec<Plane>,
    direction: Point,
    near: Point,
    inner: [(Point, f64); 2],
    slope: f64,
    low: f64,
    high: f64,
}

pub struct Outside {
    hull: Vec<Plane>,
    windows: Vec<Window>,
}

fn beyond(planes: &[Plane], p: Point) -> f64 {
    planes.iter().fold(-FAR, |value, plane| value.max(p[0] * plane[0] + p[1] * plane[1] - plane[2]))
}

impl Outside {
    pub fn at(&self, p: Point) -> f64 {
        self.beyond(p, 0.0)
    }
    pub fn beyond(&self, p: Point, swell: f64) -> f64 {
        let mut value = beyond(&self.hull, p) - swell;
        if value > NEAR {
            return value;
        }
        for window in &self.windows {
            let depth = -beyond(&window.planes, p);
            if depth <= value {
                continue;
            }
            let u = dot(p, window.direction);
            let from = minus(p, window.near);
            let height = window.inner.iter().map(|(normal, spare)| dot(from, *normal) + spare).fold(f64::MAX, f64::min);
            value = value.max(depth.min(0.32 * ((window.low - u).max(u - window.high) + window.slope * height)));
        }
        value
    }
}

fn convex_hull(points: &[Point]) -> Vec<Point> {
    let mut sorted = points.to_vec();
    sorted.sort_by(|p, q| p[0].total_cmp(&q[0]).then(p[1].total_cmp(&q[1])));
    let chain = |list: &mut dyn Iterator<Item = Point>| {
        let mut out: Vec<Point> = Vec::new();
        for p in list {
            while out.len() > 1 && cross(minus(out[out.len() - 1], out[out.len() - 2]), minus(p, out[out.len() - 1])) <= 1e-9 {
                out.pop();
            }
            out.push(p);
        }
        out.pop();
        out
    };
    let mut hull = chain(&mut sorted.iter().copied());
    hull.extend(chain(&mut sorted.iter().rev().copied()));
    hull
}

fn planes_of(ring: &[Point]) -> Vec<Plane> {
    let count = ring.len() as f64;
    let middle: Point = std::array::from_fn(|n| ring.iter().map(|p| p[n]).sum::<f64>() / count);
    (0..ring.len())
        .filter_map(|n| {
            let p = ring[n];
            let d = minus(ring[(n + 1) % ring.len()], p);
            let l = norm(d);
            if l < 1e-3 {
                return None;
            }
            let normal = [-d[1] / l, d[0] / l];
            let level = dot(normal, p);
            Some(if dot(normal, middle) > level { [-normal[0], -normal[1], -level] } else { [normal[0], normal[1], level] })
        })
        .collect()
}

pub struct Frame {
    pub camera: Camera,
    pub faces: Vec<Face>,
    pub edges: Vec<Edge>,
    pub outside: Outside,
}

pub fn face_at(i: usize, side: f64) -> usize {
    i * 2 + usize::from(side <= 0.0)
}

struct Crossings<'a> {
    camera: &'a Camera,
    sign: [f64; 3],
    lean: [f64; 3],
}

impl Crossings<'_> {
    fn turning(&self, i: usize) -> bool {
        self.lean[i].abs() < 1.0
    }
    fn crossing(&self, i: usize, side: f64) -> (f64, Point) {
        let [j, k] = others(i);
        let end = |t: f64| self.camera.at(spot(i, t, j, self.sign[j], k, self.sign[k]));
        let (a, b) = (end(-1.0), end(1.0));
        let r = minus(b, a);
        let mut best = (FAR, if side > 0.0 { b } else { a });
        for (n, o) in [(j, k), (k, j)] {
            let p = self.camera.at(spot(i, side, o, -self.sign[o], n, -1.0));
            let d = minus(self.camera.at(spot(i, side, o, -self.sign[o], n, 1.0)), p);
            let det = cross(r, d);
            if det.abs() < 1e-9 {
                continue;
            }
            let w = cross(minus(p, a), r) / det;
            let u = cross(minus(p, a), d) / det;
            let t = clamp(w, 0.0, 1.0);
            let miss = (w - t).abs() + (u - clamp(u, 0.0, 1.0)).abs();
            if miss < best.0 {
                best = (miss, [p[0] + d[0] * t, p[1] + d[1] * t]);
            }
        }
        best
    }
    fn knot(&self, front: &Edge) -> Point {
        let i = front.i;
        if self.turning(i) {
            let [low, high] = [-1.0, 1.0].map(|side| front.share(self.crossing(i, side).1));
            return front.along(mix(low, high, (1.0 - self.lean[i]) / 2.0));
        }
        let (miss, point) = self.crossing(i, -self.sign[i]);
        if miss < 1e-6 { point } else { front.hub }
    }
    fn kept(&self, face: &Face, edges: &[Edge]) -> Point {
        let Face { i, j, k, side, seen, .. } = *face;
        if seen {
            let arms: Vec<&Edge> = edges.iter().filter(|edge| edge.kind == Kind::Front && (edge.i == j || edge.i == k)).collect();
            let arm = arms
                .iter()
                .find(|edge| self.turning(edge.i))
                .or_else(|| arms.iter().find(|edge| self.crossing(edge.i, -self.sign[edge.i]).0 < 1e-6))
                .or(arms.first());
            return match arm {
                Some(edge) => self.knot(edge),
                None => self.camera.at(spot(i, side, j, self.lean[j], k, self.lean[k])),
            };
        }
        if self.turning(j) {
            return self.camera.at(spot(i, side, j, self.lean[j], k, -self.sign[k]));
        }
        if self.turning(k) {
            return self.camera.at(spot(i, side, k, self.lean[k], j, -self.sign[j]));
        }
        self.crossing(i, side).1
    }
}

fn window_of(face: &Face, crossings: &Crossings, edges: &[Edge]) -> Window {
    let ring = face.ring;
    let spread = [minus(ring[1], ring[0]), minus(ring[2], ring[1])];
    let d = if norm(spread[0]) > norm(spread[1]) { spread[0] } else { spread[1] };
    let direction = d.map(|v| v / norm(d));
    let levels = ring.map(|p| dot(p, direction));
    let (least, most) = (levels.iter().copied().fold(f64::MAX, f64::min), levels.iter().copied().fold(f64::MIN, f64::max));
    let kept = clamp(dot(crossings.kept(face, edges), direction), least, most);
    let way = if face.seen { 1.0 } else { -1.0 };
    let (sj, sk) = (way * crossings.sign[face.j], way * crossings.sign[face.k]);
    let corner = |tj: f64, tk: f64| crossings.camera.at(spot(face.i, face.side, face.j, tj, face.k, tk));
    let near = corner(sj, sk);
    let ends = [corner(-sj, sk), corner(sj, -sk)];
    let inner = std::array::from_fn(|n| {
        let e = minus(ends[n], near);
        let l = norm(e);
        let flip = if cross(e, minus(ends[1 - n], near)) > 0.0 { 1.0 } else { -1.0 };
        ([-e[1] / l * flip, e[0] / l * flip], 60.0 * smoothstep(20.0, 8.0, l))
    });
    Window {
        planes: planes_of(&ring),
        direction,
        near,
        inner,
        slope: 3.0 * (1.0 - face.open.powi(2)),
        low: kept - face.open * (kept - least + SPARE),
        high: kept + face.open * (most - kept + SPARE),
    }
}

pub fn frame_at(matrix: Matrix) -> Frame {
    let camera = Camera { matrix, eye: [matrix[6], matrix[7], matrix[8]] };
    let eye = camera.eye;
    let faces: Vec<Face> = (0..3)
        .flat_map(|i| SIDES.map(|side| (i, side)))
        .map(|(i, side)| {
            let [j, k] = others(i);
            let ring = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(tj, tk)| camera.at(spot(i, side, j, tj, k, tk)));
            let around: f64 = (0..4).map(|n| norm(minus(ring[(n + 1) % 4], ring[n]))).sum();
            let area = cross(minus(ring[2], ring[0]), minus(ring[3], ring[1])).abs() / 2.0;
            let thickness = 2.0 * area / around;
            Face { i, j, k, side, ring, thickness, seen: side * eye[i] * CAMERA > HALF[i], open: smoothstep(CLOSED, OPEN, thickness) }
        })
        .collect();

    let crossings = Crossings {
        camera: &camera,
        sign: eye.map(|e| if e >= 0.0 { 1.0 } else { -1.0 }),
        lean: std::array::from_fn(|i| clamp(eye[i] * CAMERA / HALF[i], -1.0, 1.0)),
    };
    let mut edges = Vec::with_capacity(12);
    for i in 0..3 {
        let [j, k] = others(i);
        for tj in SIDES {
            for tk in SIDES {
                let (fj, fk) = (face_at(j, tj), face_at(k, tk));
                let kind = match (faces[fj].seen, faces[fk].seen) {
                    (true, true) => Kind::Front,
                    (false, false) => Kind::Back,
                    _ => Kind::Rim,
                };
                let heading = if kind == Kind::Back { -crossings.sign[i] } else { crossings.sign[i] };
                let hub = camera.at(spot(i, heading, j, tj, k, tk));
                let tail = camera.at(spot(i, -heading, j, tj, k, tk));
                let length = norm(minus(hub, tail));
                if length < 1.0 {
                    continue;
                }
                let direction = minus(hub, tail).map(|v| v / length);
                let slimmest = faces[fj].thickness.min(faces[fk].thickness);
                let shut = |face: &Face| if face.seen { 0.0 } else { (1.0 - face.open) * face.thickness.min(OPEN) };
                let middle = spot(i, 0.0, j, tj, k, tk);
                let toward: f64 = (0..3).map(|n| eye[n] * middle[n] * HALF[n]).sum();
                let size = 1.0 + DEPTH * toward / HALF[j].hypot(HALF[k]);
                let bold = if kind == Kind::Back { BACK_BEAM } else { 1.0 };
                let pitch = PITCH * mix(1.0, size, STRETCH);
                edges.push(Edge {
                    i,
                    j,
                    k,
                    tj,
                    tk,
                    fj,
                    fk,
                    kind,
                    heading,
                    hub,
                    tail,
                    length,
                    direction,
                    normal: [-direction[1], direction[0]],
                    shut: if kind == Kind::Rim { shut(&faces[fj]).max(shut(&faces[fk])) } else { 0.0 },
                    firm: smoothstep(CLOSED, 15.0, slimmest),
                    cut: smoothstep(CLOSED, OPEN, slimmest),
                    beam: BEAM * bold * size,
                    pitch,
                    width: if kind == Kind::Rim { 0.0 } else { size * mix(HAIRLINE * smoothstep(0.0, CLOSED, slimmest), CORRIDOR, smoothstep(CLOSED, THIN, slimmest)) },
                    cap: pitch / 4.0,
                });
            }
        }
    }
    let windows = faces.iter().filter(|face| face.open < 1.0).map(|face| window_of(face, &crossings, &edges)).collect();
    let corners = [faces[0].ring, faces[1].ring].concat();
    let outside = Outside { hull: planes_of(&convex_hull(&corners)), windows };
    Frame { camera, faces, edges, outside }
}

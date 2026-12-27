//! Solid shapes: a square bar that follows a way through space, with any angle at its corners.
use super::space::*;

/// A place where the bar turns, or where it begins or ends.
type Place = [f64; 3];

/// Everything that can be drawn besides the box. Each fits into the lengths that are chosen along the three axes.
struct Way {
    places: Vec<Place>,
    is_ring: bool,
    /// Half of the width of the bar.
    half: f64,
    /// Along one of the sides of the bar where it begins.
    up: Place,
}

/// The four corners of a side of the bar, in order around it as it is seen from outside.
pub struct Face {
    pub corners: [usize; 4],
}

pub struct Edge {
    pub ends: [usize; 2],
    /// The side on its left, seen from outside, and the one on its right.
    pub faces: [usize; 2],
    /// Whether both sides lie in one plane, so that there is nothing to see.
    pub is_flat: bool,
}

pub struct Solid {
    pub points: Vec<Space>,
    pub faces: Vec<Face>,
    pub edges: Vec<Edge>,
}

fn way(shape: usize) -> Way {
    let ring = |places: Vec<Place>, half: f64| Way { places, is_ring: true, half, up: [0.0, 0.0, 1.0] };
    let open = |places: Vec<Place>, half: f64| Way { is_ring: false, ..ring(places, half) };
    // Each corner is the one before it, turned by the same angle. Its sine and cosine are roots, which every compiler rounds the same way.
    let around = |far: &[f64], [s, c]: [f64; 2]| {
        let turned = std::iter::successors(Some([0.0, -1.0]), |[x, y]| Some([x * c - y * s, x * s + y * c]));
        turned.zip(far).map(|([x, y], far)| [x * far, y * far, 0.0]).collect::<Vec<_>>()
    };
    let five = 5f64.sqrt();
    match shape {
        1 => open((0..8).map(|n: i32| [((n + 1) / 2) as f64, (n / 2) as f64, 0.0]).map(|[x, y, z]| [x * 2.0, y * 2.0, z]).collect(), 0.5),
        2 => ring(around(&[2.0; 3], [3f64.sqrt() / 2.0, -0.5]), 0.5),
        3 => ring(around(&[4.6, 2.3].repeat(5), [(10.0 - 2.0 * five).sqrt() / 4.0, (1.0 + five) / 4.0]), 0.5),
        4 => open((0..14).map(|n: i32| [[0.0, 0.0], [3.0, 0.0], [3.0, 3.0], [0.0, 3.0]][(n / 2 + n % 2) as usize % 4]).zip(0..).map(|([x, z], n)| [x, f64::from(n / 2) * 1.0, z]).collect(), 0.4),
        _ => ring(
            [[0, 0, 0], [-6, 0, 0], [-6, 0, -2], [-6, 4, -2], [-2, 4, -2], [-2, -2, -2], [-4, -2, -2], [-4, -2, 2], [-4, 2, 2], [-4, 2, -4], [-4, 0, -4], [0, 0, -4]].map(|place| place.map(f64::from)).to_vec(),
            0.5,
        ),
    }
}

impl Solid {
    /// The shape with this number, as large as `sides` say.
    pub fn new(shape: usize, sides: [f64; 3]) -> Self {
        let Way { places, is_ring, half, up } = way(shape);
        let count = places.len();
        let pieces = if is_ring { count } else { count - 1 };
        let runs: Vec<Space> = (0..pieces).map(|n| unit(minus(places[(n + 1) % count], places[n]))).collect();
        // Across every corner there is a plane in the middle between both ways.
        let cut = |n: usize| match (n, is_ring) {
            (0, false) => runs[0],
            (n, false) if n == pieces => runs[pieces - 1],
            _ => unit(plus(runs[(n + pieces - 1) % pieces], runs[n % pieces])),
        };
        let mut points: Vec<Space> = Vec::new();
        let mut known = |p: Space| {
            points.iter().position(|q| norm(minus(p, *q)) < 1e-6).unwrap_or_else(|| {
                points.push(p);
                points.len() - 1
            })
        };
        let mut faces = Vec::new();
        let mut up = up;
        for n in 0..pieces {
            let run = runs[n];
            if n > 0 {
                // What stands on the plane of the turn stays, and all the rest turns with the way.
                let axis = cross(runs[n - 1], run);
                if dot(up, unit(axis)).abs() < 0.5 {
                    up = cross(unit(axis), if dot(up, cross(unit(axis), runs[n - 1])) > 0.0 { run } else { scaled(run, -1.0) });
                }
            }
            let side = cross(run, up);
            let ring = |end: usize| {
                [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]].map(|[one, two]| {
                    let aside = plus(scaled(up, one * half), scaled(side, two * half));
                    let plane = cut(n + end);
                    plus(places[(n + end) % count], plus(aside, scaled(run, -dot(aside, plane) / dot(run, plane))))
                })
            };
            let [begin, end] = [ring(0), ring(1)].map(|ring| ring.map(&mut known));
            faces.extend((0..4).map(|k| Face { corners: [begin[k], begin[(k + 1) % 4], end[(k + 1) % 4], end[k]] }));
            if !is_ring && n == 0 {
                faces.push(Face { corners: [begin[3], begin[2], begin[1], begin[0]] });
            }
            if !is_ring && n == pieces - 1 {
                faces.push(Face { corners: end });
            }
        }
        let [low, high] = [f64::min as fn(f64, f64) -> f64, f64::max].map(|choose| [0, 1, 2].map(|axis| points.iter().map(|p| p[axis]).reduce(choose).unwrap()));
        let points: Vec<Space> = points.into_iter().map(|p| [0, 1, 2].map(|axis| ((p[axis] - low[axis]) / (high[axis] - low[axis]) - 0.5) * sides[axis])).collect();
        let normal = |face: &Face| {
            let [a, b, c, d] = face.corners.map(|n| points[n]);
            unit(cross(minus(c, a), minus(d, b)))
        };
        // A ring has an edge across it where it closes, so that no side of it goes all around.
        let is_open = |ends: [usize; 2]| is_ring && ends.iter().all(|end| faces[0].corners[..2].contains(end) || (1..4).any(|k| faces[k].corners[..2].contains(end)));
        let mut edges: Vec<Edge> = Vec::new();
        for (left, face) in faces.iter().enumerate() {
            for k in 0..4 {
                let ends = [face.corners[k], face.corners[(k + 1) % 4]];
                let right = faces.iter().position(|other| (0..4).any(|k| [other.corners[(k + 1) % 4], other.corners[k]] == ends)).unwrap();
                if left < right {
                    edges.push(Edge { ends, faces: [left, right], is_flat: !is_open(ends) && dot(normal(face), normal(&faces[right])) > 1.0 - 1e-6 });
                }
            }
        }
        Solid { points, faces, edges }
    }
}

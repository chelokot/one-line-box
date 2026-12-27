//! What the eye sees of a solid shape, as a map of the page: every seen piece of an edge, and the regions between them.
use super::shape::Solid;
use super::space::{self, Space};
use crate::style::CAMERA;
use crate::vector::*;

/// Edges are cut where something begins to hide them, and shorter pieces than this part of an edge are left out.
const SHORTEST: f64 = 1e-6;
const EYE: Space = [0.0, 0.0, CAMERA];

/// A seen piece of an edge with a region on its left. The same piece the other way around has the next or the last number.
pub struct Half {
    pub edge: usize,
    pub from: Point,
    pub to: Point,
    /// The side of the shape that ends at this edge here, or nothing if this is what lies behind the edge.
    pub own: Option<usize>,
    nodes: [usize; 2],
    /// Whether the edge goes on behind something else at `from` and at `to`.
    pub hides: [bool; 2],
}

impl Half {
    pub fn long(&self) -> f64 {
        norm(minus(self.to, self.from))
    }
    pub fn run(&self) -> Point {
        let long = self.long();
        minus(self.to, self.from).map(|v| v / long)
    }
    /// How far a place is on the left of it.
    pub fn above(&self, p: Point) -> f64 {
        let ([x, y], [over, down]) = (self.run(), minus(p, self.from));
        x * down - y * over
    }
}

pub fn twin(half: usize) -> usize {
    half ^ 1
}

pub struct Map {
    pub halves: Vec<Half>,
    /// Around every region with the region on the left, and which region that is. What lies around the shape has none.
    pub loops: Vec<(Vec<usize>, Option<usize>)>,
    /// Every corner of the shape as it is turned.
    pub places: Vec<Space>,
}

pub fn seen(p: Space) -> Point {
    let near = CAMERA / (CAMERA - p[2]);
    [p[0] * near, p[1] * near]
}

struct Side {
    corners: [Space; 4],
    normal: Space,
    /// Through the eye and each of its edges, with the side itself on the positive side.
    borders: [Space; 4],
    is_shown: bool,
}

impl Side {
    fn new(corners: [Space; 4]) -> Self {
        let [a, b, c, d] = corners;
        let normal = space::unit(space::cross(space::minus(c, a), space::minus(d, b)));
        let border = |k: usize| space::unit(space::cross(space::minus(corners[(k + 1) % 4], EYE), space::minus(corners[k], EYE)));
        Side { corners, normal, borders: [0, 1, 2, 3].map(border), is_shown: space::dot(normal, space::minus(EYE, a)) > 0.0 }
    }

    /// How far in front of it a place is.
    fn before(&self, p: Space) -> f64 {
        space::dot(self.normal, space::minus(p, self.corners[0]))
    }

    /// Between which parts of the way from `p` to `q` it hides that way.
    fn hides(&self, p: Space, q: Space) -> Option<[f64; 2]> {
        let borders = self.borders.iter().map(|border| [p, q].map(|p| space::dot(*border, space::minus(p, EYE))));
        let behind = [p, q].map(|p| -self.before(p) - 1e-6);
        let [from, to] = borders.chain([behind]).fold([0.0, 1.0], |[from, to]: [f64; 2], [begin, end]| match (begin > 0.0, end > 0.0) {
            (true, true) => [from, to],
            (false, false) => [1.0, 0.0],
            (true, false) => [from, to.min(begin / (begin - end))],
            (false, true) => [from.max(begin / (begin - end)), to],
        });
        (from < to).then_some([from, to])
    }

    /// How deep behind the page this side is under a place of the page, if it is there at all.
    fn under(&self, [x, y]: Point) -> Option<f64> {
        let ray = space::minus([x, y, 0.0], EYE);
        let is_inside = self.borders.iter().all(|border| space::dot(*border, ray) > 0.0);
        (self.is_shown && is_inside).then(|| -self.before(EYE) / space::dot(self.normal, ray))
    }
}

/// A piece of an edge before it is cut where others go behind it.
struct Piece {
    edge: usize,
    ends: [f64; 2],
    nodes: [usize; 2],
    hides: [bool; 2],
}

impl Map {
    pub fn new(solid: &Solid, turn: &Matrix) -> Self {
        let places: Vec<Space> = solid.points.iter().map(|p| [0, 1, 2].map(|row| space::dot([turn[3 * row], turn[3 * row + 1], turn[3 * row + 2]], *p))).collect();
        let sides: Vec<Side> = solid.faces.iter().map(|face| Side::new(face.corners.map(|n| places[n]))).collect();
        let ends = |edge: usize| solid.edges[edge].ends.map(|n| places[n]);
        let on = |edge: usize, share: f64| {
            let [p, q] = ends(edge);
            seen(space::plus(p, space::scaled(space::minus(q, p), share)))
        };
        let shown = |edge: usize| solid.edges[edge].faces.map(|face| sides[face].is_shown);
        let mut nodes: Vec<Point> = places.iter().map(|p| seen(*p)).collect();
        let mut pieces: Vec<Piece> = Vec::new();
        for edge in (0..solid.edges.len()).filter(|&edge| shown(edge) != [false; 2]) {
            let [p, q] = ends(edge);
            let mut hidden: Vec<[f64; 2]> = (0..sides.len()).filter(|face| sides[*face].is_shown && !solid.edges[edge].faces.contains(face)).filter_map(|face| sides[face].hides(p, q)).collect();
            hidden.sort_by(|one, two| one[0].total_cmp(&two[0]));
            hidden.push([1.0, 1.0]);
            let mut from = 0.0;
            for [begin, end] in hidden {
                if begin - from > SHORTEST {
                    let node = |share: f64, nodes: &mut Vec<Point>| match share {
                        0.0 => solid.edges[edge].ends[0],
                        1.0 => solid.edges[edge].ends[1],
                        _ => {
                            nodes.push(on(edge, share));
                            nodes.len() - 1
                        }
                    };
                    pieces.push(Piece { edge, ends: [from, begin], nodes: [node(from, &mut nodes), node(begin, &mut nodes)], hides: [from > 0.0, begin < 1.0] });
                }
                from = end.max(from);
            }
        }
        // Where an edge goes behind something, the edge of that is cut into two pieces.
        for node in places.len()..nodes.len() {
            let far = |piece: &Piece| {
                let [a, b] = piece.ends.map(|share| on(piece.edge, share));
                let run = minus(b, a);
                let share = clamp(dot(minus(nodes[node], a), run) / dot(run, run), 0.0, 1.0);
                (norm(minus([mix(a[0], b[0], share), mix(a[1], b[1], share)], nodes[node])), share)
            };
            let others = pieces.iter().enumerate().filter(|(_, piece)| shown(piece.edge) != [true; 2] && !piece.nodes.contains(&node));
            let Some((at, (_, share))) = others.map(|(at, piece)| (at, far(piece))).min_by(|one, two| one.1.0.total_cmp(&two.1.0)) else { continue };
            let Piece { edge, ends: [begin, end], nodes: [first, last], hides } = pieces[at];
            // The page is seen in perspective, so the part of the way on the page is not the part of the edge.
            let [near, far] = [begin, end].map(|share| CAMERA - mix(ends(edge)[0][2], ends(edge)[1][2], share));
            let middle = mix(begin, end, share * near / mix(far, near, share));
            pieces[at] = Piece { edge, ends: [begin, middle], nodes: [first, node], hides: [hides[0], false] };
            pieces.push(Piece { edge, ends: [middle, end], nodes: [node, last], hides: [false, hides[1]] });
        }
        let halves: Vec<Half> = pieces
            .iter()
            .flat_map(|piece| {
                let [from, to] = piece.nodes.map(|node| nodes[node]);
                let own = [0, 1].map(|n| Some(solid.edges[piece.edge].faces[n]).filter(|face| sides[*face].is_shown));
                let ([a, b], [one, two]) = (piece.nodes, piece.hides);
                [Half { edge: piece.edge, from, to, own: own[0], nodes: [a, b], hides: [one, two] }, Half { edge: piece.edge, from: to, to: from, own: own[1], nodes: [b, a], hides: [two, one] }]
            })
            .collect();
        // With the edges that nobody sees every piece of a side is a cell, and without them all cells of one plane are one region.
        let cells = around(&halves, |_| true);
        let mut cell_of = vec![0; halves.len()];
        cells.iter().enumerate().for_each(|(n, cell)| cell.iter().for_each(|half| cell_of[*half] = n));
        let mut region: Vec<usize> = (0..cells.len()).collect();
        for half in (0..halves.len()).step_by(2).filter(|half| solid.edges[halves[*half].edge].is_flat) {
            let [one, two] = [cell_of[half], cell_of[twin(half)]].map(|cell| region[cell]);
            region.iter_mut().filter(|region| **region == two).for_each(|region| *region = one);
        }
        let below = |p: Point| (0..sides.len()).filter_map(|face| sides[face].under(p).map(|deep| (deep, face))).min_by(|one, two| one.0.total_cmp(&two.0)).map(|(_, face)| face);
        let loops = around(&halves, |edge| !solid.edges[edge].is_flat).into_iter().map(|halves_around| {
            let own = halves_around.iter().find(|half| halves[**half].own.is_some());
            let known = own.map(|half| region[cell_of[*half]]).or_else(|| {
                // Nothing of what lies here ends at its border, so only a look at the page tells what it is.
                let half = &halves[halves_around[0]];
                let ([x, y], middle) = (half.run(), [0, 1].map(|n| (half.from[n] + half.to[n]) / 2.0));
                let face = below([middle[0] - y * 1e-3, middle[1] + x * 1e-3])?;
                halves.iter().position(|half| half.own == Some(face)).map(|half| region[cell_of[half]])
            });
            (halves_around, known)
        });
        Map { loops: loops.collect(), halves, places }
    }
}

/// All ways around what lies between the edges that are wanted. At every node one goes on as far to the left as possible.
fn around(halves: &[Half], is_wanted: impl Fn(usize) -> bool) -> Vec<Vec<usize>> {
    let next = |half: usize| {
        let back = halves[twin(half)].run();
        // How far it is from another way to the way back, once around: from zero to four, and the farther the greater.
        let turn = |other: usize| {
            let [x, y] = halves[other].run();
            let (along, aside) = (x * back[0] + y * back[1], x * back[1] - y * back[0]);
            let share = aside / (along.abs() + aside.abs());
            if along < 0.0 { 2.0 - share } else if aside < 0.0 { 4.0 + share } else { share }
        };
        let leaves = (0..halves.len()).filter(|&other| halves[other].nodes[0] == halves[half].nodes[1] && other != twin(half) && is_wanted(halves[other].edge));
        leaves.min_by(|one, two| turn(*one).total_cmp(&turn(*two))).unwrap_or(twin(half))
    };
    let mut is_done: Vec<bool> = halves.iter().map(|half| !is_wanted(half.edge)).collect();
    let mut loops = Vec::new();
    for begin in 0..halves.len() {
        if is_done[begin] {
            continue;
        }
        let mut way = Vec::new();
        let mut half = begin;
        while !is_done[half] {
            is_done[half] = true;
            way.push(half);
            half = next(half);
        }
        loops.push(way);
    }
    loops
}

use crate::real::{Real, Spot, Wall};
use crate::row::{Kind, Row};
use crate::style::*;
use crate::vector::Matrix;

/// The box as the eye sees it. A corner is three bits, one for each axis, and an edge is a corner and an axis.
pub struct Frame {
    pub at: [Spot; 8],
    /// How thick each face looks, negative for a face that is turned away.
    pub seen: [Real; 6],
    pub shows: [bool; 6],
    axes: [[Real; 3]; 3],
}

/// Where an edge in front is crossed by an edge behind it, as a way from one of its ends.
struct Crossing {
    at: Real,
    /// How far the corner opposite to that end is from the line of the edge.
    off: Real,
    along: Spot,
}

pub fn face(v: usize, axis: usize) -> usize {
    2 * axis + (v >> axis & 1)
}

pub fn others(axis: usize) -> [usize; 2] {
    [(axis + 1) % 3, (axis + 2) % 3]
}

/// An edge of the box in one of its two directions, from the corner `v` along an axis.
#[derive(Clone, Copy)]
pub struct Edge {
    pub v: usize,
    pub axis: usize,
}

impl Edge {
    pub fn back(self) -> Edge {
        Edge { v: self.v ^ 1 << self.axis, ..self }
    }
    pub fn is_same(self, other: Edge) -> bool {
        self.axis == other.axis && (self.v ^ other.v) & !(1 << self.axis) == 0
    }
    /// The face on the left of the way along this edge, for an eye outside of the box that sees it.
    fn left(self) -> usize {
        let [j, k] = others(self.axis);
        let (one, two) = (face(self.v, j), face(self.v, k));
        let rises = self.v >> self.axis & 1 == 0;
        if rises == ((self.v >> k & 1 == 1) == (one % 2 == 1)) { one } else { two }
    }
}

impl Frame {
    pub fn new(m: &Matrix) -> Self {
        let m = m.map(Real::new);
        let toward = |v: usize, row: usize| -> Real { (0..3).map(|i| m[row * 3 + i] * if v >> i & 1 == 1 { HALF[i] } else { -HALF[i] }).sum() };
        let at = std::array::from_fn(|v| {
            let zoom = Real::new(CAMERA).over(-toward(v, 2) + CAMERA, 1.0);
            Spot { x: toward(v, 0) * zoom, y: toward(v, 1) * zoom }
        });
        let seen = std::array::from_fn(|f| {
            let (axis, side) = (f / 2, f % 2);
            let [j, k] = others(axis);
            let v = side << axis;
            let ring: [Spot; 4] = [at[v], at[v | 1 << j], at[v | 1 << j | 1 << k], at[v | 1 << k]];
            let around: Real = (0..4).map(|n| (ring[(n + 1) % 4] - ring[n]).norm()).sum();
            let area = (ring[2] - ring[0]).cross(ring[3] - ring[1]);
            area.over(around, 1.0) * if side == 1 { 1.0 } else { -1.0 }
        });
        Frame { at, seen, shows: seen.map(|seen| seen.passes(Wall::Face)), axes: std::array::from_fn(|i| [m[i], m[3 + i], m[6 + i]]) }
    }

    pub fn edge(&self, v: usize, axis: usize) -> Spot {
        self.at[v ^ 1 << axis] - self.at[v]
    }

    /// Whether all three faces at a corner are turned to the eye.
    pub fn is_near(&self, v: usize) -> bool {
        (0..3).all(|axis| self.shows[face(v, axis)])
    }

    /// How the two halves of the strokes lean that grow along `normal` from an edge on the line through `foot` along `run`.
    ///
    /// The first half runs along the edges that leave the face behind the strokes, and the second one along the face.
    /// When one of the two faces at the edge is seen from its own edge, four edges of the box lie on one line,
    /// so there this depends only on the line.
    pub fn leans(&self, foot: Spot, run: Spot, normal: Spot, kind: Kind, edge: Edge, along: Real) -> [Real; 2] {
        let each = self.axes.map(|[x, y, z]| {
            let axis = Spot { x: x + foot.x * z * (1.0 / CAMERA), y: y + foot.y * z * (1.0 / CAMERA) };
            let (along, up) = (axis.dot(run), axis.dot(normal));
            (along * up).over(up * up + (along * along + up * up) * SOFT + 0.015, 0.015)
        });
        let behind = if kind == Kind::Back { edge.back().left() } else { edge.left() } / 2;
        let both = each.into_iter().sum::<Real>() * 0.5;
        let firm = self.firm(edge) * along;
        let halves = [behind, 3 - behind - edge.axis];
        std::array::from_fn(|half| both.mix(each[halves[half]], firm) * LEAN[kind as usize][half])
    }

    /// Zero when one of the two faces at an edge is seen from its own edge.
    pub fn firm(&self, Edge { v, axis }: Edge) -> Real {
        others(axis).map(|i| self.seen[face(v, i)].abs()).into_iter().fold(Real::new(THIN), Real::min) * (1.0 / THIN)
    }

    fn crossing(&self, v: usize, axis: usize) -> Crossing {
        let run = self.edge(v, axis).unit();
        let far = v ^ 7;
        let from = self.at[far] - self.at[v];
        let off = run.cross(from);
        let [j, k] = others(axis);
        let end = run.cross(self.at[far ^ 1 << j] - self.at[v]);
        let arm = self.edge(far, if (off * end).passes(Wall::Arm) { k } else { j });
        let fall = run.cross(arm);
        let share = (-(off * fall)).over(fall * fall, 1e-6).ramp();
        Crossing { at: run.dot(from.go(arm, share)), off, along: arm.unit() }
    }

    /// How far the channel along an edge in front has grown.
    pub fn grown(&self, v: usize, axis: usize) -> Real {
        let [j, k] = others(axis);
        let third = self.seen[2 * axis].max(self.seen[2 * axis + 1]);
        (self.seen[face(v, j)].min(self.seen[face(v, k)]) - THIN - (third * (1.0 / THIN)).ramp() * SLID) * GROW
    }

    /// The edge at the corner nearest to the eye that nothing behind the box crosses.
    pub fn trunk(&self, v: usize) -> usize {
        let at = [0, 1, 2].map(|axis| self.crossing(v, axis).at);
        (1..3).fold(0, |best, axis| if (at[best] - at[axis]).passes(Wall::Trunk) { axis } else { best })
    }

    /// Where the channel along an edge in front is closed, as a way from `v`, told by what is behind it there.
    fn closed_near(&self, v: usize, axis: usize, crossing: &Crossing) -> Real {
        if self.is_near(v) && axis == self.trunk(v) {
            return self.edge(v, axis).norm() + PLUG;
        }
        let least = (0..3).map(|i| self.seen[face(v, i)]).fold(Real::new(FAR), Real::min);
        let shut = ((least - 8.0) * 0.1).ramp() * (Real::new(1.0) - ((crossing.off.abs() - 10.0) * (1.0 / 30.0)).soft());
        (crossing.at * (Real::new(1.0) - shut)).max(HUB - PLUG / 2.0)
    }

    /// Where the channel along an edge in front is closed, as a way from `v`,
    /// and how much further this is on the left and on the right wall.
    pub fn closed(&self, v: usize, axis: usize) -> (Real, [Real; 2]) {
        let low = v & !(1 << axis);
        let long = self.edge(v, axis).norm();
        // How much is told by the low end.
        let share = Real::new(1.0) - (self.seen[2 * axis + 1] * (1.0 / 20.0) + 1.0).ramp();
        let [(one, one_slant), (two, two_slant)] = [low, low | 1 << axis].map(|v| {
            let crossing = self.crossing(v, axis);
            let closed = self.closed_near(v, axis, &crossing);
            (closed, self.slant_near(v, axis, &crossing, closed))
        });
        let from_low = (long - two).mix(one, share);
        let slant = [(-two_slant[1]).mix(one_slant[0], share), (-two_slant[0]).mix(one_slant[1], share)];
        if v == low { (from_low, slant) } else { (long - from_low, [-slant[1], -slant[0]]) }
    }

    /// The closing leans with the edge behind, so that on both walls it lies below the end of the channel there.
    fn slant_near(&self, v: usize, axis: usize, crossing: &Crossing, closed: Real) -> [Real; 2] {
        let run = self.edge(v, axis).unit();
        let steep = ((run.cross(crossing.along).abs() - 0.35) * 5.0).ramp();
        let apart = ((crossing.off.abs() - 10.0) * (1.0 / 30.0)).soft() * ((crossing.at.min(closed) - HUB) * (1.0 / 20.0)).soft();
        let edge = Edge { v, axis };
        [(1.0, run, edge), (-1.0, -run, edge.back())].map(|(side, run, edge)| {
            let row = Row::new(self, self.at[v].go(run.left(), WIDE), run, Kind::Front, edge, Real::new(1.0));
            let fall = crossing.along.dot(row.normal);
            let ahead = (crossing.along.dot(run) * fall).over(fall * fall, 0.09) * (WIDE + row.high()) - row.sway(Real::new(row.high()));
            (ahead * side).clamp(-SLANT, SLANT) * steep * apart
        })
    }

    /// The sides of the silhouette, a bit outside of the box. The box stays on the left of the way around it.
    pub fn silhouette(&self) -> Vec<Rim> {
        let mut found = Vec::new();
        for axis in 0..3 {
            let [j, k] = others(axis);
            for v in (0..8).filter(|v| v >> axis & 1 == 0) {
                let (one, two) = (face(v, j), face(v, k));
                if self.shows[one] != self.shows[two] {
                    let (inside, is_even) = if self.shows[one] { (one, v >> k & 1 == 1) } else { (two, v >> j & 1 == 0) };
                    let is_forward = is_even == (inside % 2 == 1);
                    found.push(if is_forward { (v, v | 1 << axis, axis) } else { (v | 1 << axis, v, axis) });
                }
            }
        }
        let mut chain = vec![found[0]];
        while chain.len() < found.len() {
            let last = chain[chain.len() - 1].1;
            chain.extend(found.iter().find(|side| side.0 == last));
        }
        let count = chain.len();
        let runs: Vec<Spot> = chain.iter().map(|side| (self.at[side.1] - self.at[side.0]).unit()).collect();
        let corner = |n: usize| mitre(self.at[chain[n].0], runs[(n + count - 1) % count].left(), runs[n].left(), Real::new(-HAIR));
        let rim = |n: usize| {
            let (v, end, axis) = chain[n];
            Rim { ends: [v, end], axis, firm: self.firm(Edge { v, axis }), from: corner(n), to: corner((n + 1) % count), run: runs[n], normal: runs[n].left() }
        };
        (0..count).map(rim).collect()
    }
}

/// A side of the silhouette.
pub struct Rim {
    pub ends: [usize; 2],
    pub axis: usize,
    /// Zero when one of the two faces that meet here is seen from its edge.
    pub firm: Real,
    pub from: Spot,
    pub to: Spot,
    pub run: Spot,
    pub normal: Spot,
}

/// Where the two lines meet that lie `wide` away from a place along two unit normals.
pub fn mitre(p: Spot, one: Spot, two: Spot, wide: Real) -> Spot {
    let share = wide.over(one.dot(two) + 1.0, 0.12);
    p.go(one, share).go(two, share)
}

use crate::real::{Real, Spot};
use crate::row::Kind;
use crate::style::*;
use crate::vector::Matrix;

/// How the box is shown: how it is turned, how large it is under a pencil that stays the same, how wide its sides are,
/// and how long it is along each of its three axes.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub turn: Matrix,
    pub zoom: f64,
    pub bold: f64,
    pub sides: [f64; 3],
}

/// How many numbers a view has.
pub const NUMBERS: usize = 14;

impl From<[f64; NUMBERS]> for View {
    fn from([a, b, c, d, e, f, g, h, i, zoom, bold, long, high, deep]: [f64; NUMBERS]) -> Self {
        View { turn: [a, b, c, d, e, f, g, h, i], zoom, bold, sides: [long, high, deep] }
    }
}

/// The box as the eye sees it. A corner is three bits, one for each axis, and an edge is a corner and an axis.
///
/// Here the box does not grow when one looks closer, but the pencil gets finer.
pub struct Frame {
    pub at: [Spot; 8],
    /// How thick each face looks, negative for a face that is turned away.
    pub seen: [Real; 6],
    pub shows: [bool; 6],
    axes: [[Real; 3]; 3],
    /// How large everything looks along each edge, by its axis and one of its corners.
    near: [[Real; 8]; 3],
    /// How far the bars reach that begin at each edge, if it is one of the silhouette.
    past: [[Real; 8]; 3],
    /// How large a unit of the pencil is, and how wide the sides are.
    pub fine: f64,
    pub bold: f64,
    /// Half of its length, height and depth.
    half: [f64; 3],
}

/// A bar of the figure that the line draws, as the eye sees it.
pub struct Bar {
    from: Spot,
    run: Spot,
    long: Real,
    /// At its beginning and at its end. What is near looks larger.
    half: [Real; 2],
    /// One if it lies on the silhouette.
    outer: Real,
}

/// How a stroke leans that runs along an axis from an edge on the line through `foot` along `run`.
pub fn lean([x, y, z]: [Real; 3], foot: Spot, run: Spot, normal: Spot) -> Real {
    let axis = Spot { x: x + foot.x * z * (1.0 / CAMERA), y: y + foot.y * z * (1.0 / CAMERA) };
    let (along, up) = (axis.dot(run), axis.dot(normal));
    (along * up).over(up * up + (along * along + up * up) * SOFT + 0.015, 0.015)
}

impl Bar {
    /// A bar from one place to another that is so wide on both sides of the way between them.
    pub fn new(from: Spot, to: Spot, half: Real) -> Self {
        Bar { from, run: (to - from).unit(), long: (to - from).norm(), half: [half; 2], outer: Real::ZERO }
    }

    /// The same bar on a page where the box is so much larger.
    pub fn zoomed(self, zoom: f64) -> Self {
        Bar { from: Spot::ZERO.go(self.from, zoom), long: self.long * zoom, half: self.half.map(|half| half * zoom), ..self }
    }

    /// How far a place is from this bar along it and across, squared.
    fn square(&self, p: Spot) -> Real {
        let from = p - self.from;
        let along = from.dot(self.run);
        let half = self.half[0].mix(self.half[1], along.over(self.long, 1.0).ramp());
        let (beyond, aside) = ((-along).max(along - self.long).max(0.0), (self.run.cross(from).abs() - half).max(0.0));
        beyond * beyond + aside * aside
    }

    /// How far a place is from the nearest of these bars.
    pub fn beyond(bars: &[Bar], p: Spot) -> Real {
        bars.iter().map(|bar| bar.square(p)).fold(Real::new(FAR * FAR), Real::min).root()
    }

    /// How far a place in a stroke of a row along `run` is from the nearest of these bars.
    /// A stroke may reach over to a bar ahead of it, but one that it only passes, because the bar runs another way, counts as farther.
    /// The strokes of the silhouette take care of its own bars, so the others count them as far.
    pub fn away(bars: &[Bar], p: Spot, run: Spot, kind: Kind) -> Real {
        let squares = |n: usize| {
            let bar = &bars[n];
            let turn = bar.run.cross(run);
            bar.square(p) * (turn * turn * ASKEW + 1.0) + if kind == Kind::Rim { Real::ZERO } else { bar.outer * bar.outer * (4.0 * SPAN * SPAN) }
        };
        Real::new(FAR * FAR).least(bars.len(), |_| Real::ZERO, squares).root()
    }
}

/// Where an edge in front is crossed by an edge behind it, as a way from one of its ends.
struct Crossing {
    at: Real,
    /// How far the corner opposite to that end is from the line of the edge.
    off: Real,
    along: Spot,
    /// How far from there the channel along the edge behind goes, towards that end and away from it.
    wide: [Real; 2],
    behind: Edge,
    /// Zero while it is about to be another edge.
    sure: Real,
}

/// Where the channel along an edge in front is closed.
pub struct Closed {
    /// As a way from one end of the edge.
    pub at: Real,
    /// How much further this is on the left and on the right wall.
    pub slant: [Real; 2],
    /// How far from there the channels end, the one from that end and the one from the other end.
    pub gap: [Real; 2],
    /// The edge behind that passes there, and how surely the channels end along it.
    pub behind: Edge,
    pub sure: Real,
    /// How surely the channel behind passes there. Too close to its own end it does not get there.
    pub parted: Real,
}

/// Whether something is where it should be, if it is so far away from there.
pub fn is_there(far: Real) -> Real {
    (-far.abs() * 0.25 + 1.0).ramp()
}

impl Closed {
    /// The same as a way from the other end of an edge that is so `long`.
    fn from_other_end(self, long: Real) -> Closed {
        let Closed { at, slant, gap, .. } = self;
        Closed { at: long - at, slant: [-slant[1], -slant[0]], gap: [gap[1], gap[0]], ..self }
    }
}

pub fn face(v: usize, axis: usize) -> usize {
    2 * axis + (v >> axis & 1)
}

pub fn others(axis: usize) -> [usize; 2] {
    [(axis + 1) % 3, (axis + 2) % 3]
}

/// An edge of the box in one of its two directions, from the corner `v` along an axis.
#[derive(Clone, Copy, PartialEq, Eq)]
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
    pub fn new(&View { turn, zoom, bold, sides }: &View) -> Self {
        let m = turn.map(Real::new);
        let half = sides.map(|side| side / 2.0);
        let toward = |v: usize, row: usize| -> Real { (0..3).map(|i| m[row * 3 + i] * if v >> i & 1 == 1 { half[i] } else { -half[i] }).sum() };
        let near: [Real; 8] = std::array::from_fn(|v| Real::new(CAMERA).over(-toward(v, 2) + CAMERA, 1.0));
        let at = std::array::from_fn(|v| Spot { x: toward(v, 0) * near[v], y: toward(v, 1) * near[v] });
        let seen = std::array::from_fn(|f| {
            let (axis, side) = (f / 2, f % 2);
            let [j, k] = others(axis);
            let v = side << axis;
            let ring: [Spot; 4] = [at[v], at[v | 1 << j], at[v | 1 << j | 1 << k], at[v | 1 << k]];
            let around: Real = (0..4).map(|n| (ring[(n + 1) % 4] - ring[n]).norm()).sum();
            let area = (ring[2] - ring[0]).cross(ring[3] - ring[1]);
            area.over(around, 1.0) * if side == 1 { 1.0 } else { -1.0 }
        });
        let near = nearest(std::array::from_fn(|axis| std::array::from_fn(|v| (near[v] + near[v ^ 1 << axis]) * 0.5)), seen, 1.0 / THIN);
        let frame = Frame { at, seen, shows: seen.map(|seen| seen.is_turned_to_the_eye()), axes: std::array::from_fn(|i| [m[i], m[3 + i], m[6 + i]]), near, past: [[Real::ZERO; 8]; 3], fine: 1.0 / zoom, bold, half };
        let past = std::array::from_fn(|axis| std::array::from_fn(|v| frame.past(Edge { v, axis })));
        Frame { past: nearest(past, seen, STEEP), ..frame }
    }

    /// A length that belongs to the pencil and not to the box.
    pub fn pen(&self, long: f64) -> f64 {
        long * self.fine
    }

    /// How large everything looks at an edge.
    pub fn near(&self, Edge { v, axis }: Edge) -> Real {
        self.near[axis][v]
    }

    /// How large each axis looks across the line through a place along `run`.
    fn across(&self, p: Spot, run: Spot) -> [Real; 3] {
        let foot = p.go(run, -p.dot(run));
        self.axes.map(|[x, y, z]| run.cross(Spot { x: x + foot.x * z * (1.0 / CAMERA), y: y + foot.y * z * (1.0 / CAMERA) }).abs())
    }

    /// How wide a bar at an edge looks as it lies on each of the two faces there. Its thickness looks as wide as the other one of them.
    fn bars_at(&self, edge: Edge) -> [Real; 2] {
        let across = self.across(self.at[edge.v], self.edge(edge.v, edge.axis).unit());
        others(edge.axis).map(|axis| across[axis] * (self.near(edge) * self.bold * BAR))
    }

    /// How long the strokes of an edge are: up to the far side of its own bars, from their near side or from the silhouette.
    pub fn tall(&self, edge: Edge, kind: Kind) -> Real {
        let [one, two] = self.bars_at(edge);
        let reach = if kind == Kind::Rim { one.max(two) * 0.5 + self.past[edge.axis][edge.v] } else { one + two };
        let tall = reach - self.pen(2.0 * HAIR);
        if kind == Kind::Back { (tall - self.aside(edge)[0].max(0.0)).max(0.0) } else { tall }
    }

    /// How much farther out the left and the right wall of the channel along an edge behind are, so that it does not lie behind the strokes
    /// of an edge in front that runs beside it. First the channel gets narrow, and then its other wall goes aside too.
    pub fn aside(&self, edge: Edge) -> [Real; 2] {
        let Edge { v, axis } = edge;
        let ends = [edge, edge.back()].map(|edge| self.at[edge.v]);
        let run = (ends[1] - ends[0]).unit();
        let wide = self.opening(edge, Kind::Back);
        let [j, k] = others(axis);
        let mut pushed = [Real::ZERO; 2];
        for u in [v ^ 1 << j, v ^ 1 << k, v ^ 1 << j ^ 1 << k] {
            let front = Edge { v: u, axis };
            let sees = ((self.seen[face(u, j)].max(self.seen[face(u, k)])) * (1.0 / SHY)).ramp();
            let others = [front, front.back()].map(|edge| self.at[edge.v]);
            let other = (others[1] - others[0]).unit();
            let [low, high] = others.map(|at| (at - ends[0]).dot(run));
            let long = (ends[1] - ends[0]).norm();
            let (from, to) = (low.min(high).max(0.0), low.max(high).min(long));
            let far = (ends[0].go(run, (from + to) * 0.5) - others[0]).dot(other.left());
            let near = sees * ((to - from).over(long, 1.0) * 3.0 - 1.0).ramp() * (run.cross(other).abs() * -8.0 + 2.0).ramp();
            for (n, side, edge) in [(1, 1.0, front), (0, -1.0, front.back())] {
                let push = (self.top(edge) + wide[n] + self.pen(PASSES) - far * side).max(0.0);
                pushed[n] = pushed[n].max(push * near * (far * (side / SHY) + 1.0).ramp());
            }
        }
        let slack = (wide[0] + wide[1] - 2.0 * NARROW).max(0.0);
        let both = ((pushed[0].min(slack) + pushed[1].min(slack) - slack) * 0.5).max(0.0);
        [0, 1].map(|n| (pushed[1 - n] - slack).max(0.0) - pushed[n] + both)
    }

    /// How far the bars reach that begin at an edge of the silhouette. Over a thin face that is up to the far side of the bars of the next edge.
    fn past(&self, edge: Edge) -> Real {
        let inner = |edge: Edge, outer: usize| if edge.left() == outer { self.top(edge.back()) } else { self.top(edge) };
        let run = self.edge(edge.v, edge.axis).unit();
        let [j, k] = others(edge.axis);
        let own = self.top(edge).max(self.top(edge.back()));
        [(j, k), (k, j)].into_iter().fold(own, |past, (thin, to)| {
            let (f, next) = (face(edge.v, thin), Edge { v: edge.v ^ 1 << to, ..edge });
            let far = run.cross(self.at[next.v] - self.at[edge.v]).abs() * (self.seen[f] * (1.0 / SHY)).clamp(-1.0, 1.0);
            past.max((far + inner(next, f)) * ((far - THIN) * (-1.0 / THIN) + 1.0).ramp())
        })
    }

    /// How far the bars of an edge in front reach to its left.
    fn top(&self, edge: Edge) -> Real {
        let across = self.across(self.at[edge.v], self.edge(edge.v, edge.axis).unit());
        let [one, two] = others(edge.axis).map(|i| face(edge.v, i));
        let left = edge.left();
        let right = one + two - left;
        let (deep, thick) = (across[right / 2], across[left / 2]);
        let folds = (self.seen[right] * (-1.0 / SHY)).clamp(-1.0, 1.0);
        let bars = (deep + thick * 0.5).max(thick * folds + deep * 0.5);
        (self.gap(one, two) * deep + bars * (BAR * self.bold)) * self.near(edge)
    }

    /// The number of the last stroke that a row can have, however the box is turned.
    pub fn most(&self) -> i32 {
        let far = self.half.iter().map(|half| half * half).sum::<f64>().sqrt();
        ((far * CAMERA / (CAMERA * CAMERA - far * far).sqrt() + BEYOND) / self.pen(PITCH)).ceil() as i32
    }

    fn put(&self, p: [Real; 3]) -> Spot {
        let [x, y, z] = std::array::from_fn(|row| (0..3).map(|i| self.axes[i][row] * p[i]).sum::<Real>());
        let zoom = Real::new(CAMERA).over(-z + CAMERA, 1.0);
        Spot { x: x * zoom, y: y * zoom }
    }

    /// How far from their edge the bars of two faces begin.
    fn gap(&self, one: usize, two: usize) -> Real {
        let [one, two] = [one, two].map(|f| self.seen[f]);
        (one.min(two).max(-one.max(two)).max(0.0) * (1.0 / AJAR)).soft() * GAP
    }

    /// The figure: on every face four bars along its edges.
    pub fn bars(&self) -> Vec<Bar> {
        let sign = |f: usize| if f % 2 == 1 { 1.0 } else { -1.0 };
        let bar = BAR * self.bold;
        let pairs = (0..6).flat_map(|f| (0..6).filter(move |to| to / 2 != f / 2).map(move |to| (f, to)));
        let piece = |(f, to): (usize, usize)| {
            let axis = 3 - f / 2 - to / 2;
            let begin = self.gap(f, to);
            let place = |along: Real, deep: f64, thick: f64| {
                let mut p = [Real::ZERO; 3];
                p[axis] = along;
                p[to / 2] = (-begin - deep + self.half[to / 2]) * sign(to);
                p[f / 2] = Real::new((self.half[f / 2] + thick) * sign(f));
                self.put(p)
            };
            let ends = [2 * axis, 2 * axis + 1].map(|end| (-self.gap(f, end).max(self.gap(to, end)) + self.half[axis]) * sign(end));
            let [from, end] = ends.map(|along| place(along, bar / 2.0, 0.0));
            let run = (end - from).unit();
            let half = ends.map(|along| {
                let wide = |deep: f64, thick: f64| run.cross(place(along, bar / 2.0 + deep, thick) - place(along, bar / 2.0, 0.0)).abs();
                wide(bar / 2.0, 0.0) + wide(0.0, bar / 2.0)
            });
            let [low, high] = [self.seen[f].min(self.seen[to]), self.seen[f].max(self.seen[to])];
            let outer = (high.min(-low) * (1.0 / THIN)).ramp();
            Bar { outer, from, run, long: (end - from).norm(), half }
        };
        pairs.map(piece).collect()
    }

    pub fn edge(&self, v: usize, axis: usize) -> Spot {
        self.at[v ^ 1 << axis] - self.at[v]
    }

    /// How the two halves of the strokes lean that grow along `normal` from an edge on the line through `foot` along `run`.
    ///
    /// The first half runs along the edges that leave the face behind the strokes, and the second one along the face.
    /// When one of the two faces at the edge is seen from its own edge, four edges of the box lie on one line,
    /// so there this depends only on the line.
    pub fn leans(&self, foot: Spot, run: Spot, normal: Spot, kind: Kind, edge: Edge, along: Real) -> [Real; 2] {
        let each = self.axes.map(|axis| lean(axis, foot, run, normal));
        let behind = if kind == Kind::Back { edge.back().left() } else { edge.left() } / 2;
        let both = each.into_iter().sum::<Real>() * 0.5;
        let firm = self.firm(edge) * along;
        let halves = [behind, 3 - behind - edge.axis];
        std::array::from_fn(|half| both.mix(each[halves[half]], firm) * LEAN[kind as usize][half])
    }

    /// How wide a channel along an edge is on its left and on its right side: up to the bars of the figure there.
    /// Next to a thin face the bars cover the edge, so there the channel is beside it, and one side is negative.
    pub fn wide(&self, edge: Edge, kind: Kind) -> [Real; 2] {
        let [left, right] = self.opening(edge, kind);
        let [more_left, more_right] = if kind == Kind::Back { self.aside(edge) } else { [Real::ZERO; 2] };
        [left + more_left, right + more_right]
    }

    fn opening(&self, edge: Edge, kind: Kind) -> [Real; 2] {
        let Edge { v, axis } = edge;
        let run = self.edge(v, axis).unit();
        let across = self.across(self.at[v], run);
        let [one, two] = others(axis).map(|i| face(v, i));
        let left = if kind == Kind::Back { edge.back().left() } else { edge.left() };
        let gap = self.gap(one, two);
        // A far channel does not get so narrow that it looks like the place between two strokes.
        let near = self.near(edge).max(LEAST);
        let wide = [left, one + two - left].map(|f| (gap * across[3 - axis - f / 2] - across[f / 2] * (BAR * self.bold / 2.0)) * near);
        let more = (-(wide[0] + wide[1]) * 0.5 + NARROW).max(0.0);
        wide.map(|wide| wide + more + self.pen(HAIR))
    }

    /// How wide the channels at a corner are at most, on one side.
    pub fn widest(&self, v: usize, kind: Kind) -> Real {
        (0..3).flat_map(|axis| self.wide(Edge { v, axis }, kind)).fold(Real::new(WIDE), Real::max)
    }

    /// How far from a corner the channels end while all of them are closed there.
    pub fn hub(&self, v: usize, kind: Kind) -> Real {
        let runs = [0, 1, 2].map(|axis| self.edge(v, axis).unit());
        let wide = [0, 1, 2].map(|axis| self.wide(Edge { v, axis }, kind));
        let ways = (0..3).flat_map(|axis| others(axis).map(|next| (axis, next)));
        let bends = ways.flat_map(|(axis, next)| [0, 1].map(|side| begins(runs[axis], runs[next], side, wide[axis], wide[next])));
        bends.fold(Real::new(HUB - PLUG), Real::max).min(FARTHEST) + PLUG
    }

    /// How far from a corner a channel along one of the edges behind there ends while the strokes of the other two go on past it.
    pub fn passed(&self, v: usize, axis: usize) -> Real {
        let own = self.opening(Edge { v, axis }, Kind::Back);
        let bends = others(axis).into_iter().flat_map(|next| {
            let edge = Edge { v, axis: next };
            let [one, two] = self.bars_at(edge);
            let far = self.opening(edge, Kind::Back).map(|wide| wide + one + two);
            [0, 1].map(|side| begins(self.edge(v, axis).unit(), self.edge(v, next).unit(), side, own, far))
        });
        bends.fold(Real::new(HUB), Real::max).min(FARTHEST)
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
        // One of the two edges behind that begin at the far corner. The first one crosses if it ends on the other side.
        // Right at the corner both cross in the same place, and an edge ends right there only where a face is too thin for a channel.
        let end = run.cross(self.at[far ^ 1 << j] - self.at[v]);
        let second = (off * end * (1.0 / (10.0 * THIN))).ramp();
        let [(one, one_along, one_wide), (two, two_along, two_wide)] = [j, k].map(|axis| {
            let arm = self.edge(far, axis);
            let fall = run.cross(arm);
            let share = (-(off * fall)).over(fall * fall, 1e-6).ramp();
            let along = arm.unit();
            let steep = run.cross(along);
            // Whether its left side is the one towards `v`.
            let is_left = (steep * 4.0 + 0.5).ramp();
            let [left, right] = self.wide(Edge { v: far, axis }, Kind::Back).map(|wide| wide.over(steep.abs(), 0.3));
            (run.dot(from.go(arm, share)), along, [right.mix(left, is_left), left.mix(right, is_left)])
        });
        let (_, axis, ahead) = Real::first([(second, j), (-second + 1.0, k)]);
        let wide = [0, 1].map(|end| one_wide[end].mix(two_wide[end], second));
        Crossing { at: one.mix(two, second), off, along: one_along.mix(two_along, second), wide, behind: Edge { v: far, axis }, sure: ahead }
    }

    /// How far the channel along an edge in front has grown.
    pub fn grown(&self, v: usize, axis: usize) -> Real {
        let [j, k] = others(axis);
        let third = self.seen[2 * axis].max(self.seen[2 * axis + 1]);
        (self.seen[face(v, j)].min(self.seen[face(v, k)]) - THIN - (third * (1.0 / THIN)).ramp() * SLID) * GROW
    }

    /// One for the edge at the corner nearest to the eye that nothing behind the box crosses, and zero for the others.
    /// It is zero for all of them when the far corner passes behind an edge.
    pub fn is_open(&self, v: usize, axis: usize) -> Real {
        let [own, one, two] = [axis, others(axis)[0], others(axis)[1]].map(|axis| self.crossing(v, axis).at);
        ((one.min(two) - own) * (1.0 / PLUG)).ramp()
    }

    /// One if all channels at a corner are closed next to it, because the far corner of the box is about to pass behind this edge.
    fn is_shut(&self, v: usize, crossing: &Crossing) -> Real {
        let least = (0..3).map(|i| self.seen[face(v, i)]).fold(Real::new(FAR), Real::min);
        ((least - THIN) * 0.5 + 1.0).ramp() * (Real::new(1.0) - ((crossing.off.abs() - 10.0) * (1.0 / 30.0)).soft())
    }

    /// One if the channel along an edge goes on from `v` until something behind the box crosses it, far enough from there.
    fn is_crossed(&self, v: usize, crossing: &Crossing) -> Real {
        (-self.is_shut(v, crossing) + 1.0) * ((crossing.at - self.hub(v, Kind::Front)) * (1.0 / 30.0)).ramp()
    }

    /// How far a channel along an edge has grown that leaves the box at `v`, when the face there is just too thin to be crossed by another one.
    pub fn passes_on(&self, v: usize, axis: usize) -> Real {
        self.is_crossed(v, &self.crossing(v, axis)) * (2.0 * FAR) - ROOM
    }

    /// Where the channel along an edge in front is closed, as a way from `v`, told by what is behind it there.
    fn closed_near(&self, v: usize, axis: usize, crossing: &Crossing) -> Real {
        let shut = self.is_shut(v, crossing);
        // While the face at the end turns to the eye, a short channel can open there no longer, and through another edge not yet.
        let own = self.seen[face(v, axis)] - THIN;
        let turns = (own * (1.0 / SHUT) + 1.0).ramp() * ((-own + STAY) * (1.0 / SHUT) + 1.0).ramp() * (-self.is_crossed(v, crossing) + 1.0);
        (crossing.at * (Real::new(1.0) - shut.max(turns))).max(self.hub(v, Kind::Front) - PLUG / 2.0)
    }

    /// Where the channel along an edge in front is closed, as a way from `v`.
    pub fn closed(&self, v: usize, axis: usize) -> Closed {
        let low = v & !(1 << axis);
        let long = self.edge(v, axis).norm();
        // How much is told by the low end.
        let share = Real::new(1.0) - (self.seen[2 * axis + 1] * (1.0 / 20.0) + 1.0).ramp();
        let [one, two] = [low, low | 1 << axis].map(|v| {
            let crossing = self.crossing(v, axis);
            let at = self.closed_near(v, axis, &crossing);
            // Whether it passes there steeply and away from the ends.
            let passes = ((self.edge(v, axis).unit().cross(crossing.along).abs() - 0.35) * 5.0).ramp()
                * ((crossing.off.abs() - 10.0) * (1.0 / 30.0)).soft()
                * ((crossing.at.min(at) - self.hub(v, Kind::Front)) * (1.0 / 20.0)).soft();
            let parts = passes * ((crossing.off.abs() - self.tall(Edge { v, axis }, Kind::Front) - REACHES) * (1.0 / 16.0)).soft();
            let gap = crossing.wide.map(|wide| Real::new(PLUG / 2.0).mix(wide, parts));
            Closed { at, slant: self.slant_near(v, axis, &crossing).map(|slant| slant * passes), gap, behind: crossing.behind, sure: passes * crossing.sure * is_there(crossing.at - at), parted: parts * crossing.sure * is_there(crossing.at - at) }
        });
        let two = two.from_other_end(long);
        let at = two.at.mix(one.at, share);
        let (_, (behind, sure, parted), ahead) = Real::first([(share, &two), (-share + 1.0, &one)].map(|(rest, closed)| (rest, (closed.behind, closed.sure * is_there(closed.at - at), closed.parted * is_there(closed.at - at)))));
        let [slant, gap] = [(one.slant, two.slant), (one.gap, two.gap)].map(|(one, two)| [0, 1].map(|n| two[n].mix(one[n], share)));
        let closed = Closed { at, slant, gap, behind, sure: sure * ahead, parted: parted * ahead };
        if v == low { closed } else { closed.from_other_end(long) }
    }

    /// The closing leans with the edge behind, so its two ends lie on one line with the walls of the channel there.
    fn slant_near(&self, v: usize, axis: usize, crossing: &Crossing) -> [Real; 2] {
        let run = self.edge(v, axis).unit();
        let edge = Edge { v, axis };
        [(1.0, run, edge), (-1.0, -run, edge.back())].map(|(side, run, edge)| {
            let wide = self.wide(edge, Kind::Front)[0];
            let fall = crossing.along.dot(run.left());
            ((crossing.along.dot(run) * fall).over(fall * fall, 0.09) * wide * side).clamp(-SLANT, SLANT)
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
        // It runs along the outer side of the bars of the figure.
        let hairs: Vec<Real> = chain.iter().zip(&runs).map(|(&(v, _, axis), &run)| self.across(self.at[v], run).into_iter().fold(Real::ZERO, Real::max) * self.near(Edge { v, axis }) * (BAR * self.bold / 2.0) - self.pen(HAIR)).collect();
        let corner = |n: usize| {
            let before = (n + count - 1) % count;
            mitre(self.at[chain[n].0], [runs[before], runs[n]].map(Spot::left), [-hairs[before], -hairs[n]])
        };
        let rim = |n: usize| {
            let (v, end, axis) = chain[n];
            let (from, to) = (corner(n), corner((n + 1) % count));
            let run = (to - from).unit();
            Rim { ends: [v, end], axis, firm: self.firm(Edge { v, axis }), edge: (self.at[v], runs[n].left()), from, to, run, normal: run.left(), tall: self.tall(Edge { v, axis }, Kind::Rim) }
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
    /// The line of the edge itself, by a place on it and its normal.
    pub edge: (Spot, Spot),
    pub from: Spot,
    pub to: Spot,
    pub run: Spot,
    pub normal: Spot,
    pub tall: Real,
}

/// How far along one way its wall begins, where the wall of the next way ends. Both ways start at the same place.
/// `side` is zero for the wall on the left and one for the wall on the right.
///
/// On the inner side of a bend this is where the two walls cross. On the outer side it is no later than where the ways start,
/// so when the walls are not equally far from there, a step leads from one to the other.
pub fn begins(along: Spot, next: Spot, side: usize, own: [Real; 2], beside: [Real; 2]) -> Real {
    let steep = along.cross(next) * [1.0, -1.0][side];
    let (own, beside, turn) = (own[side], beside[1 - side], along.dot(next));
    let (both, apart) = (((own + beside) * 0.5).over(-turn + 1.0, 0.12), ((beside - own) * 0.5).over(turn + 1.0, 0.03));
    let [inside, outside] = [steep.max(0.0), steep.min(0.0)];
    (both + apart) * inside + ((both + apart) * outside + ((both - apart) * outside).max(0.0) * STEEP).min(0.0)
}

/// How far beyond the end of one way its wall goes on, when the next way runs nearly straight on and its wall is `closer`.
/// The other wall may step aside in the same direction, and this keeps the two steps apart, unless this wall `begins` far enough anyway.
pub fn late(out: Spot, along: Spot, closer: Real, begins: Real) -> Real {
    (closer * ((-out.dot(along) - 0.7) * 4.0).ramp() - begins.max(0.0)).max(0.0)
}

/// Where the two lines meet that lie so `wide` away from a place along two unit normals.
fn mitre(p: Spot, [one, two]: [Spot; 2], wide: [Real; 2]) -> Spot {
    let turn = one.dot(two);
    let both = ((wide[0] + wide[1]) * 0.5).over(turn + 1.0, 0.12);
    let apart = ((wide[0] - wide[1]) * 0.5).over(-turn + 1.0, 0.03);
    p.go(one, both + apart).go(two, both - apart)
}

/// The same lengths along each edge, but where a face is thin, all of its edges have the largest one of theirs.
///
/// They lie next to each other there, and on one line when the face is seen from its own edge. `slope` is how much shorter they are for each unit of its thickness.
fn nearest(edges: [[Real; 8]; 3], seen: [Real; 6], slope: f64) -> [[Real; 8]; 3] {
    // From one edge to any other one it is no more than three faces.
    (0..3).fold(edges, |edges, _| {
        let faces: [Real; 6] = std::array::from_fn(|f| {
            let around = others(f / 2).into_iter().flat_map(|axis| (0..8).filter(move |&v| face(v, f / 2) == f).map(move |v| edges[axis][v]));
            around.fold(Real::ZERO, Real::max) - seen[f].abs() * slope
        });
        std::array::from_fn(|axis| std::array::from_fn(|v| others(axis).into_iter().fold(edges[axis][v], |near, i| near.max(faces[face(v, i)]))))
    })
}

use crate::bends::*;
use crate::frame::*;
use crate::ribbons::*;
use crate::ruler::Ruler;
use crate::style::*;
use crate::vector::*;

const LEAD: f64 = 3.0 + SWELL;
const ROOMY: f64 = 60.0;
const BUD: f64 = 3.0;
const HANDOVER: [f64; 2] = [0.04, 0.05];

struct Chevron {
    x: f64,
    knots: [Point; 5],
    spans: [f64; 4],
    base: f64,
    tip: f64,
}

struct Hand<'a> {
    frame: &'a Frame,
    bends: &'a Bends,
    ribbons: &'a Ribbons,
    at: usize,
    edge: &'a Edge,
    flank: &'a Flank,
    opened: f64,
}

impl Hand<'_> {
    fn edges(&self) -> &[Edge] {
        &self.frame.edges
    }

    fn beside(&self, at: usize, other: &Edge, p: Point, own: f64) -> f64 {
        let (edge, side) = (self.edge, self.flank.side);
        let Tie { face, end, sharp } = self.bends.ties[self.at][at];
        let foot = other.along(other.share(p));
        let past = 10.0 * (-side * dot(minus(foot, edge.tail), edge.normal)).max(0.0);
        let free = norm(minus(p, foot)) - other.width - GAP;
        let Some(at) = face else { return past + mix(free, 6.0 * (free + 3.5), edge.firm.min(other.firm)) };
        let face = &self.frame.faces[at];
        let yielding = !self.frame.faces[edge.beyond(at)].seen && self.frame.faces[other.beyond(at)].seen;
        let within = self.flank.beds.contains(&at);
        if end.is_none() {
            let wheel = wheel_of(face, edge);
            let share = mix(0.5, 0.5 + 0.3 * wheel, smoothstep(4.4 * BEAM, 2.4 * BEAM, face.thickness));
            let ahead = side * dot(minus(foot, p), edge.normal) - other.width - GAP;
            let shared = if within { 2.0 * (ahead * share - (own + 5.0) * (1.0 - share)) + past } else { ROOMY };
            return mix(if yielding { -ROOMY } else { ROOMY }, shared, smoothstep(HANDOVER[0], HANDOVER[1], face.open));
        }
        let meeting = past + 6.0 * (free + GAP + 3.0);
        let apart = if yielding { mix(free, meeting, face.open) } else { meeting };
        if !within {
            return apart;
        }
        let won = dominance(&self.frame.faces, edge, other, at);
        let tips = 6.0 * (free + GAP - FIT - 2.0 * other.beam);
        let level = tips.max(3.0 * (free + GAP + 2.0 - 11.0 * sharp - own));
        let taken = if won > 0.0 { mix(level, 6.0 * (free + 1.5 - 7.0 * sharp), won) } else { mix(level, tips.max((WOBBLE - own).min(free)), -won) };
        mix(apart, past + taken, face.open)
    }

    fn across(&self, at: usize, other: &Edge, p: Point) -> f64 {
        if other.kind == Kind::Front {
            let foot = other.along(other.share(p));
            let behind = (-self.flank.side * dot(minus(foot, self.edge.tail), self.edge.normal)).max(0.0);
            return norm(minus(p, foot)) - lidded(other) - SNUG + behind;
        }
        let along = dot(minus(p, other.tail), other.direction);
        self.ribbons.of[at]
            .pieces
            .iter()
            .map(|piece| 2.5 * (norm(minus(p, other.along(clamp(along, piece.from, piece.to)))) - other.width - self.edge.cap - WALL))
            .fold(FAR, f64::min)
    }

    fn clearance(&self, p: Point, height: f64) -> f64 {
        let (edge, flank) = (self.edge, self.flank);
        if height < edge.width {
            return FAR;
        }
        let depth = edge.shut - self.frame.outside.at(p);
        let firm = if edge.kind == Kind::Rim { 0.0 } else { edge.firm };
        let mut free = 2.5 * mix(depth + 2.0 - (0.9 * height).min(GAP - 1.0), depth - edge.cap - RIM, firm);
        let own = (height - edge.width).max(0.0);
        let veil = mix(flank.ends[0].veil, flank.ends[1].veil, edge.share(p) / edge.length);
        for (at, other) in self.edges().iter().enumerate() {
            if at == self.at {
                continue;
            }
            let Tie { face, end, .. } = self.bends.ties[self.at][at];
            let opposite = end.is_none() && face.is_some_and(|face| flank.beds.contains(&face));
            let apart = if other.kind == Kind::Rim || opposite { 0.0 } else { other.firm * if other.kind == Kind::Front { veil } else { 1.0 - veil } };
            let level = if apart < 1.0 { self.beside(at, other, p, own).min(ROOMY) } else { 0.0 };
            let through = if apart > 0.0 { self.across(at, other, p).min(ROOMY) } else { 0.0 };
            free = free.min(mix(level, through, apart));
        }
        free
    }

    fn chevron(&self, x: f64) -> Chevron {
        let edge = self.edge;
        let looseness = if edge.kind == Kind::Front {
            self.ribbons.of[self.at].knots.iter().map(|knot| smoothstep(edge.pitch, 3.0 * edge.pitch, (knot.from - x).max(x - knot.to))).fold(1.0, f64::min)
        } else {
            1.0
        };
        let beam = edge.beam * (1.0 + 0.5 * WANDER * looseness * drift(edge, x, 3.0 * self.flank.side));
        let [inner, outer] = self.flank.bend(edge, x);
        let lead = if edge.kind == Kind::Rim { LEAD } else { 0.0 };
        let lid = 2.0 * LID;
        let knots = [
            [-lead, beam * inner],
            [edge.width, beam * inner],
            [edge.width + beam, 0.0],
            [edge.width + 2.0 * beam, beam * outer],
            [edge.width + 2.0 * beam + lid, (beam + lid) * outer],
        ];
        let spans = std::array::from_fn(|n| norm(minus(knots[n + 1], knots[n])));
        Chevron { x, knots, spans, base: spans[0], tip: spans[0] + spans[1] + spans[2] }
    }

    fn point(&self, shape: &Chevron, [across, shift]: Point) -> Point {
        self.edge.beside(self.flank.side, shape.x + shift, across)
    }

    fn reach(&self, shape: &Chevron) -> f64 {
        let mut reach = shape.tip;
        let mut last: Option<(f64, f64)> = None;
        let mut u = 0.0;
        for n in 0..3 {
            for q in usize::from(n > 0)..=3 {
                let here = u + shape.spans[n] * q as f64 / 3.0;
                if last.is_some_and(|(_, there)| there >= reach) {
                    return reach;
                }
                let spot = mix_point(shape.knots[n], shape.knots[n + 1], q as f64 / 3.0);
                let free = self.clearance(self.point(shape, spot), spot[0]);
                if let Some((was, there)) = last
                    && was > 0.0
                    && free < 0.0
                {
                    reach = reach.min(mix(there, here, was / (was - free)));
                }
                reach = reach.min(here + STEEPNESS * free.max(0.0));
                last = Some((free, here));
            }
            u += shape.spans[n];
        }
        reach
    }

    fn draw(&self, shape: &Chevron, from: f64, to: f64, grown: f64, add: &mut Vec<Capsule>) {
        if to <= from || grown <= 0.0 {
            return;
        }
        let Chevron { knots, spans, .. } = shape;
        let radii: [f64; 4] = std::array::from_fn(|n| born(self.edge.cap * if spans[n] > 0.0 { (knots[n + 1][0] - knots[n][0]) / spans[n] } else { 1.0 }, grown));
        let joint = |n: usize| (radii[n.min(3)] + radii[n.saturating_sub(1)]) / 2.0;
        let joints = [radii[0], joint(1), joint(2), joint(3), radii[3]];
        let mut u = 0.0;
        for n in 0..4 {
            let [a, b] = [from, to].map(|t| clamp((t - u) / if spans[n] > 0.0 { spans[n] } else { 1.0 }, 0.0, 1.0));
            if b > a {
                let [start, end] = [a, b].map(|t| self.point(shape, mix_point(knots[n], knots[n + 1], t)));
                add.push(Capsule { from: start, to: end, start: mix(joints[n], joints[n + 1], a), end: mix(joints[n], joints[n + 1], b) });
            }
            u += spans[n];
        }
    }

    fn lowered(&self, x: f64) -> f64 {
        let edge = self.edge;
        if edge.kind != Kind::Front {
            return 0.0;
        }
        let top = x + edge.beam * self.flank.bend(edge, x)[1];
        self.ribbons.of[self.at]
            .knots
            .iter()
            .map(|knot| &knot.lids[lid_of(self.flank.side)])
            .filter(|lid| lid.weight > 0.0)
            .map(|lid| WALL * lid.weight * smoothstep(3.5 * edge.cap, 1.5 * edge.cap, (lid.span[0] - top).max(top - lid.span[1])))
            .fold(0.0, f64::max)
    }

    fn turned(&self, x: f64) -> [f64; 2] {
        let edge = self.edge;
        let near = edge.pitch / 4.0;
        let mut turned = [0.0f64; 2];
        for knot in &self.ribbons.of[self.at].knots {
            let lid = &knot.lids[lid_of(self.flank.side)];
            for (end, way) in [-1.0, 1.0].into_iter().enumerate() {
                let [from, to] = lid.turns;
                let inside = [x - from.at + way * from.through * near, to.at - x + way * to.through * near];
                let share = inside.map(|far| smoothstep(-near, near, far)).into_iter().product::<f64>() * knot.grown;
                turned[end] = turned[end].max(share * if end == 1 { lid.weight } else { 1.0 });
            }
        }
        turned
    }

    fn stroke(&self, x: f64, weight: f64, add: &mut Vec<Capsule>) {
        let edge = self.edge;
        let shown = weight * self.opened * smoothstep(0.0, 4.0, x.min(edge.length - x));
        if shown <= 0.0 {
            return;
        }
        let shape = self.chevron(x);
        let (start, rooted) = if edge.kind == Kind::Rim {
            (LEAD, smoothstep(-LEAD, -0.5, self.frame.outside.at(self.point(&shape, [0.0, shape.knots[0][1]]))))
        } else {
            (0.0, 1.0)
        };
        let [closed, opened] = self.turned(x);
        let left = (self.reach(&shape).min(shape.tip - self.lowered(x)) - start - edge.cap) * shown * rooted;
        let end = mix(start + left, shape.tip + shape.spans[3] / 2.0, opened);
        let root = mix(end, closed * (shape.base + edge.cap), mix(1.0, shown, opened));
        self.draw(&shape, root, end, clamp(mix(left, end - root, opened) / BUD, 0.0, 1.0), add);
    }

    /// Behind the corridor of a front edge the row of a back edge goes on, and its strokes open into that corridor.
    fn peek(&self, x: f64, front: &Edge, add: &mut Vec<Capsule>) {
        let shape = self.chevron(x);
        let [root, tip] = [shape.base + self.edge.cap, shape.tip + shape.spans[3] / 2.0];
        let room = |n: usize| front.width + PEEK - front.distance(self.point(&shape, shape.knots[n]));
        let [low, bent, high] = [room(1), room(2), room(3)];
        let cut = |from: f64, to: f64| clamp(-from / (to - from), 0.0, 1.0);
        let root = if bent < 0.0 {
            shape.base + shape.spans[1] + shape.spans[2] * cut(bent, high)
        } else if low < 0.0 {
            root.max(shape.base + shape.spans[1] * cut(low, bent))
        } else {
            root
        };
        let long = (tip - root) * self.opened * self.edge.firm * front.firm * smoothstep(0.0, 4.0, high);
        self.draw(&shape, tip - long, tip, clamp(long / BUD, 0.0, 1.0), add);
    }

    fn nick(&self, x: f64, add: &mut Vec<Capsule>) {
        let edge = self.edge;
        let border = edge.along(x);
        let room = self.edges().iter().enumerate().filter(|(at, _)| *at != self.at).map(|(_, other)| other.distance(border) - other.width).fold(FAR, f64::min);
        let shown = self.opened * smoothstep(0.0, NICK_ROOM, room);
        let depth = NICK * (1.0 + NICK_DRIFT * drift(edge, x, 5.0 * self.flank.side));
        self.draw(&self.chevron(x), 0.0, LEAD - SWELL + depth - edge.cap, shown, add);
    }

    /// The last stroke of a row that wins its corner is the outline there: what lies beyond it is cut off.
    fn trim(&self, add: &mut Vec<Capsule>) {
        let edge = self.edge;
        for (end, first) in self.flank.ends.iter().zip([true, false]) {
            let mut x = end.trim - edge.cap;
            while x > -2.0 * edge.beam {
                let shape = self.chevron(if first { x } else { edge.length - x });
                self.draw(&shape, 0.0, shape.tip + shape.spans[3], self.opened, add);
                x -= 1.5 * edge.cap;
            }
        }
    }

    fn lay_piece(&self, ruler: &Ruler, from: f64, to: f64, add: &mut Vec<Capsule>) {
        let Edge { kind, length, pitch, firm, cap, .. } = *self.edge;
        let Flank { span: [first, last], ends: [near, far], .. } = *self.flank;
        let inset = LID + SNUG + cap;
        let grown = smoothstep(2.0, 14.0, last.min(to) - first.max(from));
        if grown == 0.0 {
            return;
        }
        let start = if from == 0.0 { (first, near.held) } else { (from + inset, 1.0) };
        let end = if to == length { (last, far.held) } else { (to - inset, 1.0) };
        let middle = (start.0 + end.0) / 2.0;
        let a = clamp(start.0.min(middle), first, last);
        let b = clamp(end.0.max(middle), first, last);
        for (x, held) in [(a, start.1), (b, end.1)] {
            self.stroke(x, grown * held, add);
        }
        ruler.spread([a, b], |x, weight| self.stroke(x, grown * weight, add));
        if kind == Kind::Rim {
            return;
        }
        if from == 0.0 {
            let mut x = a - pitch;
            while x > 0.0 {
                self.stroke(x, grown * firm * near.held, add);
                x -= pitch;
            }
        }
        if to == length {
            let mut x = b + pitch;
            while x < length {
                self.stroke(x, grown * firm * far.held, add);
                x += pitch;
            }
        }
    }
}

pub fn lay_strokes(frame: &Frame, bends: &Bends, ribbons: &Ribbons, add: &mut Vec<Capsule>) {
    for (at, edge) in frame.edges.iter().enumerate() {
        for flank in bends.of(at) {
            let [first, last] = flank.span;
            let opened = flank.beds.iter().map(|&bed| frame.faces[bed].open).fold(0.0, f64::max);
            if last <= first || opened == 0.0 {
                continue;
            }
            let ruler = Ruler::new(edge, flank);
            let hand = Hand { frame, bends, ribbons, at, edge, flank, opened };
            hand.trim(add);
            if edge.kind == Kind::Back {
                for piece in &ribbons.of[at].pieces {
                    hand.lay_piece(&ruler, piece.from, piece.to, add);
                }
                for front in frame.edges.iter().filter(|other| other.kind == Kind::Front && other.i != edge.i) {
                    ruler.spread([first, last], |x, _| hand.peek(x, front, add));
                }
                continue;
            }
            hand.lay_piece(&ruler, 0.0, edge.length, add);
            if edge.kind == Kind::Rim {
                ruler.spread([0.0, edge.length], |x, _| hand.nick(x, add));
            }
        }
    }
}

pub struct Scene {
    pub outside: Outside,
    pub capsules: Vec<Capsule>,
    pub crossings: Vec<Point>,
}

pub fn scene_at(matrix: Matrix) -> Scene {
    let mut capsules = Vec::with_capacity(1200);
    let frame = frame_at(matrix);
    let bends = Bends::new(&frame);
    let ribbons = Ribbons::new(&frame, &bends, &mut capsules);
    lay_strokes(&frame, &bends, &ribbons, &mut capsules);
    let crossings = frame.edges.iter().zip(&ribbons.of).filter(|(edge, _)| edge.kind == Kind::Front);
    let crossings = crossings.flat_map(|(edge, ribbon)| ribbon.knots.iter().map(|knot| edge.along((knot.from + knot.to) / 2.0))).collect();
    Scene { outside: frame.outside, capsules, crossings }
}

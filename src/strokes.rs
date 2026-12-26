use crate::bends::*;
use crate::frame::*;
use crate::ribbons::*;
use crate::style::*;
use crate::vector::*;

const LEAD: f64 = 3.0 + SWELL;
const SLICES: usize = 60;
const ROOMY: f64 = 60.0;
const HANDOVER: [f64; 2] = [0.04, 0.05];
const HIDDEN: f64 = 0.3;

struct Chevron {
    x: f64,
    knots: [Point; 5],
    spans: [f64; 4],
    base: f64,
    tip: f64,
}

struct Ruler {
    from: f64,
    slice: f64,
    passed: [f64; SLICES + 1],
    forward: bool,
}

impl Ruler {
    fn new(edge: &Edge, flank: &Flank) -> Self {
        let [from, to] = flank.span;
        let slice = (to - from) / SLICES as f64;
        let mut passed = [0.0; SLICES + 1];
        let mut before = flank.bend(edge, from);
        for n in 0..SLICES {
            let after = flank.bend(edge, from + (n + 1) as f64 * slice);
            let density: f64 = (0..2)
                .map(|half| clamp(1.0 + SPREAD * edge.beam * (after[half] - before[half]) / slice, 0.4, 2.0) / 1f64.hypot(LEAN * (before[half] + after[half]) / 2.0))
                .sum();
            passed[n + 1] = passed[n] + slice * density / (2.0 * edge.pitch);
            before = after;
        }
        Ruler { from, slice, passed, forward: edge.heading > 0.0 }
    }
    fn flip(&self, count: f64) -> f64 {
        if self.forward { count } else { self.passed[SLICES] - count }
    }
    fn count_at(&self, x: f64) -> f64 {
        let along = (x - self.from) / self.slice;
        let n = along.floor().clamp(0.0, (SLICES - 1) as f64) as usize;
        self.flip(mix(self.passed[n], self.passed[n + 1], along - n as f64))
    }
    fn place_of(&self, count: f64) -> f64 {
        let sought = self.flip(count);
        let n = self.passed.partition_point(|&p| p < sought - 1e-9).clamp(1, SLICES);
        self.from + self.slice * ((n - 1) as f64 + (sought - self.passed[n - 1]) / (self.passed[n] - self.passed[n - 1]))
    }
    fn spread(&self, ends: [(f64, f64); 2], mut pen: impl FnMut(f64, f64)) {
        let mut ends = ends.map(|(x, held)| (self.count_at(x), held));
        if ends[0].0 > ends[1].0 {
            ends.swap(0, 1);
        }
        let [low, high] = ends;
        let mut n = (low.0 - 1e-6).ceil();
        while n <= (high.0 + 1e-6).floor() {
            let (early, late) = (n - low.0, high.0 - n);
            let grown = |far: f64, held: f64| mix(far.min(1.0), smoothstep(0.0, HIDDEN, far), held);
            pen(self.place_of(n), grown(early, low.1) * grown(late, high.1));
            n += 1.0;
        }
    }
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
        let tips = 6.0 * (free - 2.0 - 2.0 * other.beam);
        let level = tips.max(3.0 * (free + GAP + 2.0 - 11.0 * sharp - own));
        let taken = if won > 0.0 { mix(level, 6.0 * (free + 1.5 - 7.0 * sharp), won) } else { mix(level, tips.max((WOBBLE - own).min(free)), -won) };
        mix(apart, past + taken, face.open)
    }

    fn across(&self, at: usize, other: &Edge, p: Point) -> f64 {
        if other.kind == Kind::Front {
            let foot = other.along(other.share(p));
            let behind = (-self.flank.side * dot(minus(foot, self.edge.tail), self.edge.normal)).max(0.0);
            return norm(minus(p, foot)) - lidded(other) - GAP + behind;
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
        let left = (self.reach(&shape).min(shape.tip - self.lowered(x)) - start - edge.cap) * shown * rooted;
        self.draw(&shape, 0.0, start + left, shown * clamp(left / 6.0, 0.0, 1.0), add);
    }

    fn nick(&self, x: f64, add: &mut Vec<Capsule>) {
        let edge = self.edge;
        let border = edge.along(x);
        let room = self.edges().iter().enumerate().filter(|(at, _)| *at != self.at).map(|(_, other)| other.distance(border) - other.width).fold(FAR, f64::min);
        let shown = self.opened * smoothstep(0.0, NICK_ROOM, room);
        let depth = NICK * (1.0 + NICK_DRIFT * drift(edge, x, 5.0 * self.flank.side));
        self.draw(&self.chevron(x), 0.0, LEAD - SWELL + depth - edge.cap, shown, add);
    }

    fn facing(&self, x: f64, weight: f64, link: Option<usize>, add: &mut Vec<Capsule>) {
        let shape = self.chevron(x);
        let shown = weight * self.opened;
        let end = (self.reach(&shape).min(shape.tip - self.ribbons.tip_gap(link)) - self.edge.cap) * shown;
        self.draw(&shape, 0.0, end, shown * clamp(end / 6.0, 0.0, 1.0), add);
    }

    fn hanging(&self, x: f64, weight: f64, add: &mut Vec<Capsule>) {
        let shape = self.chevron(x);
        let shown = weight * self.opened * smoothstep(shape.tip - 6.0, shape.tip - 1.0, self.reach(&shape));
        let top = shape.tip + shape.spans[3] / 2.0;
        self.draw(&shape, mix(top, shape.base + self.edge.cap + 2.0 * WALL, shown), top, clamp(3.0 * shown, 0.0, 1.0), add);
    }

    fn lay_piece(&self, ruler: &Ruler, from: f64, to: f64, add: &mut Vec<Capsule>) {
        let Edge { kind, length, pitch, firm, cap, .. } = *self.edge;
        let Flank { span: [first, last], ends: [near, far], side, .. } = *self.flank;
        let knots = &self.ribbons.of[self.at].knots;
        let inset = if kind == Kind::Back { LID + GAP + cap } else { cap };
        let grown = smoothstep(2.0, 14.0, last.min(to) - first.max(from));
        if grown == 0.0 {
            return;
        }
        let start = if from == 0.0 { (first, near.held, None) } else { (from + inset, 1.0, knots.iter().find(|knot| knot.to == from)) };
        let end = if to == length { (last, far.held, None) } else { (to - inset, 1.0, knots.iter().find(|knot| knot.from == to)) };
        let middle = (start.0 + end.0) / 2.0;
        let a = clamp(start.0.min(middle), first, last);
        let b = clamp(end.0.max(middle), first, last);
        for (x, held, knot, way) in [(a, start.1, start.2, 1), (b, end.1, end.2, 0)] {
            match knot.filter(|_| kind == Kind::Front) {
                Some(knot) => self.facing(x, grown * knot.grown, knot.lids[lid_of(side)].links[way], add),
                None => self.stroke(x, grown * held, add),
            }
        }
        ruler.spread([(a, start.1), (b, end.1)], |x, weight| self.stroke(x, grown * weight, add));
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

    fn lay_knot(&self, ruler: &Ruler, knot: &Knot, add: &mut Vec<Capsule>) {
        let Flank { span: [first, last], side, .. } = *self.flank;
        let weight = knot.lids[lid_of(side)].weight;
        if weight == 0.0 {
            return;
        }
        let cap = self.edge.cap;
        let [a, b] = [knot.from - cap, knot.to + cap].map(|x| ruler.count_at(clamp(x, first, last)));
        let room = (b - a).abs();
        let inner = (room - 0.9).floor().max(1.0);
        let steps = inner + 1.0 + smoothstep(inner + 1.5, inner + 1.9, room);
        let shown = weight * knot.grown * smoothstep(1.5, 1.9, room);
        for (near, far, flanked) in [(a, b, knot.before), (b, a, knot.after)] {
            let mut n = if flanked.is_some() { 1.0 } else { 0.0 };
            while n <= inner / 2.0 + 1.0 {
                self.hanging(ruler.place_of(mix(near, far, n / steps)), shown, add);
                n += 1.0;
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
            if edge.kind == Kind::Rim {
                hand.lay_piece(&ruler, 0.0, edge.length, add);
                ruler.spread([(0.0, 1.0), (edge.length, 1.0)], |x, _| hand.nick(x, add));
                continue;
            }
            for piece in &ribbons.of[at].pieces {
                hand.lay_piece(&ruler, piece.from, piece.to, add);
            }
            if edge.kind == Kind::Front {
                for knot in &ribbons.of[at].knots {
                    hand.lay_knot(&ruler, knot, add);
                }
            }
        }
    }
}

pub fn scene_at(matrix: Matrix) -> (Frame, Vec<Capsule>) {
    let mut add = Vec::with_capacity(1200);
    let frame = frame_at(matrix);
    let bends = Bends::new(&frame);
    let ribbons = Ribbons::new(&frame, &bends, &mut add);
    lay_strokes(&frame, &bends, &ribbons, &mut add);
    (frame, add)
}

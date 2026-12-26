use crate::bends::{Bends, tremor};
use crate::frame::*;
use crate::links::*;
use crate::ruler::Ruler;
use crate::style::*;
use crate::vector::*;

const SAMPLES: usize = 120;
const SEA: usize = 0;
const CORNERS: usize = 8;
const TIGHT: f64 = 1.5;
const UNBORN: f64 = -3.0;
const SLANT: f64 = 0.8;
const LEDGES: usize = 4;

#[derive(Clone, Copy)]
pub struct Capsule {
    pub from: Point,
    pub to: Point,
    pub start: f64,
    pub end: f64,
}

pub fn born(radius: f64, grown: f64) -> f64 {
    mix(UNBORN, radius, grown)
}

pub struct Piece {
    pub from: f64,
    pub to: f64,
    tips: [f64; 2],
    node: usize,
    opening: Option<usize>,
    closing: Option<usize>,
}

pub struct Lid {
    node: usize,
    pub weight: f64,
    stops: [f64; 2],
    links: [Option<usize>; 2],
    pub span: [f64; 2],
    pub turns: [Turn; 2],
}

/// Where the strokes of a front row stop opening into their own corridor and start opening into the one behind.
/// The stroke there does both if `through` is 1, and the gap there leads through between two strokes if it is -1.
#[derive(Clone, Copy)]
pub struct Turn {
    pub at: f64,
    pub through: f64,
    foot: f64,
}

impl Turn {
    fn edge(&self, cap: f64, way: f64) -> f64 {
        self.at + self.foot + way * self.through * cap
    }
}

pub struct Knot {
    pub from: f64,
    pub to: f64,
    pub before: Option<usize>,
    pub after: Option<usize>,
    pub lids: [Lid; 2],
    pub grown: f64,
}

pub struct Ribbon {
    pub pieces: Vec<Piece>,
    pub knots: Vec<Knot>,
}

pub struct Ribbons {
    pub of: Vec<Ribbon>,
}

pub fn lidded(front: &Edge) -> f64 {
    front.width + 2.0 * front.beam + LID
}

pub fn lid_of(side: f64) -> usize {
    usize::from(side < 0.0)
}

fn gap_of(link: &Link) -> f64 {
    clamp(-TIGHT * link.slack, -8.0, 8.0)
}

fn room_on(edges: &[Edge], edge: &Edge, p: Point) -> f64 {
    match edge.kind {
        Kind::Front => edges
            .iter()
            .filter(|back| back.kind == Kind::Back && back.i != edge.i)
            .map(|back| back.distance(p) - mix(-GAP, back.width + KNOT * back.beam, edge.cut.min(back.cut)))
            .fold(FAR, f64::min),
        _ => edges.iter().filter(|front| front.kind == Kind::Front).map(|front| front.distance(p) - lidded(front)).fold(FAR, f64::min),
    }
}

fn split(edges: &[Edge], edge: &Edge, nodes: &mut usize) -> Ribbon {
    let mut fresh = || {
        *nodes += 1;
        *nodes - 1
    };
    let at = |n: usize| edge.length * n as f64 / SAMPLES as f64;
    let room: Vec<f64> = (0..=SAMPLES).map(|n| room_on(edges, edge, edge.along(at(n)))).collect();
    let mut bounds = Vec::new();
    if room[0] > 0.0 {
        bounds.push(0.0);
    }
    for n in 0..SAMPLES {
        if (room[n] > 0.0) != (room[n + 1] > 0.0) {
            bounds.push(mix(at(n), at(n + 1), room[n] / (room[n] - room[n + 1])));
        }
    }
    if room[SAMPLES] > 0.0 {
        bounds.push(edge.length);
    }
    let pieces: Vec<Piece> = bounds.chunks_exact(2).map(|b| Piece { from: b[0], to: b[1], tips: [b[0], b[1]], node: fresh(), opening: None, closing: None }).collect();
    let knots = (0..=pieces.len())
        .map(|n| Knot {
            from: if n == 0 { 0.0 } else { pieces[n - 1].to },
            to: pieces.get(n).map_or(edge.length, |piece| piece.from),
            before: n.checked_sub(1),
            after: (n < pieces.len()).then_some(n),
            lids: [0, 1].map(|_| Lid { node: fresh(), weight: 0.0, stops: [f64::MAX, f64::MIN], links: [None; 2], span: [0.0; 2], turns: [Turn { at: 0.0, through: -1.0, foot: 0.0 }; 2] }),
            grown: 0.0,
        })
        .filter(|knot| knot.to > knot.from)
        .collect();
    Ribbon { pieces, knots }
}

struct Web {
    links: Vec<Link>,
}

impl Web {
    fn join(&mut self, a: usize, b: usize, weight: f64, more: More) -> usize {
        self.links.push(Link { a, b, weight, slack: 0.0, more });
        self.links.len() - 1
    }
}

fn hang_backs(edges: &[Edge], ribbons: &mut [Ribbon], web: &mut Web) {
    for (at, back) in edges.iter().enumerate().filter(|(_, edge)| edge.kind == Kind::Back) {
        for n in 0..ribbons[at].pieces.len() {
            let Piece { from, to, node, .. } = ribbons[at].pieces[n];
            for y in [from, to] {
                if y == 0.0 || y == back.length {
                    continue;
                }
                let p = back.along(y);
                let near_of = |front: &Edge| front.distance(p) - lidded(front);
                let Some((over, front)) = edges.iter().enumerate().filter(|(_, edge)| edge.kind == Kind::Front).min_by(|a, b| near_of(a.1).total_cmp(&near_of(b.1))) else { continue };
                let x = front.share(p);
                if let Some(under) = ribbons[over].pieces.iter().find(|piece| piece.from <= x && x <= piece.to) {
                    let weight = -12.0 - 0.05 * front.distance(p) - if y == to { 8.0 } else { 0.0 };
                    web.join(node, under.node, weight, More::Bridge { from: p, to: front.along(x), cap: back.cap });
                }
                if front.i == back.i {
                    continue;
                }
                let away = |knot: &Knot| (knot.from - x).max(x - knot.to);
                let Some(knot) = ribbons[over].knots.iter_mut().min_by(|a, b| away(a).total_cmp(&away(b))) else { continue };
                let near = smoothstep(3.0 * front.beam, front.beam, away(knot));
                if near == 0.0 {
                    continue;
                }
                let stop = mix(clamp(x, knot.from, knot.to), x, near);
                let lid = &mut knot.lids[lid_of(dot(minus(p, front.tail), front.normal))];
                let ending = from > 0.0 && to < back.length;
                lid.weight = lid.weight.max(if ending { smoothstep(2.0, 12.0, to - from) } else { 1.0 } * near);
                lid.stops = [lid.stops[0].min(stop), lid.stops[1].max(stop)];
                web.join(node, lid.node, 200.0 * (near - 0.7), More::Nothing);
            }
        }
    }
}

fn hang_ends(edges: &[Edge], edge: &Edge, ribbon: &mut Ribbon, rims: [bool; CORNERS], web: &mut Web) {
    let count = ribbon.pieces.len();
    if count == 0 {
        return;
    }
    for (first, end, x) in [(true, -edge.heading, 0.0), (false, edge.heading, edge.length)] {
        let corner = edge.corner(end);
        let room = room_on(edges, edge, edge.along(x));
        let piece = &mut ribbon.pieces[if first { 0 } else { count - 1 }];
        let touching = if first { piece.from == 0.0 } else { piece.to == edge.length };
        if touching {
            let (node, weight) = if rims[corner] {
                (SEA, 20.0 + 0.3 * edge.length)
            } else {
                (1 + corner, (room / 50.0).min(1.0) * (15.0 + 0.15 * (piece.to - piece.from)))
            };
            let link = Some(web.join(piece.node, node, weight, More::Nothing));
            if first { piece.opening = link } else { piece.closing = link }
        } else if edge.kind == Kind::Front && !rims[corner] {
            let from = edge.along(if first { piece.from } else { piece.to });
            web.join(piece.node, 1 + corner, -(4.0 + 0.02 * edge.length).min(-0.3 * room), More::Bridge { from, to: edge.along(x), cap: edge.cap });
        }
    }
}

fn hang_knots(at: usize, ribbon: &mut Ribbon, web: &mut Web) {
    let Ribbon { pieces, knots } = ribbon;
    let long = |piece: &Piece| piece.to - piece.from;
    for knot in knots.iter_mut() {
        let sides = [knot.before, knot.after].map(|n| n.map(|n| &pieces[n]));
        if let [Some(before), Some(after)] = sides {
            let weight = -40.0 - 0.05 * long(before).min(long(after));
            web.join(before.node, after.node, weight, More::Nothing);
        }
        for lid in knot.lids.iter_mut().filter(|lid| lid.weight > 0.0) {
            lid.links = sides.map(|piece| piece.map(|piece| web.join(lid.node, piece.node, -6.0 - 0.03 * long(piece), More::Nothing)));
        }
    }
    for n in 1..knots.len() {
        for side in 0..2 {
            let (lid, next) = (&knots[n - 1].lids[side], &knots[n].lids[side]);
            if lid.weight > 0.0 && next.weight > 0.0 {
                web.join(lid.node, next.node, -(knots[n].from - knots[n - 1].to), More::Lids(at, n * 2 + side));
            }
        }
    }
}

fn lay_shaken(first: f64, last: f64, place: impl Fn(f64) -> Point, radius: f64, add: &mut Vec<Capsule>) {
    let pieces = ((last - first).abs() / SHAKEN_PIECE).ceil().max(1.0);
    let at = |n: f64| place(mix(first, last, n / pieces));
    for n in 0..pieces as usize {
        add.push(Capsule { from: at(n as f64), to: at((n + 1) as f64), start: radius, end: radius });
    }
}

fn lay_corridor(outside: &Outside, edge: &Edge, piece: &Piece, links: &[Link], add: &mut Vec<Capsule>) {
    let rounding = (edge.width - edge.cap).max(0.0);
    let front = edge.kind == Kind::Front;
    let retreat = |link: Option<usize>, x: f64, way: f64| {
        let Some(link) = link.map(|at| &links[at]).filter(|link| link.slack != f64::INFINITY) else { return 0.0 };
        let (base, deep) = if link.b == SEA { (0.0, clamp(-outside.at(edge.along(x + way * 12.0)) / 12.0, 0.3, 1.0)) } else { (edge.width, 1.0) };
        ((base + edge.width + gap_of(link).min(WALL)) / deep).max(0.0)
    };
    let (closed, shut) = (retreat(piece.opening, 0.0, 1.0), retreat(piece.closing, edge.length, -1.0));
    let start = if piece.from == 0.0 { closed } else { piece.tips[0] + edge.cap };
    let end = if piece.to == edge.length { edge.length - shut } else { piece.tips[1] - edge.cap };
    let grown = clamp((end - start) / 8.0, 0.0, 1.0);
    if grown == 0.0 {
        return;
    }
    let (radius, corner) = (born(edge.width, grown), born(edge.cap, grown));
    let core = [
        if piece.from == 0.0 { start } else { end.min(start + rounding) },
        if piece.to == edge.length { end } else { start.max(end - rounding) },
    ];
    let [first, last] = [core[0].min(core[1]), core[0].max(core[1])];
    if front {
        add.push(Capsule { from: edge.along(first), to: edge.along(last), start: radius, end: radius });
    } else {
        lay_shaken(first, last, |x| edge.beside(1.0, x, TREMOR / 2.0 * tremor(edge, x, 0.0)), radius, add);
    }
    for (flat, tip) in [(piece.from > 0.0 || (front && closed == 0.0), start), (piece.to < edge.length || (front && shut == 0.0), end)] {
        if flat {
            let [from, to] = SIDES.map(|side| edge.beside(side, tip, rounding));
            add.push(Capsule { from, to, start: corner, end: corner });
        }
    }
}

fn turn_rows(at: usize, front: &Edge, bends: &Bends, ribbon: &mut Ribbon, links: &[Link]) {
    for knot in &mut ribbon.knots {
        knot.grown = smoothstep(0.0, front.pitch, knot.to - knot.from);
    }
    for flank in bends.of(at) {
        let ruler = Ruler::new(front, flank);
        for knot in &mut ribbon.knots {
            let lid = &mut knot.lids[lid_of(flank.side)];
            let middle = (knot.from + knot.to) / 2.0;
            let [inner, outer] = flank.bend(front, middle);
            let met = (lid.stops[0] + lid.stops[1]) / 2.0 - front.beam * (outer - inner);
            let shut = match (knot.before, knot.after) {
                (None, _) => knot.from,
                (_, None) => knot.to,
                _ => middle,
            };
            let slant = if lid.weight > 0.0 { SLANT * lid.weight * (met - middle) } else { 0.0 };
            for (way, (x, piece)) in [(knot.from, knot.before), (knot.to, knot.after)].into_iter().enumerate() {
                let through = lid.links[way].map_or(-1.0, |link| -clamp(gap_of(&links[link]) / 4.0, -1.0, 1.0));
                let beyond = if way == 0 { -FAR } else { FAR };
                let foot = front.beam * inner;
                let shown = mix(shut, x, lid.weight) + slant - foot;
                lid.turns[way] = Turn { at: if piece.is_some() { ruler.snap(shown, 0.25 * (1.0 - through)) } else { beyond }, through, foot };
            }
        }
    }
    for knot in &ribbon.knots {
        let edges = |way: usize, sign: f64| knot.lids.each_ref().map(|lid| lid.turns[way].edge(front.cap, sign));
        if let Some(before) = knot.before {
            ribbon.pieces[before].tips[1] = edges(0, 1.0).into_iter().fold(FAR, f64::min);
        }
        if let Some(after) = knot.after {
            ribbon.pieces[after].tips[0] = edges(1, -1.0).into_iter().fold(-FAR, f64::max);
        }
    }
}

fn lay_ledges(front: &Edge, ribbon: &Ribbon, add: &mut Vec<Capsule>) {
    let radius = front.cap.min(0.3 * front.width);
    for knot in &ribbon.knots {
        for (way, piece) in [knot.before, knot.after].into_iter().enumerate() {
            let Some(piece) = piece.map(|n| &ribbon.pieces[n]) else { continue };
            let sign = if way == 0 { 1.0 } else { -1.0 };
            let ends = knot.lids.each_ref().map(|lid| lid.turns[way].edge(front.cap, sign));
            for n in 0..=LEDGES {
                let share = n as f64 / LEDGES as f64;
                let [from, to] = [piece.tips[1 - way], mix(ends[0], ends[1], share)].map(|x| front.beside(1.0, x - sign * radius, (front.width - radius) * (1.0 - 2.0 * share)));
                add.push(Capsule { from, to, start: radius, end: radius });
            }
        }
    }
}

impl Ribbons {
    pub fn new(Frame { edges, outside, .. }: &Frame, bends: &Bends, add: &mut Vec<Capsule>) -> Self {
        let mut nodes = 1 + CORNERS;
        let mut of: Vec<Ribbon> = edges
            .iter()
            .map(|edge| if edge.kind == Kind::Rim { Ribbon { pieces: Vec::new(), knots: Vec::new() } } else { split(edges, edge, &mut nodes) })
            .collect();
        let mut web = Web { links: Vec::with_capacity(64) };
        hang_backs(edges, &mut of, &mut web);
        let mut rims = [false; CORNERS];
        for edge in edges.iter().filter(|edge| edge.kind == Kind::Rim) {
            SIDES.iter().for_each(|&end| rims[edge.corner(end)] = true);
        }
        let order: Vec<usize> = [Kind::Front, Kind::Back].into_iter().flat_map(|kind| (0..edges.len()).filter(move |&at| edges[at].kind == kind)).collect();
        for &at in &order {
            hang_ends(edges, &edges[at], &mut of[at], rims, &mut web);
            if edges[at].kind == Kind::Front {
                hang_knots(at, &mut of[at], &mut web);
            }
        }
        let mut links = web.links;
        settle(&mut links, nodes);
        for &at in order.iter().filter(|&&at| edges[at].kind == Kind::Front) {
            turn_rows(at, &edges[at], bends, &mut of[at], &links);
        }

        for &at in &order {
            for piece in &of[at].pieces {
                lay_corridor(outside, &edges[at], piece, &links, add);
            }
        }
        for link in &links {
            if let More::Bridge { from, to, cap } = link.more {
                let long = norm(minus(to, from));
                let short = clamp(2.0 * cap - TIGHT * link.slack, 0.0, long);
                if short < long {
                    add.push(Capsule { from, to: mix_point(to, from, short / long), start: cap, end: cap });
                }
            }
        }
        for &at in order.iter().filter(|&&at| edges[at].kind == Kind::Front) {
            let front = &edges[at];
            lay_ledges(front, &of[at], add);
            for flank in bends.of(at) {
                for knot in &mut of[at].knots {
                    let lid = &mut knot.lids[lid_of(flank.side)];
                    if lid.weight == 0.0 {
                        continue;
                    }
                    let [inner, outer] = flank.bend(front, (knot.from + knot.to) / 2.0);
                    let [from, to] = [(0, knot.from, 1.0), (1, knot.to, -1.0)].map(|(way, end, sign)| if lid.turns[way].at.abs() < FAR { lid.turns[way].edge(front.cap, -sign) + sign * LID } else { end });
                    let shift = front.beam * (outer - inner);
                    let room = |x: f64| -outside.at(front.beside(flank.side, x, lidded(front))) - LID - WALL;
                    let kept = |stop: f64, end: f64| if room(end) >= 0.0 { end } else { mix(stop, end, clamp(room(stop) / (room(stop) - room(end)), 0.0, 1.0)) };
                    let [low, high] = lid.stops;
                    lid.span = [kept(low, (from + shift).min(low)), kept(high, (to + shift).max(high))];
                }
            }
        }
        for link in &links {
            if let More::Lids(at, code) = link.more {
                let (n, side) = (code / 2, code % 2);
                let middle = (of[at].knots[n - 1].lids[side].span[1] + of[at].knots[n].lids[side].span[0]) / 2.0;
                let reach = (-TIGHT * link.slack).max(-8.0) / 2.0 + LID;
                let before = &mut of[at].knots[n - 1].lids[side].span[1];
                *before = before.max(middle - reach);
                let after = &mut of[at].knots[n].lids[side].span[0];
                *after = after.min(middle + reach);
            }
        }
        for &at in &order {
            for knot in &of[at].knots {
                for (lid, side) in knot.lids.iter().zip(SIDES) {
                    if lid.weight > 0.0 {
                        let edge = &edges[at];
                        let radius = born(LID, lid.weight);
                        let [first, last] = lid.span;
                        lay_shaken(first, last, |x| edge.beside(side, x, lidded(edge) + TREMOR * tremor(edge, x, side)), radius, add);
                    }
                }
            }
        }
        Ribbons { of }
    }
}

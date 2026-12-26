//! The line itself: once around the silhouette, and in and out of every channel on the way.
use crate::channel::{Branch, Cap, Stem, Tree, Way, back_tree, exit, free, front_tree, fronts, side_at};
use crate::frame::{Edge, Frame, Rim, face, mitre};
use crate::real::{Real, Spot, Wall, points};
use crate::round::rounded;
use crate::row::{Kind, Row};
use crate::style::*;
use crate::vector::{Matrix, Point};

/// One closed line that shows the box as the eye sees it that turned it by `m`. The middle of the page is at zero.
pub fn outline(m: &Matrix) -> Vec<Point> {
    rounded(&sharp(m), ROUND)
}

/// The same line before its corners are made round.
pub fn sharp(m: &Matrix) -> Vec<Point> {
    let frame = Frame::new(m);
    let rims = frame.silhouette();
    let mut trees: Vec<Tree> = (0..8).filter_map(|v| front_tree(&frame, &rims, v)).collect();
    let fronts = fronts(&frame);
    let behind = (0..6).filter(|&f| frame.shows[f]).flat_map(|f| (0..8).filter(move |&u| face(u, f / 2) == f).map(move |u| (f, u)));
    trees.extend(behind.filter_map(|(f, u)| back_tree(&frame, &rims, &fronts, f, u)));
    let stems = trees.iter().flat_map(|tree| tree.stems(&frame)).collect();
    let joints = (0..rims.len()).map(|own| joints(&rims, own)).collect();
    let mut bent = [Real::ZERO; 8];
    (0..rims.len()).for_each(|n| bent[rims[n].ends[0]] = bend(&rims[(n + rims.len() - 1) % rims.len()], &rims[n]));
    let mut pencil = Pencil { frame, rims, joints, bent, stems, hems: Vec::new(), line: Vec::new() };
    let mut mouths = Vec::new();
    for (n, tree) in trees.iter().enumerate() {
        mouths.extend(pencil.around(tree, 3 * n));
    }
    pencil.walk(mouths);
    points(&pencil.line)
}

/// A straight piece of the way, with the box on its left.
struct Side {
    from: Spot,
    to: Spot,
    /// What strokes grow from it.
    grows: Grows,
}

enum Grows {
    Nothing,
    /// The strokes of a side of the silhouette.
    Rim(usize),
    Channel(Kind, Way),
    /// The strokes of a row in front that hang here.
    Hem(usize),
}

/// The end of a channel. Its walls may reach further than the channel, up to the row of strokes in front that stops it.
struct Hem {
    from: Spot,
    to: Spot,
    /// How much further the left and the right wall reach.
    more: [Real; 2],
    /// The row, its edge, and how sure it is.
    row: Option<(Row, Edge, Real)>,
}

impl Hem {
    /// How long the stroke is that hangs here instead of one that stands at the same place of the row.
    fn long(&self, edge: Edge, run: Spot, x: Real) -> Real {
        match &self.row {
            Some((row, own, sure)) if own.is_same(edge) && row.run.dot(run).passes(Wall::RowSide) => {
                let at = x + row.sway(Real::new(row.high()));
                let within = (self.from.dot(row.run) - at).min(at - self.to.dot(row.run)) - row.pitch * 0.25;
                (within.max(0.0) * STEEP).min(row.high() - TIP) * (*sure * 3.0 - 2.0).ramp()
            }
            _ => Real::ZERO,
        }
    }
}

/// The way in and out of a tree of channels, from one place of the silhouette to another.
struct Mouth {
    /// The side of the silhouette where it begins, and how far along.
    rim: usize,
    along: Real,
    begin: Spot,
    sides: Vec<Side>,
    end: Spot,
    end_rim: usize,
}

struct Pencil {
    frame: Frame,
    rims: Vec<Rim>,
    /// For every side of the silhouette, where it meets the others.
    joints: Vec<Vec<Joint>>,
    /// How much the silhouette bends at each corner of the box.
    bent: [Real; 8],
    stems: Vec<Stem>,
    hems: Vec<Hem>,
    line: Vec<Spot>,
}

impl Pencil {
    fn walk(&mut self, mut mouths: Vec<Mouth>) {
        for n in 1..mouths.len() {
            let is_before = |a: &Mouth, b: &Mouth| a.rim < b.rim || a.rim == b.rim && (b.along - a.along).passes(Wall::Mouth);
            let place = (0..n).find(|&k| is_before(&mouths[n], &mouths[k])).unwrap_or(n);
            mouths[place..=n].rotate_right(1);
        }
        let mut at = mouths.iter().find(|mouth| mouth.end_rim < mouth.rim).map_or(self.rims[0].from, |mouth| mouth.end);
        let mut n = 0;
        for mouth in mouths {
            at = self.corners(at, n, mouth.rim);
            self.side(&Side { from: at, to: mouth.begin, grows: Grows::Rim(mouth.rim) });
            mouth.sides.iter().for_each(|side| self.side(side));
            at = mouth.end;
            if mouth.end_rim < mouth.rim {
                return;
            }
            n = mouth.end_rim;
        }
        self.corners(at, n, self.rims.len());
    }

    /// Goes on along the silhouette until the side `end` begins.
    fn corners(&mut self, mut at: Spot, begin: usize, end: usize) -> Spot {
        for n in begin..end {
            let to = self.rims[n].to;
            self.side(&Side { from: at, to, grows: Grows::Rim(n) });
            at = to;
        }
        at
    }

    /// The way around a tree, whose trunk is the stem `trunk` and whose branches are the next two.
    fn around(&mut self, tree: &Tree, trunk: usize) -> Option<Mouth> {
        let Tree { joint, out, half, reach, short, .. } = *tree;
        if !half.passes(Wall::Grown) {
            return None;
        }
        let [mut one, mut two] = tree.branches;
        let mut stems = [trunk + 1, trunk + 2];
        if self.comes_first(out, two.along, one.along) {
            (one, two) = (two, one);
            stems.reverse();
        }
        let corner = |a: Spot, b: Spot| mitre(joint, -a.left(), b.left(), half);
        let (a, b) = ((one.long * (1.0 / 16.0)).soft(), (two.long * (1.0 / 16.0)).soft());
        let blend = |none: Spot, first: Spot, second: Spot, both: Spot| none.mix(first, a).mix(second.mix(both, a), b);
        let left = joint.go(out.left(), -half);
        let right = joint.go(out.left(), half);
        let s = blend(left, corner(out, one.along), corner(out, two.along), corner(out, one.along));
        let e = blend(right, corner(one.along, out), corner(two.along, out), corner(two.along, out));
        // Next to the outside there is no room for a trunk, and the walls of the branches go on to the outside.
        let slid = (one.long.max(two.long) * (1.0 / EASE)).ramp() * ((-reach + 24.0) * (1.0 / 12.0)).ramp();
        let opens = |first: &Branch, second: &Branch| {
            let toward = |out: Spot, branch: &Branch| out.mix(-branch.along, slid * (branch.long * (1.0 / EASE)).soft());
            toward(toward(out, second), first).unit()
        };
        let (out_s, out_e) = (opens(&one, &two), opens(&two, &one));
        let lip = half.min(LIP);
        // The silhouette is cut straight across the channel, a bit wider than the channel.
        let lips = |p: Spot, out: Spot, aside: Spot| {
            let beside = p.go(aside, lip);
            let [own, next] = [p, beside].map(|p| exit(&self.rims, p, out, 0.0));
            let place = beside.go(out, next);
            (own.min(next), place, side_at(&self.rims, place))
        };
        let (far_s, begin, rim) = lips(s, out_s, -out_s.left());
        let (far_e, end, end_rim) = lips(e, out_e, out_e.left());
        let (s_out, e_out) = (s.go(out_s, far_s), e.go(out_e, far_e));
        let pull = |p: Spot, far: Real| p.go(out, short.min(far).max(far.min(0.0)));
        let (s, e) = (pull(s, far_s).mix(s_out, slid), pull(e, far_e).mix(e_out, slid));
        let base = tree.tip();
        // Between the branches. One of them alone takes all of the way from `s` to `e`.
        let [is_one, is_two] = [one, two].map(|branch| branch.long.max(0.0));
        let m = s.mix(e, is_one.over(is_one + is_two, 1e-9)).mix(corner(one.along, two.along), a * b);
        let inward = |from: Spot, to: Spot, way: Way| Side { from, to, grows: Grows::Channel(tree.kind, way) };
        let outward = |from: Spot, to: Spot, way: Way| inward(from, to, Way { edge: way.edge.back(), ..way });
        let bare = |from: Spot, to: Spot| Side { from, to, grows: Grows::Nothing };
        let (has_one, has_two) = (one.long.passes(Wall::Grown), two.long.passes(Wall::Grown));
        let mut sides = vec![bare(begin, s_out)];
        if has_one || has_two {
            sides.push(inward(s_out, s, tree.trunk));
            for (is_there, branch, stem, from, to) in [(has_one, one, stems[0], s, m), (has_two, two, stems[1], m, e)] {
                if !is_there {
                    sides.push(bare(from, to));
                    continue;
                }
                // A wall does not end before it begins, and the strokes around have to know.
                let least = [from, to].map(|p| ((p - base).dot(branch.along) - branch.long).min(0.0));
                let slant = [0, 1].map(|side| branch.slant[side].max(least[side]));
                self.stems[stem].slant = slant;
                let ahead = |p: Spot, slant: Real| p.go(branch.along, (branch.long + slant - (p - base).dot(branch.along)).max(0.0).min(branch.long * STEEP));
                let hem = self.hem(ahead(from, slant[0]), ahead(to, slant[1]), branch.along, branch.way.cap);
                let (left, right) = (inward(from, hem.from, branch.way), outward(hem.to, to, branch.way));
                sides.push(left);
                sides.push(self.sew(hem, tree, branch.along, branch.way));
                sides.push(right);
            }
            sides.push(outward(e, e_out, tree.trunk));
        } else {
            let hem = self.hem(s, e, -out, tree.trunk.cap);
            let (left, right) = (inward(s_out, hem.from, tree.trunk), outward(hem.to, e_out, tree.trunk));
            sides.push(left);
            sides.push(self.sew(hem, tree, -out, tree.trunk));
            sides.push(right);
        }
        sides.push(bare(e_out, end));
        let along = (begin - self.rims[rim].from).dot(self.rims[rim].run);
        Some(Mouth { rim, along, begin, sides, end, end_rim })
    }

    /// Whether the way around a tree that opens to `out` meets the branch along `one` before the one along `two`.
    fn comes_first(&self, out: Spot, one: Spot, two: Spot) -> bool {
        // On the way around one turns to the right of the opening first.
        let is_right = |along: Spot| (-out.cross(along)).passes(Wall::Turn);
        match (is_right(one), is_right(two)) {
            (true, false) => true,
            (false, true) => false,
            _ => two.cross(one).passes(Wall::Turn),
        }
    }

    /// The end of a channel from its left to its right corner. Behind a row of strokes in front, its walls reach up to them.
    fn hem(&self, from: Spot, to: Spot, along: Spot, cap: Option<Cap>) -> Hem {
        let Some(Cap { edge, sure }) = cap else {
            return Hem { from, to, more: [Real::ZERO; 2], row: None };
        };
        let ends = [edge, edge.back()].map(|edge| self.frame.at[edge.v]);
        let run = (ends[1] - ends[0]).unit();
        let (run, edge) = if run.cross(from - ends[0]).passes(Wall::RowSide) { (run, edge) } else { (-run, edge.back()) };
        let row = Row::new(&self.frame, ends[0].go(run.left(), WIDE), run, Kind::Front, edge, Real::new(1.0));
        let steep = -along.dot(row.normal);
        let reach = |p: Spot| p.go(along, (row.above(p) - row.high()).over(steep, 0.3));
        let clear = |p: Spot| {
            let q = reach(p);
            let others = self.stems.iter().filter(|stem| stem.kind == Kind::Front && !stem.edge.is_same(edge));
            let free = others.map(|stem| stem.away(q) - row.high()).fold(Real::new(FAR), Real::min);
            let [one, two] = ends.map(|end| (q - end).dot(run).abs());
            let inside = (ends[1] - ends[0]).norm() - one.max(two);
            let deep = self.rims.iter().map(|rim| rim.normal.dot(q - rim.from)).fold(Real::new(FAR), Real::min);
            free.min(inside).min(row.above(p) - row.tall).min(deep - WIDE - LIP)
        };
        let sure = sure * ((steep - 0.35) * 5.0).ramp() * (clear(from).min(clear(to)) * (1.0 / 8.0) + 1.0).ramp();
        let [new_from, new_to] = [from, to].map(|p| p.mix(reach(p), (sure * 1.5).ramp()));
        let more = [(new_from - from).dot(along), (new_to - to).dot(along)];
        Hem { from: new_from, to: new_to, more, row: sure.passes(Wall::Hem).then_some((row, edge, sure)) }
    }

    fn sew(&mut self, hem: Hem, tree: &Tree, along: Spot, way: Way) -> Side {
        let Hem { from, to, more, .. } = hem;
        let row = hem.row.as_ref().map(|row| row.2);
        self.hems.push(hem);
        let Some(sure) = row else {
            return Side { from, to, grows: Grows::Nothing };
        };
        let middle = from.mix(to, 0.5).go(along, -((more[0] + more[1]) * 0.5) - 1.0);
        let stem = tree.stem(&self.frame, middle, along, Way { rank: Real::new(1.0), ..way });
        self.stems.push(Stem { long: Real::new(1.0), slant: more, sure: tree.sure * (sure * 8.0).ramp(), ..stem });
        Side { from, to, grows: Grows::Hem(self.hems.len() - 1) }
    }

    fn side(&mut self, side: &Side) {
        let run = side.to - side.from;
        if !(run.norm() - 1e-8).passes(Wall::Side) {
            return;
        }
        self.line.push(side.from);
        match side.grows {
            Grows::Nothing => {}
            Grows::Hem(n) => self.hang(n),
            Grows::Rim(n) => {
                let Rim { ends: [v, _], axis, .. } = self.rims[n];
                self.strokes(side, run.unit(), Kind::Rim, Way { edge: Edge { v, axis }, along: Real::new(1.0), rank: Real::new(1.0), cap: None }, n);
            }
            Grows::Channel(kind, way) => self.strokes(side, run.unit(), kind, way, usize::MAX),
        }
        self.line.push(side.to);
    }

    /// The strokes that hang from the end of a channel into the row in front of it.
    fn hang(&mut self, n: usize) {
        let hem = &self.hems[n];
        let Some((row, edge, _)) = &hem.row else { return };
        for k in (-MOST..=MOST).rev() {
            let x = row.pitch * k as f64;
            let long = hem.long(*edge, row.run, x);
            if long.passes(Wall::Stroke) {
                let high = Real::new(row.high());
                self.line.extend(row.stroke(x, high, high - long).into_iter().rev());
            }
        }
    }

    fn strokes(&mut self, side: &Side, run: Spot, kind: Kind, way: Way, rim: usize) {
        let row = Row::new(&self.frame, side.from, run, kind, way.edge, way.along);
        let slack = row.pitch * 0.25 + SLIP;
        // Two rows that meet share the place between them, and the one of higher rank keeps nearly all of it.
        let taken = |high: Real, other: Kind, rank: Real| {
            let lead = ((way.rank - rank) * 0.6).clamp(-0.9, 0.9);
            (high * (Real::new(1.0) - lead.max(0.0))).over(Real::new(1.0) + lead.min(0.0), 0.1).min(TALL[other as usize])
        };
        // The channels in the way, and how much they already are there. The one from whose side the strokes grow is not in the way.
        let in_the_way = self.stems.iter().filter(|stem| !(kind == Kind::Front && stem.kind == Kind::Back)).filter_map(|stem| {
            let sure = if stem.kind == kind { stem.sure * (Real::new(1.0) - stem.goes_on(side.from, run)) } else { stem.sure };
            sure.passes(Wall::Weight).then_some((stem, sure))
        });
        let in_the_way: Vec<(&Stem, Real)> = in_the_way.collect();
        let tall = Real::new(row.tall);
        let mut strokes = Vec::new();
        for k in -MOST..=MOST {
            let x = row.pitch * k as f64;
            let within = (x - side.from.dot(run)).min(side.to.dot(run) - x) - row.pitch * 0.25 - WHITE;
            if within.passes(Wall::Stroke) {
                let place = |high: Real| row.place(x + row.sway(high), high);
                let hung = self.hems.iter().map(|hem| hem.long(way.edge, run, x)).fold(Real::ZERO, Real::max);
                let inside = free(tall, 8, |high| {
                    let p = place(high);
                    let rims = self.rims.iter().enumerate().map(|(n, other)| match kind {
                        Kind::Rim => self.room_at_rim(&row, p, high, rim, n),
                        _ => other.normal.dot(p - other.from) - taken(high, Kind::Rim, Real::new(1.0)),
                    });
                    rims.fold(Real::new(FAR), Real::min) - slack
                });
                let long = in_the_way.iter().fold(inside.min(tall).min(within * STEEP).min(-hung + row.high() - TIP), |long, (stem, sure)| {
                    // The foot may stand closer if the stroke leans away, but not where a channel is about to open.
                    let room = |high: Real| {
                        let taken = if (kind, stem.kind) == (Kind::Back, Kind::Front) { Real::new(TALL[Kind::Front as usize] + OVER) } else { taken(high, stem.kind, stem.rank) };
                        stem.beside(place(high), taken) - slack
                    };
                    let foot = tall * 0.25;
                    let closer = (room(foot) - room(Real::ZERO)).max(0.0).min(stem.half * (FOOT / WIDE));
                    let beside = free(tall, 8, |high| room(high) + closer * (Real::new(1.0) - high.over(foot, 1.0)).max(0.0));
                    long.min(tall.mix(beside.min(tall), *sure))
                });
                if long.passes(Wall::Stroke) {
                    strokes.extend(row.stroke(x, Real::ZERO, long));
                }
            }
        }
        self.line.extend(strokes);
    }

    /// How much room there is between a place in a stroke on the side `own` of the silhouette and another side, or the corners on its own side.
    fn room_at_rim(&self, row: &Row, p: Spot, high: Real, own: usize, other: usize) -> Real {
        let rim = &self.rims[other];
        if own == other {
            return self.room_at_corners(rim, p);
        }
        let apart = (rim.normal.dot(p - rim.from) - high).over((rim.normal - row.normal).norm(), 0.05);
        self.joints[own].iter().filter(|joint| joint.other == other).fold(apart, |room, joint| room.mix(self.room_at_joint(row, p, own, joint), joint.sure))
    }

    /// A corner of the box that lies on a side of the silhouette is about to become a corner of the silhouette, so no stroke is there.
    fn room_at_corners(&self, rim: &Rim, p: Spot) -> Real {
        let near = |(at, bent): (&Spot, &Real)| {
            let deep = (rim.normal.dot(*at - rim.from) - HAIR).max(0.0) * (AWAY / 14.0);
            (p - *at).dot(rim.run).abs() + deep + *bent * AWAY
        };
        self.frame.at.iter().zip(&self.bent).map(near).fold(Real::new(FAR), Real::min)
    }

    /// The row that wins a corner of the silhouette goes on to the side of the other one, which starts behind it.
    fn room_at_joint(&self, row: &Row, p: Spot, own: usize, joint: &Joint) -> Real {
        let [own_rim, rim] = [own, joint.other].map(|n| &self.rims[n]);
        let middle = Spot::ZERO.go(Spot::ZERO.go(rim.run, 1.0).go(row.run, 1.0).unit(), if joint.is_before { 1.0 } else { -1.0 });
        let turn = (rim.run.cross(row.run).abs() * 1.5).ramp() * rim.firm.min(own_rim.firm) * 0.8;
        let from = p - joint.at;
        if RANK[own_rim.axis] > RANK[rim.axis] {
            from.dot(middle.mix(rim.normal, turn).unit())
        } else {
            let behind = rim.normal.dot(p - rim.from) - TALL[Kind::Rim as usize] - (-turn + 0.4).max(0.0) * (2.0 * AWAY);
            from.dot(middle.mix(-row.normal, turn).unit()).max(behind)
        }
    }
}

/// Where a side of the silhouette meets another one. This may be behind a side that lies on one line with either of them.
struct Joint {
    other: usize,
    at: Spot,
    /// Whether the other side comes before it on the way around.
    is_before: bool,
    /// One if there is no bend between the two sides except here.
    sure: Real,
}

fn bend(one: &Rim, two: &Rim) -> Real {
    (one.run.cross(two.run).abs() * 3.0).ramp()
}

fn joints(rims: &[Rim], own: usize) -> Vec<Joint> {
    let count = rims.len();
    let mut joints = Vec::new();
    for (is_before, step) in [(true, count - 1), (false, 1)] {
        // A face that is seen from its edge has at most three sides on one line.
        let on_the_way: Vec<usize> = (0..4.min(count)).map(|n| (own + n * step) % count).collect();
        for far in 1..on_the_way.len() {
            for near in 0..far {
                let along = |n: usize, with: usize| Real::new(1.0) - bend(&rims[on_the_way[n]], &rims[with]);
                let other = on_the_way[far];
                let sure = (1..=near).map(|n| along(n, own)).chain((near + 1..far).map(|n| along(n, other))).fold(Real::new(1.0), |sure, one| sure * one);
                if sure.passes(Wall::Weight) {
                    let rim = &rims[on_the_way[near]];
                    joints.push(Joint { other, at: if is_before { rim.from } else { rim.to }, is_before, sure });
                }
            }
        }
    }
    joints
}

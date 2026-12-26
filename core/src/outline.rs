//! The line itself: once around the silhouette, and in and out of every channel on the way.
use crate::channel::{Branch, Cap, Stem, Tree, Way, back_tree, exit, free, front_tree, fronts, side_at};
use crate::frame::{Bar, Edge, Frame, Rim, begins, face, late};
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
    let bars = frame.bars();
    let mut pencil = Pencil { frame, bars, hangs: Vec::new(), rims, joints, bent, stems, hems: Vec::new(), line: Vec::new() };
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

    /// Where strokes hang into the row in front, as a piece of its edge.
    fn hangs(&self, frame: &Frame) -> Option<Stem> {
        self.row.as_ref().map(|(row, edge, sure)| {
            let begin = self.to.dot(row.run) - row.sway(Real::new(row.high()));
            Stem {
                from: row.place(begin, -row.base),
                run: row.run,
                long: (self.from - self.to).dot(row.run).max(0.0),
                slant: [Real::ZERO; 2],
                begin: [Real::ZERO; 2],
                half: Real::new(WIDE),
                wide: [row.base, Real::ZERO],
                sure: (*sure * 3.0 - 1.0).ramp(),
                kind: Kind::Front,
                rank: Real::new(1.0),
                edge: *edge,
                rows: [*row, Row::new(frame, row.place(begin, -row.base), -row.run, Kind::Front, edge.back(), Real::new(1.0), Real::ZERO)],
            }
        })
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
    bars: Vec<Bar>,
    /// The pieces of edges in front where strokes hang from the end of a channel behind.
    hangs: Vec<Stem>,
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
        let [one, two] = tree.branches;
        // The trunk is told by the way in, so on the way out its sides change places.
        let [[left_wide, right_wide], wide_one, wide_two] = [tree.trunk, one.way, two.way].map(|way| tree.wide(way));
        let outside = (out, [right_wide, left_wide]);
        let (first_way, second_way) = ((one.along, wide_one), (two.along, wide_two));
        let corner = |(a, one): (Spot, [Real; 2]), (b, two): (Spot, [Real; 2])| {
            let on = |along: Spot, normal: Spot, wide: Real, far: Real| joint.go(normal, wide).go(along, far);
            [on(a, -a.left(), one[1], begins(a, b, 1, one, two)), on(b, b.left(), two[0], begins(b, a, 0, two, one))]
        };
        let shift = |[trunk, branch]: [Spot; 2], along: Spot, far: Real| [trunk.go(out, -far), branch.go(along, far)];
        let enters = |way: (Spot, [Real; 2])| shift(corner(outside, way), way.0, late(out, way.0, left_wide - way.1[0], begins(way.0, out, 0, way.1, outside.1)));
        let leaves = |way: (Spot, [Real; 2])| {
            let [branch, trunk] = corner(way, outside);
            let [trunk, branch] = shift([trunk, branch], way.0, late(out, way.0, right_wide - way.1[1], begins(way.0, out, 1, way.1, outside.1)));
            [branch, trunk]
        };
        let (a, b) = ((one.long * (1.0 / 16.0)).soft(), (two.long * (1.0 / 16.0)).soft());
        let blend = |none: Spot, first: [Spot; 2], second: [Spot; 2], both: [Spot; 2]| [0, 1].map(|n| none.mix(first[n], a).mix(second[n].mix(both[n], a), b));
        let left = joint.go(out.left(), -left_wide);
        let right = joint.go(out.left(), right_wide);
        let s = blend(left, enters(first_way), enters(second_way), enters(first_way));
        let e = blend(right, leaves(first_way), leaves(second_way), leaves(second_way));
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
        let [open_s, open_e] = [s[0].mix(s[1], slid), e[1].mix(e[0], slid)];
        let (far_s, begin, rim) = lips(open_s, out_s, -out_s.left());
        let (far_e, end, end_rim) = lips(open_e, out_e, out_e.left());
        let (s_out, e_out) = (open_s.go(out_s, far_s), open_e.go(out_e, far_e));
        let pull = |p: Spot, far: Real| p.go(out, short.min(far).max(far.min(0.0)));
        // The wall of a branch begins on its own line.
        let back = |p: Spot, wall: Spot, along: Spot, share: Real| p.mix(wall.go(along, (p - wall).dot(along)), share);
        let [ends_s, ends_e] = [s.map(|s| pull(s, far_s).mix(s_out, slid)), e.map(|e| pull(e, far_e).mix(e_out, slid))];
        let s = [ends_s[0], back(back(ends_s[1], s[1], two.along, b), s[1], one.along, a)];
        let e = [back(back(ends_e[0], e[0], one.along, a), e[0], two.along, b), ends_e[1]];
        let base = tree.tip();
        // Between the branches. One of them alone takes all of the way from `s` to `e`.
        let [is_one, is_two] = [one, two].map(|branch| branch.long.max(0.0));
        let m = corner(first_way, second_way).map(|corner| s[1].mix(e[0], is_one.over(is_one + is_two, 1e-9)).mix(corner, a * b));
        let inward = |from: Spot, to: Spot, way: Way| Side { from, to, grows: Grows::Channel(tree.kind, Way { wide: tree.wide(way), ..way }) };
        let outward = |from: Spot, to: Spot, way: Way| inward(from, to, Way { edge: way.edge.back(), wide: [way.wide[1], way.wide[0]], ..way });
        let bare = |from: Spot, to: Spot| Side { from, to, grows: Grows::Nothing };
        let (has_one, has_two) = (one.long.passes(Wall::Grown), two.long.passes(Wall::Grown));
        let mut sides = vec![bare(begin, s_out)];
        if has_one || has_two {
            sides.push(inward(s_out, s[0], tree.trunk));
            sides.push(bare(s[0], s[1]));
            let stem = &mut self.stems[trunk];
            stem.slant = [s[0], e[1]].map(|p| ((p - stem.from).dot(stem.run) - stem.long).max(0.0));
            let mut at = s[1];
            for (is_there, branch, stem, from, to) in [(has_one, one, trunk + 1, s[1], m[0]), (has_two, two, trunk + 2, m[1], e[0])] {
                if !is_there {
                    continue;
                }
                sides.push(bare(at, from));
                at = to;
                // A wall does not end before it begins, and the strokes around have to know.
                let least = [from, to].map(|p| ((p - base).dot(branch.along) - branch.long).min(0.0));
                let slant = [0, 1].map(|side| branch.slant[side].max(least[side]));
                // Without a trunk its walls go on to the outside.
                let more = slid * far_s.max(far_e).max(0.0);
                let own = &mut self.stems[stem];
                *own = Stem { from: own.from.go(branch.along, -more), long: own.long + more, begin: own.begin.map(|begin| (begin + more).mix(0.0, slid)), slant, ..*own };
                let ahead = |p: Spot, slant: Real| p.go(branch.along, (branch.long + slant - (p - base).dot(branch.along)).max(0.0).min(branch.long * STEEP));
                let hem = self.hem(ahead(from, slant[0]), ahead(to, slant[1]), branch.along, branch.way.cap);
                let (left, right) = (inward(from, hem.from, branch.way), outward(hem.to, to, branch.way));
                sides.push(left);
                sides.push(self.sew(hem, tree, branch.along, branch.way));
                sides.push(right);
            }
            sides.push(bare(at, e[1]));
            sides.push(outward(e[1], e_out, tree.trunk));
        } else {
            let hem = self.hem(s[0], e[1], -out, tree.trunk.cap);
            let (left, right) = (inward(s_out, hem.from, tree.trunk), outward(hem.to, e_out, tree.trunk));
            sides.push(left);
            sides.push(self.sew(hem, tree, -out, tree.trunk));
            sides.push(right);
        }
        sides.push(bare(e_out, end));
        let along = (begin - self.rims[rim].from).dot(self.rims[rim].run);
        Some(Mouth { rim, along, begin, sides, end, end_rim })
    }

    /// The end of a channel from its left to its right corner. Behind a row of strokes in front, its walls reach up to them.
    fn hem(&self, from: Spot, to: Spot, along: Spot, cap: Option<Cap>) -> Hem {
        let Some(Cap { edge, sure }) = cap else {
            return Hem { from, to, more: [Real::ZERO; 2], row: None };
        };
        let ends = [edge, edge.back()].map(|edge| self.frame.at[edge.v]);
        let run = (ends[1] - ends[0]).unit();
        let (run, edge) = if run.cross(from - ends[0]).passes(Wall::RowSide) { (run, edge) } else { (-run, edge.back()) };
        let wide = self.frame.wide(edge, Kind::Front)[0];
        let row = Row::new(&self.frame, ends[0].go(run.left(), wide), run, Kind::Front, edge, Real::new(1.0), wide);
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
        // A narrow channel does not reach far.
        let sure = sure * ((to - from).norm() * (1.0 / NARROW) - 1.0).ramp() * ((steep - 0.35) * 5.0).ramp() * (clear(from).min(clear(to)) * (1.0 / 8.0) + 1.0).ramp();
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
        self.hangs.extend(self.hems[self.hems.len() - 1].hangs(&self.frame));
        let [left, right] = tree.wide(way);
        let left = left.over(left + right, 1.0);
        let middle = from.mix(to, left).go(along, -more[0].mix(more[1], left) - 1.0);
        let stem = tree.stem(&self.frame, middle, along, way);
        self.stems.push(Stem { long: Real::new(1.0), slant: more, sure: tree.sure * (sure * 30.0).ramp(), ..stem });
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
                self.strokes(side, run.unit(), Kind::Rim, Way { edge: Edge { v, axis }, along: Real::new(1.0), rank: Real::new(1.0), wide: [Real::ZERO; 2], cap: None }, n);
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
            let x = row.at(k);
            let long = hem.long(*edge, row.run, x);
            if long.passes(Wall::Stroke) {
                let high = Real::new(row.high());
                self.line.extend(row.stroke(x, high, high - long).into_iter().rev());
            }
        }
    }

    fn strokes(&mut self, side: &Side, run: Spot, kind: Kind, way: Way, rim: usize) {
        let row = Row::new(&self.frame, side.from, run, kind, way.edge, way.along, way.wide[0]);
        let axis = side.from.go(row.normal, -way.wide[0]);
        let slack = row.pitch * 0.25 + SLIP;
        // Two rows that meet share the place between them, and the one of higher rank keeps nearly all of it.
        let taken = |high: Real, other: Kind, rank: Real| {
            let lead = ((way.rank - rank) * 0.6).clamp(-0.9, 0.9);
            let shared = (high * (Real::new(1.0) - lead.max(0.0))).over(Real::new(1.0) + lead.min(0.0), 0.1).min(TALL[other as usize]);
            // What is longer than the strokes of a row are without need gives way to all others.
            shared.max(((high - row.tall + 1.0) * LONG).min(high.max(TALL[other as usize])))
        };
        // The channels in the way, and how much they already are there. The one from whose side the strokes grow is not in the way.
        let in_the_way = self.stems.iter().filter_map(|stem| {
            let sure = if stem.kind == kind { stem.sure * (Real::new(1.0) - stem.goes_on(axis, run, way)) } else { stem.sure };
            sure.passes(Wall::Weight).then_some((stem, sure))
        });
        let in_the_way: Vec<(&Stem, Real)> = in_the_way.collect();
        let (tall, parts) = if kind != Kind::Back { (Real::new(LONG), 36) } else { (Real::new(row.tall), 8) };
        let limits = (kind == Kind::Rim).then(|| self.limits(&row, rim));
        let mut strokes = Vec::new();
        for k in -MOST..=MOST {
            let x = row.at(k);
            let within = (x - side.from.dot(run)).min(side.to.dot(run) - x) - row.pitch * 0.25 - WHITE;
            if within.passes(Wall::Stroke) {
                let place = |high: Real| row.place(x + row.sway(high), high);
                let hung = self.hems.iter().map(|hem| hem.long(way.edge, run, x)).fold(Real::ZERO, Real::max);
                let hung = (-hung + row.high() - TIP).max((-hung + 1.0) * FAR);
                let long = tall.min(within * STEEP).min(hung);
                let long = if kind == Kind::Back {
                    long
                } else {
                    free(tall, parts, long + SPAN, |high| -Bar::away(&self.bars, place(high), kind) + SPAN) - SPAN
                };
                let long = free(tall, parts, long, |high| {
                    let p = place(high);
                    let least = match &limits {
                        Some(limits) => limits.room(&row, p, high),
                        None => self.rims.iter().map(|other| other.normal.dot(p - other.from)).fold(Real::new(FAR), Real::min) - taken(high, Kind::Rim, Real::new(1.0)),
                    };
                    least - slack
                });
                // Nearly all channels are too far away to matter, and this tells most of them without a closer look.
                let tallest = TALL[Kind::Front as usize] + OVER;
                let clear = |long: Real, stem: &Stem| {
                    let radius = long * 0.5 * (row.steepest() + 1.0);
                    (stem.least_beside(place(long * 0.5), radius, long.max(tallest)) - slack) * STEEP
                };
                // The same channel may be told twice, from both of its ends, so every channel shortens the stroke that would be there
                // without any of them, and the shortest one counts. Nothing longer than `most` could be the shortest.
                let least_of = |alone: Real, least: Real, sure: Real, limited: &dyn Fn(Real) -> Real| {
                    let most = alone + (least - alone).over(sure, 1e-9);
                    least.min(alone.mix(limited(most), sure))
                };
                let alone = long;
                let long = in_the_way.iter().fold(alone, |least, (stem, sure)| {
                    // The foot may stand closer if the stroke leans away, but not where a channel is about to open.
                    let room = |high: Real| {
                        match (kind, stem.kind) {
                            (Kind::Back, Kind::Front) => stem.beside(place(high), Real::new(TALL[Kind::Front as usize] + OVER)) - slack,
                            // A channel behind ends before the row in front, and where it ends the strokes of that row are not long.
                            (Kind::Front, Kind::Back) => {
                                let [channel, strokes] = [0.0, TALL[Kind::Back as usize]].map(|tall| stem.beside(place(high), Real::new(tall)) - slack);
                                strokes.max(channel.min(-high + row.tall))
                            }
                            _ => stem.beside(place(high), taken(high, stem.kind, stem.rank)) - slack,
                        }
                    };
                    let ends = |most: Real| {
                        let foot = Real::new(row.tall * 0.25);
                        let closer = (room(foot) - room(Real::ZERO)).max(0.0).min(stem.half * (FOOT / WIDE));
                        free(tall, parts, most, |high| room(high) + closer * (Real::new(1.0) - high.over(foot, 1.0)).max(0.0))
                    };
                    least_of(alone, least, *sure, &|most| most.least(1, |_| clear(most, stem), |_| ends(most)))
                });
                let alone = long;
                let long = self.hangs.iter().filter(|_| kind != Kind::Back).fold(alone, |least, stem| {
                    let sure = stem.sure * (Real::new(1.0) - stem.goes_on(axis, run, way));
                    let band = Real::new(TALL[Kind::Front as usize] + OVER);
                    let ends = |most: Real| free(tall, parts, most, |high| (stem.beside(place(high), band) - slack).max(-high + row.tall));
                    least_of(alone, least, sure, &|most| most.least(1, |_| clear(most, stem), |_| ends(most)))
                });
                if long.passes(Wall::Stroke) {
                    strokes.extend(row.stroke(x, Real::ZERO, long));
                }
            }
        }
        self.line.extend(strokes);
    }

    /// What limits the strokes of a row on the side `own` of the silhouette there.
    fn limits(&self, row: &Row, own: usize) -> Limits {
        let own_rim = &self.rims[own];
        // A corner of the box that lies on a side of the silhouette is about to become a corner of the silhouette, so no stroke is there.
        let corner = |(at, bent): (&Spot, &Real)| (*at, (own_rim.normal.dot(*at - own_rim.from) - HAIR).max(0.0) * (AWAY / 14.0) + *bent * AWAY);
        let neighbour = |(other, rim): (usize, &Rim)| {
            let seams = self.joints[own].iter().filter(|joint| joint.other == other).map(|joint| {
                let middle = Spot::ZERO.go(Spot::ZERO.go(rim.run, 1.0).go(row.run, 1.0).unit(), if joint.is_before { 1.0 } else { -1.0 });
                let bend = (rim.run.cross(row.run).abs() * 1.5).ramp();
                let turn = bend * rim.firm.min(own_rim.firm) * 0.72;
                let wins = RANK[own_rim.axis] > RANK[rim.axis];
                Seam {
                    at: joint.at,
                    sure: joint.sure,
                    border: middle.mix(if wins { rim.normal } else { -row.normal }, turn).unit(),
                    behind: if wins { Real::new(FAR) } else { (-turn + 0.4).max(0.0) * (2.0 * AWAY) + TALL[Kind::Rim as usize] },
                    // What is longer than the strokes are without need stays on its own side, but only where there is a bend.
                    straight: (Real::new(1.0) - (bend * 5.0).ramp()) * LONG,
                }
            });
            Neighbour { normal: rim.normal, from: rim.from, turn: (rim.normal - row.normal).norm(), seams: seams.collect() }
        };
        Limits {
            run: own_rim.run,
            corners: self.frame.at.iter().zip(&self.bent).map(corner).collect(),
            neighbours: self.rims.iter().enumerate().filter(|(other, _)| *other != own).map(neighbour).collect(),
        }
    }
}

/// What limits the strokes of one side of the silhouette: the corners of the box on it, and the other sides.
struct Limits {
    run: Spot,
    /// Each with how much farther away it counts.
    corners: Vec<(Spot, Real)>,
    neighbours: Vec<Neighbour>,
}

/// Another side of the silhouette, as one side sees it.
struct Neighbour {
    normal: Spot,
    from: Spot,
    /// How far the ends of the two normals are apart.
    turn: Real,
    seams: Vec<Seam>,
}

/// The place where two sides of the silhouette meet, seen from one of them.
///
/// The row that wins the corner goes on to the side of the other one, which starts behind it.
struct Seam {
    at: Spot,
    sure: Real,
    /// Across the border between the two rows.
    border: Spot,
    /// How high above the other side it may go on behind the border.
    behind: Real,
    straight: Real,
}

impl Limits {
    /// How much room there is around a place at some height in a stroke of a row.
    fn room(&self, row: &Row, p: Spot, high: Real) -> Real {
        let corners = self.corners.iter().map(|(at, more)| (p - *at).dot(self.run).abs() + *more);
        let neighbours = self.neighbours.iter().map(|other| {
            let above = other.normal.dot(p - other.from);
            let apart = (above - high).over(other.turn, 0.05);
            other.seams.iter().fold(apart, |room, seam| {
                let own = (p - seam.at).dot(seam.border).max(above - seam.behind);
                room.mix(own.min(apart.max(-high + row.tall) + seam.straight), seam.sure)
            })
        });
        corners.chain(neighbours).fold(Real::new(FAR), Real::min)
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

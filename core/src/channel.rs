//! The channels that are cut into the box from outside, along its edges.
use crate::frame::{Closed, Edge, Frame, Rim, begins, face, is_there, late, others};
use crate::real::{Real, Spot};
use crate::row::{Kind, Row};
use crate::style::*;

/// A straight channel, and the strokes that may grow from both of its sides.
#[derive(Clone, Copy)]
pub struct Stem {
    pub from: Spot,
    pub run: Spot,
    pub long: Real,
    /// How much further its left and its right wall reach.
    pub slant: [Real; 2],
    /// How far from its beginning the strokes on its left and on its right side may stand.
    pub begin: [Real; 2],
    pub half: Real,
    /// How wide it is on its left and on its right side.
    pub wide: [Real; 2],
    /// Below one the channel is not there yet, but the strokes make room for it.
    pub sure: Real,
    pub kind: Kind,
    pub rank: Real,
    pub edge: Edge,
    pub rows: [Row; 2],
}

impl Stem {
    /// How far a place is from the channel together with strokes of some length on both of its sides.
    pub fn beside(&self, p: Spot, tall: Real) -> Real {
        let from = p - self.from;
        let high = self.run.cross(from);
        let side = (high + self.wide[1]).over(self.wide[0] + self.wide[1], 1.0).ramp();
        let sway = |row: &Row, high: Real| row.sway(high.max(0.0).min(tall));
        let along = from.dot(self.run) - sway(&self.rows[0], high - self.wide[0]) + sway(&self.rows[1], -high - self.wide[1]);
        let end = self.long + self.slant[1].mix(self.slant[0], side);
        let aside = (high - self.wide[0]).max(-high - self.wide[1]);
        let outside = |begin: Real, tall: Real| {
            let (beyond, aside) = ((begin - along).max(along - end), aside - tall);
            Spot { x: beyond.max(0.0), y: aside.max(0.0) }.norm() + beyond.max(aside).min(0.0)
        };
        outside(Real::ZERO, Real::ZERO).min(outside(self.begin[1].mix(self.begin[0], side), tall))
    }

    /// How long its strokes are on the side where a place is.
    pub fn tall(&self, p: Spot) -> Real {
        self.rows[1].tall.mix(self.rows[0].tall, (self.run.cross(p - self.from) * (1.0 / WIDE) + 0.5).ramp())
    }

    pub fn tallest(&self) -> Real {
        self.rows[0].high().max(self.rows[1].high())
    }

    /// Nothing within `radius` of a place is nearer to the channel than this, together with strokes up to some length.
    pub fn least_beside(&self, p: Spot, radius: Real, tall: Real) -> Real {
        let from = p - self.from;
        let high = self.run.cross(from);
        let aside = (high - self.wide[0]).max(-high - self.wide[1]) - tall;
        let along = from.dot(self.run);
        let end = self.long + self.slant[0].max(self.slant[1]).max(0.0);
        let beyond = (-along).max(along - end) - tall * self.rows[0].steepest().max(self.rows[1].steepest());
        aside.max(beyond) - radius
    }

    /// How far a place is from the channel, and farther while it is not there yet.
    pub fn away(&self, p: Spot) -> Real {
        self.beside(p, Real::ZERO) + (Real::new(1.0) - self.sure) * AWAY
    }

    /// One if this channel goes on along the line through a place on its axis in some direction, and is not wider there.
    pub fn goes_on(&self, p: Spot, run: Spot, way: Way) -> Real {
        let own = self.wide[1].mix(self.wide[0], (self.run.dot(run) * 0.5 + 0.5).ramp());
        let step = ((own - way.wide[0]) * 0.5).ramp();
        let bend = (self.run.cross(run).abs() * 16.0).ramp();
        // While another branch of its tree is born, a wall is not quite where it will be.
        let near = if self.edge.is_same(way.edge) { 2.5 } else { 0.0 };
        let aside = ((self.run.cross(p - self.from).abs() - near) * 0.5).ramp();
        (Real::new(1.0) - bend) * (Real::new(1.0) - aside) * (Real::new(1.0) - step)
    }
}

/// Channels that meet at a corner of the box and open to the outside through one of them, the trunk.
pub struct Tree {
    pub kind: Kind,
    pub joint: Spot,
    /// From the joint to the outside.
    pub out: Spot,
    /// How far the outside is.
    pub reach: Real,
    /// How far the trunk still is from the joint.
    pub short: Real,
    pub half: Real,
    pub sure: Real,
    /// One if there is no trunk, because the walls of the branches go straight on to the outside.
    pub slid: Real,
    pub trunk: Way,
    /// How much further in its left and its right wall reach.
    pub slant: [Real; 2],
    /// In the order in which the way around the tree meets them.
    pub branches: [Branch; 2],
}

/// The edge that a channel follows on its way in, and what happens at the end of the channel.
#[derive(Clone, Copy)]
pub struct Way {
    pub edge: Edge,
    /// One if it really runs along this edge, and less if it only turns to it.
    pub along: Real,
    pub rank: Real,
    /// How wide the channel is on both sides once it has grown.
    pub wide: [Real; 2],
    pub cap: Option<Cap>,
}

#[derive(Clone, Copy)]
pub struct Branch {
    pub along: Spot,
    pub long: Real,
    /// Where it is closed, which may be before its beginning.
    closed: Real,
    pub slant: [Real; 2],
    pub way: Way,
}

/// The edge in front that stops a channel behind it, or the edge behind along which a channel in front is closed.
#[derive(Clone, Copy)]
pub struct Cap {
    pub edge: Edge,
    /// One if the channel really ends because of this edge.
    pub sure: Real,
}

impl Branch {
    /// One if this branch goes straight on where a trunk ends that opens to `out`.
    fn straight(&self, out: Spot) -> Real {
        (-(-out - self.along).norm() * 3.0 + 1.0).max(0.0)
    }
}

impl Tree {
    /// How far it goes in, if the box ends `far` from the joint on the way out.
    fn long(&self, far: Real) -> Real {
        let deep = ((self.reach - 12.0) * (1.0 / 12.0)).ramp();
        let trunk = deep * (far - self.short).min(far) - (Real::new(1.0) - deep) * ROOM;
        trunk.max(trunk.max(0.0) + self.branches[0].long.max(self.branches[1].long))
    }

    fn grow(self, long: Real) -> Option<Tree> {
        (long + ROOM).grows(|| Some(self.grown(long)))
    }

    /// The same tree when it is so long, with everything it needs to know about its branches.
    /// A channel is as wide as it is long until it has its full width.
    fn grown(self, long: Real) -> Tree {
        let Tree { out, reach, short, branches, .. } = self;
        // On its way in from the outside it is never more than twice as long as it has grown.
        let short = short.max(reach - long.max(0.0) * 2.0).max(0.0).min(reach.max(0.0));
        let left = long * 2.0 - (reach - short);
        let branches = branches.map(|branch| {
            let long = (branch.long - short).min(left);
            Branch { long, closed: branch.closed - short, slant: branch.slant.map(|slant| slant.max(long.max(0.0) * -0.5)), ..branch }
        });
        // On the way around the one comes first that one has to turn right for the least, from the way out. Both have no length while they run side by side.
        let [one, two] = branches.map(|branch| (out.cross(branch.along).over(-out.dot(branch.along) + 1.0, 1e-9), branch));
        let (_, branches, ahead) = Real::first([(one.0, [one.1, two.1]), (two.0, [two.1, one.1])]);
        let branches = branches.map(|branch| Branch { long: branch.long.min(branch.long.max(0.0) * (ahead * APART).ramp()), ..branch });
        // Where a branch goes straight on, the trunk is a piece of it.
        let rank = branches.iter().fold(self.trunk.rank, |rank, branch| {
            rank.max(self.trunk.rank.mix(branch.way.rank, branch.straight(out) * (branch.long * (1.0 / EASE)).ramp()))
        });
        let trunk = Way { rank, ..self.trunk };
        let slant = self.slant.map(|slant| slant.max(long.max(0.0) * -0.5).min(long.max(0.0) * STEEP));
        Tree { trunk, slant, half: (long * 0.5).clamp(0.0, WIDE), sure: (long * (1.0 / ROOM) + 1.0).ramp(), short, branches, ..self }
    }

    /// One if every way through the joint bends there, and zero if one of them goes straight on and is there already.
    pub fn bends(&self, frame: &Frame) -> Real {
        let [one, two] = &self.branches;
        let [is_one, is_two] = [one, two].map(|branch| (branch.long * (1.0 / frame.pen(PITCH))).ramp());
        -(one.straight(self.out) * is_one).max(two.straight(self.out) * is_two).max(one.straight(two.along) * is_one.min(is_two)) + 1.0
    }

    /// Where the trunk ends.
    pub fn tip(&self) -> Spot {
        self.joint.go(self.out, self.short.min(self.reach))
    }

    pub fn stems(&self, frame: &Frame) -> [Stem; 3] {
        // The trunk goes on outside, because its two walls may leave the box through different sides.
        let root = self.joint.go(self.out, self.reach + PAST);
        // Where a branch goes straight on and is as wide, the trunk goes into it, so that nothing can tell where one ends and the other begins.
        let into = |branch: &Branch| {
            let [own, next] = [self.trunk, branch.way].map(|way| self.wide(way));
            let step = (own[0] - next[0]).abs().max((own[1] - next[1]).abs());
            branch.long.max(0.0).min(PAST) * branch.straight(self.out) * (-step * 0.5 + 1.0).max(0.0)
        };
        let long = (self.reach - self.short).max(0.0) + into(&self.branches[0]).max(into(&self.branches[1])) + PAST;
        let trunk = Stem { from: root, run: -self.out, long, ..self.stem(frame, root, -self.out, self.trunk) };
        let branch = |n: usize| {
            let (Branch { along, long, closed, slant, way }, other) = (self.branches[n], self.branches[1 - n]);
            let sure = (long * (1.0 / ROOM) + 1.0).ramp().min((closed * (1.0 / PLUG) + 1.0).ramp()).min(self.sure);
            let has_other = (other.long * (1.0 / (3.0 * EASE))).ramp();
            let [own, trunk, beside] = [way, self.trunk, other.way].map(|way| self.wide(way));
            // The other branch is on one of its sides, and the trunk on the other one, or on both.
            let corners = [0, 1].map(|side| {
                let corner = begins(along, self.out, side, own, [trunk[1], trunk[0]]);
                let corner = corner + late(self.out, along, trunk[side] - own[side], corner);
                if side == n { corner } else { corner.mix(begins(along, other.along, side, own, beside), has_other) }
            });
            let before = -corners[0].min(corners[1]).min(0.0);
            let begin = corners.map(|corner| corner + before);
            Stem { long: long.max(0.0) + before, slant, begin, sure, ..self.stem(frame, self.tip().go(along, -before), along, way) }
        };
        [trunk, branch(0), branch(1)]
    }

    /// How wide a channel of this tree is already. It opens from its axis.
    pub fn wide(&self, way: Way) -> [Real; 2] {
        let half = (way.wide[0] + way.wide[1]) * 0.5;
        let grown = (self.half * (1.0 / WIDE)).max(self.half.over(half, NARROW)).ramp();
        way.wide.map(|wide| wide * grown)
    }

    /// A channel of this tree without length.
    pub fn stem(&self, frame: &Frame, from: Spot, run: Spot, way: Way) -> Stem {
        let wide = self.wide(way);
        let rows = [(run, way.edge, wide[0]), (-run, way.edge.back(), wide[1])].map(|(run, edge, wide)| Row::new(frame, from.go(run.left(), wide), run, self.kind, edge, way.along, wide));
        Stem { from, run, long: Real::ZERO, slant: [Real::ZERO; 2], begin: [Real::ZERO; 2], half: self.half, wide, sure: self.sure, kind: self.kind, rank: way.rank, edge: way.edge, rows }
    }
}

/// How little a way may fall towards a side to still reach it, and how far away a side counts that is never reached.
const PARALLEL: f64 = 1e-3;
const NEVER: f64 = 1e6;

/// How far it is from a place to the outside in some direction. For the box itself that begins at its edges, and for the line at the silhouette.
pub fn exit(rims: &[Rim], p: Spot, along: Spot, is_box: bool) -> Real {
    // A side that runs along with it is never reached, and before that it is so far away that another one is nearer.
    let far = |rim: &Rim| {
        let (from, normal) = if is_box { rim.edge } else { (rim.from, rim.normal) };
        let fall = -normal.dot(along);
        normal.dot(p - from).over(fall, PARALLEL) + (-fall * (1.0 / PARALLEL) + 1.0).max(0.0) * NEVER
    };
    rims.iter().map(far).fold(Real::new(NEVER), Real::min)
}

/// How far one can go from zero while there is room, but no farther than `most`, and less where the room gets scarce before.
/// The room is looked at in `parts` places on the way to `long`.
pub fn free(long: Real, parts: usize, most: Real, room: impl Fn(Real) -> Real) -> Real {
    let step = long * (1.0 / parts as f64);
    let mut before = room(Real::ZERO).max(0.0);
    most.min(before * STEEP).least(
        parts,
        |n| step * n as f64,
        |n| {
            let now = room(step * (n + 1) as f64);
            // Between two places with and without room it ends where the straight line between them says.
            let share = before.over(before + (-now).max(0.0), 1e-9);
            before = now.max(0.0);
            step * (share + n as f64) + before * STEEP
        },
    )
}

/// All edges in front, each as a channel over its full length.
pub fn fronts(frame: &Frame) -> Vec<Stem> {
    let edges = (0..3).flat_map(|axis| (0..8).filter(move |v| v >> axis & 1 == 0).map(move |v| (v, axis)));
    let stem = |(v, axis): (usize, usize)| {
        let sure = (frame.grown(v, axis) * 0.01 + 1.0).ramp();
        sure.grows(|| {
            let (from, way) = (frame.at[v], frame.edge(v, axis));
            let (run, edge) = (way.unit(), Edge { v, axis });
            let wide = frame.wide(edge, Kind::Front);
            let rows = [(run, edge, wide[0]), (-run, edge.back(), wide[1])].map(|(run, edge, wide)| Row::new(frame, from.go(run.left(), wide), run, Kind::Front, edge, Real::new(1.0), wide));
            Some(Stem { from, run, long: way.norm(), slant: [Real::ZERO; 2], begin: [Real::ZERO; 2], half: Real::new(WIDE), wide, sure, kind: Kind::Front, rank: Real::new(RANK[axis]), edge, rows })
        })
    };
    edges.filter_map(stem).collect()
}

/// The channel along an edge in front that opens to the outside at one of its ends and goes in to the corner `v` at the other one.
///
/// It ends where the one from the other side does. But if nothing behind the box crosses this edge, and `v` is the corner nearest to the eye,
/// it goes on there into the other two edges.
pub fn front_tree(frame: &Frame, rims: &[Rim], v: usize, axis: usize) -> Option<Tree> {
    let end = v ^ 1 << axis;
    // There is no outside where the face at the end is turned to the eye. Until then the channel comes from another edge there, whose way out turns to here.
    let thin = -frame.seen[face(end, axis)] + THIN;
    let opens = thin * GROW + if thin.has_turned() { frame.passes_on(end, axis).max(0.0) } else { Real::ZERO };
    let own_grown = frame.grown(v, axis).min(opens);
    let is_open = frame.is_open(v, axis);
    let sides = others(axis);
    let [one, two, front] = [sides[0], sides[1], axis].map(|axis| frame.seen[face(v, axis)] - THIN);
    // How far the way out has turned, because the face at one of its sides gets too thin for it, to go straight through that face.
    let turned = [(one, two), (two, one)].map(|(own, other)| (own * (-1.0 / SWING) + 1.0).ramp() * is_open * (other - own).ramp() * front.ramp());
    let passed = [0, 1].map(|n| {
        let grown = if (-[one, two][n]).has_turned() { Real::new(-ROOM) } else { frame.passes_on(v, sides[n]) };
        grown.min(frame.grown(v, sides[n]))
    });
    let grown = [0, 1].into_iter().fold(own_grown, |grown, n| grown.max((passed[n] + ROOM) * (turned[n] * 4.0).ramp() - ROOM));
    (grown + ROOM).grows(|| Some(()))?;
    let way = |axis: usize| Way { edge: Edge { v, axis }, along: Real::new(1.0), rank: Real::new(RANK[axis]), wide: frame.wide(Edge { v, axis }, Kind::Front), cap: None };
    let edge = frame.edge(v, axis);
    let whole = edge.norm();
    let out = [0, 1].into_iter().fold(edge.unit(), |out, n| out.mix(-frame.edge(v, sides[n]).unit(), turned[n])).unit();
    let [reach, far] = [false, true].map(|is_box| exit(rims, frame.at[v], out, is_box));
    let hub = frame.hub(v, Kind::Front);
    let goes_on = is_open * (front * (1.0 / SHUT)).ramp();
    let alone = Real::new(1.0) - goes_on;
    let closings = sides.map(|axis| frame.closed(v, axis));
    // While all channels are closed next to the corner, none of them goes on there.
    let open = goes_on * ((closings[0].at.max(closings[1].at) - (hub - PLUG / 2.0)) * (1.0 / (3.0 * HUB))).ramp();
    let most = grown.min(grown * STEEP).max(-ROOM).min(far + AWAY);
    // A channel that has not grown up to there yet is closed straight across.
    let cap = |closed: &Closed, rest: Real| Some(Cap { edge: closed.behind, sure: closed.sure * is_there(rest) });
    let branches = [0, 1].map(|n| {
        let (axis, closing) = (sides[n], &closings[n]);
        let grown = frame.grown(v, axis);
        let closed = closing.at - closing.gap[0];
        let long = closed.min(grown).min((most - far) * STEEP) - alone * FAR;
        let long = long.mix(closed.min(passed[n]).min((passed[n] - far) * STEEP), turned[n]);
        let slant = closing.slant.map(|slant| slant.min((grown - long).max(0.0)));
        Branch { along: frame.edge(v, axis).unit(), long, closed, slant, way: Way { cap: cap(closing, closed - long), ..way(axis) } }
    });
    let closing = frame.closed(v, axis);
    let long = (-closing.at + whole - closing.gap[1]).min(grown).min((grown - (far - whole)) * STEEP);
    let slant = [closing.slant[1], closing.slant[0]].map(|slant| (-slant).min((grown - long).max(0.0)) * alone);
    let short = (whole - long).mix((far - most).max((Real::new(1.0) - open) * hub), goes_on);
    let inward = way(axis);
    let own = Way { edge: inward.edge.back(), wide: [inward.wide[1], inward.wide[0]], cap: cap(&closing, whole - closing.at - closing.gap[1] - long + goes_on * FAR), ..inward };
    // On its way from one edge to the other it follows neither of them, and there nobody can tell them apart.
    let trunk = [0, 1].into_iter().fold(own, |trunk, n| {
        let next = branches[n].way;
        let half = turned[n] * 2.0 - 1.0;
        let after = half.has_turned().then(|| (next.edge, next.cap.map(|cap| Cap { sure: cap.sure * half.ramp(), ..cap })));
        let (edge, cap) = after.unwrap_or((trunk.edge, trunk.cap.map(|cap| Cap { sure: cap.sure * (-half).ramp(), ..cap })));
        Way { edge, cap, along: trunk.along * half.abs(), rank: trunk.rank.mix(next.rank, turned[n]), wide: [0, 1].map(|side| trunk.wide[side].mix(next.wide[side], turned[n])) }
    });
    let turned_in = turned[0].max(turned[1]);
    let short = short.mix(0.0, turned_in);
    let slid = (turned_in * 4.0 - 3.0).ramp();
    let tree = Tree { kind: Kind::Front, joint: frame.at[v], out, reach, short, half: Real::ZERO, sure: Real::ZERO, slid, trunk, slant, branches };
    let long = long.mix(tree.long(far), goes_on);
    let long = [0, 1].into_iter().fold(long, |long, n| long.mix(tree.branches[n].long, turned[n]));
    tree.grow(long)
}

/// The channels along the edges behind that meet at a corner, for a face `f` in front of them and the corner `u` of that face before it.
/// They open to the outside along the edge between the two corners.
pub fn back_tree(frame: &Frame, rims: &[Rim], fronts: &[Stem], f: usize, u: usize) -> Option<Tree> {
    let Frame { at, seen, .. } = frame;
    let p = f / 2;
    let w = u ^ 1 << p;
    let across = others(p);
    let deep = across.map(|axis| -seen[face(w, axis)]);
    // How far inside of the faces in front the corner is.
    let mut inside = Real::new(FAR);
    for axis in across {
        let along = 3 - p - axis;
        for side in [0, 1] {
            let a = u & !(1 << axis) | side << axis;
            let run = frame.edge(a, along).unit();
            let is_around = (a >> along & 1 == 0) == (side == usize::from(along != (p + 1) % 3));
            let is_left = is_around == (f % 2 == 1);
            let normal = if is_left { run.left() } else { -run.left() };
            let wide = frame.wide(Edge { v: a, axis: along }, Kind::Front)[usize::from(!is_left)];
            let blocks = ((seen[2 * axis + side] - THIN) * (1.0 / THIN)).ramp();
            inside = inside.min(normal.dot(at[w] - at[a]) - wide + (Real::new(1.0) - blocks) * FAR);
        }
    }
    let half = frame.widest(w, Kind::Back);
    let (least, most) = (deep[0].min(deep[1]), deep[0].max(deep[1]));
    let spare = |edge: Edge| frame.tall(edge, Kind::Back).min(frame.tall(edge.back(), Kind::Back)) - frame.pen(FLAT);
    let grown = ((least - SUNK).max(inside - half - BESIDE).min(seen[f] - OPEN).min(most - SUNK).min(least + 0.6 * THIN) * GROW).min(spare(Edge { v: w, axis: p }) * GROW);
    (grown + ROOM).grows(|| Some(()))?;
    let glide = |deep: Real| (deep * (1.0 / SUNK)).soft();
    let along_trunk = Spot::ZERO.go(frame.edge(w, p).unit(), glide(deep[0]) * glide(deep[1]));
    let out = [0, 1].into_iter().fold(along_trunk, |out, n| out.go(frame.edge(w, across[n]).unit(), glide(deep[n]) - 1.0)).unit();
    // The corner goes along with the channels that step aside, but it stays between their walls and in the box.
    let beyond = |axis: usize| {
        let edge = Edge { v: w, axis };
        let [wide_left, wide_right] = frame.wide(edge, Kind::Back);
        (frame.edge(w, axis).unit().left(), (wide_left.min(0.0) - wide_right.min(0.0)) * (spare(edge) * (GROW / ROOM) + 1.0).ramp())
    };
    let moved = across.map(|axis| {
        let (normal, far) = beyond(axis);
        let steep = normal.dot(out);
        (far * steep).over(steep * steep, 0.09) * (steep.abs() * 4.0 - 1.0).ramp()
    });
    let (normal, far) = beyond(p);
    let follows = (glide(deep[0]) * glide(deep[1]) * 4.0 - 3.0).ramp();
    let joint = at[w].go(normal, far * follows);
    let joint = joint.go(out, (moved[0].max(moved[1]).max(0.0) + moved[0].min(moved[1]).min(0.0)).min(exit(rims, joint, out, false) * 0.5));
    let wide = |edge: Edge| {
        let off = frame.edge(edge.v, edge.axis).unit().left().dot(joint - at[w]);
        let [left, right] = frame.wide(edge, Kind::Back);
        [left - off, right + off]
    };
    let [reach, far] = [false, true].map(|is_box| exit(rims, joint, out, is_box));
    // How far the corner is from an edge in front, besides what the channel along the edge behind that runs beside that one needs there.
    let clear = |stem: &Stem| {
        let edge = Edge { v: w, axis: stem.edge.axis };
        let [left, right] = wide(edge);
        let is_left = (frame.edge(w, edge.axis).unit().cross(stem.from - joint) * (1.0 / WIDE) + 0.5).ramp();
        (stem.away(joint) - right.mix(left, is_left) - stem.tall(joint) * CROWD).min(spare(edge))
    };
    // Beside a channel in front there has to be less room than where it is in the way.
    let front = |along: Spot, stem: &Stem| half + stem.tallest().mix(BESIDE, (-stem.run.cross(along).abs() * 3.0 + 1.5).ramp());
    // How far a channel along an axis can go before the first edge in front, and which edge that is.
    let blocked = |axis: usize, from: Spot, along: Spot, long: Real| {
        let nothing = (Real::new(2.0 * FAR), Cap { edge: Edge { v: 0, axis: 0 }, sure: Real::ZERO });
        let stops = fronts.iter().map(|stem| {
            let is_beside = stem.edge.axis == axis;
            let free = |needs: Real, steep: f64| free(long, 24, Real::new(4.0 * FAR), |far| (stem.away(from.go(along, far)) - needs) * steep);
            let far = if is_beside && axis != p {
                free(stem.away(joint) - clear(stem), STEEP)
            } else if is_beside || axis != p {
                free(front(along, stem), 1.0)
            } else {
                let far = free(front(along, stem), 1.0);
                // It comes to the corner on this side of the edge, and there its branch goes on beside it.
                let [here, there] = [joint, from].map(|at| stem.run.cross(at - stem.from));
                let is_same = (here.min(there).max((-here).min(-there)) * (1.0 / WIDE)).ramp();
                far.max(long + (clear(stem) * GROW).min(AWAY) - (Real::new(1.0) - is_same) * (2.0 * FAR))
            };
            (far, Cap { edge: stem.edge, sure: stem.sure })
        });
        let (far, cap, ahead) = Real::first(std::iter::once(nothing).chain(stops));
        (far, Cap { sure: cap.sure * (ahead * (1.0 / 12.0)).ramp(), ..cap })
    };
    let capped = |(long, cap): (Real, Cap), rest: Real| Cap { sure: cap.sure * ((rest - long) * (1.0 / 12.0)).ramp() * (long * (1.0 / 12.0)).ramp(), ..cap };
    let trunk_blocked = blocked(p, joint.go(out, reach), -out, reach.max(0.0));
    let trunk = grown.min(trunk_blocked.0);
    let rooted = |f: usize| Real::new(1.0) - (seen[f] * (1.0 / (0.6 * THIN))).soft();
    // One if this end of an edge is nearer to being hidden than the other one.
    let hides = |v: usize, axis: usize| ((seen[face(v, axis)] - seen[face(v ^ 1 << axis, axis)]) * (1.0 / SHIFT) + 0.5).ramp();
    let branches = [0, 1].map(|n| {
        let axis = across[n];
        let edge = frame.edge(w, axis);
        let (along, long) = (edge.unit(), edge.norm());
        // It is closed at the end that is nearer to being hidden, and that changes while they are equally near.
        // Where the other two edges run nearly straight on and are not closed too, it leaves place for the strokes that go on past it,
        // and does not begin on their other side. For each end this is where it begins, and where it ends when it comes from the other one.
        let ends = [w, w ^ 1 << axis].map(|v| {
            let others = others(axis);
            let straight = (-frame.edge(v, others[0]).unit().dot(frame.edge(v, others[1]).unit()) * 5.0 - 3.75).ramp();
            let alone = others.into_iter().fold(straight, |alone, next| alone.min(-rooted(2 * next).min(rooted(2 * next + 1)) * hides(v, next) + 1.0));
            let close = frame.hub(v, Kind::Back) - PLUG / 2.0;
            let far = frame.passed(v, axis) + PASSED;
            [close.mix(-PLUG, alone), close.mix(far - PLUG, alone)]
        });
        let share = hides(w ^ 1 << axis, axis);
        let [near, far] = [0, 1].map(|side| ends[0][side].mix(ends[1][side], share));
        let on_the_way = (share.min(-share + 1.0) * 4.0).ramp();
        let half_way = ends[0][0].mix(long - ends[1][1], share) + (far - near) * on_the_way * 0.5;
        let cut = Real::new(-PLUG).mix((long + PLUG).mix(half_way, rooted(face(w ^ 1 << axis, axis))), rooted(face(w, axis)));
        let sound = deep[1 - n].min(-seen[face(w, p)]);
        let closed = (cut - PLUG / 2.0).min(exit(rims, at[w], along, false) - PLUG) - (joint - at[w]).dot(along);
        let rest = closed.min((sound - DEEP) * GROW).min(spare(Edge { v: w, axis }) * GROW).min((trunk - reach) * STEEP);
        let blocked = blocked(axis, joint, along, long);
        let way = Way { edge: Edge { v: w, axis }, along: Real::new(1.0), rank: Real::new(RANK[axis]), wide: wide(Edge { v: w, axis }), cap: Some(capped(blocked, rest)) };
        Branch { along, long: rest.min(blocked.0), closed: closed.min(blocked.0), slant: [Real::ZERO; 2], way }
    });
    let cap = capped(trunk_blocked, grown.min(reach + 12.0));
    let alone = (branches[0].long.max(branches[1].long) * (-1.0 / 12.0)).ramp();
    let along = glide(deep[0]) * glide(deep[1]);
    let way = Way { edge: Edge { v: u, axis: p }, along, rank: Real::new(1.0).mix(RANK[p], along), wide: wide(Edge { v: u, axis: p }).map(|wide| Real::new(NARROW).mix(wide, follows)), cap: Some(Cap { sure: cap.sure * alone, ..cap }) };
    let tree = Tree { kind: Kind::Back, joint, out, reach, short: reach - trunk, half: Real::ZERO, sure: Real::ZERO, slid: Real::ZERO, trunk: way, slant: [Real::ZERO; 2], branches };
    let long = tree.long(far);
    tree.grow(long)
}

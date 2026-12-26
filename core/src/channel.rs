//! The channels that are cut into the box from outside, along its edges.
use crate::frame::{Edge, Frame, Rim, begins, face, late, others};
use crate::real::{Real, Spot, Wall};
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
    pub trunk: Way,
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

/// The edge in front that stops a channel behind it.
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
    /// A channel is as wide as it is long until it has its full width. The box ends `far` from the joint on the way out.
    fn grow(self, far: Real) -> Option<Tree> {
        let Tree { reach, short, branches, .. } = self;
        let deep = ((reach - 12.0) * (1.0 / 12.0)).ramp();
        let trunk = deep * (far - short).min(far) - (Real::new(1.0) - deep) * ROOM;
        let long = trunk.max(trunk.max(0.0) + branches[0].long.max(branches[1].long));
        (long + ROOM).grows(|| Some(self.grown(long)))
    }

    /// The same tree when it is so long, with everything it needs to know about its branches.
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
        Tree { trunk, half: (long * 0.5).clamp(0.0, WIDE), sure: (long * (1.0 / ROOM) + 1.0).ramp(), short, branches, ..self }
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

/// How far it is from a place to the outside in some direction, if that begins `inside` of the silhouette.
pub fn exit(rims: &[Rim], p: Spot, along: Spot, inside: f64) -> Real {
    // A side that runs along with it is never reached, and before that it is so far away that another one is nearer.
    let far = |rim: &Rim| {
        let fall = -rim.normal.dot(along);
        (rim.normal.dot(p - rim.from) - inside).over(fall, PARALLEL) + (-fall * (1.0 / PARALLEL) + 1.0).max(0.0) * NEVER
    };
    rims.iter().map(far).fold(Real::new(NEVER), Real::min)
}

/// The side of the silhouette on which a place lies.
pub fn side_at(rims: &[Rim], place: Spot) -> usize {
    // Several sides may lie on one line, and then the place is only within one of them.
    let within = |rim: &Rim| (place - rim.from).dot(rim.run).min((rim.to - place).dot(rim.run)) - rim.normal.dot(place - rim.from).abs() * 2.0;
    (1..rims.len()).fold(0, |best, n| if (within(&rims[n]) - within(&rims[best])).passes(Wall::ExitSide) { n } else { best })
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

/// The channels along the edges in front that meet at a corner.
///
/// At the corner nearest to the eye they open to the outside along the edge that nothing behind the box crosses.
/// At the other corners there is one channel, and it opens right there.
pub fn front_tree(frame: &Frame, rims: &[Rim], v: usize) -> Option<Tree> {
    let seen: [Real; 3] = std::array::from_fn(|axis| frame.seen[face(v, axis)]);
    let is_near = frame.is_near(v);
    let hidden: Vec<usize> = (0..3).filter(|&axis| !frame.shows[face(v, axis)]).collect();
    let trunk = match hidden[..] {
        [] => frame.trunk(v),
        [axis] => axis,
        _ => return None,
    };
    let grown: [Real; 3] = std::array::from_fn(|axis| frame.grown(v, axis));
    let most = grown.into_iter().fold(Real::new(-FAR), Real::max);
    let runs: [Spot; 3] = std::array::from_fn(|axis| frame.edge(v, axis).unit());
    // It has turned to its edge before anything makes room for it there.
    let slid = |seen: Real| ((seen - THIN) * (1.0 / (SLID - ROOM / GROW))).soft();
    let along_trunk = Spot::ZERO.go(runs[trunk], seen.into_iter().fold(Real::new(1.0), |all, seen| all * slid(seen)));
    let out = (0..3).fold(along_trunk, |out, axis| out.go(runs[axis], slid(seen[axis]) - 1.0)).unit();
    let [reach, far] = [0.0, HAIR].map(|inside| exit(rims, frame.at[v], out, inside));
    let hub = frame.hub(v, Kind::Front);
    let way = |axis: usize, rank: Real| Way { edge: Edge { v, axis }, along: Real::new(1.0), rank, wide: frame.wide(Edge { v, axis }, Kind::Front), cap: None };
    let branch = |axis: usize, most: Real| {
        let (closed, slant) = frame.closed(v, axis);
        let closed = closed - PLUG / 2.0;
        let long = closed.min(grown[axis]).min((most - far) * STEEP);
        let slant = slant.map(|slant| slant.min((grown[axis] - long).max(0.0)));
        Branch { along: runs[axis], long, closed, slant, way: way(axis, Real::new(RANK[axis])) }
    };
    let arms = others(trunk);
    let (most, shut, branches) = if is_near {
        let closed = arms.map(|axis| frame.closed(v, axis).0);
        // While all channels are closed next to the corner, any of them could be the trunk,
        // so then it is no longer than it would be as a branch, and makes room for itself no earlier.
        let shut = Real::new(1.0) - ((closed[0].max(closed[1]) - (hub - PLUG / 2.0)) * (1.0 / (3.0 * HUB))).ramp();
        let most = most.min(far + AWAY).mix(grown[trunk].min(grown[trunk] * STEEP).max(-ROOM).min(far + AWAY), shut);
        (most, shut, arms.map(|axis| branch(axis, most)))
    } else {
        let alone = branch(trunk, most);
        (most, Real::ZERO, [alone, Branch { along: runs[arms[0]], long: Real::new(-FAR), ..alone }])
    };
    let short = (far - most).max(shut * hub);
    // The same from both ends of an edge.
    let along = (0..3).fold(Real::new(1.0), |all, axis| all * slid(frame.seen[2 * axis].max(frame.seen[2 * axis + 1])));
    let own = way(trunk, Real::new(1.0).mix(RANK[trunk], along));
    let inward = Way { along, wide: own.wide.map(|wide| Real::new(NARROW).mix(wide, (along * 4.0 - 3.0).ramp())), ..own };
    let trunk = if is_near { Way { edge: inward.edge.back(), wide: [inward.wide[1], inward.wide[0]], ..inward } } else { inward };
    Tree { kind: Kind::Front, joint: frame.at[v], out, reach, short, half: Real::ZERO, sure: Real::ZERO, trunk, branches }.grow(far)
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
    let grown = (least - SUNK).max(inside - half - BESIDE).min(seen[f] - OPEN).min(most - SUNK).min(least + 0.6 * THIN) * GROW;
    (grown + ROOM).grows(|| Some(()))?;
    let glide = |deep: Real| (deep * (1.0 / SUNK)).soft();
    let along_trunk = Spot::ZERO.go(frame.edge(w, p).unit(), glide(deep[0]) * glide(deep[1]));
    let out = [0, 1].into_iter().fold(along_trunk, |out, n| out.go(frame.edge(w, across[n]).unit(), glide(deep[n]) - 1.0)).unit();
    let [reach, far] = [0.0, HAIR].map(|inside| exit(rims, at[w], out, inside));
    // Beside a channel in front there has to be less room than where it is in the way.
    let front = |along: Spot, stem: &Stem| half + Real::new(TALL[Kind::Front as usize] + OVER).mix(BESIDE, (-stem.run.cross(along).abs() * 3.0 + 1.5).ramp());
    // How far a channel can go before the first edge in front, and which edge that is.
    let blocked = |from: Spot, along: Spot, long: Real| {
        let nothing = (Real::new(2.0 * FAR), Cap { edge: Edge { v: 0, axis: 0 }, sure: Real::ZERO });
        let stops = fronts.iter().map(|stem| {
            let far = free(long, 24, Real::new(4.0 * FAR), |far| stem.away(from.go(along, far)) - front(along, stem));
            (far, Cap { edge: stem.edge, sure: stem.sure })
        });
        let (far, cap, ahead) = Real::first(std::iter::once(nothing).chain(stops));
        (far, Cap { sure: cap.sure * (ahead * (1.0 / 12.0)).ramp(), ..cap })
    };
    let capped = |(long, cap): (Real, Cap), rest: Real| Cap { sure: cap.sure * ((rest - long) * (1.0 / 12.0)).ramp() * (long * (1.0 / 12.0)).ramp(), ..cap };
    let trunk_blocked = blocked(at[w].go(out, reach), -out, reach.max(0.0));
    let trunk = grown.min(trunk_blocked.0);
    let rooted = |f: usize| Real::new(1.0) - (seen[f] * (1.0 / (0.6 * THIN))).soft();
    let branches = [0, 1].map(|n| {
        let axis = across[n];
        let edge = frame.edge(w, axis);
        let (along, long) = (edge.unit(), edge.norm());
        let near = frame.hub(w | 1 << axis, Kind::Back) - PLUG / 2.0;
        let half_way = if w >> axis & 1 == 0 { long - near } else { near };
        let cut = Real::new(-PLUG).mix((long + PLUG).mix(half_way, rooted(face(w ^ 1 << axis, axis))), rooted(face(w, axis)));
        let sound = deep[1 - n].min(-seen[face(w, p)]);
        let closed = (cut - PLUG / 2.0).min(exit(rims, at[w], along, 0.0) - PLUG);
        let rest = closed.min((sound - SUNK) * GROW).min((trunk - reach) * STEEP);
        let blocked = blocked(at[w], along, long);
        let way = Way { edge: Edge { v: w, axis }, along: Real::new(1.0), rank: Real::new(RANK[axis]), wide: frame.wide(Edge { v: w, axis }, Kind::Back), cap: Some(capped(blocked, rest)) };
        Branch { along, long: rest.min(blocked.0), closed: closed.min(blocked.0), slant: [Real::ZERO; 2], way }
    });
    let cap = capped(trunk_blocked, grown.min(reach + 12.0));
    let alone = (branches[0].long.max(branches[1].long) * (-1.0 / 12.0)).ramp();
    let along = glide(deep[0]) * glide(deep[1]);
    let way = Way { edge: Edge { v: u, axis: p }, along, rank: Real::new(1.0).mix(RANK[p], along), wide: frame.wide(Edge { v: u, axis: p }, Kind::Back).map(|wide| Real::new(NARROW).mix(wide, (along * 4.0 - 3.0).ramp())), cap: Some(Cap { sure: cap.sure * alone, ..cap }) };
    Tree { kind: Kind::Back, joint: at[w], out, reach, short: reach - trunk, half: Real::ZERO, sure: Real::ZERO, trunk: way, branches }.grow(far)
}

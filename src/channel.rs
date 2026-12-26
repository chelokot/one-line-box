//! The channels that are cut into the box from outside, along its edges.
use crate::frame::{Edge, Frame, Rim, face, others};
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
        let side = (high * (0.5 / WIDE) + 0.5).ramp();
        let sway = |row: &Row, high: Real| row.sway((high - self.half).max(0.0).min(tall));
        let along = from.dot(self.run) - sway(&self.rows[0], high) + sway(&self.rows[1], -high);
        let end = self.long + self.slant[1].mix(self.slant[0], side);
        let outside = |begin: Real, half: Real| {
            let (beyond, aside) = ((begin - along).max(along - end), high.abs() - half);
            Spot { x: beyond.max(0.0), y: aside.max(0.0) }.norm() + beyond.max(aside).min(0.0)
        };
        outside(Real::ZERO, self.half).min(outside(self.begin[1].mix(self.begin[0], side), self.half + tall))
    }

    /// How far a place is from the channel, and farther while it is not there yet.
    pub fn away(&self, p: Spot) -> Real {
        self.beside(p, Real::ZERO) + (Real::new(1.0) - self.sure) * AWAY
    }

    /// One if this channel goes on along the line through a place in some direction.
    pub fn goes_on(&self, p: Spot, run: Spot) -> Real {
        let bend = (self.run.cross(run).abs() * 16.0).ramp();
        let aside = ((self.run.cross(p - self.from).abs() - self.half).abs() * 0.5).ramp();
        (Real::new(1.0) - bend) * (Real::new(1.0) - aside)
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
    pub branches: [Branch; 2],
}

/// The edge that a channel follows on its way in, and what happens at the end of the channel.
#[derive(Clone, Copy)]
pub struct Way {
    pub edge: Edge,
    /// One if it really runs along this edge, and less if it only turns to it.
    pub along: Real,
    pub rank: Real,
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
        if !(long + ROOM).passes(Wall::Grown) {
            return None;
        }
        // On its way in from the outside it is never more than twice as long as it has grown.
        let short = short.max(reach - long.max(0.0) * 2.0).max(0.0).min(reach.max(0.0));
        let left = long * 2.0 - (reach - short);
        let branches = branches.map(|branch| {
            let long = (branch.long - short).min(left);
            Branch { long, closed: branch.closed - short, slant: branch.slant.map(|slant| slant.max(long.max(0.0) * -0.5)), ..branch }
        });
        // Where a branch goes straight on, the trunk is a piece of it.
        let rank = branches.iter().fold(self.trunk.rank, |rank, branch| {
            rank.max(self.trunk.rank.mix(branch.way.rank, branch.straight(self.out) * (branch.long * (1.0 / EASE)).ramp()))
        });
        let trunk = Way { rank, ..self.trunk };
        Some(Tree { trunk, half: (long * 0.5).clamp(0.0, WIDE), sure: (long * (1.0 / ROOM) + 1.0).ramp(), short, branches, ..self })
    }

    /// Where the trunk ends.
    pub fn tip(&self) -> Spot {
        self.joint.go(self.out, self.short.min(self.reach))
    }

    pub fn stems(&self, frame: &Frame) -> [Stem; 3] {
        // The trunk goes on outside, because its two walls may leave the box through different sides.
        let root = self.joint.go(self.out, self.reach + PAST);
        // Where a branch goes straight on, the trunk goes into it, so that nothing can tell where one ends and the other begins.
        let into = |branch: &Branch| branch.long.max(0.0).min(PAST) * branch.straight(self.out);
        let long = (self.reach - self.short).max(0.0) + into(&self.branches[0]).max(into(&self.branches[1])) + PAST;
        let trunk = Stem { from: root, run: -self.out, long, ..self.stem(frame, root, -self.out, self.trunk) };
        let branch = |Branch { along, long, closed, slant, way }: Branch, other: Branch| {
            let sure = (long * (1.0 / ROOM) + 1.0).ramp().min((closed * (1.0 / PLUG) + 1.0).ramp()).min(self.sure);
            let has_other = (other.long * (1.0 / (3.0 * EASE))).ramp();
            // It begins a bit before the end of the trunk, where the outer corner of the bend is, unless the other branch is there.
            let before = self.half * self.out.cross(along).abs().over(-self.out.dot(along) + 1.0, 0.8) * (Real::new(1.0) - has_other);
            // On the inner side of a bend no stroke stands before the corner.
            let corner = |next: Spot, side: f64| {
                let steep = (along.cross(next) * side).max(0.0);
                (self.half * (along.dot(next) + 1.0) * steep).over(steep * steep + 0.04, 0.04)
            };
            let begin = [1.0, -1.0].map(|side| corner(self.out, side).max(corner(other.along, side) * has_other));
            Stem { long: long.max(0.0) + before, slant, begin, sure, ..self.stem(frame, self.tip().go(along, -before), along, way) }
        };
        let [one, two] = self.branches;
        [trunk, branch(one, two), branch(two, one)]
    }

    /// A channel of this tree without length.
    pub fn stem(&self, frame: &Frame, from: Spot, run: Spot, way: Way) -> Stem {
        let rows = [(run, way.edge), (-run, way.edge.back())].map(|(run, edge)| Row::new(frame, from.go(run.left(), self.half), run, self.kind, edge, way.along));
        Stem { from, run, long: Real::ZERO, slant: [Real::ZERO; 2], begin: [Real::ZERO; 2], half: self.half, sure: self.sure, kind: self.kind, rank: way.rank, edge: way.edge, rows }
    }
}

/// How far it is from a place to the outside in some direction, if that begins `inside` of the silhouette.
pub fn exit(rims: &[Rim], p: Spot, along: Spot, inside: f64) -> Real {
    let mut far = Real::new(1e9);
    for rim in rims {
        let fall = -rim.normal.dot(along);
        if fall.passes(Wall::Exit) {
            far = far.min((rim.normal.dot(p - rim.from) - inside).over(fall, 1e-9));
        }
    }
    far
}

/// The side of the silhouette on which a place lies.
pub fn side_at(rims: &[Rim], place: Spot) -> usize {
    // Several sides may lie on one line, and then the place is only within one of them.
    let within = |rim: &Rim| (place - rim.from).dot(rim.run).min((rim.to - place).dot(rim.run)) - rim.normal.dot(place - rim.from).abs() * 2.0;
    (1..rims.len()).fold(0, |best, n| if (within(&rims[n]) - within(&rims[best])).passes(Wall::ExitSide) { n } else { best })
}

/// How far one can go from zero while there is room, and less where the room gets scarce before.
pub fn free(long: Real, parts: usize, room: impl Fn(Real) -> Real) -> Real {
    let step = long * (1.0 / parts as f64);
    let mut before = room(Real::ZERO).max(0.0);
    let mut least = before * STEEP;
    for n in 1..=parts {
        let now = room(step * n as f64);
        // Between two places with and without room it ends where the straight line between them says.
        let share = before.over(before + (-now).max(0.0), 1e-9);
        least = least.min(step * (share + (n - 1) as f64) + now.max(0.0) * STEEP);
        before = now.max(0.0);
    }
    least
}

/// All edges in front, each as a channel over its full length.
pub fn fronts(frame: &Frame) -> Vec<Stem> {
    let edges = (0..3).flat_map(|axis| (0..8).filter(move |v| v >> axis & 1 == 0).map(move |v| (v, axis)));
    let stem = |(v, axis): (usize, usize)| {
        let sure = (frame.grown(v, axis) * 0.01 + 1.0).ramp();
        sure.passes(Wall::Grown).then(|| {
            let (from, way) = (frame.at[v], frame.edge(v, axis));
            let (run, edge) = (way.unit(), Edge { v, axis });
            let rows = [(run, edge), (-run, edge.back())].map(|(run, edge)| Row::new(frame, from.go(run.left(), WIDE), run, Kind::Front, edge, Real::new(1.0)));
            Stem { from, run, long: way.norm(), slant: [Real::ZERO; 2], begin: [Real::ZERO; 2], half: Real::new(WIDE), sure, kind: Kind::Front, rank: Real::new(RANK[axis]), edge, rows }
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
    let way = |axis: usize, rank: Real| Way { edge: Edge { v, axis }, along: Real::new(1.0), rank, cap: None };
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
        let shut = Real::new(1.0) - ((closed[0].max(closed[1]) - (HUB - PLUG / 2.0)) * (1.0 / (3.0 * HUB))).ramp();
        let most = most.min(far + AWAY).mix(grown[trunk].min(grown[trunk] * STEEP).max(-ROOM).min(far + AWAY), shut);
        (most, shut, arms.map(|axis| branch(axis, most)))
    } else {
        let alone = branch(trunk, most);
        (most, Real::ZERO, [alone, Branch { along: runs[arms[0]], long: Real::new(-FAR), ..alone }])
    };
    let short = (far - most).max(shut * HUB);
    // The same from both ends of an edge.
    let along = (0..3).fold(Real::new(1.0), |all, axis| all * slid(frame.seen[2 * axis].max(frame.seen[2 * axis + 1])));
    let inward = Way { along, ..way(trunk, Real::new(1.0).mix(RANK[trunk], along)) };
    let trunk = if is_near { Way { edge: inward.edge.back(), ..inward } } else { inward };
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
            let normal = if is_around == (f % 2 == 1) { run.left() } else { -run.left() };
            let blocks = ((seen[2 * axis + side] - THIN) * (1.0 / THIN)).ramp();
            inside = inside.min(normal.dot(at[w] - at[a]) + (Real::new(1.0) - blocks) * FAR);
        }
    }
    let band = 2.0 * WIDE + TALL[Kind::Front as usize] + OVER;
    let (least, most) = (deep[0].min(deep[1]), deep[0].max(deep[1]));
    let grown = (least - SUNK).max(inside - band).min(seen[f] - OPEN).min(most - SUNK).min(least + 0.6 * THIN) * GROW;
    if !(grown + ROOM).passes(Wall::Grown) {
        return None;
    }
    let glide = |deep: Real| (deep * (1.0 / SUNK)).soft();
    let along_trunk = Spot::ZERO.go(frame.edge(w, p).unit(), glide(deep[0]) * glide(deep[1]));
    let out = [0, 1].into_iter().fold(along_trunk, |out, n| out.go(frame.edge(w, across[n]).unit(), glide(deep[n]) - 1.0)).unit();
    let [reach, far] = [0.0, HAIR].map(|inside| exit(rims, at[w], out, inside));
    let front = TALL[Kind::Front as usize] + OVER + WIDE;
    // How far a channel can go before the first edge in front, and which edge that is.
    let blocked = |from: Spot, along: Spot, long: Real| {
        let nothing = (Real::new(2.0 * FAR), Cap { edge: Edge { v: 0, axis: 0 }, sure: Real::ZERO });
        fronts.iter().fold(nothing, |(least, cap), stem| {
            let far = free(long, 24, |far| stem.away(from.go(along, far)) - front);
            let lead = ((far - least).abs() * (1.0 / 12.0)).ramp();
            if (least - far).passes(Wall::Blocker) { (far, Cap { edge: stem.edge, sure: stem.sure * lead }) } else { (least, Cap { sure: cap.sure.min(lead), ..cap }) }
        })
    };
    let capped = |(long, cap): (Real, Cap), rest: Real| Cap { sure: cap.sure * ((rest - long) * (1.0 / 12.0)).ramp() * (long * (1.0 / 12.0)).ramp(), ..cap };
    let trunk_blocked = blocked(at[w].go(out, reach), -out, reach.max(0.0));
    let trunk = grown.min(trunk_blocked.0);
    let rooted = |f: usize| Real::new(1.0) - (seen[f] * (1.0 / (0.6 * THIN))).soft();
    let branches = [0, 1].map(|n| {
        let axis = across[n];
        let edge = frame.edge(w, axis);
        let (along, long) = (edge.unit(), edge.norm());
        let near = Real::new(HUB - PLUG / 2.0);
        let half_way = if w >> axis & 1 == 0 { long - near } else { near };
        let cut = Real::new(-PLUG).mix((long + PLUG).mix(half_way, rooted(face(w ^ 1 << axis, axis))), rooted(face(w, axis)));
        let sound = deep[1 - n].min(-seen[face(w, p)]);
        let closed = (cut - PLUG / 2.0).min(exit(rims, at[w], along, 0.0) - PLUG);
        let rest = closed.min((sound - SUNK) * GROW).min((trunk - reach) * STEEP);
        let blocked = blocked(at[w], along, long);
        let way = Way { edge: Edge { v: w, axis }, along: Real::new(1.0), rank: Real::new(RANK[axis]), cap: Some(capped(blocked, rest)) };
        Branch { along, long: rest.min(blocked.0), closed: closed.min(blocked.0), slant: [Real::ZERO; 2], way }
    });
    let cap = capped(trunk_blocked, grown.min(reach + 12.0));
    let alone = (branches[0].long.max(branches[1].long) * (-1.0 / 12.0)).ramp();
    let along = glide(deep[0]) * glide(deep[1]);
    let way = Way { edge: Edge { v: u, axis: p }, along, rank: Real::new(1.0).mix(RANK[p], along), cap: Some(Cap { sure: cap.sure * alone, ..cap }) };
    Tree { kind: Kind::Back, joint: at[w], out, reach, short: reach - trunk, half: Real::ZERO, sure: Real::ZERO, trunk: way, branches }.grow(far)
}

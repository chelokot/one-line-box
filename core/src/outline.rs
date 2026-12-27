//! The line itself: once around the silhouette, and in and out of every channel on the way.
use crate::apart::{Step, Stroke, apart};
use crate::channel::{Branch, Cap, Stem, Tree, Way, back_tree, exit, free, front_tree, fronts};
use crate::fold::unfolded;
use crate::frame::{Bar, Edge, Frame, Rim, View, begins, face, late};
use crate::hand::{Dot, drawn};
use crate::real::{Real, Spot, Weighted};
use crate::round::rounded;
use crate::row::{Kind, Row};
use crate::solid;
use crate::style::*;
use crate::untie::clear;

/// One closed line that shows the box as the eye sees it. The middle of the page is at zero.
pub fn outline(view: &View) -> Vec<Dot> {
    finished(sharp(view))
}

/// The same for the shape with this number, in the middle of the page. The box is number zero, and it is drawn with everything that is behind it.
pub fn shape(shape: usize, view: &View) -> Vec<Dot> {
    if shape == 0 {
        return outline(view);
    }
    let (way, bars, [x, y]) = solid::way(shape, view);
    finished(laid((way, bars), view).into_iter().map(|[over, down, wide]| [over - x * view.zoom, down - y * view.zoom, wide]).collect())
}

fn finished(sharp: Vec<Dot>) -> Vec<Dot> {
    clear(drawn(&rounded(&unfolded(sharp), ROUND)))
}

/// The same line before its folds are pulled in and its corners are made round.
pub fn sharp(view: &View) -> Vec<Dot> {
    laid(way(view), view)
}

/// All strokes on their way, as long as there is place for them.
fn laid((way, bars): (Vec<Step>, Vec<Bar>), view: &View) -> Vec<Dot> {
    let bars: Vec<Bar> = bars.into_iter().map(|bar| bar.zoomed(view.zoom)).collect();
    apart(way.into_iter().map(|step| step.zoomed(view.zoom)).collect(), &bars)
}

/// The way around the silhouette and through all channels, with a stroke wherever there is room for one.
pub fn way(view: &View) -> (Vec<Step>, Vec<Bar>) {
    let frame = Frame::new(view);
    let rims = frame.silhouette();
    let mut trees: Vec<Tree> = (0..24).filter_map(|n| front_tree(&frame, &rims, n / 3, n % 3)).collect();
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
    (pencil.line, pencil.bars)
}

/// A straight piece of the way, with the box on its left.
struct Side {
    from: Spot,
    to: Spot,
    /// How surely it ends there, at `from` and at `to`. The way may also go straight on, and then nobody should see where.
    ends: [Real; 2],
    /// What strokes grow from it.
    grows: Grows,
}

enum Grows {
    Nothing,
    /// The strokes of a side of the silhouette.
    Rim(usize),
    Channel(Kind, Way),
    /// The strokes of rows in front that hang here. No two of them do at once.
    Hems(Vec<usize>),
    /// The strokes of an edge behind, back into the channel in front that ends here and leads along this way for some length.
    Closing(Spot, Real, Cap),
}

/// The end of a channel. Its walls may reach further than the channel, up to the row of strokes in front that stops it.
struct Hem {
    /// Where its walls end.
    walls: [Spot; 2],
    /// Where strokes hang from. The strokes of the row may lean another way than the channel, and then one of its ends goes on
    /// along the row up to where the last of them hangs, and `turns` tells where it leaves its wall for that.
    turns: [Spot; 2],
    from: Spot,
    to: Spot,
    /// Where the feet of these strokes would stand, as places of the row.
    feet: [Real; 2],
    /// How much further the left and the right wall reach.
    more: [Real; 2],
    /// The row, its edge, and how sure it is. Only channels behind the box have one.
    row: Option<(Row, Edge, Real)>,
    /// One if the wall of that row is interrupted here. Only then something hangs, and otherwise all of its strokes stand.
    parted: Real,
}

impl Hem {
    /// The strokes that hang here where the row is interrupted: where, and how long.
    fn between(&self, row: &Row, sure: Real) -> [(Real, Real); SHARED] {
        let long = (sure * 3.0 - 2.0).ramp() * (self.parted * 4.0 - 1.0).ramp() * (row.high() - row.pen(TIP));
        let [end, begin] = self.feet;
        row.shared((end - begin).max(0.0)).map(|(at, is_there)| (begin + at, long * is_there))
    }

    /// Where strokes hang into the row in front, as a piece of its edge.
    fn hangs(&self, frame: &Frame) -> Option<Stem> {
        self.row.as_ref().map(|(row, edge, sure)| {
            let [end, begin] = self.feet;
            Stem {
                from: row.place(begin + row.pitch * 0.2, -row.base),
                run: row.run,
                long: (end - begin - row.pitch * 0.4).max(0.0),
                slant: [Real::ZERO; 2],
                begin: [Real::ZERO; 2],
                half: Real::new(WIDE),
                wide: [row.base, Real::ZERO],
                sure: (*sure * 3.0 - 1.0).ramp() * (self.parted * 8.0 - 1.0).ramp(),
                kind: Kind::Front,
                rank: Real::new(1.0),
                edge: *edge,
                rows: [*row, Row::new(frame, row.place(begin, -row.base), -row.run, Kind::Front, edge.back(), Real::new(1.0), Real::ZERO)],
            }
        })
    }
}

/// The way in and out of a tree of channels, from one place of the silhouette to another.
///
/// Every tree opens at a corner of the silhouette of its own. So nobody has to ask which one comes first on the way around.
struct Mouth {
    corner: usize,
    /// How much of the sides of the silhouette around that corner comes before the mouth, and how much before its end.
    begin: [Real; AROUND],
    end: [Real; AROUND],
    sides: Vec<Side>,
}

/// A mouth lies on the two sides that meet at its corner or on the next ones.
const AROUND: usize = 4;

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
    line: Vec<Step>,
}

impl Pencil {
    /// From mouth to mouth along the silhouette, and through every one of them.
    fn walk(&mut self, mut mouths: Vec<Mouth>) {
        mouths.sort_by_key(|mouth| mouth.corner);
        let count = self.rims.len();
        if mouths.is_empty() {
            (0..count).fold(self.rims[0].from, |at, n| self.rim(at, n, Real::ZERO, Real::new(1.0)));
        }
        for (n, mouth) in mouths.iter().enumerate() {
            mouth.sides.iter().for_each(|side| self.side(side));
            let mut at = mouth.sides[mouth.sides.len() - 1].to;
            let (next, corner) = if n + 1 < mouths.len() { (&mouths[n + 1], mouths[n + 1].corner) } else { (&mouths[0], mouths[0].corner + count) };
            let apart = corner - mouth.corner;
            for step in 0..apart + AROUND {
                let from = if step < AROUND { mouth.end[step] } else { Real::ZERO };
                let to = if step < apart { Real::new(1.0) } else { next.begin[step - apart] };
                at = self.rim(at, (mouth.corner + count - AROUND / 2 + step) % count, from, to);
            }
        }
    }

    /// Goes on from a place along a side of the silhouette, over the part of it that lies between two others.
    fn rim(&mut self, at: Spot, n: usize, from: Real, to: Real) -> Spot {
        let part = (to - from).max(0.0);
        let to = at.go(self.rims[n].to - self.rims[n].from, part);
        // A mouth may be born anywhere on it, so it never tells its strokes where it ends.
        part.grows(|| Some(())).into_iter().for_each(|()| self.side(&Side { from: at, to, ends: [Real::ZERO; 2], grows: Grows::Rim(n) }));
        to
    }

    /// How much of the sides around a corner of the silhouette comes before the place where one leaves the box from `p` to `out`.
    /// This is all of a side that lies on the right of this way, and nothing of one on the left.
    fn before(&self, corner: usize, p: Spot, out: Spot) -> [Real; AROUND] {
        let count = self.rims.len();
        let mut before = [Real::ZERO; AROUND];
        let mut later = Real::ZERO;
        for step in (0..AROUND).rev() {
            let rim = &self.rims[(corner + count - AROUND / 2 + step) % count];
            let [right, left] = [(rim.from, -1.0), (rim.to, 1.0)].map(|(end, side)| (out.cross(end - p) * side).max(0.0));
            // Behind the back it is the other way around, but whatever comes before a side that has begun is complete.
            before[step] = right.over(right + left, 1e-9).max((later * STEEP).ramp());
            later = before[step];
        }
        before
    }

    /// The way around a tree, whose trunk is the stem `trunk` and whose branches are the next two.
    fn around(&mut self, tree: &Tree, trunk: usize) -> Option<Mouth> {
        let Tree { joint, out, half, reach, short, .. } = *tree;
        if !half.is_open() {
            return None;
        }
        // It opens at the end of its trunk. If a thin face lies before that, it leaves the box at the opposite corner of this face.
        let Edge { v, axis } = tree.trunk.edge;
        let opening = [v, v ^ 7 ^ 1 << axis].into_iter().find_map(|v| self.rims.iter().position(|rim| rim.ends[0] == v))?;
        let [one, two] = tree.branches;
        // The trunk is told by the way in, so on the way out its sides change places.
        let [[left_wide, right_wide], wide_one, wide_two] = [tree.trunk, one.way, two.way].map(|way| tree.wide(way));
        let outside = (out, [right_wide, left_wide]);
        let (first_way, second_way) = ((one.along, wide_one), (two.along, wide_two));
        let corner = |(a, one): (Spot, [Real; 2]), (b, two): (Spot, [Real; 2])| {
            let on = |along: Spot, normal: Spot, wide: Real, far: Real| joint.go(normal, wide).go(along, far);
            [on(a, -a.left(), one[1], begins(a, b, 1, one, two)), on(b, b.left(), two[0], begins(b, a, 0, two, one))]
        };
        // Where a branch goes nearly straight on, their walls may meet only beyond its end.
        let shift = |[trunk, branch]: [Spot; 2], along: Spot, far: Real, long: Real| {
            let within = |p: Spot, along: Spot| p.go(along, ((joint - p).dot(along) + long.max(0.0)).min(0.0));
            [within(trunk.go(out, -far), -out), within(branch.go(along, far), along)]
        };
        let enters = |way: (Spot, [Real; 2]), long: Real| shift(corner(outside, way), way.0, late(out, way.0, left_wide - way.1[0], begins(way.0, out, 0, way.1, outside.1)), long);
        let leaves = |way: (Spot, [Real; 2]), long: Real| {
            let [branch, trunk] = corner(way, outside);
            let [trunk, branch] = shift([trunk, branch], way.0, late(out, way.0, right_wide - way.1[1], begins(way.0, out, 1, way.1, outside.1)), long);
            [branch, trunk]
        };
        let (a, b) = ((one.long * (1.0 / 16.0)).soft(), (two.long * (1.0 / 16.0)).soft());
        let blend = |none: Spot, first: [Spot; 2], second: [Spot; 2], both: [Spot; 2]| [0, 1].map(|n| none.mix(first[n], a).mix(second[n].mix(both[n], a), b));
        let left = joint.go(out.left(), -left_wide);
        let right = joint.go(out.left(), right_wide);
        let s = blend(left, enters(first_way, one.long), enters(second_way, two.long), enters(first_way, one.long));
        let e = blend(right, leaves(first_way, one.long), leaves(second_way, two.long), leaves(second_way, two.long));
        // Next to the outside there is no room for a trunk, and the walls of the branches go on to the outside.
        let slid = (one.long.max(two.long) * (1.0 / EASE)).ramp() * ((-reach + 24.0) * (1.0 / 12.0)).ramp().max(tree.slid);
        let opens = |first: &Branch, second: &Branch| {
            // While there is another branch that turns less, this one would lead across it.
            let toward = |way: Spot, branch: &Branch, other: &Branch| {
                let [own, others] = [branch, other].map(|branch| (branch.long * (1.0 / EASE)).soft());
                way.mix(-branch.along, slid * own * Real::new(1.0).mix((out.dot(other.along - branch.along) * 2.0).ramp(), others))
            };
            toward(toward(out, second, first), first, second).unit()
        };
        let (out_s, out_e) = (opens(&one, &two), opens(&two, &one));
        let lip = half.min(self.frame.pen(LIP));
        // The silhouette is cut straight across the channel, a bit wider than the channel.
        let far = |p: Spot, along: Spot| exit(&self.rims, p, along, false);
        let lips = |p: Spot, out: Spot, aside: Spot, wall: Spot| {
            let long = far(p, out).min(far(p.go(aside, lip), out));
            // Where the trunk would end outside already, the wall of the branch only begins where it comes into the box.
            let inside = p.go(wall, (-far(p, -wall)).min(-long * STEEP).max(0.0));
            let moved = inside.go(out, far(inside, out).min(0.0)) - p;
            let lip_at = p.go(out, long.max(0.0)).go(moved, 1.0);
            let beside = lip_at.go(aside, lip);
            (long, moved, lip_at, beside.go(out, far(beside, out)), self.before(opening, beside, out))
        };
        // There is no trunk either on a side where its wall would end outside.
        let [slid_s, slid_e] = [(s[0], out_s), (e[1], out_e)].map(|(p, out)| slid.max((-far(p, out) * 0.25).ramp()));
        let [open_s, open_e] = [s[0].mix(s[1], slid_s), e[1].mix(e[0], slid_e)];
        let wall = |[(one, a), (two, b)]: [(Spot, Real); 2]| (-out).mix(two, b).mix(one, a).unit();
        let (far_s, moved_s, s_out, begin, before) = lips(open_s, out_s, -out_s.left(), wall([(one.along, a), (two.along, b)]));
        let (far_e, moved_e, e_out, end, before_end) = lips(open_e, out_e, out_e.left(), wall([(two.along, b), (one.along, a)]));
        let pull = |p: Spot, far: Real, slant: Real, moved: Spot| p.go(out, (short - slant).min(far).max(0.0)).go(moved, 1.0);
        // The wall of a branch begins on its own line.
        let back = |p: Spot, wall: Spot, along: Spot, share: Real| p.mix(wall.go(along, (p - wall).dot(along)), share);
        let [ends_s, ends_e] = [s.map(|s| pull(s, far_s, tree.slant[0], moved_s).mix(s_out, slid_s)), e.map(|e| pull(e, far_e, tree.slant[1], moved_e).mix(e_out, slid_e))];
        let s = [ends_s[0], back(back(ends_s[1], s[1], two.along, b * (-a + 1.0)), s[1], one.along, a)];
        let e = [back(back(ends_e[0], e[0], one.along, a * (-b + 1.0)), e[0], two.along, b), ends_e[1]];
        let base = tree.tip();
        self.stems[trunk].slant = [(s[0], 0), (e[1], 1)].map(|(p, side)| ((p - self.stems[trunk].from).dot(self.stems[trunk].run) - self.stems[trunk].long).max(tree.slant[side].min(0.0)));
        // Without branches the trunk ends here, and otherwise it does not reach any further.
        let ending = self.hem(tree.kind, s[0], e[1], -out, tree.trunk);
        let (walls, turns) = (ending.walls, ending.turns);
        let (s, e) = (s.map(|p| p.go(ending.from - s[0], 1.0)), e.map(|p| p.go(ending.to - e[1], 1.0)));
        let ending = self.sew(ending, tree, -out, tree.trunk);
        // Between the branches. One of them alone takes all of the way from `s` to `e`.
        let [is_one, is_two] = [one, two].map(|branch| branch.long.max(0.0));
        let m = corner(first_way, second_way).map(|corner| s[1].mix(e[0], is_one.over(is_one + is_two, 1e-9)).mix(corner, (is_one.min(is_two) * (1.0 / 6.0)).soft()));
        let inward = |from: Spot, to: Spot, ends: [Real; 2], way: Way| Side { from, to, ends, grows: Grows::Channel(tree.kind, Way { wide: tree.wide(way), ..way }) };
        let outward = |from: Spot, to: Spot, [begin, end]: [Real; 2], way: Way| inward(from, to, [end, begin], Way { edge: way.edge.back(), wide: [way.wide[1], way.wide[0]], ..way });
        let bare = |from: Spot, to: Spot| Side { from, to, ends: [Real::ZERO; 2], grows: Grows::Nothing };
        let open = (half * (1.0 / WIDE)).ramp();
        let bends = tree.bends(&self.frame);
        let mut sides = vec![bare(begin, s_out), inward(s_out, walls[0], [open, bends], tree.trunk), bare(walls[0], turns[0]), bare(turns[0], s[0]), bare(s[0], s[1])];
        let mut at = s[1];
        // Without branches the way across the end of the trunk is the one from `m` to `e`.
        for (branch, long, stem, from, to, beside) in [(one, is_one, trunk + 1, s[1], m[0], None), (two, is_two, trunk + 2, m[1], e[0], ending)] {
            // A wall does not end before it begins, and the strokes around have to know.
            let least = [from, to].map(|p| ((p - base).dot(branch.along) - long).min(0.0));
            let slant = [0, 1].map(|side| branch.slant[side].max(least[side]));
            // Without a trunk its walls go on to the outside.
            let more = slid * far_s.max(far_e).max(0.0);
            let own = &mut self.stems[stem];
            *own = Stem { from: own.from.go(branch.along, -more), long: own.long + more, begin: own.begin.map(|begin| (begin + more).mix(0.0, slid)), slant, ..*own };
            let ahead = |p: Spot, slant: Real| p.go(branch.along, (long + slant - (p - base).dot(branch.along)).max(0.0).min(long * STEEP));
            let hem = self.hem(tree.kind, ahead(from, slant[0]), ahead(to, slant[1]), branch.along, branch.way);
            let ends = [bends.mix(open, slid), Real::new(1.0)];
            let (left, right) = (inward(from, hem.walls[0], ends, branch.way), outward(hem.walls[1], to, ends, branch.way));
            let (from, to, turns) = (hem.from, hem.to, hem.turns);
            let hems = self.sew(hem, tree, branch.along, branch.way).into_iter().chain(beside).collect();
            // The last closing is that of the trunk while there is no branch.
            let is_branch = (long * (1.0 / EASE)).ramp();
            let (way, far) = ((-out).mix(branch.along, is_branch), (reach - short).mix(long, is_branch));
            let grows = match (tree.kind, branch.way.cap, tree.trunk.cap) {
                (Kind::Front, Some(own), Some(trunk)) => {
                    let (_, edge, sure) = Real::first([(-own.sure * is_branch, own.edge), (-trunk.sure * (-is_branch + 1.0), trunk.edge)]);
                    Grows::Closing(way.unit(), far, Cap { edge, sure })
                }
                _ => Grows::Hems(hems),
            };
            let wall = left.to;
            sides.extend([bare(at, left.from), left, bare(wall, turns[0]), bare(turns[0], from), Side { grows, ..bare(from, to) }, bare(to, turns[1]), bare(turns[1], right.from), right]);
            at = sides[sides.len() - 1].to;
        }
        sides.extend([bare(at, e[1]), bare(e[1], turns[1]), bare(turns[1], walls[1]), outward(walls[1], e_out, [open, bends], tree.trunk), bare(e_out, end)]);
        Some(Mouth { corner: opening, begin: before, end: before_end, sides })
    }

    /// The end of a channel from its left to its right corner. Behind a row of strokes in front, its walls reach up to them.
    fn hem(&self, kind: Kind, from: Spot, to: Spot, along: Spot, way: Way) -> Hem {
        let (Kind::Back, Some(Cap { edge, sure })) = (kind, way.cap) else {
            return Hem { walls: [from, to], turns: [from, to], from, to, feet: [Real::ZERO; 2], more: [Real::ZERO; 2], row: None, parted: Real::ZERO };
        };
        let ends = [edge, edge.back()].map(|edge| self.frame.at[edge.v]);
        // The row on each side of the edge, with how surely the channel ends at it.
        let on = |edge: Edge| {
            let run = (self.frame.at[edge.back().v] - self.frame.at[edge.v]).unit();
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
                free.min(inside).min(row.above(p) - row.tall).min(deep - WIDE - row.pen(LIP))
            };
            // A narrow channel does not reach far.
            let narrow = ((to - from).norm() * (1.0 / NARROW) - 1.0).ramp();
            let sure = (sure * narrow * ((steep - 0.35) * 5.0).ramp()).up_to(|sure| sure * (clear(from).min(clear(to)) * (1.0 / 8.0) + 1.0).ramp());
            (-sure, (row, edge, [from, to].map(reach)))
        };
        // It comes from one side only, and nobody asks for the other one.
        let (_, (row, edge, ends), sure) = Real::first([on(edge), on(edge.back())]);
        let [new_from, new_to] = [(from, ends[0]), (to, ends[1])].map(|(p, end)| p.mix(end, (sure * 1.5).ramp()));
        let more = [(new_from - from).dot(along), (new_to - to).dot(along)];
        let closed = self.frame.closed(edge.v, edge.axis);
        let parted = if closed.behind.is_same(way.edge) { closed.parted } else { Real::ZERO };
        // How much farther the channel goes aside over the height of the row than its strokes do.
        let steep = -along.dot(row.normal);
        let sway = (-along.dot(row.run) * steep).over(steep * steep, 0.09) * row.high();
        // The first of them is not right at the end, so a small difference does not matter.
        let slight = row.pitch * 0.25;
        let most = (new_from - new_to).dot(row.run).max(0.0) + slight;
        let aside = ((sway - row.sway(row.high())) * parted * (sure * 3.0 - 1.0).ramp()).min(most).max(-most);
        let [ahead, back] = [-aside, aside].map(|aside| (aside - slight).max(0.0));
        let (from, to) = (new_from.go(row.run, ahead), new_to.go(row.run, -back));
        let up = |p: Spot| p.go(along, -(sure * 1.5).ramp() * Real::new(row.pen(SLIT)).over(steep, 0.3));
        let feet = [new_from, new_to].map(|p| p.dot(row.run) - row.sway(row.high()) - aside);
        Hem { walls: [new_from, new_to].map(up), turns: [from, to].map(up), from, to, feet, more, row: Some((row, edge, sure)), parted }
    }

    /// Tells all strokes around about the end of a channel. Returns its number if something hangs there.
    fn sew(&mut self, hem: Hem, tree: &Tree, along: Spot, way: Way) -> Option<usize> {
        let Hem { walls: [from, to], more, .. } = hem;
        let sure = hem.row.as_ref()?.2;
        self.hangs.extend(hem.hangs(&self.frame));
        // Where it goes aside, the strokes of its own walls end before that.
        let slits = [0, 1].map(|n| {
            let (run, end) = (hem.turns[n] - hem.walls[n], [hem.from, hem.to][n]);
            let half = (end - hem.turns[n]).norm() * 0.5;
            let mut slit = tree.stem(&self.frame, hem.walls[n].mix(end - run, 0.5), run.unit(), way);
            slit.rows.iter_mut().for_each(|row| row.tall = Real::ZERO);
            Stem { long: run.norm(), wide: [half; 2], sure: tree.sure * (run.norm() * (1.0 / self.frame.pen(SLIT))).ramp(), ..slit }
        });
        self.stems.extend(slits);
        self.hems.push(hem);
        let [left, right] = tree.wide(way);
        let left = left.over(left + right, 1.0);
        let middle = from.mix(to, left).go(along, -more[0].mix(more[1], left) - 1.0);
        let stem = tree.stem(&self.frame, middle, along, way);
        self.stems.push(Stem { long: Real::new(1.0), slant: more, sure: tree.sure * (sure * 30.0).ramp(), ..stem });
        Some(self.hems.len() - 1)
    }

    fn side(&mut self, side: &Side) {
        let run = side.to - side.from;
        self.line.push(Step::Go(side.from));
        match side.grows {
            Grows::Nothing => self.line.extend(self.fillers(side, Real::new(1.0)).map(|(_, step)| step)),
            Grows::Hems(ref hems) => self.hang(side, hems),
            Grows::Closing(along, long, cap) => self.close(side, along, long, cap),
            Grows::Rim(n) => {
                let Rim { ends: [v, _], axis, .. } = self.rims[n];
                self.strokes(side, run.unit(), Kind::Rim, Way { edge: Edge { v, axis }, along: Real::new(1.0), rank: Real::new(1.0), wide: [Real::ZERO; 2], cap: None }, n);
            }
            Grows::Channel(kind, way) => self.strokes(side, run.unit(), kind, way, usize::MAX),
        }
        self.line.push(Step::Go(side.to));
    }

    /// The end of a channel in front where an edge behind passes. It runs along the side of the channel there,
    /// and its strokes are those of the edge behind, so that the row behind goes on through the channel in front.
    fn close(&mut self, side: &Side, along: Spot, long: Real, Cap { edge, sure }: Cap) {
        let wide = (side.to - side.from).cross(along).abs();
        let sure = sure * ((wide - self.frame.pen(PITCH)) * (1.0 / self.frame.pen(WHITE_ASIDE))).ramp();
        // The strokes are on the left of their row and go back into the channel.
        let faces = |edge: Edge| {
            let run = (self.frame.at[edge.back().v] - self.frame.at[edge.v]).unit();
            (run.left().dot(along), (edge, run))
        };
        let (_, (edge, run), _) = Real::first([faces(edge), faces(edge.back())]);
        let begin = self.frame.at[edge.v];
        let base = (side.from.mix(side.to, 0.5) - begin).dot(run.left());
        let row = Row::new(&self.frame, begin.go(run.left(), base), run, Kind::Back, edge, Real::new(1.0), base).inside(along);
        // Where the channel behind does not pass, its two rows begin next to each other, and still end at the outer sides of its bars.
        let tall = row.tall + (self.frame.wide(edge, Kind::Back)[0] - base).max(0.0);
        let [end, begin] = [side.from, side.to].map(|p| row.meets(p, along, Real::ZERO));
        let whole = (end - begin).max(0.0);
        // The rows in front lean, so next to them it goes aside to where there is place between their strokes.
        // Where it goes into the channel, that leaves more place for the strokes.
        let [back, ahead] = TURN.map(|most| most * self.frame.bold);
        let turn = |p: Spot, x: Real| {
            let aside = (p - row.place(x, Real::ZERO)).dot(along) * 0.7;
            ((-aside).max(0.0).min(back) + aside.max(0.0).min(ahead)).min(whole * 0.4)
        };
        let turns = [turn(side.from, end), turn(side.to, begin)];
        let (last, first) = (end - turns[0], begin + turns[1]);
        // While it does not run along the edge behind, that edge tells nothing.
        let is_along = (sure * 1.25).ramp();
        let corner = |from: Spot, to: Spot, turn: Real, x: Real| from.mix(to, turn.over(whole, 1.0) * is_along).mix(row.place(x, Real::ZERO), is_along);
        let bare = Side { from: corner(side.from, side.to, turns[0], last), to: corner(side.to, side.from, turns[1], first), ends: side.ends, grows: Grows::Nothing };
        self.line.push(Step::Go(bare.from));
        let grown = (sure * 5.0 - 4.0).ramp() * (last - first - row.pitch * 0.5).ramp() * (long * 0.5).min(tall);
        // Next to the walls there is as much room as between two of its strokes.
        let strokes = row.shared((whole - row.pitch * 0.5).max(0.0)).map(|(at, is_there)| (begin + row.pitch * 0.25 + at, is_there));
        for n in (0..SHARED).rev() {
            let (x, is_there) = strokes[n];
            // One that has no place next to the one before does not grow.
            let apart = if n == 0 { Real::new(1.0) } else { (x - strokes[n - 1].0 - row.pitch * 0.5 - row.pen(CLOSE)).ramp() };
            let long = grown * is_there * apart;
            self.line.extend(long.grows(|| Some(Step::Stroke(Stroke { row, x, foot: Real::ZERO, hangs: false, back: true, long, most: Real::ZERO }))));
        }
        let bareness = (-sure * 5.0 + 1.0).ramp();
        self.line.extend(self.fillers(&bare, bareness).map(|(_, step)| step));
        self.line.push(Step::Go(bare.to));
    }

    /// The strokes that hang from the end of a channel into the row in front of it, and between them those that only may grow.
    fn hang(&mut self, side: &Side, hems: &[usize]) {
        let run = (side.to - side.from).unit();
        let mut steps: Vec<(Real, Step)> = self.fillers(side, Real::new(1.0)).collect();
        for hem in hems.iter().map(|&n| &self.hems[n]) {
            let Some((row, _, sure)) = &hem.row else { continue };
            steps.extend(hem.between(row, *sure).into_iter().filter_map(|(x, long)| {
                let foot = row.high();
                let at = (row.place(x + row.sway(foot), foot) - side.from).dot(run);
                long.grows(|| Some((at, Step::Stroke(Stroke { row: *row, x, foot, hangs: true, back: true, long, most: (long * QUICK).min(foot) }))))
            }));
        }
        steps.sort_by(|(one, _), (two, _)| one.along(*two));
        self.line.extend(steps.into_iter().map(|(_, step)| step));
    }

    /// Strokes of no length that share a bare side, and how far along the side each of them stands.
    fn fillers(&self, side: &Side, sure: Real) -> impl Iterator<Item = (Real, Step)> + use<> {
        let long = (side.to - side.from).norm();
        let run = (side.to - side.from).unit();
        let row = Row::plain(&self.frame, side.from, run);
        let from = side.from.dot(run);
        row.shared(long).into_iter().filter_map(move |(at, is_there)| {
            let most = ((at.min(long - at) - row.pitch * INSET) * QUICK).min(row.tall) * sure * is_there;
            most.grows(|| Some((at, Step::Stroke(Stroke { row, x: from + at, foot: Real::ZERO, hangs: false, back: false, long: Real::ZERO, most }))))
        })
    }

    fn strokes(&mut self, side: &Side, run: Spot, kind: Kind, way: Way, rim: usize) {
        let row = Row::new(&self.frame, side.from, run, kind, way.edge, way.along, way.wide[0]);
        let axis = side.from.go(row.normal, -way.wide[0]);
        let slack = row.pitch * 0.25 + row.pen(SLIP);
        // Two rows that meet share the place between them, and the one of higher rank keeps nearly all of it.
        // Where they run side by side that is the one that is nearer.
        let taken = |high: Real, other: Real, rank: Real, along: Spot, ahead: f64| {
            let beside = (run.cross(along).abs() * -8.0 + 2.0).ramp();
            let lead = ((way.rank - rank) * 0.6).clamp(-0.9, 0.9).mix(((way.rank - rank) * 0.6 + ahead * 9.0).clamp(-0.9, 0.9), beside);
            let shared = (high * (Real::new(1.0) - lead.max(0.0))).over(Real::new(1.0) + lead.min(0.0), 0.1).min(other);
            // What is longer than the strokes of a row are without need gives way to all others.
            shared.max(((high - row.tall + 1.0) * LONG).min(high.max(other)))
        };
        // How much room there is between a place at some height in a stroke and a channel with its strokes.
        let beside = |stem: &Stem, p: Spot, high: Real| match (kind, stem.kind) {
            (Kind::Back, Kind::Front) => stem.beside(p, stem.tall(p)) - slack,
            // A channel behind ends before the row in front, and where it ends the strokes of that row are not long.
            (Kind::Front, Kind::Back) => {
                let [channel, strokes] = [Real::ZERO, stem.tall(p)].map(|tall| stem.beside(p, tall) - slack);
                strokes.max(channel.min(-high + row.tall))
            }
            _ => stem.beside(p, taken(high, stem.tall(p), stem.rank, stem.run, if kind == Kind::Rim && stem.kind == Kind::Back { 1.0 } else { 0.0 })) - slack,
        };
        // The channels in the way, and how much they already are there. The one from whose side the strokes grow is not in the way.
        let counts = |stem: &Stem| if stem.kind == kind { stem.sure * (Real::new(1.0) - stem.goes_on(axis, run, way)) } else { stem.sure };
        let in_the_way: Weighted<&Stem> = self.stems.iter().map(|stem| (stem, counts(stem))).collect();
        let hangs: Weighted<&Stem> = self.hangs.iter().filter(|_| kind != Kind::Back).map(|stem| (stem, counts(stem))).collect();
        let (tall, parts) = (row.tall, 12);
        let limits = (kind == Kind::Rim).then(|| self.limits(&row, rim));
        // On a short side there are too few strokes to move them.
        let whole = (side.to - side.from).norm();
        let ends = side.ends.map(|end| end * (whole.over(row.pitch, row.pen(PITCH)) * 0.5 - 1.0).ramp());
        // A row ends where its strokes would come too close to the next row.
        let edges = [(side.from.dot(run), 1.0), (side.to.dot(run), -1.0)];
        let least = row.pitch * 0.25 + row.pen(WHITE);
        let ahead = (row.pitch * 3.0).min(whole * 0.5);
        let margins = [0, 1].map(|n| {
            let (edge, inward) = edges[n];
            let room = |far: Real| {
                let x = edge + (ahead - far) * inward;
                let place = |high: Real| row.place(x + row.sway(high), high);
                let half = row.tall * 0.5;
                let clear = |stem: &Stem| stem.least_beside(place(half), half * (row.steepest() + 1.0), stem.tallest().max(half * 2.0)) - slack;
                in_the_way.least(Real::new(FAR), |most, stem| {
                    most.least(1, |_| clear(stem), |_| {
                        let [foot, low, high] = [0.0, 0.25, 0.75].map(|high| row.tall * high).map(|high| beside(stem, place(high), high));
                        let closer = (low - foot).max(0.0).min(stem.half * (row.pen(FOOT) / WIDE));
                        (foot + closer).min(low).min(high)
                    })
                }) - row.pen(EASY)
            };
            least + ends[n].grows(|| Some(ends[n] * (ahead - free(ahead, 9, ahead, room) - least).max(0.0))).unwrap_or(Real::ZERO)
        });
        // How long a stroke may get where the rules leave place to nobody, but not where a channel opens or a corner of the silhouette is about to be.
        let most = |x: Real| {
            let foot = row.place(x, Real::ZERO);
            let clear = (x - edges[0].0).min(edges[1].0 - x) - row.pitch * INSET;
            let clear = limits.iter().flat_map(|limits| limits.beside_corners(foot)).fold(clear, |clear, room| clear.min(room - slack));
            (clear * QUICK).min(row.tall * MORE).up_to(|most| in_the_way.least(most, |most, stem| {
                let open = stem.half * (2.0 / WIDE) - 1.0;
                most.least(1, |_| (stem.least_beside(foot, Real::ZERO, Real::ZERO) + slack * open) * STEEP, |_| (stem.beside(foot, Real::ZERO) + slack * open) * STEEP)
            }))
        };
        let stroke = |x: Real, long: Real, most: Real| long.max(most).grows(|| Some(Step::Stroke(Stroke { row, x, foot: Real::ZERO, hangs: false, back: false, long, most })));
        // The row goes on beyond its ends with strokes that only may grow.
        let beyond = |n: usize| {
            let places = row.shared((margins[n] - row.pitch * 0.4).max(0.0)).map(|(at, is_there)| (edges[n].0 + at * edges[n].1, is_there));
            places.into_iter().filter_map(|(x, is_there)| stroke(x, Real::ZERO, most(x) * is_there)).collect::<Vec<_>>()
        };
        let mut strokes = beyond(0);
        for k in -self.frame.most()..=self.frame.most() {
            let x = row.at(k);
            let before = [0, 1].map(|end| (x - edges[end].0) * edges[end].1 - margins[end] + ends[end] * row.pitch * 0.5);
            let within = (before[0] - ends[0] * row.pen(LATE)).min(before[1] - ends[1] * row.pen(LATE));
            let x = x - ends[0] * row.stretched(before[0]) + ends[1] * row.stretched(before[1]);
            // The mouth of a channel that is born here ends the side, and changes nothing yet: it already is in the way itself.
            // So nothing in between may know how far the side goes.
            let long = (within * QUICK).up_to(|_| {
                let place = |high: Real| row.place(x + row.sway(high), high);
                let long = if kind == Kind::Back {
                    tall
                } else {
                    free(tall, parts, tall + SPAN, |high| -Bar::away(&self.bars, place(high), run, kind) + SPAN) - SPAN
                };
                let long = free(tall, parts, long, |high| {
                    let p = place(high);
                    let least = match &limits {
                        Some(limits) => limits.room(&row, p, high),
                        None => self.rims.iter().map(|other| other.normal.dot(p - other.from) - taken(high, other.tall, Real::new(1.0), other.run, if kind == Kind::Back { -1.0 } else { 0.0 })).fold(Real::new(FAR), Real::min),
                    };
                    least - slack
                });
                // Nearly all channels are too far away to matter, and this tells most of them without a closer look.
                let clear = |long: Real, stem: &Stem| {
                    let radius = long * 0.5 * (row.steepest() + 1.0);
                    (stem.least_beside(place(long * 0.5), radius, long.max(stem.tallest())) - slack) * STEEP
                };
                // The same channel may be told twice, from both of its ends.
                let long = in_the_way.least(long, |most, stem| {
                    // The foot may stand closer if the stroke leans away, but not where a channel is about to open.
                    let room = |high: Real| beside(stem, place(high), high);
                    most.least(1, |_| clear(most, stem), |_| {
                        let foot = row.tall * 0.25;
                        let closer = (room(foot) - room(Real::ZERO)).max(0.0).min(stem.half * (row.pen(FOOT) / WIDE));
                        free(tall, parts, most, |high| room(high) + closer * (Real::new(1.0) - high.over(foot, 1.0)).max(0.0))
                    })
                });
                hangs.least(long, |most, stem| {
                    most.least(1, |_| clear(most, stem), |_| free(tall, parts, most, |high| (stem.beside(place(high), stem.rows[0].high()) - slack).max(-high + row.tall)))
                })
            });
            // As soon as the others have made room for it.
            let is_there = before[0].min(before[1]);
            strokes.extend(is_there.grows(|| stroke(x, long, most(x).min(is_there * QUICK))));
        }
        strokes.extend(beyond(1).into_iter().rev());
        self.line.extend(strokes);
    }

    /// What limits the strokes of a row on the side `own` of the silhouette there.
    fn limits(&self, row: &Row, own: usize) -> Limits {
        let own_rim = &self.rims[own];
        // A corner of the box that lies on a side of the silhouette is about to become a corner of the silhouette, so no stroke is there.
        let corner = |(at, bent): (&Spot, &Real)| (*at, own_rim.edge.1.dot(*at - own_rim.edge.0).max(0.0) * (AWAY / 14.0) + *bent * AWAY);
        let neighbour = |(other, rim): (usize, &Rim)| {
            let seams = self.joints[own].iter().filter(|joint| joint.other == other).map(|joint| {
                let middle = Spot::ZERO.go(Spot::ZERO.go(rim.run, 1.0).go(row.run, 1.0).unit(), if joint.is_before { 1.0 } else { -1.0 });
                let bend = (rim.run.cross(row.run).abs() * 1.5).ramp();
                let turn = bend * rim.firm.min(own_rim.firm) * 0.72;
                let wins = RANK[own_rim.axis] > RANK[rim.axis];
                let seam = Seam {
                    at: joint.at,
                    border: middle.mix(if wins { rim.normal } else { -row.normal }, turn).unit(),
                    behind: if wins { Real::new(FAR) } else { (-turn + 0.4).max(0.0) * (2.0 * AWAY) + rim.tall },
                    // What is longer than the strokes are without need stays on its own side, but only where there is a bend.
                    straight: (Real::new(1.0) - (bend * 5.0).ramp()) * LONG,
                };
                (seam, joint.sure)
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
    /// Each counts as much as there is no bend between the two sides except there.
    seams: Weighted<Seam>,
}

/// The place where two sides of the silhouette meet, seen from one of them.
///
/// The row that wins the corner goes on to the side of the other one, which starts behind it.
struct Seam {
    at: Spot,
    /// Across the border between the two rows.
    border: Spot,
    /// How high above the other side it may go on behind the border.
    behind: Real,
    straight: Real,
}

impl Limits {
    /// How far along the side a place is from each corner of the box.
    fn beside_corners(&self, p: Spot) -> impl Iterator<Item = Real> {
        self.corners.iter().map(move |(at, more)| (p - *at).dot(self.run).abs() + *more)
    }

    /// How much room there is around a place at some height in a stroke of a row.
    fn room(&self, row: &Row, p: Spot, high: Real) -> Real {
        let neighbours = self.neighbours.iter().map(|other| {
            let above = other.normal.dot(p - other.from);
            let apart = (above - high).over(other.turn, 0.05);
            other.seams.change(apart, |_, seam| (p - seam.at).dot(seam.border).max(above - seam.behind).min(apart.max(-high + row.tall) + seam.straight))
        });
        self.beside_corners(p).chain(neighbours).fold(Real::new(FAR), Real::min)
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
                let rim = &rims[on_the_way[near]];
                joints.push(Joint { other, at: if is_before { rim.from } else { rim.to }, is_before, sure });
            }
        }
    }
    joints
}

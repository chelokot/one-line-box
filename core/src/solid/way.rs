//! One closed way around everything that is seen of a shape.
//!
//! Every region of the page that belongs to the shape has walls a bit inside of its border, so that between two regions a gap is left.
//! The walls around one region are a closed way. Where two regions meet, a bridge over the gap makes one way out of both.
//! With as many bridges as it takes to get everywhere and not one more it is one way, whatever the shape looks like.
use super::map::{Half, Map, seen, twin};
use super::shape::Solid;
use super::space::{self, Space};
use crate::apart::{Step, Stroke};
use crate::channel::free;
use crate::frame::{Bar, View, lean};
use crate::real::{Real, Spot};
use crate::row::Row;
use crate::style::*;
use crate::vector::*;

/// How far the wall of a region is from an edge that two sides share, from the silhouette, and from something in front of it.
const CREASE: f64 = 8.0;
const RIM: f64 = HAIR;
const SHADE: f64 = 7.0;
/// No wall takes more than this part of its region, and no row of strokes more than that part.
const MOST: f64 = 0.3;
const SHARE: f64 = 0.42;
/// How wide a region has to be so that it is drawn at all.
const THIN: f64 = 5.5;
/// Between which widths of a region the row at its farther edge gives its room to the nearer one.
const NARROWS: f64 = 44.0;
const NARROWEST: f64 = 22.0;
/// Over how much more than that it unrolls from its bridge, along the edge where it appears.
const UNROLLS: f64 = 3.0;
/// A region of which so much is there is a part of all the rest, and does not have to be the last one anymore.
const WHOLE: f64 = 2.0;
/// How long the strokes are, on a side that is seen from the front.
const TALL: f64 = 24.0;
/// How wide a bridge is.
const BRIDGE: f64 = PLUG;
/// How much a place is wanted for a bridge: where an edge goes behind something, at a corner, and over the gap behind something in front.
const HIDDEN: f64 = 3.0;
const CORNER: f64 = 2.0;
const BEHIND: f64 = 1.0;

/// A wall along a piece of an edge, as a way on the line `off` inside of it.
struct Wall {
    from: Point,
    to: Point,
    off: f64,
    row: Option<Row>,
    /// Which of two rows that meet goes on to the corner: the greater one.
    rank: (f64, usize),
}

/// A gap in a wall through which the way leaves it for another wall and comes back.
#[derive(Clone, Copy)]
struct Mouth {
    half: usize,
    /// How far along the half it begins and ends.
    ways: [f64; 2],
    /// The same on the other wall.
    other: usize,
    others: [f64; 2],
}

struct Mason {
    map: Map,
    /// The wall of every half that has one.
    walls: Vec<Option<Wall>>,
    /// The halves with a wall around every region, in order.
    rounds: Vec<Vec<usize>>,
    round_of: Vec<usize>,
    regions: Vec<usize>,
    /// How much of every region is there already, which is more than one for what hangs on it to come too, and along which half it unrolls.
    unrolled: Vec<(f64, usize)>,
    mouths: Vec<Mouth>,
    fine: f64,
    steps: Vec<Step>,
    /// How many regions the way has been to.
    walked: usize,
}

fn spot([x, y]: Point) -> Spot {
    Spot { x: Real::new(x), y: Real::new(y) }
}

fn ramp(v: f64) -> f64 {
    clamp(v, 0.0, 1.0)
}

fn along(from: Point, run: Point, far: f64) -> Point {
    [from[0] + run[0] * far, from[1] + run[1] * far]
}

/// How far a place is from the straight way between two others.
fn away(p: Spot, [a, b]: [Spot; 2]) -> Real {
    let run = b - a;
    (p - a.go(run, (p - a).dot(run).over(run.dot(run), 1e-9).ramp())).norm()
}

/// How long something in space looks across a line of the page through `foot` along `run`.
fn across(axis: Space, foot: Point, run: Point) -> f64 {
    let [x, y] = [0, 1].map(|n| axis[n] + foot[n] * axis[2] / CAMERA);
    (run[0] * y - run[1] * x).abs()
}

/// The way, where strokes may grow, and the middle of all that is seen.
pub fn way(shape: usize, view: &View) -> (Vec<Step>, Vec<Bar>, Point) {
    let solid = Solid::new(shape, view.sides);
    let map = Map::new(&solid, &view.turn);
    let middle = middle(&map);
    let mut mason = Mason::new(&solid, map, view);
    mason.connect();
    mason.open_rings();
    mason.unroll(&solid, view);
    let bars = mason.bars();
    mason.walk();
    (mason.steps, bars, middle)
}

/// Whether the way gets to everything that is seen.
#[cfg(test)]
pub fn is_whole(shape: usize, view: &View) -> bool {
    let solid = Solid::new(shape, view.sides);
    let map = Map::new(&solid, &view.turn);
    let mut mason = Mason::new(&solid, map, view);
    mason.connect();
    mason.open_rings();
    mason.walk();
    mason.walked == mason.rounds.len()
}

impl Mason {
    fn new(solid: &Solid, map: Map, view: &View) -> Self {
        let fine = 1.0 / view.zoom;
        let mut walls: Vec<Option<Wall>> = map.halves.iter().map(|_| None).collect();
        let (mut rounds, mut regions, mut unrolled) = (Vec::new(), Vec::new(), Vec::new());
        let mut round_of = vec![usize::MAX; map.halves.len()];
        for (halves, region) in map.loops.iter().filter_map(|(halves, region)| region.map(|region| (halves, region))) {
            let around: Vec<usize> = map.loops.iter().filter(|(_, other)| *other == Some(region)).flat_map(|(halves, _)| halves.iter().copied()).collect();
            let whole: Vec<Wall> = halves.iter().map(|half| wall(solid, &map, &around, *half, view)).collect();
            let pieces = || around.iter().map(|half| &map.halves[*half]);
            let thick = pieces().map(|Half { from, to, .. }| from[0] * to[1] - from[1] * to[0]).sum::<f64>().abs() / pieces().map(Half::long).sum::<f64>();
            let longest = halves.iter().copied().max_by(|one, two| map.halves[*one].long().total_cmp(&map.halves[*two].long())).unwrap();
            if thick < THIN * fine {
                continue;
            }
            let Some(kept) = enclosed(&map, halves, &whole) else { continue };
            for (n, from, to) in &kept {
                walls[halves[*n]] = Some(Wall { from: *from, to: *to, row: whole[*n].row, ..whole[*n] });
            }
            halves.iter().for_each(|half| round_of[*half] = rounds.len());
            rounds.push(kept.iter().map(|(n, ..)| halves[*n]).collect());
            regions.push(region);
            unrolled.push(((thick / fine - THIN) / UNROLLS, longest));
        }
        Mason { map, walls, rounds, round_of, regions, unrolled, mouths: Vec::new(), fine, steps: Vec::new(), walked: 0 }
    }

    /// Builds bridges over the gaps until one can get everywhere.
    fn connect(&mut self) {
        let mut wanted: Vec<(f64, Mouth)> = Vec::new();
        for half in (0..self.walls.len()).step_by(2) {
            let (Some(_), Some(_)) = (&self.walls[half], &self.walls[twin(half)]) else { continue };
            let (piece, long) = (&self.map.halves[half], self.map.halves[half].long());
            let [begin, end] = self.reach(half);
            let [first, last] = self.reach(twin(half));
            let (low, high) = (begin.max(long - last), end.min(long - first));
            let wide = (BRIDGE * self.fine).min((high - low) * 0.8);
            if wide <= 0.0 {
                continue;
            }
            let [one, two] = [half, twin(half)].map(|half| self.unrolled[self.round_of[half]].0);
            let room = ramp((high - low) / (4.0 * BRIDGE * self.fine)) * (0.1 + 0.9 * ramp(one.max(two) / WHOLE));
            let is_crease = piece.own.is_some() && self.map.halves[twin(half)].own.is_some();
            let mut want = |weight: f64, from: f64| {
                let ways = [from, from + wide];
                wanted.push((weight * room, Mouth { half, ways, other: twin(half), others: [long - ways[1], long - ways[0]] }));
            };
            if is_crease {
                [low, high - wide].into_iter().zip(piece.hides).for_each(|(from, hides)| want(if hides { HIDDEN } else { CORNER }, from));
            } else {
                want(BEHIND, (low + high - wide) / 2.0);
            }
        }
        wanted.sort_by(|one, two| two.0.total_cmp(&one.0));
        let mut group = self.regions.clone();
        // A region that has only just appeared comes last, so that no way to another one leads over it.
        for is_last in [false, true] {
            let all: Vec<usize> = (0..self.rounds.len()).filter(|round| is_last || self.unrolled[*round].0 >= WHOLE).collect();
            for (_, mouth) in &wanted {
                if [(mouth.half, mouth.ways), (mouth.other, mouth.others)].iter().all(|(half, ways)| all.contains(&self.round_of[*half]) && self.is_free(*half, *ways)) {
                    self.join(&mut group, *mouth);
                }
            }
            // What is left has no gap in common with the rest that is wide enough, and is reached where it is nearest.
            loop {
                let (one, two): (Vec<usize>, Vec<usize>) = all.iter().partition(|round| group[**round] == group[all[0]]);
                let Some(mouth) = self.nearest(&one, &two) else { break };
                self.join(&mut group, mouth);
            }
        }
    }

    /// Whether no way leaves the wall of a half there yet.
    fn is_free(&self, half: usize, [begin, end]: [f64; 2]) -> bool {
        self.mouths.iter().all(|mouth| mouth.half != half || mouth.ways[0] >= end || mouth.ways[1] <= begin)
    }

    /// Opens a mouth between two groups of regions, unless one can already get from one to the other.
    fn join(&mut self, group: &mut [usize], mouth: Mouth) {
        let [one, two] = [mouth.half, mouth.other].map(|half| group[self.round_of[half]]);
        if one != two {
            group.iter_mut().filter(|group| **group == two).for_each(|group| *group = one);
            self.open(mouth);
        }
    }

    /// A region that has just appeared begins at its bridge, and gets longer as it gets wider.
    fn unroll(&mut self, solid: &Solid, view: &View) {
        for (round, door) in self.doors() {
            let (share, longest) = self.unrolled[round];
            let before = self.unrolled[self.round_of[self.mouths[door].other]].0;
            let share = if share < WHOLE { share.min(before - 1.0) } else { f64::INFINITY };
            self.unrolled[round].0 = share;
            if share >= 1.0 {
                continue;
            }
            let is_seen = share > 0.0;
            let Mouth { half, ways, .. } = self.mouths[door];
            let place = self.on(half, (ways[0] + ways[1]) / 2.0);
            let run = self.map.halves[longest].run();
            let nearer = |p: Point| along(p, run, dot(minus(place, p), run) * (1.0 - share.max(0.0)));
            let halves = self.map.loops.iter().find(|(halves, _)| halves.contains(&half)).unwrap().0.clone();
            for half in &halves {
                let piece = &mut self.map.halves[*half];
                (piece.from, piece.to) = (nearer(piece.from), nearer(piece.to));
                self.walls[*half] = None;
            }
            // What has no length has no direction either, so nothing may be asked about its sides.
            let whole: Vec<Wall> = halves.iter().filter(|_| is_seen).map(|half| wall(solid, &self.map, &halves, *half, view)).collect();
            let kept = is_seen.then(|| enclosed(&self.map, &halves, &whole)).flatten().unwrap_or_default();
            for (n, from, to) in &kept {
                self.walls[halves[*n]] = Some(Wall { from: *from, to: *to, row: whole[*n].row, ..whole[*n] });
            }
            self.rounds[round] = kept.iter().map(|(n, ..)| halves[*n]).collect();
            let ways = self.walls[half].is_some().then(|| {
                let ([begin, end], far) = (self.reach(half), dot(minus(place, self.map.halves[half].from), self.map.halves[half].run()));
                let wide = (ways[1] - ways[0]).min((end - begin) * 0.8);
                let middle = clamp(far, begin + wide / 2.0, end - wide / 2.0);
                [middle - wide / 2.0, middle + wide / 2.0]
            });
            match ways {
                Some(ways) => {
                    self.mouths[door].ways = ways;
                    self.mouths[door ^ 1].others = ways;
                }
                // It is too short to be seen yet.
                None => [door, door ^ 1].iter().for_each(|n| self.mouths[*n].ways = [f64::NAN; 2]),
            }
        }
    }

    /// Every region but the first, each after the one from which the way comes to it, with the mouth through which it comes.
    fn doors(&self) -> Vec<(usize, usize)> {
        let Some(first) = self.first() else { return Vec::new() };
        let mut doors: Vec<(usize, usize)> = Vec::new();
        let mut at = 0;
        let mut round = first;
        loop {
            for (n, mouth) in self.mouths.iter().enumerate().filter(|(_, mouth)| self.round_of[mouth.other] == round) {
                let next = self.round_of[mouth.half];
                if next != first && doors.iter().all(|(known, _)| *known != next) {
                    doors.push((next, n));
                }
            }
            let Some((next, _)) = doors.get(at) else { return doors };
            (round, at) = (*next, at + 1);
        }
    }

    /// The region that is there the most. The way begins in it.
    fn first(&self) -> Option<usize> {
        (0..self.rounds.len()).max_by(|one, two| self.unrolled[*one].0.total_cmp(&self.unrolled[*two].0))
    }

    fn open(&mut self, mouth: Mouth) {
        self.mouths.push(mouth);
        self.mouths.push(Mouth { half: mouth.other, ways: mouth.others, other: mouth.half, others: mouth.ways });
    }

    /// The shortest way from the walls of some rounds to those of others, where no other way leaves them.
    fn nearest(&self, one: &[usize], two: &[usize]) -> Option<Mouth> {
        let places = |rounds: &[usize]| -> Vec<(usize, [f64; 2])> {
            let halves = rounds.iter().flat_map(|round| &self.rounds[*round]).flat_map(|half| {
                let mut free = vec![self.reach(*half)];
                for mouth in self.mouths.iter().filter(|mouth| mouth.half == *half) {
                    free = free.into_iter().flat_map(|[begin, end]| [[begin, end.min(mouth.ways[0])], [begin.max(mouth.ways[1]), end]]).filter(|[begin, end]| end > begin).collect();
                }
                free.into_iter().map(|free| (*half, free))
            });
            halves.flat_map(|(half, [begin, end])| {
                let wide = (BRIDGE * self.fine).min((end - begin) * 0.6);
                (0..=16).map(move |n| mix(begin + 0.6 * wide, end - 0.6 * wide, f64::from(n) / 16.0)).map(move |far| (half, [far - wide / 2.0, far + wide / 2.0]))
            }).collect()
        };
        let middle = |(half, ways): (usize, [f64; 2])| self.on(half, (ways[0] + ways[1]) / 2.0);
        let far = |(p, q): &((usize, [f64; 2]), (usize, [f64; 2]))| norm(minus(middle(*p), middle(*q)));
        let others = places(two);
        let pairs = places(one).into_iter().flat_map(|p| others.iter().map(move |q| (p, *q)));
        let ((half, ways), (other, others)) = pairs.min_by(|one, two| far(one).total_cmp(&far(two)))?;
        Some(Mouth { half, ways, other, others })
    }

    /// A region with a hole has more than one way around it. A cut through the region makes one of them.
    fn open_rings(&mut self) {
        let mut joined: Vec<usize> = (0..self.rounds.len()).collect();
        for two in 1..self.rounds.len() {
            let Some(one) = (0..two).find(|one| self.regions[*one] == self.regions[two] && joined[*one] != joined[two]) else { continue };
            let Some(mouth) = self.nearest(&[one], &[two]) else { continue };
            self.open(mouth);
            let old = joined[two];
            joined.iter_mut().filter(|join| **join == old).for_each(|join| *join = one);
        }
    }

    fn wall(&self, half: usize) -> &Wall {
        self.walls[half].as_ref().unwrap()
    }

    /// Between which places along a half its wall runs.
    fn reach(&self, half: usize) -> [f64; 2] {
        let (piece, wall) = (&self.map.halves[half], self.wall(half));
        [wall.from, wall.to].map(|p| dot(minus(p, piece.from), piece.run()))
    }

    /// The place on the wall of a half that is so far along it.
    fn on(&self, half: usize, far: f64) -> Point {
        let (piece, run) = (&self.map.halves[half], self.map.halves[half].run());
        along(along(piece.from, run, far), [-run[1], run[0]], self.wall(half).off)
    }

    /// Where strokes may grow.
    fn bars(&self) -> Vec<Bar> {
        let bar = |wall: &Wall| {
            let row = wall.row?;
            let [from, to] = [wall.from, wall.to].map(|p| spot(p).go(row.normal, row.tall * 0.5));
            Some(Bar::new(from, to, row.tall * 0.5))
        };
        self.walls.iter().flatten().filter_map(bar).collect()
    }

    fn walk(&mut self) {
        if let Some(first) = self.first().map(|round| self.rounds[round][0]) {
            let far = self.reach(first)[0];
            self.round(first, [far, far], None);
        }
    }

    /// Goes around a region from a place on the wall of a half to another place on it, and over every bridge on the way except the one it came by.
    fn round(&mut self, first: usize, [from, to]: [f64; 2], came: Option<[usize; 2]>) {
        self.walked += 1;
        let round = self.rounds[self.round_of[first]].clone();
        let at = round.iter().position(|half| *half == first).unwrap();
        for n in 0..=round.len() {
            let half = round[(at + n) % round.len()];
            let [begin, end] = self.reach(half);
            let part = [if n == 0 { from } else { begin }, if n == round.len() { to } else { end }];
            let mut mouths: Vec<Mouth> = self.mouths.iter().filter(|mouth| mouth.half == half && Some([mouth.half, mouth.other]) != came && (mouth.ways[0] + mouth.ways[1]) / 2.0 > part[0] && (mouth.ways[0] + mouth.ways[1]) / 2.0 < part[1]).copied().collect();
            mouths.sort_by(|one, two| one.ways[0].total_cmp(&two.ways[0]));
            let mut far = part[0];
            for mouth in mouths {
                self.side(half, [far, mouth.ways[0]]);
                self.round(mouth.other, [mouth.others[1], mouth.others[0]], Some([mouth.other, mouth.half]));
                far = mouth.ways[1];
            }
            self.side(half, [far, part[1]]);
        }
    }

    /// A piece of a wall with its strokes.
    fn side(&mut self, half: usize, ways: [f64; 2]) {
        let [from, to] = ways.map(|far| spot(self.on(half, far)));
        self.steps.push(Step::Go(from));
        if let Some(row) = self.wall(half).row.filter(|_| ways[1] - ways[0] > 1e-9) {
            let strokes = self.strokes(half, row, from, to);
            self.steps.extend(strokes);
        }
        self.steps.push(Step::Go(to));
    }

    fn strokes(&self, half: usize, row: Row, from: Spot, to: Spot) -> Vec<Step> {
        let own = self.wall(half);
        let round = &self.rounds[self.round_of[half]];
        let count = round.len();
        let at = round.iter().position(|other| *other == half).unwrap();
        let slack = row.pitch * 0.25 + row.pen(SLIP);
        // Where two rows meet one of them goes on to the corner, and the other one begins behind it.
        let others: Vec<([Spot; 2], Real)> = (0..self.rounds.len())
            .filter(|n| self.regions[*n] == self.regions[self.round_of[half]])
            .flat_map(|n| self.rounds[n].iter())
            .filter(|other| **other != half)
            .map(|other| {
                let wall = self.wall(*other);
                let is_next = [1, count - 1].map(|step| round[(at + step) % count]).contains(other);
                let needs = wall.row.filter(|_| is_next && wall.rank > own.rank).map_or(Real::ZERO, |row| row.tall);
                ([spot(wall.from), spot(wall.to)], needs)
            })
            .collect();
        let edges = [(from.dot(row.run), 1.0), (to.dot(row.run), -1.0)];
        let least = row.pitch * 0.25 + row.pen(WHITE);
        let most = (1.0 / self.fine * 100.0) as i32;
        let mut strokes = Vec::new();
        for k in -most..=most {
            let x = row.at(k);
            let before = edges.map(|(edge, inward)| (x - edge) * inward - least + row.pitch * 0.5);
            let within = before[0].min(before[1]) - row.pen(LATE);
            let x = x - row.stretched(before[0]) + row.stretched(before[1]);
            let long = (within * QUICK).up_to(|_| {
                let place = |high: Real| row.place(x + row.sway(high), high);
                free(row.tall, 12, row.tall, |high| {
                    let p = place(high);
                    others.iter().map(|(wall, needs)| away(p, *wall) - *needs).fold(Real::new(FAR), Real::min) - slack
                })
            });
            let is_there = before[0].min(before[1]);
            let most = (is_there * QUICK).min(row.tall * MORE);
            strokes.extend(is_there.grows(|| long.max(most).grows(|| Some(Step::Stroke(Stroke { row, x, foot: Real::ZERO, hangs: false, back: false, long, most })))));
        }
        strokes
    }
}

/// The wall of a half as a line without ends yet, and its row of strokes.
fn wall(solid: &Solid, map: &Map, region: &[usize], half: usize, view: &View) -> Wall {
    let piece: &Half = &map.halves[half];
    let fine = 1.0 / view.zoom;
    let deep = region.iter().flat_map(|other| [map.halves[*other].from, map.halves[*other].to]).map(|p| piece.above(p)).fold(0.0, f64::max);
    let edge = &solid.edges[piece.edge];
    let ends = edge.ends.map(|n| map.places[n]);
    let long = space::norm(space::minus(ends[1], ends[0]));
    let rank = (long, piece.edge);
    let Some(own) = piece.own else { return Wall { from: piece.from, to: piece.to, off: (SHADE * fine).min(deep * MOST), row: None, rank } };
    let corners = solid.faces[own].corners.map(|n| map.places[n]);
    let deep = corners.map(|p| piece.above(seen(p))).into_iter().fold(0.0, f64::max).min(deep);
    let normal = space::unit(space::cross(space::minus(corners[2], corners[0]), space::minus(corners[3], corners[1])));
    let toward = space::cross(normal, space::unit(space::minus(ends[1], ends[0])));
    let run = piece.run();
    let foot = along(piece.from, run, -dot(piece.from, run));
    let near = CAMERA / (CAMERA - (ends[0][2] + ends[1][2]) / 2.0);
    let wide = across(toward, foot, run) * near * view.bold;
    // The gap at an edge opens while the side on the other side of it appears.
    let other = &map.halves[twin(half)];
    let beyond = other.own.map_or(0.0, |face| solid.faces[face].corners.iter().map(|n| other.above(seen(map.places[*n]))).fold(0.0, f64::max));
    let off = mix(RIM * fine, CREASE * wide, ramp(beyond / fine / (THIN + WHOLE * UNROLLS))).min(deep * MOST);
    // Where a side gets narrow, the row at its nearer edge takes the room, and the other one gets smaller until only its line is left.
    let nearer = -toward[2] * ramp((NARROWS - deep / fine) / (NARROWS - NARROWEST));
    let tall = Real::new((TALL * wide).min(deep * SHARE) * (1.0 + nearer) - off - 2.0 * HAIR * fine);
    let (from, to) = (spot(foot), spot(run));
    let row = tall.grows(|| {
        let leans = [normal, toward].map(|axis| lean(axis.map(Real::new), from, to, to.left()) * LEAN[0][1]);
        Some(Row::leaning(from.go(to.left(), off), to, leans, tall, tall * KNEE, Real::ZERO, view.bold, fine))
    });
    Wall { from: piece.from, to: piece.to, off, row, rank }
}

/// Where the walls around a region meet: which of them are left, and from where to where each of them goes.
/// A wall that would have to go backwards has no place, and the ones next to it meet instead.
fn enclosed(map: &Map, halves: &[usize], walls: &[Wall]) -> Option<Vec<(usize, Point, Point)>> {
    let mut left: Vec<usize> = (0..halves.len()).collect();
    loop {
        let count = left.len();
        if count < 3 {
            return None;
        }
        let corner = |n: usize| {
            let [one, two] = [left[n % count], left[(n + 1) % count]];
            let [(p, r), (q, s)] = [one, two].map(|n| {
                let run = map.halves[halves[n]].run();
                (along(map.halves[halves[n]].from, [-run[1], run[0]], walls[n].off), run)
            });
            let turn = r[0] * s[1] - r[1] * s[0];
            let way = minus(q, p);
            let meet = along(p, r, (way[0] * s[1] - way[1] * s[0]) / if turn.abs() < 1e-9 { 1e-9 } else { turn });
            // Two that run nearly straight on do not have to meet. There a step leads from one to the other.
            let node = map.halves[halves[two]].from;
            let bends = ramp(turn.abs() * 10.0 - 1.0);
            [(p, r), (q, s)].map(|(p, r)| {
                let foot = along(p, r, dot(minus(node, p), r));
                if bends == 0.0 { foot } else { [mix(foot[0], meet[0], bends), mix(foot[1], meet[1], bends)] }
            })
        };
        let corners: Vec<[Point; 2]> = (0..count).map(corner).collect();
        let long = |n: usize| dot(minus(corners[n][0], corners[(n + count - 1) % count][1]), map.halves[halves[left[n]]].run());
        let (least, at) = (0..count).map(|n| (long(n), n)).min_by(|one, two| one.0.total_cmp(&two.0)).unwrap();
        if least > 0.0 {
            return Some((0..count).map(|n| (left[n], corners[(n + count - 1) % count][1], corners[n][0])).collect());
        }
        left.remove(at);
    }
}

fn middle(map: &Map) -> Point {
    [0, 1].map(|n| {
        let ends = [f64::min as fn(f64, f64) -> f64, f64::max].map(|choose| map.places.iter().map(|p| seen(*p)[n]).reduce(choose).unwrap());
        (ends[0] + ends[1]) / 2.0
    })
}

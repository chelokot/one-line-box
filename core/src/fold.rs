//! Pulls in what is folded together.
//!
//! Where a wall is about to leave the box or a gap is about to open, the line may go a few steps ahead and come back right next to where it was,
//! or make a tiny loop. Nobody would draw that. So where the line comes back to itself soon, what lies in between is only as stiff
//! as the way between both places is wide. Without any stiffness it is a straight line, and then nothing is left of the fold.
use crate::hand::Dot;
use crate::near::*;
use crate::vector::*;

/// How close to itself the line has to come so that it begins to count as a fold, and how close so that it is nothing else.
const OPEN: f64 = 1.2;
const SHUT: f64 = 0.4;
/// How much closer than the way in between is long, because around a corner the line is always close to itself.
const TURN: f64 = 0.4;
/// What is not even so long disappears when the corners are made round.
const SHORT: f64 = 3.0;
/// How wide the place is in the middle that such a way goes around, when it is not a fold but a stroke, and when it is nothing else than a fold.
const STROKE: f64 = 1.4;
const FLAT: f64 = 0.8;
/// How long this way is at most, and how much shorter it is when it fully counts.
const LONG: f64 = 150.0;
const FADES: f64 = 50.0;
/// How long the pieces are into which a fold is cut, and over which distance a half open fold bends.
const FINE: f64 = 0.25;
const BENDS: f64 = 2.0;

/// Where the line comes back to itself: from where to where on the way around, and how much of a fold this is.
struct Fold {
    from: f64,
    to: f64,
    shut: f64,
}

fn turned(p: Point, q: Point) -> f64 {
    p[0] * q[1] - p[1] * q[0]
}

/// The places of two pieces that are close to each other: how far along each of them, as parts of it, and how close.
/// From each end this is the closest place on the other piece, and where they cross it is that place.
fn meetings([a, b]: [Dot; 2], [c, d]: [Dot; 2]) -> impl Iterator<Item = ([f64; 2], f64)> {
    let (one, two, apart) = (away(a, b), away(c, d), away(a, c));
    let turn = turned(one, two);
    let cross = Some([turned(apart, two) / turn, turned(apart, one) / turn]).filter(|shares| shares.iter().all(|share| (0.0..=1.0).contains(share)));
    let ends = [[closest([a, b], c), 0.0], [closest([a, b], d), 1.0], [0.0, closest([c, d], a)], [1.0, closest([c, d], b)]];
    ends.into_iter().chain(cross).map(move |shares| (shares, norm(away(between(a, b, shares[0]), between(c, d, shares[1])))))
}

fn folds(line: &[Dot], ways: &[f64]) -> Vec<Fold> {
    let count = line.len();
    let all = ways[count];
    // Twice the area on the left of everything before a piece, seen from the middle of the page.
    let turn = |p: Dot, q: Dot| turned([p[0], p[1]], [q[0], q[1]]);
    let turns = (0..count).fold(vec![0.0], |mut turns, n| {
        let [a, b] = piece(line, n);
        turns.push(turns[n] + turn(a, b));
        turns
    });
    let mut folds = Vec::new();
    neighbours(line, 0..count, OPEN, |one, two| {
        let long = ways[two] - ways[one + 1];
        if one + 1 == two || long.min(all - ways[two + 1] + ways[one]) > LONG {
            return;
        }
        let ([a, b], [c, d]) = (piece(line, one), piece(line, two));
        for ([at_one, at_two], close) in meetings([a, b], [c, d]) {
            let (p, q) = (between(a, b, at_one), between(c, d, at_two));
            let [from, to] = [(one, at_one), (two, at_two)].map(|(n, share)| mix(ways[n], ways[n + 1], share));
            let around = turn(p, b) + turns[two] - turns[one + 1] + turn(c, q) + turn(q, p);
            for (from, to, around) in [(from, to, around), (to, from + all, turns[count] - around)] {
                let open = OPEN.min((to - from - SHORT) * TURN);
                let wide = around.abs() / (to - from).max(SHORT);
                let shut = clamp((open - close) / (OPEN - SHUT), 0.0, 1.0) * clamp((STROKE - wide) / (STROKE - FLAT), 0.0, 1.0) * clamp((LONG - to + from) / FADES, 0.0, 1.0);
                if shut > 0.0 {
                    folds.push(Fold { from, to, shut });
                }
            }
        }
    });
    folds
}

/// The same line, but where it comes back to itself soon it does not go there.
pub fn unfolded(line: Vec<Dot>) -> Vec<Dot> {
    let count = line.len();
    let ways = ways(&line);
    let all = ways[count];
    let folds = folds(&line, &ways);
    if folds.is_empty() {
        return line;
    }
    // A fold may lead over the end of the way, so it is told on both turns around.
    let folds: Vec<Fold> = folds.iter().flat_map(|fold| [0.0, all].map(|turn| Fold { from: fold.from - turn, to: fold.to - turn, ..*fold })).filter(|fold| fold.to > 0.0).collect();
    let shut = |way: f64| folds.iter().filter(|fold| fold.from < way && way < fold.to).fold(0.0, |most: f64, fold| most.max(fold.shut));
    // Cut where a fold begins or ends, and into short pieces inside of them.
    let mut cuts: Vec<f64> = folds.iter().flat_map(|fold| [fold.from, fold.to]).filter(|way| (0.0..all).contains(way)).collect();
    cuts.sort_by(f64::total_cmp);
    let mut cuts = cuts.into_iter().peekable();
    let mut fine: Vec<(Dot, f64, f64)> = Vec::new();
    for n in 0..count {
        let (from, to) = (ways[n], ways[n + 1]);
        let mut stops = vec![from];
        while let Some(cut) = cuts.next_if(|cut| *cut < to) {
            stops.push(cut);
        }
        stops.push(to);
        for ends in stops.windows(2).filter(|ends| ends[1] - ends[0] > 1e-9) {
            let shut = shut((ends[0] + ends[1]) / 2.0);
            let parts = if shut > 0.0 { ((ends[1] - ends[0]) / FINE).ceil() } else { 1.0 };
            fine.extend((0..parts as usize).map(|part| {
                let way = mix(ends[0], ends[1], part as f64 / parts);
                (between(line[n], line[(n + 1) % count], (way - from) / (to - from)), (ends[1] - ends[0]) / parts, shut)
            }));
        }
    }
    straightened(fine)
}

/// The closed line through these places, each with how long the piece after it is and how much of a fold that piece belongs to.
/// All places between two that do not move are pulled by their neighbours and held by where they were, and end up where both are equal.
fn straightened(line: Vec<(Dot, f64, f64)>) -> Vec<Dot> {
    let count = line.len();
    let is_still = |n: usize| line[n % count].2 == 0.0 || line[(n + count - 1) % count].2 == 0.0;
    let mut places: Vec<Dot> = line.iter().map(|(place, _, _)| *place).collect();
    let Some(begin) = (0..count).find(|&n| is_still(n)) else { return places };
    let hold = |n: usize| {
        let (_, long, shut) = line[n % count];
        ((1.0 - shut) / shut / BENDS).powi(2) * long / 2.0
    };
    // From one side to the other each place is told as a part of the next one, and on the way back all of them are known.
    let mut told = vec![(0.0, [0.0; 3]); count];
    for n in begin..begin + count {
        let at = n % count;
        told[at] = if is_still(at) {
            (0.0, places[at])
        } else {
            let before = (n - 1) % count;
            let [left, right] = [before, at].map(|n| 1.0 / line[n].1);
            let held = hold(before) + hold(at);
            let (share, rest) = told[before];
            let sum = left * (1.0 - share) + right + held;
            (right / sum, [0, 1, 2].map(|axis| (left * rest[axis] + held * places[at][axis]) / sum))
        };
    }
    for n in (begin..begin + count).rev() {
        let (share, rest) = told[n % count];
        let next = places[(n + 1) % count];
        places[n % count] = [0, 1, 2].map(|axis| rest[axis] + share * next[axis]);
    }
    places
}

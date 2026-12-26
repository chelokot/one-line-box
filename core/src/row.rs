use crate::frame::{Edge, Frame};
use crate::real::{Real, Spot};
use crate::style::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Front,
    Rim,
    Back,
}

/// A row of strokes: where it stands and how its strokes run.
///
/// The strokes are counted from the middle of the page, so two edges that lie on one line have the same ones.
#[derive(Clone, Copy)]
pub struct Row {
    foot: Spot,
    pub run: Spot,
    pub normal: Spot,
    leans: [Real; 2],
    /// How far its edge is behind it, and how high above it the strokes bend.
    pub base: Real,
    knee: Real,
    pub pitch: Real,
    pub tall: f64,
}

impl Row {
    /// The row that begins at `p` and runs along an edge of the box `base` away from it, with its strokes to the left.
    /// `along` is one if it really runs there, and less if it only turns to it.
    pub fn new(frame: &Frame, p: Spot, run: Spot, kind: Kind, edge: Edge, along: Real, base: Real) -> Self {
        let normal = run.left();
        let foot = p.go(run, -p.dot(run));
        let leans = frame.leans(foot, run, normal, kind, edge, along);
        let [low, high] = leans.map(|lean| Spot { x: Real::new(1.0), y: lean * 0.85 }.norm());
        let tall = TALL[kind as usize];
        Row { foot, run, normal, leans, base, knee: Real::new(if kind == Kind::Rim { 0.0 } else { WIDE } + tall * KNEE), pitch: low.max(high) * PITCH, tall }
    }

    /// A row from `from` to `to`, on the right of this way, whose strokes run along `up`.
    pub fn across(from: Spot, to: Spot, up: Spot) -> Self {
        let run = (to - from).unit();
        let normal = -run.left();
        let lean = up.dot(run).over(up.dot(normal), 0.3);
        let pitch = Spot { x: Real::new(1.0), y: lean }.norm() * PITCH;
        Row { foot: from.go(run, -from.dot(run)), run, normal, leans: [lean; 2], base: Real::ZERO, knee: Real::ZERO, pitch, tall: TALL[Kind::Front as usize] }
    }

    /// Where a channel behind ends that reaches for this row.
    pub fn high(&self) -> f64 {
        self.tall + OVER
    }

    /// How far a stroke has moved along the row at some height.
    pub fn sway(&self, high: Real) -> Real {
        self.aside(self.base + high) - self.aside(self.base)
    }

    /// How far a stroke moves along the row at most while it gets one unit higher.
    pub fn steepest(&self) -> Real {
        self.leans[0].abs().max(self.leans[1].abs())
    }

    /// Where a stroke stands. All rows of one edge have the same strokes, no matter how far from the edge they begin.
    pub fn at(&self, k: i32) -> Real {
        self.pitch * k as f64 + self.aside(self.base)
    }

    /// How far a stroke moves towards the end of its side, so that the last one stands right at the end. That may be half of a step away.
    /// `before` is how far the end is from the stroke, and half of a step more.
    ///
    /// The others follow, each a bit less. When there is room for one more behind the last one, they all make place for it, and it grows there.
    pub fn stretched(&self, before: Real) -> Real {
        let at = before.over(self.pitch, PITCH);
        let late = Real::new(BACK).over(self.pitch, PITCH);
        let share = |n: usize| 1.0 - n as f64 / FOLLOW as f64;
        let steps = (1..=FOLLOW).map(|n| {
            let back = -late * share(n) + share(n - 1) - 0.5 / FOLLOW as f64;
            let again = (-late + 1.0) * share(n);
            again * (at - late - n as f64).over(-late + 1.0, 0.1).ramp() - back * (at - n as f64).over(late, 0.01).ramp()
        });
        (at.ramp() - 0.5 + steps.sum::<Real>()) * self.pitch
    }

    fn aside(&self, high: Real) -> Real {
        self.leans[0] * high.min(self.knee) + self.leans[1] * (high - self.knee).max(0.0)
    }

    pub fn place(&self, x: Real, high: Real) -> Spot {
        self.foot.go(self.run, x).go(self.normal, high)
    }

    /// How high a place is above the row.
    pub fn above(&self, p: Spot) -> Real {
        (p - self.foot).dot(self.normal)
    }

    /// Where a stroke between two heights bends.
    pub fn knee_between(&self, one: Real, two: Real) -> Real {
        (self.knee - self.base).max(one.min(two)).min(one.max(two))
    }

    /// The way around a stroke at `x` from the height `from` to `to`, which may lie below it.
    pub fn stroke(&self, x: Real, from: Real, to: Real) -> [Spot; 6] {
        let side = self.pitch * 0.25;
        let knee = self.knee_between(from, to);
        [(-side, from), (-side, knee), (-side, to), (side, to), (side, knee), (side, from)].map(|(aside, high)| self.place(x + self.sway(high) + aside, high))
    }
}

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
    pub pitch: Real,
    pub tall: f64,
}

impl Row {
    /// The row that begins at `p` and runs along an edge of the box, with its strokes to the left.
    /// `along` is one if it really runs there, and less if it only turns to it.
    pub fn new(frame: &Frame, p: Spot, run: Spot, kind: Kind, edge: Edge, along: Real) -> Self {
        let normal = run.left();
        let foot = p.go(run, -p.dot(run));
        let leans = frame.leans(foot, run, normal, kind, edge, along);
        let [low, high] = leans.map(|lean| Spot { x: Real::new(1.0), y: lean * 0.85 }.norm());
        Row { foot, run, normal, leans, pitch: low.max(high) * PITCH, tall: TALL[kind as usize] }
    }

    /// Where a channel behind ends that reaches for this row.
    pub fn high(&self) -> f64 {
        self.tall + OVER
    }

    /// How far a stroke has moved along the row at some height.
    pub fn sway(&self, high: Real) -> Real {
        let knee = self.tall * KNEE;
        self.leans[0] * high.min(knee) + self.leans[1] * (high - knee).max(0.0)
    }

    pub fn place(&self, x: Real, high: Real) -> Spot {
        self.foot.go(self.run, x).go(self.normal, high)
    }

    /// How high a place is above the row.
    pub fn above(&self, p: Spot) -> Real {
        (p - self.foot).dot(self.normal)
    }

    /// The way around a stroke at `x` from the height `from` to `to`, which may lie below it.
    pub fn stroke(&self, x: Real, from: Real, to: Real) -> [Spot; 6] {
        let side = self.pitch * 0.25;
        let knee = Real::new(self.tall * KNEE).max(from.min(to)).min(from.max(to));
        [(-side, from), (-side, knee), (-side, to), (side, to), (side, knee), (side, from)].map(|(aside, high)| self.place(x + self.sway(high) + aside, high))
    }
}

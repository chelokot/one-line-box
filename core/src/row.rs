use crate::fill::Slim;
use crate::frame::{Edge, Frame};
use crate::hand::{Look, look};
use crate::real::{Real, Spot};
use crate::style::*;

/// How many places the way around a stroke has.
pub const STROKE: usize = 12;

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
    /// Half of how far the middle of a stroke bows out.
    bow: Real,
    pub pitch: Real,
    pub tall: Real,
    /// How large a unit of the pencil is here.
    fine: f64,
}

impl Row {
    /// The row that begins at `p` and runs along an edge of the box `base` away from it, with its strokes to the left.
    /// `along` is one if it really runs there, and less if it only turns to it.
    pub fn new(frame: &Frame, p: Spot, run: Spot, kind: Kind, edge: Edge, along: Real, base: Real) -> Self {
        let foot = p.go(run, -p.dot(run));
        let leans = frame.leans(foot, run, run.left(), kind, edge, along);
        let tall = Real::new(TURNED * frame.bold).mix(frame.tall(edge, kind), along);
        let knee = tall * KNEE + if kind == Kind::Rim { 0.0 } else { WIDE };
        Row::leaning(foot, run, leans, tall, knee, base, frame.bold, frame.fine)
    }

    /// The row on the line through `foot` along `run`, whose strokes lean so much below their knee and above it.
    #[allow(clippy::too_many_arguments)]
    pub fn leaning(foot: Spot, run: Spot, leans: [Real; 2], tall: Real, knee: Real, base: Real, bold: f64, fine: f64) -> Self {
        let [low, high] = leans.map(|lean| Spot { x: Real::new(1.0), y: lean * 0.85 }.norm());
        // It bows to where its two halves already lead. Where they lead nowhere it bows as well, so no stroke is ever straight.
        // The more they lean against each other, the less it has to bow on its own. That is only seen if the knee is not close to an end.
        let share = (knee - base).over(tall, 1.0).ramp();
        let bend = (leans[0] - leans[1]) * share * (-share + 1.0) * 4.0;
        let bow = (bend * (2.0 / AGAINST) + 2.0).clamp(-1.0, 1.0) * (-bend.abs() + 1.3).clamp(0.6, 1.0);
        let bow = bow.over(low.max(high), 1.0) * (BOW * 0.5 * bold);
        Row { foot, run, normal: run.left(), leans, base, knee, bow, pitch: low.max(high) * (PITCH * fine), tall, fine }
    }

    /// The strokes of a piece of the way that no edge tells anything. They stand straight on it.
    pub fn plain(frame: &Frame, p: Spot, run: Spot) -> Self {
        let tall = Real::new(2.0 * BAR * frame.bold);
        Row { foot: p.go(run, -p.dot(run)), run, normal: run.left(), leans: [Real::ZERO; 2], base: Real::ZERO, knee: tall * KNEE, bow: Real::new(BOW * 0.5 * frame.bold), pitch: Real::new(frame.pen(PITCH)), tall, fine: frame.fine }
    }

    /// A length that belongs to the pencil and not to the box.
    pub fn pen(&self, long: f64) -> f64 {
        long * self.fine
    }

    /// The same row on a page where the box is so much larger.
    pub fn zoomed(self, zoom: f64) -> Self {
        let Row { foot, base, knee, bow, pitch, tall, fine, .. } = self;
        Row { foot: Spot::ZERO.go(foot, zoom), base: base * zoom, knee: knee * zoom, bow: bow * zoom, pitch: pitch * zoom, tall: tall * zoom, fine: fine * zoom, ..self }
    }

    /// The same row inside of a channel that leads along another way. Its strokes run along with the channel and bow less.
    pub fn inside(self, along: Spot) -> Self {
        let steep = along.dot(self.normal);
        let lean = (along.dot(self.run) * steep).over(steep * steep, 0.09);
        let pitch = Spot { x: Real::new(1.0), y: lean }.norm() * self.pen(PITCH);
        Row { leans: [lean; 2], bow: self.bow * CALM, pitch, ..self }
    }

    /// Which of its strokes the way from `p` along another direction meets at some height.
    pub fn meets(&self, p: Spot, along: Spot, high: Real) -> Real {
        let steep = self.run.cross(along);
        ((p - self.foot.go(self.normal, high)).cross(along) * steep).over(steep * steep, 0.09) - self.sway(high)
    }

    /// Where strokes stand that share a piece of it, so `long`, evenly, and how surely each of them is there.
    pub fn shared(&self, long: Real) -> [(Real, Real); SHARED] {
        let is_there = |count: usize| ((long.over(self.pitch, self.pen(PITCH)) - count as f64 + 0.4) * 5.0).ramp();
        std::array::from_fn(|n| {
            let first = (n as f64 + 0.5) / (n as f64 + 1.0);
            let share = (n + 2..=SHARED).fold(Real::new(first), |share, count| share.mix((n as f64 + 0.5) / count as f64, is_there(count)));
            (long * share, if n == 0 { Real::new(1.0) } else { (is_there(n + 1) * 5.0 - 4.0).ramp() })
        })
    }

    /// Where a channel behind ends that reaches for this row.
    pub fn high(&self) -> Real {
        self.tall + self.pen(OVER)
    }

    /// How far a stroke has moved along the row at some height.
    pub fn sway(&self, high: Real) -> Real {
        self.aside(self.base + high) - self.aside(self.base) + self.bow * (high.over(self.tall, 1.0).ramp().wave() + 1.0)
    }

    /// How far a stroke moves along the row at most while it gets one unit higher.
    pub fn steepest(&self) -> Real {
        self.leans[0].abs().max(self.leans[1].abs()) + (self.bow.abs() * 6.0).over(self.tall, 1.0)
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
        let at = before.over(self.pitch, self.pen(PITCH));
        let late = Real::new(self.pen(BACK)).over(self.pitch, self.pen(PITCH));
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

    /// The heights where a stroke between two of them turns.
    pub fn heights(&self, from: Real, to: Real) -> [Real; STROKE / 2] {
        let knee = self.knee_between(from, to);
        // It bows only up to the height of an ordinary stroke. What is longer goes on straight.
        let top = knee.max(self.tall).min(to);
        [from, from.mix(knee, 0.5.into()), knee, knee.mix(top, 0.5.into()), top, to]
    }

    /// The way around a stroke at `x` from the height `from` to `to`, which may lie below it.
    /// Next to each place stands how much heavier the pen is there.
    ///
    /// No two strokes are the same, but one that is born does not differ from its place on the row yet.
    /// One that `hangs` stands between strokes of another kind and has no room to lean its own way.
    pub fn stroke(&self, x: Real, from: Real, to: Real, hangs: bool, slim: Slim) ->[(Spot, Real); STROKE] {
        let number = (x - self.aside(self.base)).over(self.pitch, PITCH);
        let grown = ((to - from).abs() * (1.0 / FREE)).ramp();
        let look = |which: Look| look(which, number, [self.foot.x, self.foot.y, self.run.x, self.run.y]) * grown;
        let to = to.mix(from, (look(Look::Short) + grown) * (SHORT * 0.5));
        let heights = self.heights(from, to);
        let free = if hangs { 0.0 } else { 1.0 };
        let (tilt, bow, full) = (look(Look::Tilt) * (ASIDE * free), look(Look::Bow) * (ASIDE * free), look(Look::Full) * (FULL * free));
        std::array::from_fn(|n| {
            let is_back = n >= STROKE / 2;
            let at = if is_back { STROKE - 1 - n } else { n };
            let share = at as f64 / (heights.len() - 1) as f64;
            let wide = self.pitch * 0.25 * ((full * share + (BODY[at] - 1.0) * free) * grown + 1.0) * slim.at((heights[at] - from).abs());
            // Told by the height and not by the length, or a long stroke would come close to a short one next to it.
            let high = heights[at].over(self.tall, 1.0).ramp();
            let aside = tilt * high + bow * (high * (-high + 1.0)) * 4.0 + if is_back { wide } else { -wide };
            // The pen is told by how far the foot and the tip are, so no place has two of these numbers.
            let [from_foot, from_tip] = [from, to].map(|end| ((heights[at] - end).abs() * (1.0 / FREE)).ramp());
            let ink = look(Look::Tip).mix(look(if is_back { Look::Back } else { Look::There }), from_tip) * from_foot * HEAVY;
            (self.place(x + self.sway(heights[at]) + aside, heights[at]), ink)
        })
    }
}

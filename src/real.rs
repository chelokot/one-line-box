//! Numbers that depend on the angle of the box, and the only things the program may do with them.
//!
//! The value inside is private, and there is no `if a < b` for a `Real`. Every operation here is continuous,
//! except one: [`Real::passes`], which has to name the [`Wall`] it stands at. So the line can only jump at a wall,
//! and `walls.rs` says for each of them why both sides draw the same line there, and tests it.
use crate::vector;
use std::ops::{Add, Mul, Neg, Sub};

#[derive(Clone, Copy)]
pub struct Real(f64);

/// The places where the program decides something by the angle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Wall {
    /// A face turns away from the eye.
    Face,
    /// The far corner passes behind an edge in front, and another edge there becomes the one that nothing crosses.
    Trunk,
    /// The edge behind that crosses an edge in front gives way to the next one.
    Arm,
    /// A ray turns parallel to a side of the silhouette.
    Exit,
    /// A ray leaves through a corner of the silhouette.
    ExitSide,
    /// Something that had a weight of zero begins to count.
    Weight,
    /// A channel starts to grow.
    Grown,
    /// Which of two branches comes first on the way around.
    Turn,
    /// Which mouth comes first on the way around.
    Mouth,
    /// A side of a channel shrinks to a point.
    Side,
    /// A stroke is born on its side.
    Stroke,
    /// Two edges in front stop a channel behind them equally early.
    Blocker,
    /// A channel behind starts to reach for the row of strokes that stops it.
    Hem,
    /// A channel behind comes to the other side of an edge in front.
    RowSide,
}

#[cfg(test)]
thread_local! {
    /// What was decided so far, in order.
    pub static DECIDED: std::cell::RefCell<Vec<(Wall, bool)>> = const { std::cell::RefCell::new(Vec::new()) };
}

impl Real {
    pub const ZERO: Real = Real(0.0);

    pub const fn new(value: f64) -> Self {
        Real(value)
    }
    pub fn min(self, other: impl Into<Real>) -> Self {
        Real(self.0.min(other.into().0))
    }
    pub fn max(self, other: impl Into<Real>) -> Self {
        Real(self.0.max(other.into().0))
    }
    pub fn abs(self) -> Self {
        Real(self.0.abs())
    }
    pub fn clamp(self, low: f64, high: f64) -> Self {
        self.max(low).min(high)
    }
    /// The square root of a number that is not negative.
    pub fn root(self) -> Self {
        Real(self.0.sqrt())
    }
    /// From zero to one, and no further.
    pub fn ramp(self) -> Self {
        self.clamp(0.0, 1.0)
    }
    /// The same without corners.
    pub fn soft(self) -> Self {
        Real(vector::smoothstep(0.0, 1.0, self.0))
    }
    /// Divided by a number that counts as `least` when it is smaller.
    pub fn over(self, by: Real, least: f64) -> Self {
        Real(self.0 / by.0.max(least))
    }
    pub fn mix(self, to: impl Into<Real>, amount: Real) -> Self {
        self + (to.into() - self) * amount
    }
    /// The least of this and `count` more numbers. None of them is below its `floor`, and the floors rise,
    /// so once this is not above a floor, the rest is not worth a look. Without that short cut it is the same.
    pub fn least(self, count: usize, floor: impl Fn(usize) -> Real, mut next: impl FnMut(usize) -> Real) -> Self {
        let mut least = self;
        for n in 0..count {
            if floor(n).0 >= least.0 {
                break;
            }
            least = least.min(next(n));
        }
        least
    }
    /// The only decision. It is not continuous, so it names the place where it happens.
    pub fn passes(self, wall: Wall) -> bool {
        let passes = self.0 > 0.0;
        #[cfg(test)]
        DECIDED.with_borrow_mut(|decided| decided.push((wall, passes)));
        let _ = wall;
        passes
    }
}

impl From<f64> for Real {
    fn from(value: f64) -> Self {
        Real(value)
    }
}

impl<T: Into<Real>> Add<T> for Real {
    type Output = Real;
    fn add(self, other: T) -> Real {
        Real(self.0 + other.into().0)
    }
}

impl<T: Into<Real>> Sub<T> for Real {
    type Output = Real;
    fn sub(self, other: T) -> Real {
        Real(self.0 - other.into().0)
    }
}

impl<T: Into<Real>> Mul<T> for Real {
    type Output = Real;
    fn mul(self, other: T) -> Real {
        Real(self.0 * other.into().0)
    }
}

impl Neg for Real {
    type Output = Real;
    fn neg(self) -> Real {
        Real(-self.0)
    }
}

impl std::iter::Sum for Real {
    fn sum<I: Iterator<Item = Real>>(numbers: I) -> Real {
        numbers.fold(Real::ZERO, |sum, number| sum + number)
    }
}

/// A place or a direction on the page.
#[derive(Clone, Copy)]
pub struct Spot {
    pub x: Real,
    pub y: Real,
}

impl Spot {
    pub const ZERO: Spot = Spot { x: Real::ZERO, y: Real::ZERO };

    pub fn go(self, along: Spot, far: impl Into<Real>) -> Spot {
        let far = far.into();
        Spot { x: self.x + along.x * far, y: self.y + along.y * far }
    }
    pub fn dot(self, other: Spot) -> Real {
        self.x * other.x + self.y * other.y
    }
    pub fn cross(self, other: Spot) -> Real {
        self.x * other.y - self.y * other.x
    }
    pub fn norm(self) -> Real {
        Real(vector::norm([self.x.0, self.y.0]))
    }
    pub fn unit(self) -> Spot {
        let long = self.norm();
        Spot { x: self.x.over(long, 1e-9), y: self.y.over(long, 1e-9) }
    }
    pub fn left(self) -> Spot {
        Spot { x: -self.y, y: self.x }
    }
    pub fn mix(self, to: Spot, amount: impl Into<Real>) -> Spot {
        self.go(to - self, amount)
    }
}

impl Sub for Spot {
    type Output = Spot;
    fn sub(self, from: Spot) -> Spot {
        Spot { x: self.x - from.x, y: self.y - from.y }
    }
}

impl Neg for Spot {
    type Output = Spot;
    fn neg(self) -> Spot {
        Spot { x: -self.x, y: -self.y }
    }
}

/// The finished line, as plain numbers. Nothing goes back from here.
pub fn points(line: &[Spot]) -> Vec<vector::Point> {
    line.iter().map(|spot| [spot.x.0, spot.y.0]).collect()
}

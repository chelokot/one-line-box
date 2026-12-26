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
    /// A ray leaves through a corner of the silhouette.
    ExitSide,
    /// Which mouth comes first on the way around.
    Mouth,
}

/// The places where the program takes another way because of the angle: at walls, and at short cuts, which are the same as the long way.
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Fork {
    At(Wall),
    Grows,
    First,
    Counts,
    Detour,
}

#[cfg(test)]
thread_local! {
    /// Which ways were taken so far, in order.
    pub static TAKEN: std::cell::RefCell<Vec<(Fork, usize)>> = const { std::cell::RefCell::new(Vec::new()) };
}

#[cfg(test)]
fn takes(fork: Fork, way: usize) {
    TAKEN.with_borrow_mut(|taken| taken.push((fork, way)));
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
    /// This or less, as `less` says, but nothing below zero. Without that short cut for a number that is not above zero it is the same.
    pub fn up_to(self, less: impl FnOnce(Real) -> Real) -> Self {
        if self.0 > 0.0 { less(self).max(0.0).min(self) } else { Real::ZERO }
    }
    /// Something that shrinks to nothing together with this number, or nothing once it is zero.
    pub fn grows<T>(self, thing: impl FnOnce() -> Option<T>) -> Option<T> {
        #[cfg(test)]
        takes(Fork::Grows, (self.0 > 0.0).into());
        if self.0 > 0.0 { thing() } else { None }
    }
    /// The least of some numbers, whose it is, and by how much it is the least.
    /// Two of them may be equal, and then this last number is zero. So whatever is done for the first one has to shrink to nothing with it.
    pub fn first<T>(numbers: impl IntoIterator<Item = (Real, T)>) -> (Real, T, Real) {
        #[cfg(test)]
        let numbers = {
            let numbers: Vec<_> = numbers.into_iter().collect();
            takes(Fork::First, (1..numbers.len()).fold(0, |best, n| if numbers[n].0.0 < numbers[best].0.0 { n } else { best }));
            numbers
        };
        let mut numbers = numbers.into_iter();
        let (least, whose) = numbers.next().unwrap();
        numbers.fold((least, whose, Real(f64::MAX)), |(least, whose, ahead), (number, other)| {
            if number.0 < least.0 { (number, other, least - number) } else { (least, whose, ahead.min(number - least)) }
        })
    }
    /// The only decision. It is not continuous, so it names the place where it happens.
    pub fn passes(self, wall: Wall) -> bool {
        let passes = self.0 > 0.0;
        #[cfg(test)]
        takes(Fork::At(wall), passes.into());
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

/// Things that count only so much. What does not count at all is left out,
/// and that is a short cut and nothing else, because whatever they say is mixed in by how much they count.
pub struct Weighted<T>(Vec<(T, Real)>);

impl<T> FromIterator<(T, Real)> for Weighted<T> {
    fn from_iter<I: IntoIterator<Item = (T, Real)>>(all: I) -> Self {
        #[cfg(test)]
        let all = all.into_iter().inspect(|(_, weight)| takes(Fork::Counts, (weight.0 > 0.0).into()));
        Weighted(all.into_iter().filter(|(_, weight)| weight.0 > 0.0).collect())
    }
}

impl<T> Weighted<T> {
    /// A number that one after the other changes to what `next` makes of it.
    pub fn change(&self, number: Real, next: impl Fn(Real, &T) -> Real) -> Real {
        self.0.iter().fold(number, |now, (one, weight)| now.mix(next(now, one), *weight))
    }

    /// Everyone changes the same number to something less, and the least of all that counts. So saying something twice changes nothing.
    /// `less` is told what the least answer is that can still matter, and never says more than that.
    pub fn least(&self, number: Real, less: impl Fn(Real, &T) -> Real) -> Real {
        self.0.iter().fold(number, |least, (one, weight)| {
            let most = number + (least - number).over(*weight, 1e-9);
            least.min(number.mix(less(most, one), *weight))
        })
    }
}

/// A way from place to place.
pub struct Path(Vec<Spot>);

impl Path {
    pub fn new() -> Self {
        Path(Vec::new())
    }
    pub fn go(&mut self, to: Spot) {
        self.0.push(to);
    }
    /// A detour that leads `long` away from the way and back. With a length of zero all of its places would lie on the way,
    /// so then it is left out.
    pub fn detour<const N: usize>(&mut self, long: Real, places: impl FnOnce() -> [Spot; N]) {
        #[cfg(test)]
        takes(Fork::Detour, (long.0 > 0.0).into());
        if long.0 > 0.0 {
            self.0.extend(places());
        }
    }
    pub fn append(&mut self, mut other: Path) {
        self.0.append(&mut other.0);
    }
    /// The finished line, as plain numbers. Nothing goes back from here.
    pub fn points(&self) -> Vec<vector::Point> {
        self.0.iter().map(|spot| [spot.x.0, spot.y.0]).collect()
    }
}

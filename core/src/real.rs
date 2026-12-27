//! Numbers that depend on the angle of the box, and the only things the program may do with them.
//!
//! The value inside is private, and there is no `if a < b` for a `Real`. Every operation here is continuous,
//! except [`Real::is_turned_to_the_eye`], the only decision in the whole program. A few others leave out what has shrunk to nothing.
//! `forks.rs` says why the line does not jump there either, and tests it.
use crate::hand::Dot;
use crate::vector;
use std::ops::{Add, Mul, Neg, Sub};

#[derive(Clone, Copy)]
pub struct Real(f64);

/// The places where the program takes another way because of the angle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Fork {
    /// A face is turned to the eye, or not.
    Face,
    /// Which one of several comes first.
    First,
    /// A channel is open, or there is none yet.
    Opens,
    /// A way out of the box is told by one edge or by another one.
    Turns,
    /// Two things are close enough to mind each other, or not yet.
    Meets,
    /// Something is there, or it has shrunk to nothing and is left out.
    Grows,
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

#[cfg(not(test))]
fn takes(_: Fork, _: usize) {}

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
    /// From minus one to one and back, again and again.
    pub fn wave(self) -> Self {
        Real(vector::wave(self.0))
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
    /// Whether something is left of what shrinks to nothing together with this number.
    fn is_left(self, fork: Fork) -> bool {
        takes(fork, (self.0 > 0.0).into());
        self.0 > 0.0
    }
    /// Something that shrinks to nothing together with this number, or nothing once it is zero.
    pub fn grows<T>(self, thing: impl FnOnce() -> Option<T>) -> Option<T> {
        if self.is_left(Fork::Grows) { thing() } else { None }
    }
    /// Whether a way out that turns from one edge to another is told by the second one already. Right there both tell the same.
    pub fn has_turned(self) -> bool {
        self.is_left(Fork::Turns)
    }
    /// Which of two places along a way comes first.
    pub fn along(self, other: Real) -> std::cmp::Ordering {
        self.0.total_cmp(&other.0)
    }
    /// Whether two things mind each other that are by so much too close. What they do about it shrinks to nothing with it.
    pub fn is_too_close(self) -> bool {
        self.is_left(Fork::Meets)
    }
    /// Whether a channel that is so wide is open. A channel that opens has no width, and goes nowhere yet.
    pub fn is_open(self) -> bool {
        self.is_left(Fork::Opens)
    }
    /// The least of some numbers, whose it is, and by how much it is the least.
    /// Two of them may be equal, and then this last number is zero. So whatever is done for the first one has to shrink to nothing with it.
    pub fn first<T>(numbers: impl IntoIterator<Item = (Real, T)>) -> (Real, T, Real) {
        let mut numbers = numbers.into_iter().zip(0..);
        let (first, at) = numbers.next().unwrap();
        let ((least, whose), at, ahead) = numbers.fold((first, at, Real(f64::MAX)), |(first, at, ahead), (other, next)| {
            let behind = other.0 - first.0;
            if behind.0 < 0.0 { (other, next, -behind) } else { (first, at, ahead.min(behind)) }
        });
        takes(Fork::First, at);
        (least, whose, ahead)
    }
    /// Whether a face looks at the eye, when this is how thick it looks. This is the only decision, and it is not continuous.
    pub fn is_turned_to_the_eye(self) -> bool {
        self.is_left(Fork::Face)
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
        Weighted(all.into_iter().filter(|(_, weight)| weight.is_left(Fork::Counts)).collect())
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

/// A way from place to place, and how much heavier the pen is at each of them.
pub struct Path(Vec<(Spot, Real)>);

impl Path {
    pub fn new() -> Self {
        Path(Vec::new())
    }
    pub fn go(&mut self, to: Spot) {
        self.0.push((to, Real::ZERO));
    }
    /// A detour that leads `long` away from the way and back. With a length of zero all of its places would lie on the way,
    /// so then it is left out.
    pub fn detour<const N: usize>(&mut self, long: Real, places: impl FnOnce() -> [(Spot, Real); N]) {
        if long.is_left(Fork::Detour) {
            self.0.extend(places());
        }
    }
    /// The finished line, as plain numbers. Nothing goes back from here.
    pub fn dots(&self) -> Vec<Dot> {
        self.0.iter().map(|(spot, ink)| [spot.x.0, spot.y.0, ink.0]).collect()
    }
}

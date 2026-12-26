use crate::outline::outline;
use crate::style::SIDE;
use crate::view::orient;
use std::cell::RefCell;

thread_local! {
    static POINTS: RefCell<Vec<[f32; 2]>> = const { RefCell::new(Vec::new()) };
}

/// Draws the box and returns how many points the line has. The angles are in radians.
#[unsafe(no_mangle)]
pub extern "C" fn draw(yaw: f64, pitch: f64, roll: f64) -> usize {
    POINTS.with_borrow_mut(|points| {
        points.clear();
        points.extend(outline(&orient(yaw, pitch, roll)).iter().map(|point| point.map(|v| (v + SIDE as f64 / 2.0) as f32)));
        points.len()
    })
}

/// Where the points of the last drawing are, as pairs of `f32` on a page of 640 by 640.
#[unsafe(no_mangle)]
pub extern "C" fn points() -> *const [f32; 2] {
    POINTS.with_borrow(|points| points.as_ptr())
}

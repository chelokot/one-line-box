//! The same formula for a browser, where only an ordinary compiler can bring it.
mod apart;
mod channel;
mod frame;
mod hand;
mod outline;
mod real;
mod round;
mod row;
mod style;
mod vector;

use std::cell::RefCell;

thread_local! {
    static ROTATION: RefCell<vector::Matrix> = const { RefCell::new([0.0; 9]) };
    static LINE: RefCell<Vec<hand::Dot>> = const { RefCell::new(Vec::new()) };
}

/// Where the nine numbers of the rotation have to be written.
#[unsafe(no_mangle)]
pub extern "C" fn rotation() -> *mut f64 {
    ROTATION.with_borrow_mut(|rotation| rotation.as_mut_ptr())
}

/// Draws the box and returns how many points the line has.
#[unsafe(no_mangle)]
pub extern "C" fn draw() -> usize {
    LINE.replace(ROTATION.with_borrow(outline::outline));
    LINE.with_borrow(Vec::len)
}

/// Where the points of the last line are, two numbers each.
#[unsafe(no_mangle)]
pub extern "C" fn points() -> *const hand::Dot {
    LINE.with_borrow(|line| line.as_ptr())
}

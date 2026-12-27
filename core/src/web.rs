//! The same formula for a browser, where only an ordinary compiler can bring it.
mod apart;
mod channel;
mod fill;
mod fold;
mod frame;
mod hand;
mod near;
mod outline;
mod real;
mod round;
mod row;
mod solid;
mod style;
mod untie;
mod vector;

use std::cell::RefCell;

thread_local! {
    static VIEW: RefCell<[f64; frame::NUMBERS]> = const { RefCell::new([0.0; frame::NUMBERS]) };
    static LINE: RefCell<Vec<hand::Dot>> = const { RefCell::new(Vec::new()) };
}

/// Where the numbers of the view have to be written: nine for the rotation, the zoom and the width of the sides.
#[unsafe(no_mangle)]
pub extern "C" fn view() -> *mut f64 {
    VIEW.with_borrow_mut(|view| view.as_mut_ptr())
}

/// Draws the shape with this number and returns how many points the line has. Zero is the box.
#[unsafe(no_mangle)]
pub extern "C" fn draw(shape: usize) -> usize {
    LINE.replace(outline::shape(shape, &VIEW.with_borrow(|view| (*view).into())));
    LINE.with_borrow(Vec::len)
}

/// Where the points of the last line are, two numbers each.
#[unsafe(no_mangle)]
pub extern "C" fn points() -> *const hand::Dot {
    LINE.with_borrow(|line| line.as_ptr())
}

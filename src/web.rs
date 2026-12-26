use crate::field::Field;
use crate::line::Line;
use crate::order::Order;
use crate::strokes::scene_at;
use crate::view::orient;
use std::cell::RefCell;

const PARTS: f32 = 64.0;

struct Sketch {
    field: Field,
    order: Order,
    line: Line,
    points: Vec<[f32; 2]>,
}

thread_local! {
    static SKETCH: RefCell<Sketch> = RefCell::new(Sketch { field: Field::new(), order: Order::new(), line: Line::new(), points: Vec::new() });
}

/// Draws the box and returns how many points the line has. The angles are in radians.
#[unsafe(no_mangle)]
pub extern "C" fn draw(yaw: f64, pitch: f64, roll: f64) -> usize {
    SKETCH.with_borrow_mut(|Sketch { field, order, line, points }| {
        let (frame, capsules) = scene_at(orient(yaw, pitch, roll));
        field.draw(&frame.outside, &capsules);
        order.plan(&field.ink);
        line.draw(&order.cells, &order.levels);
        points.clear();
        points.extend(line.points().map(|point| point.map(|v| v as f32 / PARTS)));
        points.len()
    })
}

/// Where the points of the last drawing are, as pairs of `f32` on a page of 640 by 640.
#[unsafe(no_mangle)]
pub extern "C" fn points() -> *const [f32; 2] {
    SKETCH.with_borrow(|sketch| sketch.points.as_ptr())
}

use crate::field::{Field, SIDE};
use crate::line::Line;
use crate::order::Order;
use crate::paint::Picture;
use crate::strokes::scene_at;
use crate::vector::Matrix;
use std::time::{Duration, Instant};

pub const STAGES: [&str; 5] = ["scene", "field", "order", "line", "paint"];

pub struct Studio {
    field: Field,
    pub order: Order,
    pub line: Line,
    pub picture: Picture,
}

impl Studio {
    pub fn new(size: usize, margin: f32) -> Self {
        Studio { field: Field::new(), order: Order::new(), line: Line::new(), picture: Picture::new(size, margin) }
    }

    pub fn draw(&mut self, matrix: Matrix) -> [Duration; STAGES.len()] {
        let begun = Instant::now();
        let (frame, capsules) = scene_at(matrix);
        let laid_out = Instant::now();
        self.field.draw(&frame.outside, &capsules);
        let filled = Instant::now();
        self.order.plan(&self.field.ink);
        let planned = Instant::now();
        self.line.draw(&self.order.cells, &self.order.levels);
        let traced = Instant::now();
        self.picture.draw(self.line.points());
        [laid_out - begun, filled - laid_out, planned - filled, traced - planned, traced.elapsed()]
    }

    pub fn svg(&self) -> String {
        let points: Vec<String> = self.line.points().map(|p| p.map(|v| format!("{:.2}", v as f32 / 64.0)).join(" ")).collect();
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {SIDE} {SIDE}\"><path fill=\"none\" stroke=\"#16161a\" stroke-width=\"1.56\" stroke-linejoin=\"round\" d=\"M{}Z\"/></svg>\n",
            points.join("L")
        )
    }
}

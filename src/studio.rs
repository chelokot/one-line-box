use crate::outline::outline;
use crate::paint::Picture;
use crate::style::{PEN, SIDE};
use crate::vector::{Matrix, Point};
use std::time::{Duration, Instant};

pub const STAGES: [&str; 2] = ["line", "paint"];

pub struct Studio {
    pub line: Vec<Point>,
    pub picture: Picture,
}

impl Studio {
    pub fn new(size: usize, margin: f32) -> Self {
        Studio { line: Vec::new(), picture: Picture::new(size, margin) }
    }

    pub fn draw(&mut self, matrix: Matrix) -> [Duration; STAGES.len()] {
        let begun = Instant::now();
        self.line = outline(&matrix);
        let traced = Instant::now();
        self.picture.draw(&self.line);
        [traced - begun, traced.elapsed()]
    }

    pub fn svg(&self) -> String {
        let points: Vec<String> = self.line.iter().map(|p| p.map(|v| format!("{:.2}", v + SIDE as f64 / 2.0)).join(" ")).collect();
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {SIDE} {SIDE}\"><path fill=\"none\" stroke=\"#16161a\" stroke-width=\"{PEN}\" stroke-linejoin=\"round\" d=\"M{}Z\"/></svg>\n",
            points.join("L")
        )
    }
}

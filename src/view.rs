use crate::vector::*;
use std::f64::consts::PI;

const X: [f64; 3] = [1.0, 0.0, 0.0];
const Y: [f64; 3] = [0.0, 1.0, 0.0];
const Z: [f64; 3] = [0.0, 0.0, 1.0];

pub fn orient(yaw: f64, pitch: f64, roll: f64) -> Matrix {
    compose(rotation(Z, roll), compose(rotation(X, pitch), rotation(Y, yaw)))
}

pub fn path(name: &str, t: f64) -> Matrix {
    let wave = |times: f64, shift: f64| (times * PI * t + shift).sin();
    match name {
        "turn" => orient(2.0 * PI * t + 0.52, 0.0, 0.0).pipe(0.5 + 0.13 * wave(4.0, 0.0), 0.06 * wave(2.0, 1.0)),
        "tumble" => orient(2.0 * PI * t + 0.6, 0.0, 0.0).pipe(0.5 + 0.32 * wave(2.0, 0.0), 0.2 * wave(2.0, 1.0)),
        "roll" => compose(rotation([0.35, 1.0, 0.3], 2.0 * PI * t), compose(rotation(X, 0.55), rotation(Y, 0.6))),
        _ => panic!("no path named {name}"),
    }
}

trait Tilt {
    fn pipe(self, pitch: f64, roll: f64) -> Matrix;
}

impl Tilt for Matrix {
    fn pipe(self, pitch: f64, roll: f64) -> Matrix {
        compose(rotation(X, pitch), compose(rotation(Z, roll), self))
    }
}

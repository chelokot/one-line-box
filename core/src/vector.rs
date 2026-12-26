pub type Point = [f64; 2];
pub type Matrix = [f64; 9];

pub fn mix(from: f64, to: f64, amount: f64) -> f64 {
    from + (to - from) * amount
}

pub fn clamp(value: f64, low: f64, high: f64) -> f64 {
    value.max(low).min(high)
}

pub fn smoothstep(low: f64, high: f64, value: f64) -> f64 {
    let t = clamp((value - low) / (high - low), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn mix_point(p: Point, q: Point, t: f64) -> Point {
    [mix(p[0], q[0], t), mix(p[1], q[1], t)]
}

pub fn minus(p: Point, q: Point) -> Point {
    [p[0] - q[0], p[1] - q[1]]
}

pub fn dot(p: Point, q: Point) -> f64 {
    p[0] * q[0] + p[1] * q[1]
}

pub fn norm(p: Point) -> f64 {
    dot(p, p).sqrt()
}

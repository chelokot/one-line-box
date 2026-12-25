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

pub fn cross(p: Point, q: Point) -> f64 {
    p[0] * q[1] - p[1] * q[0]
}

pub fn norm(p: Point) -> f64 {
    dot(p, p).sqrt()
}

pub fn segment_distance(p: Point, a: Point, b: Point) -> f64 {
    let d = minus(b, a);
    let squared = dot(d, d);
    let t = if squared > 0.0 { clamp(dot(minus(p, a), d) / squared, 0.0, 1.0) } else { 0.0 };
    norm(minus(p, mix_point(a, b, t)))
}

pub fn compose(m: Matrix, n: Matrix) -> Matrix {
    std::array::from_fn(|at| (0..3).map(|k| m[at / 3 * 3 + k] * n[k * 3 + at % 3]).sum())
}

pub fn rotation(axis: [f64; 3], angle: f64) -> Matrix {
    let length = axis.iter().map(|v| v * v).sum::<f64>().sqrt();
    let [x, y, z] = axis.map(|v| v / length);
    let (s, c) = angle.sin_cos();
    let k = 1.0 - c;
    [
        c + x * x * k, x * y * k - z * s, x * z * k + y * s,
        y * x * k + z * s, c + y * y * k, y * z * k - x * s,
        z * x * k - y * s, z * y * k + x * s, c + z * z * k,
    ]
}

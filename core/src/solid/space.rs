//! Places and directions in space.
pub type Space = [f64; 3];

pub fn plus(p: Space, q: Space) -> Space {
    std::array::from_fn(|n| p[n] + q[n])
}

pub fn minus(p: Space, q: Space) -> Space {
    std::array::from_fn(|n| p[n] - q[n])
}

pub fn scaled(p: Space, by: f64) -> Space {
    p.map(|v| v * by)
}

pub fn dot(p: Space, q: Space) -> f64 {
    p[0] * q[0] + p[1] * q[1] + p[2] * q[2]
}

pub fn cross(p: Space, q: Space) -> Space {
    [p[1] * q[2] - p[2] * q[1], p[2] * q[0] - p[0] * q[2], p[0] * q[1] - p[1] * q[0]]
}

pub fn norm(p: Space) -> f64 {
    dot(p, p).sqrt()
}

pub fn unit(p: Space) -> Space {
    scaled(p, 1.0 / norm(p))
}

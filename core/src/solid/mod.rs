//! Everything that is not a box: any shape made of a bar that turns through space. Only what the eye sees of it is drawn.
mod map;
mod shape;
mod space;
mod way;

#[cfg(test)]
pub use way::is_whole;
pub use way::way;

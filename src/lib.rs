mod channel;
#[cfg(target_arch = "x86_64")]
pub mod film;
mod frame;
#[cfg(target_arch = "x86_64")]
pub mod goal;
pub mod measure;
mod outline;
#[cfg(target_arch = "x86_64")]
mod paint;
mod real;
mod round;
mod row;
#[cfg(target_arch = "x86_64")]
pub mod studio;
mod style;
pub mod vector;
pub mod view;
#[cfg(test)]
mod order;
#[cfg(test)]
mod walls;
#[cfg(target_arch = "wasm32")]
mod web;

pub use outline::outline;

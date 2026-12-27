//! Draws a box as one closed line. Reads views, fourteen numbers of eight bytes each: the rotation row by row, the zoom, the width of the sides,
//! and how long the box is along each of its three axes.
//! Answers each of them with the number of points of the line and then with these points.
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

#[cfg(test)]
mod crossings;
#[cfg(test)]
mod measure;
#[cfg(test)]
mod forks;
#[cfg(test)]
mod shapes;

use std::io::{Read, Write};

const NUMBER: usize = 8;

fn main() {
    let shape = std::env::args().nth(1).map_or(0, |shape| shape.parse().unwrap());
    let (mut views, mut lines) = (std::io::stdin().lock(), std::io::stdout().lock());
    let mut view = [0; frame::NUMBERS * NUMBER];
    let mut answer = Vec::new();
    while views.read_exact(&mut view).is_ok() {
        let numbers: [f64; frame::NUMBERS] = std::array::from_fn(|n| f64::from_le_bytes(std::array::from_fn(|byte| view[n * NUMBER + byte])));
        let line = outline::shape(shape, &numbers.into());
        answer.clear();
        answer.extend((line.len() as u64).to_le_bytes());
        line.iter().flatten().for_each(|v| answer.extend(v.to_le_bytes()));
        if lines.write_all(&answer).and_then(|()| lines.flush()).is_err() {
            break;
        }
    }
}

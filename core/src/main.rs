//! Draws a box as one closed line. Reads rotations, nine numbers of eight bytes each, row by row.
//! Answers each of them with the number of points of the line and then with these points.
mod apart;
mod channel;
mod frame;
mod hand;
mod outline;
mod real;
mod round;
mod row;
mod style;
mod vector;

#[cfg(test)]
mod measure;
#[cfg(test)]
mod forks;

use std::io::{Read, Write};

const NUMBER: usize = 8;

fn main() {
    let (mut rotations, mut lines) = (std::io::stdin().lock(), std::io::stdout().lock());
    let mut rotation = [0; 9 * NUMBER];
    let mut answer = Vec::new();
    while rotations.read_exact(&mut rotation).is_ok() {
        let line = outline::outline(&std::array::from_fn(|n| f64::from_le_bytes(std::array::from_fn(|byte| rotation[n * NUMBER + byte]))));
        answer.clear();
        answer.extend((line.len() as u64).to_le_bytes());
        line.iter().flatten().for_each(|v| answer.extend(v.to_le_bytes()));
        if lines.write_all(&answer).and_then(|()| lines.flush()).is_err() {
            break;
        }
    }
}

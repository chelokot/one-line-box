//! The hand that draws the line.
//!
//! No stroke is quite like the one before it, no line is quite straight, and the pen is never equally heavy. All of this comes from waves
//! over the numbers that say where a stroke stands and where its row lies. So a stroke keeps its own look while the box turns,
//! and changes it slowly, and nothing here can jump.
use crate::real::Real;
use crate::round::Round;
use crate::style::*;
use crate::vector::*;

/// A place on the line, and how thick the line is there.
pub type Dot = [f64; 3];

/// How a stroke is different from the ones around it. Everything goes from minus one to one.
#[derive(Clone, Copy)]
pub enum Look {
    Short,
    Full,
    Tilt,
    Bow,
    /// How heavy the pen is on the way there, at the tip and on the way back.
    There,
    Tip,
    Back,
}

/// How many waves there are from one stroke to the next, over the page across the row, and over the direction of the row.
/// The last number moves the waves of every look away from those of the others.
const STROKES: [[f64; 6]; 3] = [
    [0.4142, 0.0061, -0.0047, 0.31, 0.23, 0.6180],
    [0.2679, -0.0043, 0.0066, -0.27, 0.36, 0.7549],
    [0.1213, 0.0052, 0.0039, 0.19, -0.29, 0.5698],
];

/// The look of the stroke with this number in a row that lies there and runs there.
pub fn look(which: Look, number: Real, [x, y, run, rise]: [Real; 4]) -> Real {
    let waves = STROKES.map(|[often, over, down, turn, tilt, apart]| {
        (number * often + x * over + y * down + run * turn + rise * tilt + which as usize as f64 * apart).wave()
    });
    waves.into_iter().sum::<Real>() * (1.0 / 1.8)
}

/// How the paper is under the pen: each wave with its direction and with what it does to the place and to the thickness of the line.
/// They are so long and so flat that two places never change their order, so the line does not touch itself because of them.
const PAPER: [[f64; 6]; 4] = [
    [0.0157, 0.0091, 0.13, 0.55, -0.45, 0.03],
    [-0.0083, 0.0192, 0.57, 0.50, 0.55, 0.03],
    [0.0262, -0.0171, 0.29, -0.30, -0.35, 0.02],
    [0.0151, 0.0334, 0.83, 0.32, -0.22, 0.02],
];

/// The line as it lies on the page.
pub fn drawn(line: &[Round]) -> Vec<Dot> {
    line.iter()
        .map(|round| {
            let [x, y, ink] = round.place;
            let [along, down] = round.speed;
            // Where the line bends its middle is slower than the pen, and the pen leaves more ink there.
            let bend = 1.0 - norm(round.speed);
            let fall = (along * along - down * down) * FALL[0] + 2.0 * along * down * FALL[1];
            let sum = PAPER.iter().fold([0.0; 3], |sum, [over, below, shift, aside, under, heavy]| {
                let now = wave(x * over + y * below + shift);
                [sum[0] + aside * now, sum[1] + under * now, sum[2] + heavy * now]
            });
            [x + sum[0], y + sum[1], PEN * (LIGHT + ink + sum[2] + bend * BLOT - fall)]
        })
        .collect()
}

mod bends;
mod field;
mod film;
mod frame;
mod lanes;
mod line;
mod links;
mod order;
mod paint;
mod pockets;
mod ribbons;
mod strokes;
mod studio;
mod style;
mod vector;
mod view;

use std::time::Duration;
use studio::{STAGES, Studio};

const REPEATS: usize = 7;
const TIMED: usize = 100;

fn seen_from(view: &str) -> vector::Matrix {
    if let Some((name, t)) = view.split_once('@') {
        return view::path(name, t.parse().unwrap());
    }
    let angles: Vec<f64> = view.split(',').map(|v| v.parse::<f64>().unwrap().to_radians()).collect();
    view::orient(angles[0], angles[1], angles.get(2).copied().unwrap_or(0.0))
}

fn sheet(output: &str, columns: usize, size: usize, views: &[&str]) {
    let mut studio = Studio::new(size, 1.0);
    let rows = views.len().div_ceil(columns);
    let mut sheet = vec![255; rows * columns * size * size * 3];
    for (n, view) in views.iter().enumerate() {
        studio.draw(seen_from(view));
        for (y, row) in studio.picture.rgb().chunks_exact(size * 3).enumerate() {
            let to = ((n / columns * size + y) * columns + n % columns) * size * 3;
            sheet[to..][..size * 3].copy_from_slice(row);
        }
    }
    let header = format!("P6\n{} {}\n255\n", columns * size, rows * size);
    std::fs::write(output, [header.as_bytes(), &sheet].concat()).unwrap();
}

fn time(name: &str) {
    let mut studio = Studio::new(1080, 1.0);
    let mut spent = [Duration::ZERO; STAGES.len()];
    for n in 0..TIMED {
        let runs: [_; REPEATS] = std::array::from_fn(|_| studio.draw(view::path(name, n as f64 / TIMED as f64)));
        spent = std::array::from_fn(|stage| spent[stage] + runs.iter().map(|run| run[stage]).min().unwrap());
    }
    for (stage, sum) in STAGES.iter().zip(spent) {
        println!("{stage}: {:?}", sum / TIMED as u32);
    }
    println!("a frame: {:?}", spent.iter().sum::<Duration>() / TIMED as u32);
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match words[..] {
        ["film", output, path, seconds, rate, size] => film::film(output, path, seconds.parse().unwrap(), rate.parse().unwrap(), size.parse().unwrap()),
        ["sheet", output, columns, size, ref views @ ..] => sheet(output, columns.parse().unwrap(), size.parse().unwrap(), views),
        ["svg", output, view] => {
            let mut studio = Studio::new(1080, 1.0);
            studio.draw(seen_from(view));
            std::fs::write(output, studio.svg()).unwrap();
        }
        ["time", path] => time(path),
        _ => {
            eprintln!("film out.mp4 PATH SECONDS RATE SIZE | sheet out.ppm COLUMNS SIZE VIEW... | svg out.svg VIEW | time PATH");
            eprintln!("PATH is turn, tumble or roll. VIEW is yaw,pitch[,roll] in degrees, or PATH@0.25");
            std::process::exit(2);
        }
    }
}

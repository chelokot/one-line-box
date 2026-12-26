use one_line_box::studio::{STAGES, Studio};
use one_line_box::{film, measure, vector, view};
use std::time::Duration;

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

fn check(first: usize, count: usize) {
    let orders = measure::orders(first, count);
    let crossed: Vec<usize> = (0..count).filter(|&n| orders[n].crossings > 0).collect();
    println!("{} of {count} views cross themselves {:?}", crossed.len(), &crossed[..crossed.len().min(8)]);
    let mut narrow: Vec<(f64, usize)> = orders.iter().enumerate().map(|(n, order)| (order.gap, n)).collect();
    narrow.sort_by(|a, b| a.0.total_cmp(&b.0));
    for share in [0.0, 0.0001, 0.001, 0.01, 0.1, 0.5] {
        let (gap, n) = narrow[(share * count as f64) as usize];
        println!("narrowest gap, all but {:.2}% have more: {gap:.2} in view {}", share * 100.0, first + n);
    }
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
        ["check", first, count] => check(first.parse().unwrap(), count.parse().unwrap()),
        _ => {
            eprintln!("film out.mp4 PATH SECONDS RATE SIZE | sheet out.ppm COLUMNS SIZE VIEW... | svg out.svg VIEW | time PATH | check FIRST COUNT");
            eprintln!("PATH is turn, tumble or roll. VIEW is yaw,pitch[,roll] in degrees, or PATH@0.25. FIRST is the number of the first random view");
            std::process::exit(2);
        }
    }
}

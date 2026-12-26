mod bends;
mod field;
mod frame;
mod lanes;
mod line;
mod links;
mod order;
mod paint;
mod ribbons;
mod strokes;
mod style;
mod vector;
mod view;

use std::time::{Duration, Instant};

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments[0].as_str() {
        "sheet" => {
            let (columns, size): (usize, usize) = (arguments[2].parse().unwrap(), arguments[3].parse().unwrap());
            let mut field = field::Field::new();
            let mut order = order::Order::new();
            let mut line = line::Line::new();
            let mut picture = paint::Picture::new(size, 1.0);
            let views = &arguments[4..];
            let rows = views.len().div_ceil(columns);
            let mut sheet = vec![255u8; rows * columns * size * size * 3];
            for (n, view) in views.iter().enumerate() {
                let matrix = if let Some((name, t)) = view.split_once('@') {
                    view::path(name, t.parse().unwrap())
                } else {
                    let angles: Vec<f64> = view.split(',').map(|v| v.parse::<f64>().unwrap().to_radians()).collect();
                    view::orient(angles[0], angles[1], angles.get(2).copied().unwrap_or(0.0))
                };
                let (frame, capsules) = strokes::scene_at(matrix);
                field.draw(&frame.outside, &capsules);
                order.plan(&field.ink);
                line.draw(&order.cells, &order.levels);
                picture.draw(line.points());
                let rgb = picture.rgb();
                for y in 0..size {
                    let to = ((n / columns * size + y) * columns * size + n % columns * size) * 3;
                    sheet[to..to + size * 3].copy_from_slice(&rgb[y * size * 3..][..size * 3]);
                }
            }
            let header = format!("P6\n{} {}\n255\n", columns * size, rows * size);
            std::fs::write(&arguments[1], [header.as_bytes(), &sheet].concat()).unwrap();
        }
        "time" => {
            let (count, repeats) = (100, 7);
            let mut spent = [Duration::ZERO; 5];
            let mut field = field::Field::new();
            let mut order = order::Order::new();
            let mut line = line::Line::new();
            let mut picture = paint::Picture::new(1080, 0.92);
            let mut yuv = Vec::new();
            for n in 0..count {
                let mut best = [Duration::MAX; 5];
                for _ in 0..repeats {
                    let mut marks = [Instant::now(); 6];
                    let (frame, capsules) = strokes::scene_at(view::path(&arguments[1], n as f64 / count as f64));
                    marks[1] = Instant::now();
                    field.draw(&frame.outside, &capsules);
                    marks[2] = Instant::now();
                    order.plan(&field.ink);
                    marks[3] = Instant::now();
                    line.draw(&order.cells, &order.levels);
                    marks[4] = Instant::now();
                    picture.draw(line.points());
                    picture.yuv(&mut yuv);
                    marks[5] = Instant::now();
                    best = std::array::from_fn(|n| best[n].min(marks[n + 1] - marks[n]));
                }
                spent = std::array::from_fn(|n| spent[n] + best[n]);
            }
            println!("scene, field, order, line, paint: {:?}, total {:?}", spent.map(|sum| sum / count), spent.iter().sum::<Duration>() / count);
        }
        other => panic!("unknown command {other}"),
    }
}

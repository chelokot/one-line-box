mod bends;
mod field;
mod frame;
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
                order.plan(&mut field.ink);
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
            let count = 200;
            let mut spent = [Duration::ZERO; 5];
            let mut field = field::Field::new();
            let mut order = order::Order::new();
            let mut line = line::Line::new();
            let mut picture = paint::Picture::new(1080, 0.92);
            let mut points = 0;
            for n in 0..count {
                let begun = Instant::now();
                let (frame, capsules) = strokes::scene_at(view::path(&arguments[1], n as f64 / count as f64));
                let drawn = Instant::now();
                field.draw(&frame.outside, &capsules);
                let laid = Instant::now();
                order.plan(&mut field.ink);
                let planned = Instant::now();
                line.draw(&order.cells, &order.levels);
                let traced = Instant::now();
                picture.draw(line.points());
                let yuv = picture.yuv();
                points += line.points().len() + yuv.len() % 2;
                let done = Instant::now();
                for (sum, span) in spent.iter_mut().zip([drawn - begun, laid - drawn, planned - laid, traced - planned, done - traced]) {
                    *sum += span;
                }
            }
            println!("scene, field, order, line, paint: {:?}, total {:?}, {} points", spent.map(|sum| sum / count), spent.iter().sum::<Duration>() / count, points / count as usize);
        }
        other => panic!("unknown command {other}"),
    }
}

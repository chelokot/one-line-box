use crate::studio::Studio;
use crate::view::path;
use std::collections::BTreeMap;
use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::mpsc::sync_channel;
use std::thread::{available_parallelism, scope};

const MARGIN: f32 = 0.92;

pub fn film(output: &str, name: &str, seconds: f64, rate: usize, size: usize) {
    let total = (seconds * rate as f64).round() as usize;
    let mut encoder = Command::new("ffmpeg")
        .args(["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "yuv420p"])
        .args(["-s", &format!("{size}x{size}"), "-r", &rate.to_string(), "-i", "-"])
        .args(["-c:v", "libopenh264", "-b:v", "9M", "-movflags", "+faststart", output])
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    let mut pipe = encoder.stdin.take().unwrap();
    let workers = available_parallelism().unwrap().get().min(8);
    let next = AtomicUsize::new(0);
    let (send, receive) = sync_channel(workers);
    scope(|threads| {
        for _ in 0..workers {
            let (send, next) = (send.clone(), &next);
            threads.spawn(move || {
                let mut studio = Studio::new(size, MARGIN);
                loop {
                    let frame = next.fetch_add(1, Relaxed);
                    if frame >= total {
                        break;
                    }
                    studio.draw(path(name, frame as f64 / total as f64));
                    send.send((frame, studio.picture.yuv())).unwrap();
                }
            });
        }
        drop(send);
        let mut early = BTreeMap::new();
        let mut written = 0;
        for (frame, picture) in receive {
            early.insert(frame, picture);
            while let Some(picture) = early.remove(&written) {
                pipe.write_all(&picture).unwrap();
                written += 1;
            }
        }
    });
    drop(pipe);
    assert!(encoder.wait().unwrap().success());
}

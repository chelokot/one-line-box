use std::{env, fs, path::Path};

const KERNEL: &str = "kernel/src/main.rt";
const ONLY_RATTLE: [&str; 4] = ["#![targets", "#[total]", "requires ", "ensures "];

fn main() {
    println!("cargo:rerun-if-changed={KERNEL}");
    let kernel = fs::read_to_string(KERNEL).unwrap();
    let rust: Vec<&str> = kernel.lines().filter(|line| !ONLY_RATTLE.iter().any(|start| line.trim_start().starts_with(start))).collect();
    let target = Path::new(&env::var("OUT_DIR").unwrap()).join("kernel.rs");
    fs::write(target, rust.join("\n").replace("\nfn draw(", "\npub fn draw(")).unwrap();
}

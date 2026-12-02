use std::{fs, time::Instant};

pub mod days;

pub struct Day {
    n: u8,
    part: u8,
    example: bool,
    solve: fn(&str) -> i32,
}

pub fn print_result(d: &Day) {
    let suffix = if d.example { "_example" } else { "" };
    let path = format!("./resources/input{:0>2}{suffix}", d.n);
    let input = fs::read_to_string(path).unwrap();
    let now = Instant::now();
    let result = (d.solve)(&input);

    println!(
        "Day {} Part {}: {} ({:?})",
        d.n,
        d.part,
        result,
        now.elapsed()
    );
}

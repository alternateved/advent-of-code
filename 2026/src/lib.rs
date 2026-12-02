use std::{fs, time::Instant};

pub mod days;

pub struct Day {
    n: u8,
    part: u8,
    example: bool,
    solve: fn(&str) -> i32,
}

pub fn print_result(d: &Day) {
    let input = read_input(d.n, d.example);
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

pub fn read_input(day: u8, example: bool) -> String {
    let suffix = if example { "_example" } else { "" };
    let path = format!("./resources/input{:0>2}{suffix}", day);

    fs::read_to_string(path).unwrap()
}

use std::{fs, time::Instant};

use aoc_2026::days::day01;

fn main() {
    let day = 1;
    let now = Instant::now();
    let input01 = fs::read_to_string("./resources/input01").unwrap();
    let result = day01::part1(&input01);

    println!("Day {day} Part 1: {result} ({:?})", now.elapsed());

    let day = 1;
    let now = Instant::now();
    let input01 = fs::read_to_string("./resources/input01").unwrap();
    let result = day01::part2(&input01);

    println!("Day {day} Part 2: {result} ({:?})", now.elapsed());
}

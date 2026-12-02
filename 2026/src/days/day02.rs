use std::cmp::Reverse;

const WAYPOINTS: &str = "oygbvr";

fn calculate_distance(mut program: impl Iterator<Item = char>) -> i32 {
    let mut distance = 0;
    let mut step = 1;
    let mut s = program.next().unwrap();

    for c in WAYPOINTS.chars().cycle() {
        if c == s {
            distance += step;
            step = 1;
            s = match program.next() {
                Some(next) => next,
                None => break,
            };
        } else {
            step += 1;
        }
    }

    distance
}

pub fn part1(input: &str) -> i32 {
    calculate_distance(input.trim().chars())
}

pub fn part2(input: &str) -> i32 {
    let color_distance = |c: char| WAYPOINTS.find(c).unwrap();
    let mut steps: Vec<_> = input.trim().chars().collect();
    steps.sort_unstable_by_key(|&c| Reverse(color_distance(c)));

    calculate_distance(steps.into_iter())
}

use crate::Day;

pub mod day01;

pub const DAYS: &[Day] = &[
    Day {
        n: 1,
        part: 1,
        example: false,
        solve: day01::part1,
    },
    Day {
        n: 1,
        part: 2,
        example: false,
        solve: day01::part2,
    },
];

use crate::Day;

pub mod day01;
pub mod day02;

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
    Day {
        n: 2,
        part: 1,
        example: false,
        solve: day02::part1,
    },
    Day {
        n: 2,
        part: 2,
        example: false,
        solve: day02::part2,
    },
];

use crate::Day;

pub mod day01;
pub mod day02;
pub mod day03;
pub mod day04;
pub mod day05;
pub mod day06;
pub mod day07;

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
    Day {
        n: 3,
        part: 1,
        example: false,
        solve: day03::part1,
    },
    Day {
        n: 3,
        part: 2,
        example: false,
        solve: day03::part2,
    },
    Day {
        n: 4,
        part: 1,
        example: false,
        solve: day04::part1,
    },
    Day {
        n: 4,
        part: 2,
        example: false,
        solve: day04::part2,
    },
    Day {
        n: 5,
        part: 1,
        example: false,
        solve: day05::part1,
    },
    Day {
        n: 5,
        part: 2,
        example: false,
        solve: day05::part2,
    },
    Day {
        n: 6,
        part: 1,
        example: false,
        solve: day06::part1,
    },
    Day {
        n: 6,
        part: 2,
        example: false,
        solve: day06::part2,
    },
    Day {
        n: 7,
        part: 1,
        example: false,
        solve: day07::part1,
    },
    Day {
        n: 7,
        part: 2,
        example: false,
        solve: day07::part2,
    },
];

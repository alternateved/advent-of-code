use std::{collections::HashSet, num::ParseIntError, str::FromStr};

#[derive(Debug)]
enum Op {
    Set(i32),
    Multiply(i32),
    Divide(i32),
    Replace(i32, i32),
    Oct,
    Bksp,
}

impl Op {
    fn run(&self, x: i32) -> i32 {
        match self {
            Op::Set(n) => format!("{x}{n}").parse().unwrap(),
            Op::Multiply(n) => x * n,
            Op::Divide(n) => x / n,
            Op::Replace(a, b) => x
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Op::Oct => format!("{x:o}").parse().unwrap(),
            Op::Bksp => {
                if x < 10 {
                    0
                } else {
                    let s = x.to_string();
                    let mut new = s.chars();
                    new.next_back();
                    new.as_str().parse().unwrap()
                }
            }
        }
    }
}

impl FromStr for Op {
    type Err = ParseOpError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .ok_or(ParseOpError)?;

        if s == "oct" {
            return Ok(Op::Oct);
        }

        if s == "bksp" {
            return Ok(Op::Bksp);
        }

        if let Some(n) = s.strip_prefix('*') {
            return Ok(Op::Multiply(n.parse()?));
        }

        if let Some(n) = s.strip_prefix('/') {
            return Ok(Op::Divide(n.parse()?));
        }

        match s.split_once("->") {
            Some((from, to)) => Ok(Op::Replace(from.parse()?, to.parse()?)),
            None => Ok(Op::Set(s.parse()?)),
        }
    }
}

#[derive(Debug)]
struct ParseOpError;

impl From<ParseIntError> for ParseOpError {
    fn from(_: ParseIntError) -> Self {
        ParseOpError
    }
}

fn parse_operations(input: &str) -> Vec<Op> {
    input
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<Vec<_>, _>>()
        .unwrap()
}

fn reachable_numbers(operations: &[Op], limit: bool) -> HashSet<i32> {
    let max_depth = if limit { 3 } else { usize::MAX };
    let mut numbers = HashSet::new();
    let mut current = vec![0];

    for _ in 0..max_depth {
        let mut next = Vec::new();

        for x in current {
            for op in operations {
                let y = op.run(x);

                if y < 10_000 && numbers.insert(y) {
                    next.push(y);
                }
            }
        }

        if next.is_empty() {
            break;
        }

        current = next;
    }

    numbers
}

pub fn part1(input: &str) -> i32 {
    let operations = parse_operations(input);
    let numbers = reachable_numbers(&operations, true);
    numbers.iter().sum()
}

pub fn part2(input: &str) -> i32 {
    let operations = parse_operations(input);
    let numbers = reachable_numbers(&operations, false);
    numbers.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_input;

    #[test]
    fn part1_example() {
        let input = read_input(5, true);
        let result = part1(&input);
        assert_eq!(result, 4268);
    }

    #[test]
    fn part1_input() {
        let input = read_input(5, false);
        let result = part1(&input);
        assert_eq!(result, 26341);
    }

    #[test]
    fn part2_example() {
        let input = read_input(5, true);
        let result = part2(&input);
        assert_eq!(result, 35332647);
    }

    #[test]
    fn part2_input() {
        let input = read_input(5, false);
        let result = part2(&input);
        assert_eq!(result, 40190719);
    }
}

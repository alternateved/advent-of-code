use std::collections::HashSet;

enum Op {
    Set(i32),
    Multiply(i32),
    Divide(i32),
    Replace(i32, i32),
    Oct,
    Bksp,
}

fn parse_operations(input: &str) -> Vec<Op> {
    input
        .split_whitespace()
        .map(|tok| {
            let mut it = tok.chars();
            it.next();
            it.next_back();

            let inner = it.as_str();
            match inner.chars().next() {
                Some('*') => Op::Multiply(inner[1..].parse().unwrap()),
                Some('/') => Op::Divide(inner[1..].parse().unwrap()),
                Some('o') => Op::Oct,
                Some('b') => Op::Bksp,
                _ => match inner.split_once("->") {
                    Some((from, to)) => Op::Replace(from.parse().unwrap(), to.parse().unwrap()),
                    None => Op::Set(inner.parse().unwrap()),
                },
            }
        })
        .collect()
}

fn run_operation(v: i32, op: &Op) -> i32 {
    match *op {
        Op::Set(n) => {
            if v == 0 {
                n
            } else {
                format!("{v}{n}").parse().unwrap()
            }
        }
        Op::Multiply(n) => v * n,
        Op::Divide(n) => v / n,
        Op::Replace(a, b) => v
            .to_string()
            .replace(a.to_string().as_str(), b.to_string().as_str())
            .parse()
            .unwrap(),
        Op::Oct => format!("{v:o}").parse().unwrap(),
        Op::Bksp => {
            if v == 0 || v < 10 {
                0
            } else {
                let s = v.to_string();
                let mut new = s.chars();
                new.next_back();
                new.as_str().parse().unwrap()
            }
        }
    }
}

fn reachable_numbers(operations: &Vec<Op>, limit: bool) -> HashSet<i32> {
    let mut numbers = HashSet::new();
    let mut current = vec![0];
    let mut i = 0;

    loop {
        if limit && i == 3 {
            break;
        }

        let mut next = Vec::new();

        for x in current {
            for op in operations {
                let y = run_operation(x, op);
                let digits = y.to_string().len();

                if digits <= 4 && numbers.insert(y) {
                    next.push(y);
                }
            }
        }

        if next.is_empty() {
            break;
        }

        current = next;
        i += 1;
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

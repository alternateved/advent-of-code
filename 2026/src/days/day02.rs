use std::cmp::Reverse;

const WAYPOINTS: &str = "oygbvr";

fn calculate_distance(mut program: impl Iterator<Item = u8>) -> i32 {
    let mut distance = 0;
    let mut step = 1;
    let mut s = program.next().unwrap();

    for c in WAYPOINTS.bytes().cycle() {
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
    calculate_distance(input.trim().bytes())
}

pub fn part2(input: &str) -> i32 {
    let color_distance = |c| WAYPOINTS.bytes().position(|b| b == c);
    let mut steps: Vec<_> = input.trim().bytes().collect();
    steps.sort_unstable_by_key(|&c| Reverse(color_distance(c)));

    calculate_distance(steps.into_iter())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_input;

    #[test]
    fn part1_example() {
        let input = read_input(2, true);
        let result = part1(&input);
        assert_eq!(result, 16);
    }

    #[test]
    fn part1_input() {
        let input = read_input(2, false);
        let result = part1(&input);
        assert_eq!(result, 3397);
    }

    #[test]
    fn part2_example() {
        let input = read_input(2, true);
        let result = part2(&input);
        assert_eq!(result, 25);
    }

    #[test]
    fn part2_input() {
        let input = read_input(2, false);
        let result = part2(&input);
        assert_eq!(result, 5515);
    }
}

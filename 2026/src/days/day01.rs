use std::{cmp::Ordering, collections::HashMap};

fn product_of_ids(input: &str, compare: impl FnMut(&(i32, i32), &(i32, i32)) -> Ordering) -> i32 {
    let mut ids = HashMap::new();

    for raw in input.lines() {
        let id: i32 = raw.parse().unwrap();
        *ids.entry(id).or_insert(0) += 1;
    }

    let mut counts: Vec<_> = ids.into_iter().collect();
    counts.select_nth_unstable_by(2, compare);

    counts[..3].iter().map(|&(id, _)| id).product()
}

pub fn part1(input: &str) -> i32 {
    product_of_ids(input, |(_, a), (_, b)| b.cmp(a))
}

pub fn part2(input: &str) -> i32 {
    product_of_ids(input, |(_, a), (_, b)| a.cmp(b))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_input;

    #[test]
    fn part1_example() {
        let input = read_input(1, true);
        let result = part1(&input);
        assert_eq!(result, 186276);
    }

    #[test]
    fn part1_input() {
        let input = read_input(1, false);
        let result = part1(&input);
        assert_eq!(result, 114404778);
    }

    #[test]
    fn part2_example() {
        let input = read_input(1, true);
        let result = part2(&input);
        assert_eq!(result, 193050);
    }

    #[test]
    fn part2_input() {
        let input = read_input(1, false);
        let result = part2(&input);
        assert_eq!(result, 301848182);
    }
}

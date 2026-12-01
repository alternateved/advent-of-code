use std::{cmp::Ordering, collections::HashMap};

fn product_of_ids(input: &str, compare: impl FnMut(&(i32, i32), &(i32, i32)) -> Ordering) -> i32 {
    let mut ids = HashMap::new();

    for raw in input.split_whitespace() {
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

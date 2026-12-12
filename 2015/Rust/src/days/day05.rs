use std::collections::HashSet;

const VOWELS: &[u8] = b"aeiou";
const BAD: [&[u8]; 4] = [b"ab", b"cd", b"pq", b"xy"];

fn is_nice(line: &str) -> bool {
    let bytes = line.as_bytes();
    !bytes.windows(2).any(|w| BAD.contains(&w))
        && bytes.windows(2).any(|w| w[0] == w[1])
        && bytes.iter().filter(|b| VOWELS.contains(b)).take(3).count() == 3
}

fn is_more_nice(line: &str) -> bool {
    let bytes = line.as_bytes();
    let mut pairs = HashSet::new();

    bytes.windows(3).any(|w| w[0] == w[2])
        && bytes
            .windows(2)
            .zip(bytes.windows(2).skip(1))
            .any(|(prev, cur)| {
                if pairs.contains(cur) {
                    return true;
                }
                pairs.insert(prev);
                false
            })
}

pub fn part1(input: &str) -> i32 {
    input.lines().filter(|l| is_nice(l)).count() as i32
}

pub fn part2(input: &str) -> i32 {
    input.lines().filter(|l| is_more_nice(l)).count() as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_input;

    #[test]
    fn part1_input() {
        let input = read_input(5, false);
        let result = part1(&input);
        assert_eq!(result, 255);
    }

    #[test]
    fn part2_input() {
        let input = read_input(5, false);
        let result = part2(&input);
        assert_eq!(result, 55);
    }
}

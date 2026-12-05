use std::str;

fn count_instructions(line: &str) -> usize {
    let bytes = line.as_bytes();
    let n = bytes.len();

    'p: for l in 1..=n {
        for r in 0..l {
            let mut seen: Option<u8> = None;

            for &b in bytes[r..].iter().step_by(l) {
                if b == b'?' {
                    continue;
                }
                match seen {
                    None => seen = Some(b),
                    Some(x) if x != b => continue 'p,
                    _ => {}
                }
            }
        }
        return l;
    }
    n
}

pub fn part1(input: &str) -> i32 {
    input.lines().map(|l| count_instructions(l) as i32).sum()
}

pub fn part2(input: &str) -> i32 {
    count_instructions(&input.replace('\n', "")) as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_input;

    #[test]
    fn part1_example() {
        let input = read_input(4, true);
        let result = part1(&input);
        assert_eq!(result, 16);
    }

    #[test]
    fn part1_input() {
        let input = read_input(4, false);
        let result = part1(&input);
        assert_eq!(result, 7947);
    }

    #[test]
    fn part2_example() {
        let input = read_input(4, true);
        let result = part2(&input);
        assert_eq!(result, 29);
    }

    #[test]
    fn part2_input() {
        let input = read_input(4, false);
        let result = part2(&input);
        assert_eq!(result, 1759);
    }
}

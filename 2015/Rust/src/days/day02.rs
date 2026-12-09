struct Present(u32, u32, u32);

impl Present {
    fn parse(line: &str) -> Self {
        let mut it = line.split('x').map(|n| n.parse().unwrap());
        let mut d = [it.next().unwrap(), it.next().unwrap(), it.next().unwrap()];
        d.sort_unstable();
        Self(d[0], d[1], d[2])
    }

    fn ribbon(&self) -> u32 {
        let Self(a, b, c) = *self;
        2 * (a + b) + a * b * c
    }

    fn paper(&self) -> u32 {
        let Self(a, b, c) = *self;
        2 * (a * b + b * c + c * a) + a * b
    }
}

pub fn part1(input: &str) -> i32 {
    input
        .lines()
        .map(|l| Present::parse(l).paper() as i32)
        .sum()
}

pub fn part2(input: &str) -> i32 {
    input
        .lines()
        .map(|l| Present::parse(l).ribbon() as i32)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_input;

    #[test]
    fn part1_input() {
        let input = read_input(2, false);
        let result = part1(&input);
        assert_eq!(result, 1598415);
    }

    #[test]
    fn part2_input() {
        let input = read_input(2, false);
        let result = part2(&input);
        assert_eq!(result, 3812909);
    }
}

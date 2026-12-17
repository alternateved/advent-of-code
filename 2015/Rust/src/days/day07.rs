pub fn part1(input: &str) -> i32 {
    0
}

pub fn part2(input: &str) -> i32 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_input;

    #[test]
    fn part1_input() {
        let input = read_input(6, false);
        let result = part1(&input);
        assert_eq!(result, 377891);
    }

    #[test]
    fn part2_input() {
        let input = read_input(6, false);
        let result = part2(&input);
        assert_eq!(result, 14110788);
    }
}

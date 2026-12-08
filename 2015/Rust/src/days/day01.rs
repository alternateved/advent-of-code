pub fn part1(input: &str) -> i32 {
    input.bytes().fold(0, |acc, b| match b {
        b'(' => acc + 1,
        b')' => acc - 1,
        _ => acc,
    })
}

pub fn part2(input: &str) -> i32 {
    let mut floor = 0;
    input
        .bytes()
        .position(|b| {
            match b {
                b'(' => floor += 1,
                b')' => floor -= 1,
                _ => {}
            }
            floor == -1
        })
        .map(|i| i as i32)
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_input;

    #[test]
    fn part1_input() {
        let input = read_input(1, false);
        let result = part1(&input);
        assert_eq!(result, 232);
    }

    #[test]
    fn part2_input() {
        let input = read_input(1, false);
        let result = part2(&input);
        assert_eq!(result, 1782);
    }
}

use std::io::Write;

fn find_suffix(input: &str, zeros: u32) -> i32 {
    let zero_bits = 4 * zeros;
    let mut context = md5::Context::new();
    context.consume(input);

    (0..)
        .find(|n| {
            let mut ctx = context.clone();
            let _ = write!(ctx, "{n}");
            let hash = ctx.finalize();
            let bits = u128::from_be_bytes(hash.0);
            bits.leading_zeros() >= zero_bits
        })
        .unwrap()
}

pub fn part1(input: &str) -> i32 {
    find_suffix(input.trim(), 5)
}

pub fn part2(input: &str) -> i32 {
    find_suffix(input.trim(), 6)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_input;

    #[test]
    fn part1_input() {
        let input = read_input(4, false);
        let result = part1(&input);
        assert_eq!(result, 282749);
    }

    #[test]
    fn part2_input() {
        let input = read_input(4, false);
        let result = part2(&input);
        assert_eq!(result, 9962624);
    }
}

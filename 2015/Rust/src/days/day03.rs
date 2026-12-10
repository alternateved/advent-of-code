use std::{collections::HashSet, iter};

type Pos = (i32, i32);

fn direction(b: u8) -> Pos {
    match b {
        b'^' => (0, -1),
        b'v' => (0, 1),
        b'>' => (1, 0),
        b'<' => (-1, 0),
        _ => (0, 0),
    }
}

fn step(pos: Pos, dir: u8) -> Pos {
    let (x, y) = direction(dir);
    (pos.0 + x, pos.1 + y)
}

fn visit(dirs: impl Iterator<Item = u8>) -> HashSet<Pos> {
    iter::once((0, 0))
        .chain(dirs.scan((0, 0), |pos, b| {
            *pos = step(*pos, b);
            Some(*pos)
        }))
        .collect()
}

pub fn part1(input: &str) -> i32 {
    visit(input.bytes()).len() as i32
}

pub fn part2(input: &str) -> i32 {
    let s = visit(input.bytes().step_by(2));
    let r = visit(input.bytes().skip(1).step_by(2));
    s.union(&r).count() as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_input;

    #[test]
    fn part1_input() {
        let input = read_input(3, false);
        let result = part1(&input);
        assert_eq!(result, 2572);
    }

    #[test]
    fn part2_input() {
        let input = read_input(3, false);
        let result = part2(&input);
        assert_eq!(result, 2631);
    }
}

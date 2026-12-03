use std::collections::HashSet;

type Point = (usize, usize);
struct Points(HashSet<Point>);

impl Points {
    fn parse(input: &str) -> Self {
        let mut points = HashSet::new();

        for (y, line) in input.lines().enumerate() {
            for (x, b) in line.bytes().enumerate() {
                if b == b'#' {
                    points.insert((x, y));
                }
            }
        }

        Points(points)
    }

    fn count_squares(&self, rotated: bool) -> i32 {
        let Self(points) = self;
        let mut squares = 0;

        for &(x1, y1) in points {
            for &(x2, y2) in points {
                if x2 <= x1 || y2 < y1 {
                    continue;
                }
                let (dx, dy) = (x2 - x1, y2 - y1);

                if !rotated && dy != 0 {
                    continue;
                }

                if dy > x1 {
                    continue;
                }

                let p3 = (x1 - dy, y1 + dx);
                let p4 = (x2 - dy, y2 + dx);

                if points.contains(&p3) && points.contains(&p4) {
                    squares += 1;
                }
            }
        }

        squares
    }
}

pub fn part1(input: &str) -> i32 {
    Points::parse(input).count_squares(false)
}

pub fn part2(input: &str) -> i32 {
    Points::parse(input).count_squares(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_input;

    #[test]
    fn part1_example() {
        let input = read_input(3, true);
        let result = part1(&input);
        assert_eq!(result, 5);
    }

    #[test]
    fn part1_input() {
        let input = read_input(3, false);
        let result = part1(&input);
        assert_eq!(result, 405);
    }

    #[test]
    fn part2_example() {
        let input = read_input(3, true);
        let result = part2(&input);
        assert_eq!(result, 6);
    }

    #[test]
    fn part2_input() {
        let input = read_input(3, false);
        let result = part2(&input);
        assert_eq!(result, 2433);
    }
}

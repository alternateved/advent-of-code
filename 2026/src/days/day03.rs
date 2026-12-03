use std::collections::HashSet;

type Point = (usize, usize);

fn find_points(input: &str) -> HashSet<Point> {
    let mut pts = HashSet::new();

    for (y, line) in input.lines().enumerate() {
        for (x, b) in line.bytes().enumerate() {
            if b == b'#' {
                pts.insert((x, y));
            }
        }
    }

    pts
}

fn find_squares(pts: &HashSet<Point>, w: usize, h: usize, rotated: bool) -> i32 {
    let bound = if rotated { h } else { 1 };
    let mut squares = 0;

    for &(x, y) in pts {
        for dx in 1..w - x {
            for dy in 0..bound {
                if x < dy || y + dx + dy >= h {
                    break;
                }

                let (x2, y2) = (x + dx, y + dy);
                let (x3, y3) = (x - dy, y + dx);
                let (x4, y4) = (x + dx - dy, y + dy + dx);
                if !pts.contains(&(x2, y2)) || !pts.contains(&(x3, y3)) || !pts.contains(&(x4, y4))
                {
                    continue;
                }

                squares += 1;
            }
        }
    }

    squares
}

pub fn part1(input: &str) -> i32 {
    let pts = find_points(input);
    let w = input.lines().next().unwrap().len();
    let h = input.lines().count();

    find_squares(&pts, w, h, false)
}

pub fn part2(input: &str) -> i32 {
    let pts = find_points(input);
    let w = input.lines().next().unwrap().len();
    let h = input.lines().count();

    find_squares(&pts, w, h, true)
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

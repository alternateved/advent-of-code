use std::{num::ParseIntError, str::FromStr};

#[derive(Debug)]
struct Point(usize, usize);

impl FromStr for Point {
    type Err = ParsePointError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.split_once(',') {
            Some((x, y)) => Ok(Point(x.parse()?, y.parse()?)),
            None => Err(ParsePointError),
        }
    }
}

#[derive(Debug)]
struct ParsePointError;

impl From<ParseIntError> for ParsePointError {
    fn from(_: ParseIntError) -> Self {
        ParsePointError
    }
}

#[derive(Debug)]
struct Action {
    kind: Kind,
    region: Region,
}

#[derive(Debug)]
enum Kind {
    On,
    Off,
    Toggle,
}

#[derive(Debug)]
struct Region {
    from: Point,
    to: Point,
}

impl FromStr for Action {
    type Err = ParseActionError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let words: Vec<&str> = s.split_whitespace().collect();

        let (kind, p1, p2) = match words[..] {
            ["turn", "on", p1, "through", p2] => (Kind::On, p1, p2),
            ["turn", "off", p1, "through", p2] => (Kind::Off, p1, p2),
            ["toggle", p1, "through", p2] => (Kind::Toggle, p1, p2),
            _ => return Err(ParseActionError),
        };

        Ok(Self {
            kind,
            region: Region {
                from: p1.parse()?,
                to: p2.parse()?,
            },
        })
    }
}

#[derive(Debug)]
struct ParseActionError;

impl From<ParsePointError> for ParseActionError {
    fn from(_: ParsePointError) -> Self {
        ParseActionError
    }
}

fn each_cell(grid: &mut [[i32; 1000]], region: &Region, mut f: impl FnMut(&mut i32)) {
    for row in &mut grid[region.from.1..=region.to.1] {
        for cell in &mut row[region.from.0..=region.to.0] {
            f(cell)
        }
    }
}

pub fn part1(input: &str) -> i32 {
    let mut grid = vec![[0; 1000]; 1000];

    input
        .lines()
        .map(Action::from_str)
        .flatten()
        .for_each(|a| match a.kind {
            Kind::On => each_cell(&mut grid, &a.region, |c| *c = 1),
            Kind::Off => each_cell(&mut grid, &a.region, |c| *c = 0),
            Kind::Toggle => each_cell(&mut grid, &a.region, |c| *c = 1 - *c),
        });

    grid.as_flattened().iter().sum()
}

pub fn part2(input: &str) -> i32 {
    let mut grid = vec![[0; 1000]; 1000];

    input
        .lines()
        .map(Action::from_str)
        .flatten()
        .for_each(|a| match a.kind {
            Kind::On => each_cell(&mut grid, &a.region, |c| *c += 1),
            Kind::Off => each_cell(&mut grid, &a.region, |c| {
                if *c >= 1 {
                    *c -= 1
                }
            }),
            Kind::Toggle => each_cell(&mut grid, &a.region, |c| *c += 2),
        });

    grid.as_flattened().iter().sum()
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

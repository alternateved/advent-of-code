use std::{collections::HashMap, num::ParseIntError, str::FromStr};

#[derive(Debug)]
struct Nodes(HashMap<u32, Vec<u32>>);

impl Nodes {
    fn neighbor_with_degree(&self, prev: u32, node: u32, degree: usize) -> u32 {
        let neighbors = self.0.get(&node).unwrap();
        let mut neighbor = node;

        for n in neighbors {
            if *n != prev && self.0.get(n).unwrap().len() == degree {
                neighbor = *n;
                break;
            }
        }

        neighbor
    }

    fn midpoint(&self, start: u32, side: u32) -> u32 {
        let mut prev = start;
        let mut node = start;

        for _ in 0..side / 2 {
            let next = self.neighbor_with_degree(prev, node, 3);
            prev = node;
            node = next;
        }

        node
    }

    fn corners(&self) -> Vec<u32> {
        let mut corners = Vec::with_capacity(4);

        for (k, v) in &self.0 {
            if v.len() == 2 {
                corners.push(*k);
            }
        }

        corners
    }

    fn side(&self) -> u32 {
        self.0.len().isqrt().try_into().unwrap()
    }

    fn center(&self, start: u32, side: u32) -> u32 {
        let mut prev = start;
        let mut cur = self.neighbor_with_degree(prev, start, 4);

        for _ in 0..side / 2 - 1 {
            let prev_ns = self.0.get(&prev).unwrap();
            let cur_ns = self.0.get(&cur).unwrap();

            'outer: for n in cur_ns {
                if *n == prev {
                    continue;
                }

                for o in self.0.get(n).unwrap() {
                    if *o == cur {
                        continue;
                    }

                    if prev_ns.contains(o) {
                        continue 'outer;
                    };
                }

                prev = cur;
                cur = *n;
                break;
            }
        }

        cur
    }
}

impl FromStr for Nodes {
    type Err = ParseNodesError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let lines: Vec<&str> = s.lines().collect();
        let mut nodes = HashMap::with_capacity(lines.len());

        for line in lines {
            match line.split_once('-') {
                Some((c, ns)) => {
                    let c = c.parse()?;
                    let mut neighbors = Vec::with_capacity(4);

                    for n in ns.split(',') {
                        let n = n.parse()?;
                        neighbors.push(n);
                    }

                    for n in neighbors {
                        let c_ent = nodes.entry(c).or_insert(Vec::with_capacity(4));
                        if !c_ent.contains(&n) {
                            c_ent.push(n);
                        }

                        let n_ent = nodes.entry(n).or_insert(Vec::with_capacity(4));
                        if !n_ent.contains(&c) {
                            n_ent.push(c);
                        }
                    }
                }
                None => {}
            }
        }

        Ok(Nodes(nodes))
    }
}

#[derive(Debug)]
struct ParseNodesError;

impl From<ParseIntError> for ParseNodesError {
    fn from(_: ParseIntError) -> Self {
        ParseNodesError
    }
}

pub fn part1(input: &str) -> i32 {
    let nodes: Nodes = input.parse().unwrap();
    let corners = nodes.corners();
    let side = nodes.side();
    let midpoint = nodes.midpoint(corners[0], side);

    nodes.center(midpoint, side) as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read_input;

    #[test]
    fn part1_input() {
        let input = read_input(6, false);
        let result = part1(&input);
        assert_eq!(result, 1676);
    }
}

use std::collections::{HashMap, HashSet};
use itertools::Itertools;

const DESIRED_L1_POSITION: (usize, usize) = (47, 30);
const DESIRED_L2_POSITION: (usize, usize) = (29, 59);
const DESIRED_L3_POSITION: (usize, usize) = (56, 35);

pub fn generator(input: &str) -> Vec<Vec<usize>> {
    LightingSystem::parse(input).expect("Unable to parse input").make_grid()
}

pub fn part1(matrix: &[Vec<usize>]) -> u32 {
    let side = matrix.len() / 2;
    matrix[side][side] as u32
}

fn find_location(curr: Vec<((usize, usize), (usize, usize))>, of: (usize, usize)) -> (usize, usize) {
    let (ofy, ofx) = of;
    let answer = curr.iter()
        .flat_map(|((cy, cx), (ty, tx))| {
            let d1 = cy.abs_diff(ofy) as isize;
            let d2 = cx.abs_diff(ofx) as isize;

            [d1, -d1].iter().cartesian_product([d2, -d2])
                .flat_map(|(d1, d2)| [
                    (*ty as isize + d1, *tx as isize + d2),
                    (*ty as isize + d2, *tx as isize + d1),
                ])
                .sorted_unstable()
                .dedup()
        })
        .sorted_unstable()
        .dedup_with_count()
        .filter_map(|(cnt, ofd)| {
            if cnt == 3 {
                Some(ofd)
            } else { None }
        })
        .collect_vec();
    assert_eq!(answer.len(), 1);
    (answer[0].0 as usize, answer[0].1 as usize)
}

pub fn part2(matrix: &[Vec<usize>]) -> String {
    let mut l1 = (0, 0);
    let mut l2 = (0, 0);
    let mut l3 = (0, 0);
    let mut l2026 = (0, 0);

    for y in 0..matrix.len() {
        for x in 0..matrix[0].len() {
            match matrix[y][x] {
                1 => l1 = (y, x),
                2 => l2 = (y, x),
                3 => l3 = (y, x),
                2026 => l2026 = (y, x),
                _ => {}
            }
        }
    }

    let references = vec![
        (l1, DESIRED_L1_POSITION),
        (l2, DESIRED_L2_POSITION),
        (l3, DESIRED_L3_POSITION),
    ];

    format!("{:?}", find_location(references, l2026))
}

pub struct LightingSystem {
    connections: HashMap<usize, Vec<usize>>,
}

impl LightingSystem {
    fn parse(input: &str) -> Result<LightingSystem, String> {
        let mut connections: HashMap<usize, Vec<usize>> = HashMap::new();
        for line in input.lines() {
            let (l, conn) = line.split_once("-").ok_or("Cannot parse input")?;
            let conn: Vec<usize> = conn.split(",")
                .map(|e| e.parse().unwrap())
                .collect();
            let l = l.parse::<usize>().map_err(|_| "Cannot parse input")?;
            connections.entry(l)
                .and_modify(|entry| {
                    conn.iter().for_each(|e| entry.push(*e));
                })
                .or_insert(conn.clone());
            for e in conn {
                connections.entry(e)
                    .and_modify(|connects| connects.push(l))
                    .or_insert(vec![l]);
            }
        }

        connections.values_mut().for_each(|v| {
            v.sort_unstable();
            v.dedup();
        });

        Ok(LightingSystem {
            connections,
        })
    }

    fn _make_any_edge(&self, seen: &mut HashSet<usize>) -> Vec<usize> {
        let corners = self.connections.iter()
            .filter_map(|(i, v)| if v.len() == 2 {
                Some(*i)
            } else { None })
            .collect::<Vec<usize>>();
        assert_eq!(corners.len(), 4);

        // Build an edge
        let mut edge = Vec::new();
        edge.push(corners[0]);
        seen.insert(corners[0]);

        // Pick any side
        edge.push(self.connections[&corners[0]][0]);
        seen.insert(self.connections[&corners[0]][0]);

        while self.connections[edge.last().unwrap()].len() > 2 {
            let last = edge.last().unwrap();
            self.connections[last].iter()
                .filter(|e| self.connections[e].len() < 4)
                .for_each(|e| {
                    if !seen.contains(e) {
                        edge.push(*e);
                        seen.insert(*e);
                    }
                })
        }
        edge
    }

    fn make_grid(&self) -> Vec<Vec<usize>> {
        let side_len = self.connections.len().isqrt();
        assert_eq!(side_len % 2, 1);
        let corners = self.connections.iter()
            .filter_map(|(i, v)| if v.len() == 2 {
                Some(*i)
            } else { None })
            .collect::<Vec<usize>>();
        assert_eq!(corners.len(), 4);

        let mut seen = HashSet::new();
        let edge = self._make_any_edge(&mut seen);

        // Build the remaining matrix
        let mut matrix: Vec<Vec<usize>> = vec![edge];
        while seen.len() < self.connections.len() {
            let mut next = Vec::new();
            for prev in matrix.last().unwrap() {
                self.connections[prev].iter()
                    .for_each(|e| {
                        if !seen.contains(e) {
                            next.push(*e);
                            seen.insert(*e);
                        }
                    });
            }
            matrix.push(next);
        }
        matrix
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn test_generator() {
        let matrix = generator(INPUT);
        assert_eq!(matrix.len(), 3);
        assert_eq!(matrix[0].len(), 3);
    }

    #[test]
    fn test_part1() {
        let ls = generator(INPUT);
        assert_eq!(part1(&ls), 6);
    }

    #[test]
    fn test_part2() {
        let references = vec![
            ((1, 0), (11, 20)),
            ((0, 2), (10, 22)),
            ((2, 0), (12, 20))
        ];
        assert_eq!(find_location(references, (2, 2)), (12, 22))
    }
}
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

struct Region {
    moves: Vec<[usize; 4]>,
    robots: Vec<usize>,
    distance: Vec<usize>,
}

impl Region {
    fn parse(lines: &[&str]) -> Option<Self> {
        let width = lines.first()?.len();
        let mut grid = vec![None; width * lines.len()];
        let mut robots = Vec::new();
        let mut shelters = Vec::new();
        let mut positions = Vec::new();
        for (row, line) in lines.iter().enumerate() {
            if line.len() != width {
                return None;
            }
            for (col, glyph) in line.bytes().enumerate() {
                let cell = positions.len();
                match glyph {
                    b'@' => robots.push(cell),
                    b'S' => shelters.push(cell),
                    b'.' => (),
                    b'#' => continue,
                    _ => return None,
                }
                let position = row * width + col;
                grid[position] = Some(cell);
                positions.push(position);
            }
        }
        let moves: Vec<_> = positions
            .iter()
            .enumerate()
            .map(|(i, &pos)| {
                [
                    pos.checked_sub(width),
                    (pos % width + 1 < width).then_some(pos + 1),
                    (pos + width < grid.len()).then_some(pos + width),
                    pos.checked_sub(1).filter(|_| pos % width != 0),
                ]
                .map(|neighbor| neighbor.and_then(|p| grid[p]).unwrap_or(i))
            })
            .collect();

        // Each maze compartment containing a robot has one robot and one shelter.
        let mut distance = vec![usize::MAX; moves.len()];
        let mut compartment = vec![usize::MAX; moves.len()];
        for shelter in shelters {
            if distance[shelter] != usize::MAX {
                return None;
            }
            let mut queue = VecDeque::from([shelter]);
            distance[shelter] = 0;
            compartment[shelter] = shelter;
            while let Some(cell) = queue.pop_front() {
                for &next in &moves[cell] {
                    if distance[next] == usize::MAX {
                        distance[next] = distance[cell] + 1;
                        compartment[next] = shelter;
                        queue.push_back(next);
                    }
                }
            }
        }
        let mut assigned = vec![false; moves.len()];
        for &robot in &robots {
            if std::mem::replace(assigned.get_mut(compartment[robot])?, true) {
                return None;
            }
        }
        Some(Self {
            moves,
            robots,
            distance,
        })
    }

    fn individual_commands(&self) -> Option<usize> {
        Some(self.robots.iter().map(|&cell| self.distance[cell]).sum())
    }

    fn broadcast_commands(&self) -> Option<usize> {
        // One command can move every robot one step. The largest distance
        // remaining is therefore a lower bound on the shared command count.
        let remaining = |positions: &[usize]| {
            positions
                .iter()
                .map(|&cell| self.distance[cell])
                .max()
                .unwrap_or(0)
        };
        let mut best = HashMap::from([(self.robots.clone(), 0)]);
        let mut queue =
            BinaryHeap::from([(Reverse(remaining(&self.robots)), 0, self.robots.clone())]);
        while let Some((Reverse(estimate), steps, positions)) = queue.pop() {
            if best[&positions] != steps {
                continue;
            }
            if estimate == steps {
                return Some(steps);
            }
            for direction in 0..4 {
                let next: Vec<_> = positions
                    .iter()
                    .map(|&cell| self.moves[cell][direction])
                    .collect();
                let distance = best.entry(next.clone()).or_insert(usize::MAX);
                if steps + 1 < *distance {
                    *distance = steps + 1;
                    queue.push((Reverse(steps + 1 + remaining(&next)), steps + 1, next));
                }
            }
        }
        None
    }
}

fn solve(input: &str, commands: fn(&Region) -> Option<usize>) -> Option<u128> {
    let lines: Vec<_> = input.lines().collect();
    lines
        .split(|line| line.is_empty())
        .filter(|region| !region.is_empty())
        .try_fold(1u128, |product, lines| {
            product.checked_mul(commands(&Region::parse(lines)?)? as u128)
        })
}

pub fn part_one(input: &str) -> Option<u128> {
    solve(input, Region::individual_commands)
}

pub fn part_two(input: &str) -> Option<u128> {
    solve(input, Region::broadcast_commands)
}

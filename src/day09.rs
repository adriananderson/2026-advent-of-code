use std::collections::VecDeque;

const COSTS: [u64; 6] = [2, 3, 5, 7, 11, 13];
const ALL: u8 = (1 << COSTS.len()) - 1;
// For each direction (north, east, south, west), the shapes pointing that way.
const CONNECTS: [u8; 4] = [0b110001, 0b010110, 0b001101, 0b101010];

struct Board {
    width: usize,
    neighbors: Vec<[Option<usize>; 4]>,
    traces: usize,
}

impl Board {
    fn parse(input: &str) -> Option<(Self, Vec<u8>)> {
        let width = input.lines().next()?.len();
        let mut domains = Vec::new();
        for line in input.lines() {
            if line.len() != width {
                return None;
            }
            for glyph in line.bytes() {
                domains.push(match glyph {
                    b'#' => 0,
                    b'.' => ALL,
                    _ => 1 << b"|-F7LJ".iter().position(|&shape| shape == glyph)?,
                });
            }
        }
        let mut neighbors = vec![[None; 4]; domains.len()];
        for (i, adjacent) in neighbors.iter_mut().enumerate() {
            if domains[i] == 0 {
                continue;
            }
            *adjacent = [
                i.checked_sub(width),
                (i % width + 1 < width).then_some(i + 1),
                (i + width < domains.len()).then_some(i + width),
                i.checked_sub(1).filter(|_| i % width != 0),
            ]
            .map(|cell| cell.filter(|&j| domains[j] != 0));
        }
        let traces = domains.iter().filter(|&&domain| domain != 0).count();
        Some((
            Self {
                width,
                neighbors,
                traces,
            },
            domains,
        ))
    }

    fn propagate(&self, domains: &mut [u8], mut queue: VecDeque<usize>) -> Option<()> {
        while let Some(i) = queue.pop_front() {
            let old = domains[i];
            let mut allowed = old;
            for (direction, &neighbor) in self.neighbors[i].iter().enumerate() {
                let opposite = CONNECTS[(direction + 2) % 4];
                let toward = CONNECTS[direction];
                let other = neighbor.map_or(0, |j| domains[j]);
                if other & opposite == 0 {
                    allowed &= !toward;
                } else if other & !opposite == 0 {
                    allowed &= toward;
                }
            }
            if allowed == 0 {
                return None;
            }
            if allowed != old {
                domains[i] = allowed;
                queue.extend(self.neighbors[i].iter().flatten().copied());
            }
        }
        Some(())
    }

    fn repair_loop(&self, domains: &mut [u8], mut queue: VecDeque<usize>) -> Option<()> {
        loop {
            self.propagate(domains, std::mem::take(&mut queue))?;
            // The forced edges form paths and cycles. A path may close
            // only if it already includes every trace.
            let mut seen = vec![false; domains.len()];
            let mut forbidden = Vec::new();
            for start in 0..domains.len() {
                if seen[start] || domains[start] == 0 {
                    continue;
                }
                seen[start] = true;
                let mut stack = vec![start];
                let mut ends = Vec::new();
                let mut size = 0;
                while let Some(i) = stack.pop() {
                    size += 1;
                    let mut degree = 0;
                    for (direction, &toward) in CONNECTS.iter().enumerate() {
                        if domains[i] & !toward == 0 {
                            degree += 1;
                            let j = self.neighbors[i][direction]?;
                            if !seen[j] {
                                seen[j] = true;
                                stack.push(j);
                            }
                        }
                    }
                    if degree == 1 {
                        ends.push(i);
                    }
                }
                if size == self.traces {
                    if ends.is_empty() {
                        return Some(());
                    }
                    continue;
                }
                if size > 1 && ends.is_empty() {
                    return None;
                }
                // Two adjacent vertices already share the forced edge.
                if size <= 2 {
                    continue;
                }
                if let [a, b] = ends[..] {
                    if let Some(direction) = self.neighbors[a].iter().position(|&j| j == Some(b)) {
                        let toward = CONNECTS[direction];
                        if domains[a] & toward != 0 {
                            forbidden.push((a, toward));
                        }
                    }
                }
            }
            for (cell, toward) in forbidden {
                domains[cell] &= !toward;
                if domains[cell] == 0 {
                    return None;
                }
                queue.extend(self.neighbors[cell].iter().flatten().copied());
            }
            if queue.is_empty() {
                break;
            }
        }

        let (cell, &options) = domains
            .iter()
            .enumerate()
            .filter(|(_, domain)| domain.count_ones() > 1)
            .min_by_key(|(_, domain)| domain.count_ones())?;
        for shape in 0..COSTS.len() {
            let choice = 1 << shape;
            if options & choice != 0 {
                let mut branch = domains.to_vec();
                branch[cell] = choice;
                if self
                    .repair_loop(
                        &mut branch,
                        self.neighbors[cell].iter().flatten().copied().collect(),
                    )
                    .is_some()
                {
                    domains.copy_from_slice(&branch);
                    return Some(());
                }
            }
        }
        None
    }

    fn score(&self, domains: &[u8]) -> u64 {
        domains
            .iter()
            .enumerate()
            .filter(|(_, domain)| domain.is_power_of_two())
            .map(|(i, domain)| {
                COSTS[domain.trailing_zeros() as usize]
                    * (1 + (i / self.width) as u64 + 1000 * (i % self.width) as u64)
            })
            .sum()
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let (board, mut domains) = Board::parse(input)?;
    let queue = (0..domains.len()).filter(|&i| domains[i] != 0).collect();
    board.propagate(&mut domains, queue)?;
    Some(board.score(&domains))
}

pub fn part_two(input: &str) -> Option<u64> {
    let (board, mut domains) = Board::parse(input)?;
    let queue = (0..domains.len()).filter(|&i| domains[i] != 0).collect();
    board.repair_loop(&mut domains, queue)?;
    Some(board.score(&domains))
}

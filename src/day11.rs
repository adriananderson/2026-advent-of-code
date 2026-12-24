const TARGET: i128 = 2026;

type Interval = (i128, i128);

struct Instruction {
    offset: i128,
    reflects: bool,
    guard: Option<(Interval, Interval)>,
}

impl Instruction {
    fn parse(line: &str) -> Option<Self> {
        let words: Vec<_> = line.split_whitespace().collect();
        let (offset, reflects, rest) = match words.as_slice() {
            ["acc", "=", "acc", "+", offset, rest @ ..] => (offset, false, rest),
            ["acc", "=", offset, "-", "acc", rest @ ..] => (offset, true, rest),
            _ => return None,
        };
        let guard = match rest {
            [] => None,
            ["if", "acc", comparison, threshold] => {
                let threshold = i128::from(threshold.parse::<i64>().ok()?);
                let below = (i128::MIN, threshold - 1);
                let above = (threshold + 1, i128::MAX);
                Some(match *comparison {
                    "<" => (below, (threshold, i128::MAX)),
                    ">" => (above, (i128::MIN, threshold)),
                    _ => return None,
                })
            }
            _ => return None,
        };
        Some(Self {
            offset: i128::from(offset.parse::<i64>().ok()?),
            reflects,
            guard,
        })
    }

    fn inverse(&self, (lo, hi): Interval) -> Interval {
        if self.reflects {
            (self.offset - hi, self.offset - lo)
        } else {
            (lo - self.offset, hi - self.offset)
        }
    }
}

fn intersect((lo, hi): Interval, (min, max): Interval) -> Option<Interval> {
    let bounds = (lo.max(min), hi.min(max));
    (bounds.0 <= bounds.1).then_some(bounds)
}

pub fn part_one(input: &str) -> Option<i128> {
    let mut acc = TARGET;
    for line in input.lines().filter(|line| !line.trim().is_empty()) {
        let instruction = Instruction::parse(line)?;
        if let Some(((lo, hi), _)) = instruction.guard {
            if !(lo..=hi).contains(&acc) {
                continue;
            }
        }
        acc = if instruction.reflects {
            instruction.offset - acc
        } else {
            acc + instruction.offset
        };
    }
    Some(acc)
}

pub fn part_two(input: &str) -> Option<i128> {
    let mut possible = vec![(TARGET, TARGET)];
    for line in input.lines().rev().filter(|line| !line.trim().is_empty()) {
        let instruction = Instruction::parse(line)?;
        let mut previous = Vec::new();
        for output in possible.drain(..) {
            let applied = instruction.inverse(output);
            if let Some((taken, skipped)) = instruction.guard {
                previous.extend(intersect(applied, taken));
                previous.extend(intersect(output, skipped));
            } else {
                previous.push(applied);
            }
        }

        previous.sort_unstable();
        for (lo, hi) in previous {
            if let Some(last) = possible.last_mut() {
                if lo <= last.1 + 1 {
                    last.1 = last.1.max(hi);
                    continue;
                }
            }
            possible.push((lo, hi));
        }
    }
    Some(possible.into_iter().map(|(lo, hi)| hi - lo + 1).sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample() {
        let input = include_str!("../day11/day11-test.txt");
        assert_eq!(part_one(input), Some(3545));
        assert_eq!(part_two(input), Some(40));
    }
}

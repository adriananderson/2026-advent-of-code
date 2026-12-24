use std::collections::{HashSet, VecDeque};

enum Button {
    Append(u128, u32),
    Multiply(u128),
    Divide(u128),
    Replace(char, char),
    Octal,
    Backspace,
}

impl Button {
    fn parse(token: &str) -> Option<Self> {
        let label = token.strip_prefix('[')?.strip_suffix(']')?;
        match label {
            "oct" => Some(Self::Octal),
            "bksp" => Some(Self::Backspace),
            _ => {
                if let Some(value) = label.strip_prefix('*') {
                    Some(Self::Multiply(value.parse().ok()?))
                } else if let Some(value) = label.strip_prefix('/') {
                    let divisor = value.parse().ok()?;
                    (divisor != 0).then_some(Self::Divide(divisor))
                } else if let Some((from, to)) = label.split_once("->") {
                    let digit = |value: &str| match value.as_bytes() {
                        [byte @ b'0'..=b'9'] => Some(char::from(*byte)),
                        _ => None,
                    };
                    Some(Self::Replace(digit(from)?, digit(to)?))
                } else {
                    Some(Self::Append(
                        label.parse().ok()?,
                        label.len().try_into().ok()?,
                    ))
                }
            }
        }
    }

    fn press(&self, value: u128) -> Option<u128> {
        match *self {
            Self::Append(number, _) if value == 0 => Some(number),
            Self::Append(number, digits) => value
                .checked_mul(10_u128.checked_pow(digits)?)?
                .checked_add(number),
            Self::Multiply(factor) => value.checked_mul(factor),
            Self::Divide(divisor) => Some(value / divisor),
            Self::Replace(from, to) => value
                .to_string()
                .replace(from, &to.to_string())
                .parse()
                .ok(),
            Self::Octal => format!("{value:o}").parse().ok(),
            Self::Backspace => Some(value / 10),
        }
    }
}

pub fn part_one(input: &str) -> Option<u128> {
    reachable_sum(input, Some(3), None)
}

pub fn part_two(input: &str) -> Option<u128> {
    reachable_sum(input, None, Some(9999))
}

fn reachable_sum(
    input: &str,
    max_presses: Option<usize>,
    max_display: Option<u128>,
) -> Option<u128> {
    let buttons = input
        .split_whitespace()
        .map(Button::parse)
        .collect::<Option<Vec<_>>>()?;
    let mut queue = VecDeque::from([(0, 0)]);
    let mut seen = HashSet::from([0]);
    let mut sum = 0_u128;
    while let Some((value, presses)) = queue.pop_front() {
        if max_presses == Some(presses) {
            continue;
        }
        for button in &buttons {
            let next = match (button.press(value), max_display) {
                (Some(next), Some(limit)) if next > limit => continue,
                (None, Some(_)) => continue,
                (result, _) => result?,
            };
            if seen.insert(next) {
                sum = sum.checked_add(next)?;
                queue.push_back((next, presses + 1));
            }
        }
    }
    Some(sum)
}

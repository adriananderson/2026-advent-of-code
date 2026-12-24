pub fn part_one(input: &str) -> Option<String> {
    password(input, 0)
}

pub fn part_two(input: &str) -> Option<String> {
    password(input, 100_000_000_000_000)
}

fn password(input: &str, extra: u128) -> Option<String> {
    let mut lines = input.lines();
    let seed: Vec<_> = lines.next()?.strip_prefix("Seed: ")?.chars().collect();
    let start: u64 = lines
        .next()?
        .strip_prefix("Password start: ")?
        .parse()
        .ok()?;
    let length: u64 = lines
        .next()?
        .strip_prefix("Password length: ")?
        .parse()
        .ok()?;
    if seed.len() < 2 {
        return None;
    }

    let start = u128::from(start.checked_sub(1)?) + extra;
    Some(
        (start..start + u128::from(length))
            .map(|mut index| {
                while index >= seed.len() as u128 {
                    let offset = index - seed.len() as u128;
                    // The zero-based block k starts after k(k+1)/2 appended letters.
                    let block = ((8 * offset + 1).isqrt() - 1) / 2;
                    let within = offset - block * (block + 1) / 2;
                    index = 2 * block - within;
                }
                seed[index as usize]
            })
            .collect(),
    )
}

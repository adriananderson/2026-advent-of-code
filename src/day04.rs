pub fn part_one(input: &str) -> Option<usize> {
    input.lines().try_fold(0, |total, barcode| {
        Some(total + minimum_period(barcode.as_bytes())?)
    })
}

pub fn part_two(input: &str) -> Option<usize> {
    let barcode: Vec<_> = input.lines().flat_map(str::bytes).collect();
    minimum_period(&barcode)
}

fn minimum_period(barcode: &[u8]) -> Option<usize> {
    if barcode.iter().any(|color| !b"roygbv?".contains(color)) {
        return None;
    }

    let known: Vec<_> = barcode
        .iter()
        .copied()
        .enumerate()
        .filter(|&(_, color)| color != b'?')
        .collect();
    let mut pattern = vec![b'?'; barcode.len()];
    (1..=barcode.len()).find(|&period| {
        pattern[..period].fill(b'?');
        known.iter().all(|&(position, color)| {
            let slot = &mut pattern[position % period];
            let matches = *slot == b'?' || *slot == color;
            *slot = color;
            matches
        })
    })
}

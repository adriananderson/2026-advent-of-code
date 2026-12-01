use std::cmp::Reverse;
use std::collections::HashMap;

pub fn part_one(input: &str) -> Option<i64> {
    multiply_ranked_ids(input, |id, count| (Reverse(count), id))
}

pub fn part_two(input: &str) -> Option<i64> {
    multiply_ranked_ids(input, |id, count| (count, id))
}

fn multiply_ranked_ids<K: Ord>(
    input: &str,
    mut rank: impl FnMut(i64, usize) -> K,
) -> Option<i64> {
    let mut counts = HashMap::new();
    for line in input.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let id = line.parse::<i64>().ok()?;
        *counts.entry(id).or_insert(0_usize) += 1;
    }

    let mut ranked: Vec<_> = counts.into_iter().collect();
    ranked.sort_unstable_by_key(|&(id, count)| rank(id, count));
    ranked
        .get(..3)?
        .iter()
        .try_fold(1_i64, |product, &(id, _)| product.checked_mul(id))
}

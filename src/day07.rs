use std::collections::HashMap;

pub fn part_one(input: &str) -> Option<String> {
    locate(input, "SHOVEL")
}

pub fn part_two(input: &str) -> Option<String> {
    locate(input, "X")
}

fn point(text: &str) -> Option<[f64; 2]> {
    let (x, y) = text.split_once(',')?;
    Some([x.parse::<i64>().ok()? as f64, y.parse::<i64>().ok()? as f64])
}

fn locate(input: &str, target: &str) -> Option<String> {
    let mut names = HashMap::new();
    let mut equations = Vec::new();
    for line in input.lines().filter(|line| !line.is_empty()) {
        let (name, description) = line.split_once(" is ")?;
        let (terms, offset) = if let Some(coords) = description.strip_prefix("at ") {
            (vec![(name, 1.0)], point(coords)?)
        } else if let Some(between) = description.strip_prefix("between ") {
            let (a, b) = between.split_once(" and ")?;
            (vec![(name, 2.0), (a, -1.0), (b, -1.0)], [0.0; 2])
        } else {
            let (coords, from) = description.split_once(" from ")?;
            (vec![(name, 1.0), (from, -1.0)], point(coords)?)
        };
        let terms: Vec<_> = terms
            .into_iter()
            .map(|(name, coefficient)| {
                let next = names.len();
                (*names.entry(name).or_insert(next), coefficient)
            })
            .collect();
        equations.push((terms, offset));
    }

    let target = *names.get(target)?;
    let n = names.len();
    let mut matrix: Vec<_> = equations
        .into_iter()
        .map(|(terms, offset)| {
            let mut row = vec![0.0; n + 2];
            for (column, coefficient) in terms {
                row[column] += coefficient;
            }
            row[n..].copy_from_slice(&offset);
            row
        })
        .collect();

    // Eliminate both coordinate systems together. Unrelated free variables
    // are allowed, so only the target's reduced row needs a unique value.
    const EPSILON: f64 = 1e-9;
    let mut rank = 0;
    let mut target_row = None;
    for column in 0..n {
        let Some(pivot) = (rank..matrix.len())
            .max_by(|&a, &b| matrix[a][column].abs().total_cmp(&matrix[b][column].abs()))
        else {
            break;
        };
        if matrix[pivot][column].abs() < EPSILON {
            continue;
        }
        matrix.swap(rank, pivot);
        let divisor = matrix[rank][column];
        for value in &mut matrix[rank][column..] {
            *value /= divisor;
        }
        let pivot = matrix[rank][column..].to_vec();
        for (index, row) in matrix.iter_mut().enumerate() {
            let factor = row[column];
            if index != rank && factor.abs() >= EPSILON {
                for (value, pivot_value) in row[column..].iter_mut().zip(&pivot) {
                    *value -= factor * pivot_value;
                }
            }
        }
        if column == target {
            target_row = Some(rank);
        }
        rank += 1;
    }
    let row = &matrix[target_row?];
    if matrix[rank..]
        .iter()
        .any(|row| row[n..].iter().any(|v| v.abs() > EPSILON))
        || row[..n]
            .iter()
            .enumerate()
            .any(|(column, value)| column != target && value.abs() > EPSILON)
        || row[n..].iter().any(|v| (v - v.round()).abs() > 1e-6)
    {
        return None;
    }
    Some(format!("{:.0},{:.0}", row[n].round(), row[n + 1].round()))
}

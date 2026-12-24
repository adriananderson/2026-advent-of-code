use std::collections::{HashMap, HashSet, VecDeque};

type Light = u32;
type Point = (i32, i32);
type Wiring = HashMap<Light, HashSet<Light>>;

const PUZZLE_PINS: [Point; 3] = [(47, 30), (29, 59), (56, 35)];
const SAMPLE_PINS: [Point; 3] = [(11, 20), (10, 22), (12, 20)];

pub fn part_one(input: &str) -> Option<Light> {
    let (side, positions) = unfold(input)?;
    if side % 2 == 0 {
        return None;
    }
    let middle = side / 2;
    positions
        .into_iter()
        .find_map(|(id, point)| (point == (middle, middle)).then_some(id))
}

pub fn part_two(input: &str) -> Option<String> {
    locate_light(input, PUZZLE_PINS, 2026)
}

pub fn part_two_sample(input: &str) -> Option<String> {
    locate_light(input, SAMPLE_PINS, 7)
}

fn locate_light(input: &str, pins: [Point; 3], target: Light) -> Option<String> {
    let (_, positions) = unfold(input)?;
    let origin = *positions.get(&1)?;
    let matches = [1, 2, 3].map(|id| positions.get(&id).copied());
    let target = *positions.get(&target)?;
    for swap in [false, true] {
        for row_sign in [-1, 1] {
            for col_sign in [-1, 1] {
                let orient = |(row, col): Point| {
                    let (row, col) = (row - origin.0, col - origin.1);
                    let (row, col) = if swap { (col, row) } else { (row, col) };
                    (pins[0].0 + row_sign * row, pins[0].1 + col_sign * col)
                };
                if matches.map(|point| point.map(orient)) == pins.map(Some) {
                    let (row, col) = orient(target);
                    return Some(format!("{row},{col}"));
                }
            }
        }
    }
    None
}

fn distances(wiring: &Wiring, corner: Light) -> HashMap<Light, i32> {
    let mut distances = HashMap::from([(corner, 0)]);
    let mut queue = VecDeque::from([corner]);
    while let Some(id) = queue.pop_front() {
        let distance = distances[&id] + 1;
        for &neighbor in &wiring[&id] {
            if let std::collections::hash_map::Entry::Vacant(entry) = distances.entry(neighbor) {
                entry.insert(distance);
                queue.push_back(neighbor);
            }
        }
    }
    distances
}

fn unfold(input: &str) -> Option<(i32, HashMap<Light, Point>)> {
    let mut wiring = Wiring::new();
    for line in input.lines() {
        let (id, neighbors) = line.split_once('-')?;
        let id = id.parse().ok()?;
        for neighbor in neighbors.split(',') {
            let neighbor = neighbor.parse().ok()?;
            if id == neighbor {
                return None;
            }
            wiring.entry(id).or_default().insert(neighbor);
            wiring.entry(neighbor).or_default().insert(id);
        }
    }

    let corners: Vec<_> = wiring
        .iter()
        .filter_map(|(&id, edges)| (edges.len() == 2).then_some(id))
        .collect();
    let &[origin, ref others @ ..] = corners.as_slice() else {
        return None;
    };
    if others.len() != 3 {
        return None;
    }
    let from_origin = distances(&wiring, origin);
    if from_origin.len() != wiring.len() {
        return None;
    }
    let adjacent = *others.iter().min_by_key(|id| from_origin[id])?;
    let span = from_origin[&adjacent];
    let side = span + 1;
    if usize::try_from(i64::from(side).pow(2)).ok()? != wiring.len() {
        return None;
    }
    let from_adjacent = distances(&wiring, adjacent);

    // Distances from (0,0) and (0,span) are row+col and row+span-col.
    let mut positions = HashMap::new();
    let mut occupied = HashSet::new();
    for (id, first) in from_origin {
        let difference = first - from_adjacent[&id] + span;
        let col = difference / 2;
        let row = first - col;
        if difference % 2 != 0
            || !(0..side).contains(&row)
            || !(0..side).contains(&col)
            || !occupied.insert((row, col))
        {
            return None;
        }
        positions.insert(id, (row, col));
    }
    for (id, neighbors) in wiring {
        let (row, col) = positions[&id];
        let degree =
            4 - usize::from(row == 0 || row == span) - usize::from(col == 0 || col == span);
        if neighbors.len() != degree
            || neighbors.iter().any(|neighbor| {
                let (other_row, other_col) = positions[neighbor];
                row.abs_diff(other_row) + col.abs_diff(other_col) != 1
            })
        {
            return None;
        }
    }
    Some((side, positions))
}

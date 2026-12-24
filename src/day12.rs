use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

type Position = (u64, u64);
type Graph = Vec<Vec<(usize, u64)>>;

struct Boundary {
    ports: Vec<Position>,
    edges: Graph,
}

fn distances(graph: &Graph, start: usize) -> Vec<u64> {
    let mut distances = vec![u64::MAX; graph.len()];
    let mut queue = BinaryHeap::from([Reverse((0, start))]);
    distances[start] = 0;
    while let Some(Reverse((distance, node))) = queue.pop() {
        if distance != distances[node] {
            continue;
        }
        for &(next, cost) in &graph[node] {
            if let Some(candidate) = distance.checked_add(cost) {
                if candidate < distances[next] {
                    distances[next] = candidate;
                    queue.push(Reverse((candidate, next)));
                }
            }
        }
    }
    distances
}

fn summarize(graph: &Graph, boundary: &[(Position, usize)], width: u64) -> Boundary {
    let mut ports = Vec::new();
    let mut edges = Vec::new();
    let mut indices = vec![None; boundary.len()];
    for (index, &((row, col), node)) in boundary.iter().enumerate() {
        let distances = distances(graph, node);
        let routes: Vec<_> = boundary
            .iter()
            .enumerate()
            .filter_map(|(other, &(_, end))| {
                (index != other && distances[end] != u64::MAX).then_some((other, distances[end]))
            })
            .collect();

        // A lone opening is a dead end unless it touches two sides at a corner.
        let corner = (row == 0 || row == width - 1) && (col == 0 || col == width - 1);
        if corner || !routes.is_empty() {
            indices[index] = Some(ports.len());
            ports.push((row, col));
            edges.push(routes);
        }
    }
    for routes in &mut edges {
        for (other, _) in routes {
            *other = indices[*other].expect("reachable ports have a return path");
        }
    }
    Boundary { ports, edges }
}

fn connect(graph: &mut Graph, from: usize, to: usize) {
    graph[from].push((to, 1));
    graph[to].push((from, 1));
}

fn mundane(cells: &[u8], side: usize) -> Boundary {
    let mut graph = vec![Vec::new(); cells.len()];
    let mut boundary = Vec::new();
    for (node, &cell) in cells.iter().enumerate().filter(|(_, cell)| **cell == b'.') {
        let (row, col) = (node / side, node % side);
        if row > 0 && cells[node - side] == cell {
            connect(&mut graph, node, node - side);
        }
        if col > 0 && cells[node - 1] == cell {
            connect(&mut graph, node, node - 1);
        }
        if row == 0 || col == 0 || row + 1 == side || col + 1 == side {
            boundary.push(((row as u64, col as u64), node));
        }
    }
    summarize(&graph, &boundary, side as u64)
}

fn expand(
    layout: &[u8],
    side: usize,
    child_width: u64,
    width: u64,
    rooms: &HashMap<u8, Boundary>,
) -> Option<Boundary> {
    let mut graph = Vec::new();
    let mut nodes = HashMap::new();
    let mut boundary = Vec::new();
    for (tile, name) in layout.iter().enumerate() {
        let child = rooms.get(name)?;
        let row_start = (tile / side) as u64 * child_width;
        let col_start = (tile % side) as u64 * child_width;
        let start = graph.len();

        for (port, &(local_row, local_col)) in child.ports.iter().enumerate() {
            let (row, col) = (row_start + local_row, col_start + local_col);
            let node = start + port;
            graph.push(
                child.edges[port]
                    .iter()
                    .map(|&(next, cost)| (start + next, cost))
                    .collect(),
            );
            nodes.insert((row, col), node);

            if row == 0 || col == 0 || row == width - 1 || col == width - 1 {
                boundary.push(((row, col), node));
            }
            if local_row == 0 && row > 0 {
                if let Some(&above) = nodes.get(&(row - 1, col)) {
                    connect(&mut graph, node, above);
                }
            }
            if local_col == 0 && col > 0 {
                if let Some(&left) = nodes.get(&(row, col - 1)) {
                    connect(&mut graph, node, left);
                }
            }
        }
    }
    Some(summarize(&graph, &boundary, width))
}

fn shortest_crossing(input: &str, expansions: usize) -> Option<u64> {
    let mut lines = input.lines().map(str::trim).filter(|line| !line.is_empty());
    let mut layouts = HashMap::new();
    let mut rooms = HashMap::new();
    let mut side = None;

    while let Some(header) = lines.next() {
        let [name] = header
            .strip_prefix("Room \"")?
            .strip_suffix("\":")?
            .as_bytes()
        else {
            return None;
        };
        let first = lines.next()?;
        let size = *side.get_or_insert(first.len());
        let mut layout = Vec::new();
        let mut cells = Vec::new();
        for row in std::iter::once(first).chain(lines.by_ref().take(size - 1)) {
            if row.len() != size {
                return None;
            }
            layout.extend_from_slice(row.as_bytes());
        }
        for row in lines.by_ref().take(size) {
            if row.len() != size || !row.bytes().all(|cell| matches!(cell, b'.' | b'#')) {
                return None;
            }
            cells.extend_from_slice(row.as_bytes());
        }
        if layout.len() != size * size || cells.len() != size * size {
            return None;
        }
        if layouts.insert(*name, layout).is_some() {
            return None;
        }
        rooms.insert(*name, mundane(&cells, size));
    }

    let side = side?;
    let mut width = side as u64;
    // Include the initial recursive deployment of T in addition to the expansions.
    for _ in 0..=expansions {
        let next_width = width.checked_mul(side as u64)?;
        rooms = layouts
            .iter()
            .map(|(&name, layout)| Some((name, expand(layout, side, width, next_width, &rooms)?)))
            .collect::<Option<_>>()?;
        width = next_width;
    }

    let workshop = rooms.get(&b'T')?;
    if width == 1 && !workshop.ports.is_empty() {
        return Some(0);
    }
    workshop
        .ports
        .iter()
        .zip(&workshop.edges)
        .filter(|&(&(_, col), _)| col == 0)
        .flat_map(|(_, edges)| edges)
        .filter(|&&(end, _)| workshop.ports[end].1 == width - 1)
        .map(|&(_, steps)| steps)
        .min()
}

pub fn part_one(input: &str) -> Option<u64> {
    shortest_crossing(input, 8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample() {
        let input = include_str!("../day12/day12-test.txt");
        assert_eq!(shortest_crossing(input, 0), Some(40));
        assert_eq!(part_one(input), Some(19_472_200));
    }
}

const COLORS: &[u8] = b"roygbv";

pub fn part_one(input: &str) -> Option<String> {
    program_distances(input, distance)
}

pub fn part_two(input: &str) -> Option<String> {
    program_distances(input, maximum_distance)
}

fn program_distances(input: &str, measure: fn(&str) -> Option<u64>) -> Option<String> {
    // Each nonblank line is a separate program starting at red.
    let distances = input
        .lines()
        .map(str::trim)
        .filter(|program| !program.is_empty())
        .map(|program| measure(program).map(|distance| distance.to_string()))
        .collect::<Option<Vec<_>>>()?;
    Some(distances.join(", "))
}

fn maximum_distance(program: &str) -> Option<u64> {
    let cycle = COLORS.len();
    let mut farthest_back = 0;
    for instruction in program.bytes() {
        let color = COLORS.iter().position(|&color| color == instruction)?;
        farthest_back = farthest_back.max((cycle - color) % cycle);
    }

    // Each move falls short of a full lap by the backward gap to its target.
    // Grouping colors in backward order from red visits every required color
    // while accumulating only the gap to the farthest one.
    Some((cycle * program.len() - farthest_back) as u64)
}

fn distance(program: &str) -> Option<u64> {
    let cycle = COLORS.len();
    let mut current = 0;
    let mut total = 0;
    for instruction in program.bytes() {
        let next = COLORS.iter().position(|&color| color == instruction)?;
        // Offset by one so an instruction for the current color advances a full cycle.
        let steps = (next + cycle - current - 1) % cycle + 1;
        total += steps as u64;
        current = next;
    }
    Some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maximizes_distance_by_reordering_instructions() {
        assert_eq!(maximum_distance("obbvb"), Some(25));
        assert_eq!(maximum_distance("rrrr"), Some(24));
        assert_eq!(
            part_two("roygbv\nvbgyor\nvvvvvv\n").as_deref(),
            Some("31, 31, 35")
        );
    }

    #[test]
    fn follows_the_next_waypoint_of_each_color() {
        assert_eq!(distance("obbvb"), Some(16));
        assert_eq!(
            part_one("roygbv\nvbgyor\nvvvvvv\n").as_deref(),
            Some("11, 30, 35")
        );
    }
}

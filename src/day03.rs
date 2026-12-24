pub fn part_one(input: &str) -> Option<usize> {
    count_squares(input, false)
}

pub fn part_two(input: &str) -> Option<usize> {
    count_squares(input, true)
}

fn count_squares(input: &str, allow_tilt: bool) -> Option<usize> {
    let grid: Vec<_> = input.lines().map(str::as_bytes).collect();
    let width = grid.first()?.len();
    let height = grid.len();
    if width == 0
        || grid
            .iter()
            .any(|row| row.len() != width || row.iter().any(|&cell| cell != b'#' && cell != b'.'))
    {
        return None;
    }

    let mut count = 0;
    for (y, row) in grid.iter().enumerate() {
        for (x, &cell) in row.iter().enumerate() {
            if cell != b'#' {
                continue;
            }
            // Start at the top corner and follow the edge going right and down.
            let max_dy = if allow_tilt { x.min(height - y - 1) } else { 0 };
            for dy in 0..=max_dy {
                let max_dx = (width - x - 1).min(height - y - dy - 1);
                for dx in 1..=max_dx {
                    if grid[y + dy][x + dx] == b'#'
                        && grid[y + dx][x - dy] == b'#'
                        && grid[y + dx + dy][x + dx - dy] == b'#'
                    {
                        count += 1;
                    }
                }
            }
        }
    }
    Some(count)
}

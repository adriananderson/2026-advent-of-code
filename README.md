# Advent of Code 2026 in Rust

This project uses Cargo and the Rust standard library. Run these commands from the project root.

```sh
cargo run -- 1 --sample
cargo run -- 1
cargo test
```

The sample command reads `day01/day01-test.txt`. The default command reads
`day01/day01.txt`. Git ignores personal puzzle inputs with that naming pattern.

## Solve a puzzle

Implement `part_one` and `part_two` in `src/day01.rs`. Return `Some(answer)`
for a solved part and `None` to display “unsolved”. Each part can use its own
answer type as long as it implements `Display`.

To start Day 2, copy `src/day01.rs` to `src/day02.rs` and reset the two functions
to return `None`. In `src/main.rs`, add `mod day02;` and register
`2 => solve(day, sample, day02::part_one, day02::part_two),` in the day match.
Save your input in `day02/day02.txt` and your example in `day02/day02-test.txt`.
For example assertions, add unit tests in the day module and load the sample
with `include_str!("../day02/day02-test.txt")`.

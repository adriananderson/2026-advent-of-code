mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;
mod day07;
mod day08;
mod day09;
mod day10;
mod day11;
mod day12;

use std::env;
use std::fmt::Display;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "Usage: cargo run -- <day> [--sample]";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let (day, sample) = match args.as_slice() {
        [flag] if flag == "--help" || flag == "-h" => {
            println!("{USAGE}");
            return Ok(());
        }
        [day] => (day, false),
        [day, flag] if flag == "--sample" => (day, true),
        _ => return Err(USAGE.to_owned()),
    };
    let day: u8 = day
        .parse()
        .map_err(|_| format!("Invalid day: {day}\n{USAGE}"))?;

    match day {
        1 => solve(day, sample, day01::part_one, day01::part_two),
        2 => solve(day, sample, day02::part_one, day02::part_two),
        3 => solve(day, sample, day03::part_one, day03::part_two),
        4 => solve(day, sample, day04::part_one, day04::part_two),
        5 => solve(day, sample, day05::part_one, day05::part_two),
        6 if sample => solve(day, sample, day06::part_one, day06::part_two_sample),
        6 => solve(day, sample, day06::part_one, day06::part_two),
        7 => solve(day, sample, day07::part_one, day07::part_two),
        8 => solve(day, sample, day08::part_one, day08::part_two),
        9 => solve(day, sample, day09::part_one, day09::part_two),
        10 => solve(day, sample, day10::part_one, day10::part_two),
        11 => solve(day, sample, day11::part_one, day11::part_two),
        12 => {
            let input = read_input(day, sample)?;
            print_answer(1, day12::part_one(&input));
            Ok(())
        }
        _ => Err(format!("Day {day} has no registered solver.")),
    }
}

fn solve<A: Display, B: Display>(
    day: u8,
    sample: bool,
    part_one: impl FnOnce(&str) -> Option<A>,
    part_two: impl FnOnce(&str) -> Option<B>,
) -> Result<(), String> {
    let input = read_input(day, sample)?;
    print_answer(1, part_one(&input));
    print_answer(2, part_two(&input));
    Ok(())
}

fn read_input(day: u8, sample: bool) -> Result<String, String> {
    let directory = format!("day{day:02}");
    let suffix = if sample { "-test" } else { "" };
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(&directory)
        .join(format!("{directory}{suffix}.txt"));
    fs::read_to_string(&path)
        .map_err(|error| format!("Could not read {}: {error}", path.display()))
}

fn print_answer(part: u8, answer: Option<impl Display>) {
    match answer {
        Some(answer) => println!("Part {part}: {answer}"),
        None => println!("Part {part}: unsolved"),
    }
}

use std::env::args;
use std::fs::read_to_string;
use std::time::{Duration, Instant};

const BOLD: &str = "\x1b[1m";
const RED: &str = "\x1b[31m";
const YELLOW: &str = "\x1b[33m";
const RESET: &str = "\x1b[0m";

struct Solution {
    year: u32,
    day: u32,
    part1: fn(&str) -> String,
    part2: fn(&str) -> String,
}

/// `solutions![year2026: day01, day02; year2027: day01]` builds one
/// `Solution` per day, calling `aoc::<year>::<day>::{parse, part1, part2}`.
macro_rules! solutions {
    ($($year:ident: $($day:ident),+);+ $(;)?) => {
        [$($(
            Solution {
                year: number(stringify!($year)),
                day: number(stringify!($day)),
                part1: |data| {
                    use aoc::$year::$day::*;
                    part1(&parse(data)).to_string()
                },
                part2: |data| {
                    use aoc::$year::$day::*;
                    part2(&parse(data)).to_string()
                },
            },
        )+)+]
    };
}

/// Extracts the digits from a module name: "year2026" -> 2026, "day01" -> 1.
fn number(name: &str) -> u32 {
    name.trim_start_matches(|c: char| !c.is_ascii_digit())
        .parse()
        .unwrap()
}

fn main() {
    // `cargo run -- 2026 2` runs one day, `cargo run -- 2026` a whole year,
    // and no numbers runs everything.
    let mut numbers = args().skip(1).filter_map(|arg| arg.parse::<u32>().ok());
    let (year, day) = (numbers.next(), numbers.next());

    let mut total = Duration::ZERO;

    let selected = solutions![
        year2026: day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12;
    ]
    .into_iter()
    .filter(|s| year.is_none_or(|y| y == s.year))
    .filter(|s| day.is_none_or(|d| d == s.day));

    for Solution {
        year,
        day,
        part1,
        part2,
    } in selected
    {
        let path = format!(
            "{}/../inputs/{year}/day{day:02}.input",
            env!("CARGO_MANIFEST_DIR")
        );
        let Ok(data) = read_to_string(&path) else {
            eprintln!("{BOLD}{RED}{year} day {day}{RESET}: missing input, expected at {path}");
            continue;
        };

        println!("{BOLD}{YELLOW}{year} day {day}{RESET}");
        for (label, part) in [("Part 1", part1), ("Part 2", part2)] {
            let start = Instant::now();
            let answer = part(&data);
            let elapsed = start.elapsed();
            total += elapsed;
            println!("    {label}: {answer} ({elapsed:?})");
        }
    }

    if args().any(|arg| arg == "--totals") {
        println!("{BOLD}Total: {total:?}{RESET}");
    }
}

mod day01;
mod day02;

use std::hint::black_box;
use std::io::{self, Write};
use std::time::Instant;

const WARMUP: u32 = 10;
const ITERATIONS: u32 = 100_000;

fn prompt(label: &str) -> String {
    print!("{label}");
    io::stdout().flush().expect("cannot flush stdout");
    let mut buf = String::new();
    io::stdin().read_line(&mut buf).expect("cannot read stdin");
    buf.trim().to_string()
}

pub type Solver = fn(&str) -> String;

fn solver(day: u8, variant: &str) -> Option<Solver> {
    match day {
        1 => day01::solver(variant),
        2 => day02::solver(variant),
        _ => None,
    }
}

fn main() {
    let input = prompt("Day: ");
    let split = input.find(|c: char| !c.is_ascii_digit()).unwrap_or(input.len());
    let (number, variant) = input.split_at(split);
    let day: u8 = number.parse().expect("day must be a number");
    let (actual, bench) = match prompt("(T)est, (a)ctual or (b)enchmark: ").as_str() {
        "" | "t" | "test" => (false, false),
        "a" | "actual" => (true, false),
        "b" | "bench" => (true, true),
        other => panic!("unknown mode: {other}"),
    };
    let path = format!("inputs/day{:02}{}", day, if actual { ".txt" } else { "" });
    let solve = solver(day, variant).unwrap_or_else(|| panic!("day {input} is not implemented"));

    if !bench {
        println!("{}", solve(&path));
        return;
    }

    for _ in 0..WARMUP {
        black_box(solve(black_box(&path)));
    }
    let start = Instant::now();
    for _ in 0..ITERATIONS {
        black_box(solve(black_box(&path)));
    }
    let elapsed = start.elapsed();
    println!("{ITERATIONS} runs: {elapsed:?} total, {:?} per run", elapsed / ITERATIONS);
}

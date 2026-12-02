mod b;
mod c;
mod d;
mod e;
mod f;
mod g;
mod h;
mod i;
mod j;

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use crate::Solver;

pub fn solver(variant: &str) -> Option<Solver> {
    match variant {
        "" => Some(|p| run(p)),
        "b" => Some(|p| b::run(p)),
        "c" => Some(|p| c::run(p)),
        "d" => Some(|p| d::run(p)),
        "e" => Some(|p| e::run(p)),
        "f" => Some(|p| f::run(p)),
        "g" => Some(|p| g::run(p)),
        "h" => Some(|p| h::run(p)),
        "i" => Some(|p| i::run(p)),
        "j" => Some(|p| j::run(p)),
        _ => None,
    }
}

fn run<P: AsRef<Path>>(input: P) -> String {
    let mut counts = parse(input);
    counts.sort_by(|a, b| a.1.cmp(&b.1));

    format!(
        "Day 1: {}\nDay 1 part two: {}",
        part1(&counts),
        part2(&counts)
    )
}

fn parse<P: AsRef<Path>>(input: P) -> Vec<(u64, u32)> {
    let file = File::open(input).expect("File not found");
    let reader = BufReader::new(file);
    reader
        .lines()
        .fold(HashMap::new(), |mut acc, line| {
            let id: u64 = line
                .expect("cannot read line")
                .parse()
                .expect("id is not u64");
            *acc.entry(id).or_insert(0) += 1;
            acc
        })
        .into_iter()
        .collect()
}

fn part1(counts: &[(u64, u32)]) -> u64 {
    counts.iter().rev().take(3).map(|(id, _)| id).product()
}

fn part2(counts: &[(u64, u32)]) -> u64 {
    counts.iter().take(3).map(|(id, _)| id).product()
}

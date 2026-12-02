use rustc_hash::FxHashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

pub fn run<P: AsRef<Path>>(input: P) -> String {
    let mut counts = parse(input);
    counts.sort_by(|a, b| a.1.cmp(&b.1));

    format!(
        "Day 1e: {}\nDay 1e part two: {}",
        part1(&counts),
        part2(&counts)
    )
}

fn parse<P: AsRef<Path>>(input: P) -> Vec<(u64, u32)> {
    let file = File::open(input).expect("File not found");
    let mut reader = BufReader::new(file);
    let mut line = String::new();
    let mut counts = FxHashMap::default();

    while reader.read_line(&mut line).expect("cannot read line") > 0 {
        let id: u64 = line.trim_end().parse().expect("id is not u64");
        *counts.entry(id).or_insert(0) += 1;
        line.clear();
    }
    counts.into_iter().collect()
}

fn part1(counts: &[(u64, u32)]) -> u64 {
    counts.iter().rev().take(3).map(|(id, _)| id).product()
}

fn part2(counts: &[(u64, u32)]) -> u64 {
    counts.iter().take(3).map(|(id, _)| id).product()
}

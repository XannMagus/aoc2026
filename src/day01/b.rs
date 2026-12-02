use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

pub fn run<P: AsRef<Path>>(input: P) -> String {
    let mut ranked: Vec<(u64, u32)> = parse(input)
        .into_iter()
        .enumerate()
        .filter(|&(_, count)| count > 0)
        .map(|(id, count)| (id as u64, count))
        .collect();
    ranked.sort_by(|a, b| a.1.cmp(&b.1));

    format!(
        "Day 1b: {}\nDay 1b part two: {}",
        part1(&ranked),
        part2(&ranked)
    )
}

fn parse<P: AsRef<Path>>(input: P) -> Vec<u32> {
    let file = File::open(input).expect("File not found");
    let reader = BufReader::new(file);
    reader.lines().fold(Vec::new(), |mut counts, line| {
        let id: usize = line
            .expect("cannot read line")
            .parse()
            .expect("id is not usize");
        if id >= counts.len() {
            counts.resize(id + 1, 0);
        }
        counts[id] += 1;
        counts
    })
}

fn part1(counts: &[(u64, u32)]) -> u64 {
    counts.iter().rev().take(3).map(|(id, _)| id).product()
}

fn part2(counts: &[(u64, u32)]) -> u64 {
    counts.iter().take(3).map(|(id, _)| id).product()
}

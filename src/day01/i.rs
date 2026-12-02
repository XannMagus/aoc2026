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
        "Day 1i: {}\nDay 1i part two: {}",
        part1(&ranked),
        part2(&ranked)
    )
}

fn parse<P: AsRef<Path>>(input: P) -> Vec<u32> {
    let bytes = std::fs::read(input).expect("File not found");
    let mut counts = Vec::new();
    for line in bytes.split(|&b| b == b'\n') {
        if line.is_empty() {
            continue;
        }
        let id = line
            .iter()
            .take_while(|b| b.is_ascii_digit())
            .fold(0usize, |id, b| id * 10 + (b - b'0') as usize);
        if id >= counts.len() {
            counts.resize(id + 1, 0);
        }
        counts[id] += 1;
    }
    counts
}

fn part1(counts: &[(u64, u32)]) -> u64 {
    counts.iter().rev().take(3).map(|(id, _)| id).product()
}

fn part2(counts: &[(u64, u32)]) -> u64 {
    counts.iter().take(3).map(|(id, _)| id).product()
}

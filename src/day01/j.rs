use std::path::Path;

pub fn run<P: AsRef<Path>>(input: P) -> String {
    let (most, least) = select(&parse(input));
    format!("Day 1j: {most}\nDay 1j part two: {least}")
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

fn select(counts: &[u32]) -> (u64, u64) {
    let mut top = [(0u64, 0u32); 3];
    let mut bottom = [(0u64, u32::MAX); 3];
    for (id, &count) in counts.iter().enumerate() {
        if count == 0 {
            continue;
        }
        let item = (id as u64, count);
        if let Some(pos) = top.iter().position(|&(_, c)| count >= c) {
            insert(&mut top, pos, item);
        }
        if let Some(pos) = bottom.iter().position(|&(_, c)| count < c) {
            insert(&mut bottom, pos, item);
        }
    }
    let product = |slots: &[(u64, u32); 3]| slots.iter().map(|(id, _)| id).product();
    (product(&top), product(&bottom))
}

fn insert(slots: &mut [(u64, u32); 3], pos: usize, item: (u64, u32)) {
    slots.copy_within(pos..2, pos + 1);
    slots[pos] = item;
}

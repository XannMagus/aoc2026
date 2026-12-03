use std::fs;
use std::path::Path;

pub fn run<P: AsRef<Path>>(input: P) -> String {
    let (distance, counts) = parse(input);

    format!("Day 2: {}\nDay 2 part two: {}", distance, part2(counts))
}

fn parse<P: AsRef<Path>>(input: P) -> (u32, [usize; 6]) {
    let input = fs::read(input).expect("cannot read input");
    let mut counts = [0usize; 6];
    let mut cycles = 0u32;
    let mut previous = Instruction::Red;

    // Count colors and cycle crossings while parsing; no instruction vector is needed.
    for byte in input {
        if byte == b'\n' || byte == b'\r' {
            continue;
        }
        let current = Instruction::from_byte(byte).expect("invalid input");
        counts[current as usize] += 1;
        if current <= previous {
            cycles += 1;
        }
        previous = current;
    }

    (previous.total_distance(cycles), counts)
}

fn part2(mut counts: [usize; 6]) -> u32 {
    let mut current = Instruction::Red;
    std::iter::from_fn(|| {
        let next = if counts[current as usize] > 0 {
            current
        } else {
            Instruction::ALL
                .iter()
                .copied()
                .filter(|&color| counts[color as usize] > 0)
                .max_by_key(|&color| current.distance(color))?
        };
        let count = counts[next as usize];
        // The first move reaches this color; all remaining copies travel a full cycle.
        let distance = current.distance(next) + 6 * (count as u32 - 1);
        counts[next as usize] = 0;
        current = next;

        Some(distance)
    })
    .sum()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Instruction {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Instruction {
    const ALL: [Self; 6] = [
        Self::Red,
        Self::Orange,
        Self::Yellow,
        Self::Green,
        Self::Blue,
        Self::Violet,
    ];

    fn from_byte(byte: u8) -> Option<Self> {
        match byte {
            b'r' => Some(Instruction::Red),
            b'o' => Some(Instruction::Orange),
            b'y' => Some(Instruction::Yellow),
            b'g' => Some(Instruction::Green),
            b'b' => Some(Instruction::Blue),
            b'v' => Some(Instruction::Violet),
            _ => None,
        }
    }
    fn total_distance(self, cycles: u32) -> u32 {
        cycles * 6 + self as u32
    }

    fn distance(self, other: Self) -> u32 {
        (other as u32 + 6u32 - self as u32 - 1) % 6 + 1
    }
}

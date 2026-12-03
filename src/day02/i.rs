use std::fs;
use std::path::Path;

pub fn run<P: AsRef<Path>>(input: P) -> String {
    let program = parse(input);

    format!(
        "Day 2: {}\nDay 2 part two: {}",
        part1(&program),
        part2(&program)
    )
}

fn parse<P: AsRef<Path>>(input: P) -> Vec<Instruction> {
    let input = fs::read(input).expect("cannot read input");

    input
        .into_iter()
        .filter(|&byte| byte != b'\n' && byte != b'\r')
        .map(Instruction::from_byte)
        .collect::<Option<Vec<Instruction>>>()
        .expect("invalid input")
}

fn part1(instructions: &[Instruction]) -> u32 {
    // Equal or earlier colors start a new cycle; the last color gives the final offset.
    let (cycles, last) =
        instructions
            .iter()
            .fold((0u32, Instruction::Red), |(cycles, previous), &current| {
                let cycles = if current <= previous {
                    cycles + 1
                } else {
                    cycles
                };

                (cycles, current)
            });

    last.total_distance(cycles)
}

fn part2(instructions: &[Instruction]) -> u32 {
    let (mut red, mut orange, mut yellow, mut green, mut blue, mut violet) =
        (0usize, 0usize, 0usize, 0usize, 0usize, 0usize);
    for &instruction in instructions {
        match instruction {
            Instruction::Red => red += 1,
            Instruction::Orange => orange += 1,
            Instruction::Yellow => yellow += 1,
            Instruction::Green => green += 1,
            Instruction::Blue => blue += 1,
            Instruction::Violet => violet += 1,
        }
    }
    let mut counts = [red, orange, yellow, green, blue, violet];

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

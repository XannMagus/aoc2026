mod b;
mod c;
mod d;
mod e;
mod f;
mod g;
mod h;
mod i;
mod j;
mod k;
mod l;
mod m;
mod n;

use std::fs;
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
        "k" => Some(|p| k::run(p)),
        "l" => Some(|p| l::run(p)),
        "m" => Some(|p| m::run(p)),
        "n" => Some(|p| n::run(p)),
        _ => None,
    }
}

fn run<P: AsRef<Path>>(input: P) -> String {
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
    instructions.first().map_or(0, |&first| {
        Instruction::Red.distance(first)
            + instructions
                .windows(2)
                .map(|pair| pair[0].distance(pair[1]))
                .sum::<u32>()
    })
}

fn part2(instructions: &[Instruction]) -> u32 {
    let mut counts = instructions
        .iter()
        .fold([0usize; 6], |mut counts, &instruction| {
            counts[instruction as usize] += 1;
            counts
        });

    let mut current = Instruction::Red;
    let reordered: Vec<Instruction> = std::iter::from_fn(|| {
        let next = Instruction::ALL
            .iter()
            .copied()
            .filter(|&color| counts[color as usize] > 0)
            .max_by_key(|&color| current.distance(color))?;
        counts[next as usize] -= 1;
        current = next;

        Some(next)
    })
    .collect();

    part1(&reordered)
}

#[derive(Clone, Copy, Debug)]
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
    fn distance(self, other: Self) -> u32 {
        (other as u32 + 6u32 - self as u32 - 1) % 6 + 1
    }
}

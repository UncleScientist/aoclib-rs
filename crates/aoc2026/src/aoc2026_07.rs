use std::{collections::HashMap, convert::Infallible, str::FromStr};

use aoclib::Runner;

#[derive(Default)]
pub struct Aoc2026_07 {
    instructions: HashMap<String, Instruction>,
}

impl Aoc2026_07 {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Runner for Aoc2026_07 {
    fn name(&self) -> (usize, usize) {
        (2026, 7)
    }

    fn parse(&mut self) {
        let lines = aoclib::read_lines("input/2026-07.txt");
        self.instructions = generate_instructions(&lines);
    }

    fn part1(&mut self) -> Vec<String> {
        let (x, y) = find_coords_for("SHOVEL", &self.instructions);
        aoclib::output(format!("{x},{y}"))
    }

    fn part2(&mut self) -> Vec<String> {
        aoclib::output("unsolved")
    }
}

fn generate_instructions<S: AsRef<str>>(lines: &[S]) -> HashMap<String, Instruction> {
    lines
        .iter()
        .map(|line| line.as_ref())
        .map(|line| line.parse::<Instruction>().unwrap())
        .map(|instruction| (instruction.name(), instruction))
        .collect()
}

fn find_coords_for<S: AsRef<str>>(name: S, map: &HashMap<String, Instruction>) -> (isize, isize) {
    match map.get(name.as_ref()).unwrap() {
        Instruction::Absolute(_, x, y) => (*x, *y),
        Instruction::Relative(_, from, dx, dy) => {
            let other = find_coords_for(from, map);
            (other.0 + dx, other.1 + dy)
        }
        Instruction::Between(_, first, second) => {
            let first = find_coords_for(first, map);
            let second = find_coords_for(second, map);
            let x = first.0 + second.0;
            let y = first.1 + second.1;
            assert!((x & 1) == 0);
            assert!((y & 1) == 0);
            (x / 2, y / 2)
        }
    }
}

#[derive(Debug, PartialEq)]
enum Instruction {
    Absolute(String, isize, isize),
    Relative(String, String, isize, isize),
    Between(String, String, String),
}

impl Instruction {
    fn name(&self) -> String {
        match self {
            Instruction::Absolute(name, ..)
            | Instruction::Relative(name, ..)
            | Instruction::Between(name, ..) => name.to_string(),
        }
    }
}

impl FromStr for Instruction {
    type Err = Infallible;

    fn from_str(line: &str) -> Result<Self, Self::Err> {
        let mut words = line.split_whitespace();
        let name = words.next().unwrap().to_string();

        // ignore the "is"
        let _ = words.next();

        Ok(match words.next().unwrap() {
            "at" => {
                let (x, y) = words.next().unwrap().split_once(',').unwrap();
                Self::Absolute(name, x.parse().unwrap(), y.parse().unwrap())
            }
            "between" => {
                let first = words.next().unwrap();
                let _ = words.next(); // skip "and"
                let second = words.next().unwrap();

                Self::Between(name, first.into(), second.into())
            }
            offsets => {
                let (dx, dy) = offsets.split_once(',').unwrap();
                let _ = words.next(); // skip "from"
                let from = words.next().unwrap();
                Self::Relative(name, from.into(), dx.parse().unwrap(), dy.parse().unwrap())
            }
        })
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_parse_absolute() {
        assert_eq!(
            Ok(Instruction::Absolute("A".to_string(), 10606, 13707)),
            "A is at 10606,13707".parse::<Instruction>()
        );
    }

    #[test]
    fn test_parse_between() {
        assert_eq!(
            Ok(Instruction::Between(
                "SHOVEL".into(),
                "F".into(),
                "C".into()
            )),
            "SHOVEL is between F and C".parse::<Instruction>()
        );
    }

    #[test]
    fn test_parse_relative() {
        assert_eq!(
            Ok(Instruction::Relative("C".into(), "D".into(), -91, 60)),
            "C is -91,+60 from D".parse::<Instruction>()
        );
    }

    #[test]
    fn test_part1_example() {
        let input = r#"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"#;
        let map = generate_instructions(&input.lines().collect::<Vec<_>>());
        println!("{map:?}");
        assert_eq!((10185, 13797), find_coords_for("SHOVEL", &map));
    }
}

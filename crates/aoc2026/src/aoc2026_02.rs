use std::collections::HashMap;

use aoclib::Runner;

#[derive(Default)]
pub struct Aoc2026_02 {
    program: Program,
}

impl Aoc2026_02 {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Runner for Aoc2026_02 {
    fn name(&self) -> (usize, usize) {
        (2026, 2)
    }

    fn parse(&mut self) {
        let lines = aoclib::read_lines("input/2026-02.txt");
        self.program = Program::new(lines[0].as_str());
    }

    fn part1(&mut self) -> Vec<String> {
        aoclib::output(self.program.get_dist())
    }

    fn part2(&mut self) -> Vec<String> {
        aoclib::output(self.program.get_longest())
    }
}

#[derive(Debug, Default)]
struct Program {
    instructions: Vec<usize>,
}

impl Program {
    fn new(line: &str) -> Self {
        Self {
            instructions: line.chars().map(|ch| ch.to_number()).collect(),
        }
    }

    fn get_dist(&self) -> usize {
        self.instructions
            .iter()
            .fold((0, 0), |(dist, prev), next| {
                if *next > prev {
                    (dist + *next - prev, *next)
                } else {
                    (dist + (6 + *next) - prev, *next)
                }
            })
            .0
    }

    fn get_longest(&self) -> usize {
        let mut map = HashMap::<usize, usize>::new();
        for pos in &self.instructions {
            *map.entry(*pos).or_default() += 1;
        }

        let mut prev = 0;
        let mut total_dist = 0;
        for color in [0, 5, 4, 3, 2, 1] {
            if let Some(count) = map.get(&color) {
                if prev == color {
                    total_dist += 6;
                } else {
                    total_dist += ((6 + color) - prev) % 6;
                }
                if *count > 1 {
                    total_dist += (count - 1) * 6;
                }
                prev = color;
            }
        }

        total_dist
    }
}

trait ToNumber {
    fn to_number(&self) -> usize;
}

impl ToNumber for char {
    fn to_number(&self) -> usize {
        match self {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("invalid char {self}"),
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part1() {
        let cases = vec![
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ];
        for case in cases {
            let program = Program::new(case.0);
            assert_eq!(case.1, program.get_dist());
        }
    }

    #[test]
    fn part2() {
        let cases = vec![
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];
        for case in cases {
            let program = Program::new(case.0);
            assert_eq!(case.1, program.get_longest());
        }
    }
}

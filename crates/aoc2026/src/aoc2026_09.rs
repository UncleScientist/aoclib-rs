use std::fmt::Display;

use aoclib::Runner;

#[derive(Default)]
pub struct Aoc2026_09 {
    mainboard: Mainboard,
}

impl Aoc2026_09 {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Runner for Aoc2026_09 {
    fn name(&self) -> (usize, usize) {
        (2026, 9)
    }

    fn parse(&mut self) {
        let lines = aoclib::read_lines("input/2026-09.txt");
        self.mainboard = Mainboard::new(&lines);
        println!("{}", self.mainboard);
    }

    fn part1(&mut self) -> Vec<String> {
        aoclib::output("unsolved")
    }

    fn part2(&mut self) -> Vec<String> {
        aoclib::output("unsolved")
    }
}

#[derive(Default, Debug)]
struct Mainboard {
    traces: Vec<Vec<Trace>>,
}

impl Mainboard {
    fn new(lines: &[String]) -> Self {
        Self {
            traces: lines
                .iter()
                .map(|line| line.chars().map(|ch| ch.into()).collect())
                .collect(),
        }
    }
}

impl Display for Mainboard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in &self.traces {
            for trace in row {
                write!(f, "{trace}")?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

#[derive(Debug, Default)]
enum Trace {
    UpperLeft,
    UpperRight,
    LowerLeft,
    LowerRight,
    Vertical,
    Horizontal,
    #[default]
    Broken,
    Obstruction,
}

impl Display for Trace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Trace::UpperLeft => "\u{250F}",
                Trace::UpperRight => "\u{2513}",
                Trace::LowerLeft => "\u{2517}",
                Trace::LowerRight => "\u{251b}",
                Trace::Vertical => "\u{2503}",
                Trace::Horizontal => "\u{2501}",
                Trace::Broken => " ",
                Trace::Obstruction => "\u{2589}",
            }
        )
    }
}

impl From<char> for Trace {
    fn from(value: char) -> Self {
        match value {
            '#' => Self::Obstruction,
            '.' => Self::Broken,
            '|' => Self::Vertical,
            '-' => Self::Horizontal,
            'F' => Self::UpperLeft,
            '7' => Self::UpperRight,
            'L' => Self::LowerLeft,
            'J' => Self::LowerRight,
            _ => panic!("invalid trace type '{value}'"),
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part1a() {
        let lines = [
            "...#..".to_string(),
            "......".to_string(),
            "F...F.".to_string(),
            "L..7..".to_string(),
            "......".to_string(),
            "...#..".to_string(),
        ];
        let mb = Mainboard::new(&lines);
        println!("{mb}");
        assert!(false);
    }
}

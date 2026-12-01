use aoclib::{LineParser, Runner};

use std::collections::HashMap;

#[derive(Default)]
pub struct Aoc2026_01 {
    data: HashMap<usize, usize>,
}

impl Aoc2026_01 {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Runner for Aoc2026_01 {
    fn name(&self) -> (usize, usize) {
        (2026, 1)
    }

    fn parse(&mut self) {
        let lines = aoclib::read_lines("input/2026-01.txt");
        let parsed: Vec<usize> = lines.parse_lines();
        for p in parsed {
            *self.data.entry(p).or_insert(0) += 1;
        }
    }

    fn part1(&mut self) -> Vec<String> {
        let mut tuples = self.data.iter().collect::<Vec<_>>();
        tuples.sort_by_key(|item| item.1);
        let best = tuples
            .iter()
            .rev()
            .take(3)
            .map(|item| item.0)
            .product::<usize>();
        aoclib::output(best)
    }

    fn part2(&mut self) -> Vec<String> {
        let mut tuples = self.data.iter().collect::<Vec<_>>();
        tuples.sort_by_key(|item| item.1);
        let best = tuples.iter().take(3).map(|item| item.0).product::<usize>();
        aoclib::output(best)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use aoclib::LineParser;

    const DATA: &str = r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"#;

    #[test]
    fn test_part_1() {
        let mut aoc = Aoc2026_01::new();
        let lines = DATA
            .lines()
            .map(|line| line.to_string())
            .collect::<Vec<_>>();
        let parsed: Vec<usize> = lines.parse_lines();
        for p in parsed {
            *aoc.data.entry(p).or_insert(0) += 1;
        }
        let result = &aoc.part1()[0];
        assert_eq!("186276", result.as_str());
    }

    #[test]
    fn test_part_2() {
        let mut aoc = Aoc2026_01::new();
        let lines = DATA
            .lines()
            .map(|line| line.to_string())
            .collect::<Vec<_>>();
        let parsed: Vec<usize> = lines.parse_lines();
        for p in parsed {
            *aoc.data.entry(p).or_insert(0) += 1;
        }
        let result = &aoc.part2()[0];
        assert_eq!("193050", result.as_str());
    }
}

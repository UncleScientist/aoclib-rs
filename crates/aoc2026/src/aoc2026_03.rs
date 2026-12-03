use std::collections::HashSet;

use aoclib::Runner;

#[derive(Default)]
pub struct Aoc2026_03 {
    forest: Forest,
}

impl Aoc2026_03 {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Runner for Aoc2026_03 {
    fn name(&self) -> (usize, usize) {
        (2026, 3)
    }

    fn parse(&mut self) {
        let lines = aoclib::read_lines("input/2026-03.txt");
        self.forest = Forest::new(&lines);
    }

    fn part1(&mut self) -> Vec<String> {
        aoclib::output(self.forest.count_squares())
    }

    fn part2(&mut self) -> Vec<String> {
        aoclib::output(self.forest.count_rotating_squares())
    }
}

#[derive(Debug, Default)]
struct Forest {
    trees: HashSet<(usize, usize)>,
    width: usize,
    height: usize,
}

impl Forest {
    fn new(lines: &[String]) -> Self {
        let width = lines[0].len();
        let height = lines.len();
        let mut trees = HashSet::new();

        for (r, row) in lines.iter().enumerate() {
            for (c, ch) in row.chars().enumerate() {
                if ch == '#' {
                    trees.insert((r, c));
                }
            }
        }

        Self {
            width,
            height,
            trees,
        }
    }

    fn iter_squares(&self) -> SquareIterator {
        SquareIterator {
            width: self.width,
            height: self.height,
            row: 0,
            col: 0,
            size: 1,
        }
    }

    fn iter_rotating_squares(&self) -> RotatingSquareIterator {
        RotatingSquareIterator {
            width: self.width,
            height: self.height,
            row: 0,
            col: 0,
            size: 1,
            rotation: 0,
        }
    }

    fn count_squares(&self) -> usize {
        let mut count = 0;

        for pattern in self.iter_squares() {
            if pattern.iter().all(|x| self.trees.contains(x)) {
                count += 1;
            }
        }

        count
    }

    fn count_rotating_squares(&self) -> usize {
        let mut count = 0;

        for pattern in self.iter_rotating_squares() {
            if pattern.iter().all(|x| self.trees.contains(x)) {
                count += 1;
            }
        }

        count
    }
}

fn _print_square_patterns(squiterator: &mut RotatingSquareIterator, width: usize, height: usize) {
    for pattern in squiterator {
        println!("{pattern:?}");
        for row in 0..height {
            print!("  ");
            for col in 0..width {
                if pattern.contains(&(row, col)) {
                    print!("#");
                } else {
                    print!(".");
                }
            }
            println!();
        }
    }
}

struct SquareIterator {
    width: usize,
    height: usize,
    row: usize,
    col: usize,
    size: usize,
}

impl Iterator for SquareIterator {
    type Item = Vec<(usize, usize)>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.row + self.size >= self.height || self.col + self.size >= self.width {
            return None;
        }

        let return_value = vec![
            (self.row, self.col),
            (self.row, self.col + self.size),
            (self.row + self.size, self.col + self.size),
            (self.row + self.size, self.col),
        ];

        self.col += 1;
        if self.col + self.size >= self.width {
            self.col = 0;
            self.row += 1;

            if self.row + self.size >= self.height {
                self.row = 0;
                self.size += 1;
            }
        }

        Some(return_value)
    }
}

#[derive(Debug)]
struct RotatingSquareIterator {
    width: usize,
    height: usize,
    row: usize,
    col: usize,
    size: usize,
    rotation: usize,
}

impl Iterator for RotatingSquareIterator {
    type Item = Vec<(usize, usize)>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.row + self.size >= self.height || self.col + self.size >= self.width {
            return None;
        }

        let return_value = vec![
            (self.row, self.col + self.rotation),
            (self.row + self.rotation, self.col + self.size),
            (self.row + self.size, self.col + self.size - self.rotation),
            (self.row + self.size - self.rotation, self.col),
        ];

        self.rotation += 1;
        if self.rotation == self.size {
            self.rotation = 0;
            self.col += 1;
            if self.col + self.size >= self.width {
                self.col = 0;
                self.row += 1;

                if self.row + self.size >= self.height {
                    self.row = 0;
                    self.size += 1;
                }
            }
        }

        Some(return_value)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    const SIMPLE_FOREST: &str = ".##..\n.##.#\n.....\n#.##.\n..##.\n";

    #[test]
    fn test_build_forest() {
        let data = SIMPLE_FOREST
            .lines()
            .map(|s| s.to_string())
            .collect::<Vec<_>>();
        let forest = Forest::new(&data);

        assert_eq!(10, forest.trees.len());
    }

    #[test]
    fn test_simple_forest() {
        let data = SIMPLE_FOREST
            .lines()
            .map(|s| s.to_string())
            .collect::<Vec<_>>();
        let forest = Forest::new(&data);
        assert_eq!(2, forest.count_squares());
    }

    #[test]
    fn test_massive_rotating_square() {
        let grid = [
            "#######\n".to_string(),
            "#######\n".to_string(),
            "#######\n".to_string(),
            "#######\n".to_string(),
            "#######\n".to_string(),
            "#######\n".to_string(),
            "#######\n".to_string(),
        ];

        let forest = Forest::new(&grid);

        assert_eq!(196, forest.count_rotating_squares());
    }
}

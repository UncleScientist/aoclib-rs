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
        SquareIterator::new(self.width, self.height, Rotation::None)
    }

    fn iter_rotating_squares(&self) -> SquareIterator {
        SquareIterator::new(self.width, self.height, Rotation::Rotating)
    }

    fn all_trees(&self, pattern: &[(usize, usize)]) -> bool {
        pattern.iter().all(|pat| self.trees.contains(pat))
    }

    fn count_squares(&self) -> usize {
        self.iter_squares()
            .filter(|pat| self.all_trees(pat))
            .count()
    }

    fn count_rotating_squares(&self) -> usize {
        self.iter_rotating_squares()
            .filter(|pat| self.all_trees(pat))
            .count()
    }

    #[cfg(test)]
    fn _count_rotating_squares(&self) -> usize {
        let mut total = 0;
        for (row, col) in &self.trees {
            println!("-- starting at {row},{col} --");
            let ipsi = InPlaceSquareIterator::new(self.width, self.height, *row, *col);

            total += ipsi
                .filter(|pat| {
                    _print_pattern(self.width, self.height, pat);
                    let result = self.all_trees(pat);
                    if result {
                        println!("   > found 1");
                    }
                    result
                })
                .count();
        }

        total
    }
}

fn _print_pattern(width: usize, height: usize, pat: &[(usize, usize)]) {
    for row in 0..height {
        for col in 0..width {
            if pat.contains(&(row, col)) {
                print!("#");
            } else {
                print!(".");
            }
        }
        println!();
    }
    println!();
}

fn _print_square_patterns(squiterator: &mut SquareIterator, width: usize, height: usize) {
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

enum Rotation {
    None,
    Rotating,
}

#[cfg(test)]
struct InPlaceSquareIterator {
    _width: usize,
    _height: usize,
    row: usize,
    col: usize,
    size: usize,
    rotation: usize,
}

#[cfg(test)]
impl InPlaceSquareIterator {
    fn new(width: usize, height: usize, row: usize, col: usize) -> Self {
        let size = (height - row).min(width - col);
        Self {
            _width: width,
            _height: height,
            row,
            col,
            size,
            rotation: size - 1,
        }
    }
}

#[cfg(test)]
impl Iterator for InPlaceSquareIterator {
    type Item = Vec<(usize, usize)>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.size == 0 {
            return None;
        }

        let return_value = vec![
            (self.row, self.col),
            (
                self.row + self.rotation,
                self.col + self.size - self.rotation,
            ),
            (
                self.row + self.size,
                self.col + self.size - 2 * self.rotation,
            ),
            (
                self.row + self.size - self.rotation,
                self.col - self.rotation,
            ),
        ];

        if self.rotation == 0 {
            self.size -= 1;
            self.rotation = self.rotation.saturating_sub(1);
        } else {
            self.rotation -= 1;
            // TODO: check if points are out of bounds; if so, dec size & reset rotation
        }

        Some(return_value)
    }
}

struct SquareIterator {
    width: usize,
    height: usize,
    row: usize,
    col: usize,
    size: usize,
    rotation: usize,
    rotating: Rotation,
}

impl SquareIterator {
    fn new(width: usize, height: usize, rotating: Rotation) -> Self {
        Self {
            width,
            height,
            row: 0,
            col: 0,
            size: 1,
            rotation: 0,
            rotating,
        }
    }

    fn rotating(&self) -> bool {
        matches!(self.rotating, Rotation::Rotating)
    }
}

impl Iterator for SquareIterator {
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

        if self.rotating() {
            self.rotation += 1;
        }

        if !self.rotating() || self.rotation == self.size {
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

    #[test]
    #[ignore]
    fn test_five_squares() {
        let grid = [
            "#.###".to_string(),
            ".##.#".to_string(),
            "##.##".to_string(),
            ".#.#.".to_string(),
            ".##.#".to_string(),
        ];
        let forest = Forest::new(&grid);
        for pat in forest.iter_rotating_squares() {
            _print_pattern(forest.width, forest.height, &pat);
            if forest.all_trees(&pat) {
                println!("   > found 1");
            }
        }
        assert_eq!(5, forest._count_rotating_squares());
    }
}

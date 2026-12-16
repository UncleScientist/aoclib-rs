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
    }

    fn part1(&mut self) -> Vec<String> {
        let result = self.mainboard.fill_in_grid();
        aoclib::output(result.time_to_print())
    }

    fn part2(&mut self) -> Vec<String> {
        aoclib::output("unsolved")
    }
}

#[derive(Default, Debug, Clone)]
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

    fn time_to_print(&self) -> usize {
        let mut total = 0;
        for (r, row) in self.traces.iter().enumerate() {
            for (c, trace) in row.iter().enumerate() {
                total += trace.cost() * (1 + r + 1000 * c);
            }
        }

        total
    }

    fn fill_in_grid(&self) -> Self {
        let mut mb = self.clone();
        let mut changed = true;

        while changed {
            changed = false;
            for row in 0..mb.traces.len() {
                for col in 0..mb.traces[row].len() {
                    if mb.traces[row][col] == Trace::Broken {
                        let poss = mb.trace_check(row, col);
                        use Check::*;
                        use Trace::*;

                        #[rustfmt::skip]
                        let insert = match poss {
                            // blocked possibilities
                            Poss { up: Blockage, right: Blockage, .. } => UpperRight,
                            Poss { up: Blockage, left: Blockage, .. } => UpperLeft,
                            Poss { up: Blockage, down: Blockage, .. } => Horizontal,
                            Poss { right: Blockage, down: Blockage, .. } => LowerRight,
                            Poss { right: Blockage, left: Blockage, .. } => Vertical,
                            Poss { down: Blockage, left: Blockage, .. } => LowerLeft,
                            // connection possibilities
                            Poss { up: Connection, right: Connection, .. } => LowerLeft,
                            Poss { up: Connection, left: Connection, .. } => LowerRight,
                            Poss { up: Connection, down: Connection, .. } => Vertical,
                            Poss { right: Connection, down: Connection, .. } => UpperLeft,
                            Poss { right: Connection, left: Connection, .. } => Horizontal,
                            Poss { down: Connection, left: Connection, .. } => UpperRight,
                            // everything else stays broken
                            _ => Broken,
                        };
                        if mb.traces[row][col] != insert {
                            changed = true;
                            mb.traces[row][col] = insert;
                        }
                    }
                }
            }
        }

        mb
    }

    fn trace_check(&self, row: usize, col: usize) -> Poss {
        let up = if row == 0 {
            Check::Blockage
        } else {
            self.traces[row - 1][col].can_go_down()
        };

        let right = if col + 1 >= self.traces[0].len() {
            Check::Blockage
        } else {
            self.traces[row][col + 1].can_go_left()
        };

        let down = if row + 1 >= self.traces.len() {
            Check::Blockage
        } else {
            self.traces[row + 1][col].can_go_up()
        };

        let left = if col == 0 {
            Check::Blockage
        } else {
            self.traces[row][col - 1].can_go_right()
        };

        Poss {
            up,
            right,
            down,
            left,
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

#[derive(Debug)]
struct Poss {
    up: Check,
    right: Check,
    down: Check,
    left: Check,
}

#[derive(Debug)]
enum Check {
    Connection,
    Blockage,
    Unknown,
}

#[derive(Debug, Default, PartialEq, Copy, Clone)]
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

impl Trace {
    fn cost(&self) -> usize {
        match self {
            Trace::UpperLeft => 5,
            Trace::UpperRight => 7,
            Trace::LowerLeft => 11,
            Trace::LowerRight => 13,
            Trace::Vertical => 2,
            Trace::Horizontal => 3,
            Trace::Broken => 0,
            Trace::Obstruction => 0,
        }
    }
    fn can_go_down(&self) -> Check {
        match self {
            Self::Obstruction | Self::Horizontal | Self::LowerLeft | Self::LowerRight => {
                Check::Blockage
            }
            Self::Broken => Check::Unknown,
            Self::Vertical | Self::UpperLeft | Self::UpperRight => Check::Connection,
        }
    }

    fn can_go_right(&self) -> Check {
        match self {
            Self::Obstruction | Self::Vertical | Self::UpperRight | Self::LowerRight => {
                Check::Blockage
            }
            Self::Broken => Check::Unknown,
            Self::Horizontal | Self::UpperLeft | Self::LowerLeft => Check::Connection,
        }
    }

    fn can_go_up(&self) -> Check {
        match self {
            Self::Obstruction | Self::Horizontal | Self::UpperLeft | Self::UpperRight => {
                Check::Blockage
            }
            Self::Broken => Check::Unknown,
            Self::Vertical | Self::LowerLeft | Self::LowerRight => Check::Connection,
        }
    }

    fn can_go_left(&self) -> Check {
        match self {
            Self::Obstruction | Self::Vertical | Self::UpperLeft | Self::LowerLeft => {
                Check::Blockage
            }
            Self::Broken => Check::Unknown,
            Self::Horizontal | Self::UpperRight | Self::LowerRight => Check::Connection,
        }
    }
}

impl Display for Trace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Self::UpperLeft => "\u{250F}",
                Self::UpperRight => "\u{2513}",
                Self::LowerLeft => "\u{2517}",
                Self::LowerRight => "\u{251b}",
                Self::Vertical => "\u{2503}",
                Self::Horizontal => "\u{2501}",
                Self::Broken => " ",
                Self::Obstruction => "\u{2589}",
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

    #[ignore]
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
        mb.fill_in_grid();
        assert!(false);
    }

    #[test]
    fn test_tiny() {
        let lines = ["F-7".to_string(), "|#|".to_string(), "L-J".to_string()];
        let mb = Mainboard::new(&lines);

        assert_eq!(50104, mb.time_to_print());
    }

    #[test]
    fn test_large() {
        let lines = [
            "..........".to_string(),
            ".|.F..|...".to_string(),
            "..|....-..".to_string(),
            "...L.F-..J".to_string(),
            "L...#...-.".to_string(),
            ".....-...|".to_string(),
            "..7#L..|..".to_string(),
            "|.........".to_string(),
            "..||..-.-.".to_string(),
            "..........".to_string(),
        ];
        let mb = Mainboard::new(&lines);
        let filled_in = mb.fill_in_grid();

        assert_eq!(1853455, filled_in.time_to_print());
    }
}

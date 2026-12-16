use std::{
    collections::{HashMap, HashSet},
    fmt::Display,
};

use aoclib::{DisjointSet, Runner};

#[derive(Default)]
pub struct Aoc2026_09 {
    mainboard: Mainboard,
    part1_solution: Mainboard,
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
        self.part1_solution = self.mainboard.fill_in_grid();
        println!("{}", self.part1_solution);
        self.part1_solution.get_next_region();
        aoclib::output(self.part1_solution.time_to_print())
    }

    fn part2(&mut self) -> Vec<String> {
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
        let _complete = filled_in.draw_rest_of_owl(0);

        // self.part1_solution.draw_rest_of_owl(0);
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

    fn get_next_region(&self) -> HashMap<(usize, usize), Vec<Trace>> {
        let rows = self.traces.len();
        let cols = self.traces[0].len();

        let mut found = None;
        // FIXME: Change this back to 0 before sumitting an answer!
        'found: for row in 2..rows {
            for col in 0..cols {
                if self.traces[row][col] == Trace::Broken {
                    found = Some((row, col));
                    break 'found;
                }
            }
        }

        let Some(found) = found else {
            return HashMap::new();
        };

        let mut queue = Vec::from([found]);
        let mut visited = HashSet::new();
        let mut broken = HashSet::new();
        while let Some((row, col)) = queue.pop() {
            if self.traces[row][col] != Trace::Broken {
                continue;
            }
            broken.insert((row, col));
            if visited.insert((row, col)) {
                if row > 0 {
                    queue.push((row - 1, col));
                }
                if row + 1 < rows {
                    queue.push((row + 1, col));
                }
                if col > 0 {
                    queue.push((row, col - 1));
                }
                if col + 1 < cols {
                    queue.push((row, col + 1));
                }
            }
        }

        let mut region = HashMap::<(usize, usize), Vec<Trace>>::new();
        for (row, col) in broken {
            use Trace::*;

            let poss = self.trace_check(row, col);
            if poss.up.connected() {
                if poss.down.unknown() {
                    region.entry((row, col)).or_default().push(Vertical);
                }
                if poss.left.unknown() {
                    region.entry((row, col)).or_default().push(LowerRight);
                }
                if poss.right.unknown() {
                    region.entry((row, col)).or_default().push(LowerLeft);
                }
            }

            if poss.right.connected() {
                if poss.down.unknown() {
                    region.entry((row, col)).or_default().push(UpperLeft);
                }
                if poss.left.unknown() {
                    region.entry((row, col)).or_default().push(Horizontal);
                }
                if poss.up.unknown() {
                    region.entry((row, col)).or_default().push(LowerLeft);
                }
            }

            if poss.left.connected() {
                if poss.down.unknown() {
                    region.entry((row, col)).or_default().push(UpperRight);
                }
                if poss.right.unknown() {
                    region.entry((row, col)).or_default().push(Horizontal);
                }
                if poss.up.unknown() {
                    region.entry((row, col)).or_default().push(LowerRight);
                }
            }

            if poss.down.connected() {
                if poss.left.unknown() {
                    region.entry((row, col)).or_default().push(UpperRight);
                }
                if poss.right.unknown() {
                    region.entry((row, col)).or_default().push(UpperLeft);
                }
                if poss.up.unknown() {
                    region.entry((row, col)).or_default().push(Vertical);
                }
            }
        }

        region
    }

    fn generate_disjoint_set(&self) -> DisjointSet {
        let mut ds = DisjointSet::init_by_size(self.traces.len() * self.traces[0].len());
        let rows = self.traces.len();
        let cols = self.traces[0].len();

        for row in 0..rows {
            for col in 0..cols {
                let poss = self.trace_check(row, col);
                let cur = row * cols + col;

                #[rustfmt::skip]
                {
                    if poss.up == Check::Connection { ds.union(cur, cur - row); }
                    if poss.down == Check::Connection { ds.union(cur, cur + row); }
                    if poss.left == Check::Connection { ds.union(cur, cur - 1); }
                    if poss.right == Check::Connection { ds.union(cur, cur + 1); }
                };
            }
        }

        ds
    }

    fn try_trace_at(&mut self, row: usize, col: usize, trace: Trace) -> Self {
        self.traces[row][col] = trace;
        self.fill_in_grid()
    }

    fn all_solved_for_points<'a, T: Iterator<Item = &'a (usize, usize)>>(
        &self,
        mut iter: T,
    ) -> bool {
        iter.all(|&(row, col)| self.traces[row][col] != Trace::Broken)
    }

    fn increase_depth(&self, region: &HashMap<(usize, usize), Vec<Trace>>, depth: usize) -> Self {
        println!("Depth: {depth}");
        println!("{region:?}");

        let mut mb = self.clone();
        for (point, list) in region {
            for option in list {
                let fill = mb.try_trace_at(point.0, point.1, *option);
                println!("{point:?} + {option:?}");
                println!("{fill}");
                println!("----------------------------");

                for (point, _) in region {
                    if fill.traces[point.0][point.1] == Trace::Broken {
                        let result = fill.increase_depth(region, depth + 1);
                        if result.all_solved_for_points(region.keys()) {
                            let mut ds = fill.generate_disjoint_set();
                            let cols = fill.traces[0].len();
                            for (point, _) in region {
                                println!("{point:?} -> {}", ds.find(point.0 * cols + point.1));
                            }
                        }
                    }
                }
            }
        }
        println!("<---- back up a level");

        todo!()
    }

    fn draw_rest_of_owl(&self, depth: usize) -> Self {
        let region = self.get_next_region();

        self.increase_depth(&region, 0)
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

#[derive(Debug, PartialEq)]
enum Check {
    Connection,
    Blockage,
    Unknown,
}

impl Check {
    fn connected(&self) -> bool {
        *self == Self::Connection
    }

    fn unknown(&self) -> bool {
        *self == Self::Unknown
    }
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
                Self::Broken => ".",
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

        println!("{filled_in}");
        let complete = filled_in.draw_rest_of_owl(0);
        assert_eq!(2663193, complete.time_to_print());
    }
}

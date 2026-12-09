use std::collections::{HashMap, HashSet, VecDeque};

use aoclib::Runner;

#[derive(Default)]
pub struct Aoc2026_06 {
    lighting: Lighting,
}

impl Aoc2026_06 {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Runner for Aoc2026_06 {
    fn name(&self) -> (usize, usize) {
        (2026, 6)
    }

    fn parse(&mut self) {
        let lines = aoclib::read_lines("input/2026-06.txt");
        for line in lines {
            self.lighting.add(&line);
        }
    }

    fn part1(&mut self) -> Vec<String> {
        aoclib::output(self.lighting.find_center())
    }

    fn part2(&mut self) -> Vec<String> {
        self.lighting.messing_around();
        aoclib::output("unsolved")
    }
}

// know: a and b
//   calculate c is opposite a, and d is opposite b
//
//   ab  ab  ba  ba
//   cd  dc  cd  dc
//
//   cd  dc  cd  dc
//   ab  ab  ba  ba

#[derive(Debug, Default)]
struct Lighting {
    lights: HashMap<usize, HashSet<usize>>,
}

impl Lighting {
    fn add(&mut self, line: &str) {
        let (left, rights) = line.split_once('-').unwrap();
        let left = left.parse::<usize>().unwrap();
        for right in rights.split(',').map(|right| right.parse().unwrap()) {
            self.lights.entry(left).or_default().insert(right);
            self.lights.entry(right).or_default().insert(left);
        }
    }

    fn side_length(&self) -> usize {
        self.lights.len().isqrt()
    }

    fn corners(&self) -> Vec<usize> {
        self.lights
            .iter()
            .filter_map(|(corner, set)| if set.len() == 2 { Some(corner) } else { None })
            .copied()
            .collect()
    }

    fn find_dists(&self, from: usize) -> HashMap<usize, usize> {
        let mut result = HashMap::new();

        let mut queue = VecDeque::from([(from, 0)]);
        let mut visited = HashSet::new();
        while let Some((pos, dist)) = queue.pop_front() {
            if visited.insert(pos) {
                result.insert(pos, dist);
                for neighbor in &self.lights[&pos] {
                    queue.push_back((*neighbor, dist + 1));
                }
            }
        }

        result
    }

    fn get_adjacent_dists(
        &self,
        corners: &[usize],
    ) -> (HashMap<usize, usize>, HashMap<usize, usize>) {
        let first_corner = corners[0];

        let dists1 = self.find_dists(first_corner);
        let sidelen = self.side_length() - 1;
        let second_corner = if dists1[&corners[1]] == sidelen {
            corners[1]
        } else {
            corners[2]
        };

        (dists1, self.find_dists(second_corner))
    }

    fn find_center(&self) -> usize {
        let corners = self.corners();
        let sidelen = self.side_length() - 1;
        let (dists1, dists2) = self.get_adjacent_dists(&corners);

        println!("   1: {} {}", dists1[&1], dists2[&1]);
        println!("   2: {} {}", dists1[&2], dists2[&2]);
        println!("   3: {} {}", dists1[&3], dists2[&3]);
        println!("2026: {} {}", dists1[&2026], dists2[&2026]);

        // x + y = 63
        // 40 - x + y = 31
        //
        // y = 63 - x
        // y = 31 - 40 + x
        // 63 - x = x - 9
        // 63 = 2x - 9
        // 72 = 2x
        //  x = 36 ==> 36 + y = 63; y = 27
        //
        // (0,0)
        //  a                                            b
        //
        //
        //
        //
        //               63                     31
        //
        //
        //
        //                               1
        //
        //
        //
        //
        //
        //
        //
        //
        //
        //  c                                             d (40,40)

        for index in dists1.keys() {
            if dists1[index] == dists2[index] && dists1[index] == sidelen {
                return *index;
            }
        }

        panic!("not found");
    }

    fn messing_around(&self) {
        let corners = self.corners();
        let sidelen = self.side_length() - 1;
        let (dists1, dists2) = self.get_adjacent_dists(&corners);

        //          a                 b
        // bottom: x+y             (40-x)+y
        //      ..
        //      ab
        //   left: x+(40-y)             x+y
        //      a.
        //      b.
        //    top: (40-x)+(40-y)      x + (40-y)
        //      ba
        //      ..
        //  right: (40-x)+y,       (40-x)+(40-y)
        //      .b
        //      .a
        //
        // Then repeat the above with a & b swapped.
        //

        let d1 = dists1[&1] as isize;
        let d2 = dists2[&1] as isize;

        // bottom
        //    x + y = d1; y = d1 - x
        //    (40 - x) + y = d2; y = d2 + x - 40
        //
        //    d1 - x = d2 + x - 40
        //    d1 = d2 + 2x - 40
        // solution:
        //    x = (d1 - d2 + 40) / 2
        //    y = d1 - x
        //
        // left:
        //    x+(40-y) = d1; y = x + 40 - d1
        //    x + y = d2; y = d2 - x
        //
        //    d2 - x = x + 40 - d1
        //    d2 = 2x + 40 - d1
        // solution:
        //    x = (d2 + d1 - 40) / 2
        //    y = d2 - x
        //
        // top:
        //    (40 - x) + (40 - y) = d1; y = 80 - d1 - x
        //    x + (40 - y) = d2; y = x + 40 - d2
        //
        //    80 - d1 - x = x + 40 - d2
        //    40 = 2x - d2 + d1
        //    40 + d2 - d1 = 2x
        // solution:
        //    x = (40 + d2 - d1) / 2
        //    y = x + 40 - d2
        //
        // right:
        //    (40 - x) + y = d1; y = d1 + x - 40
        //    (40 - x) + (40 - y) = d2; y = 80 - d2 - x
        //
        //    d1 + x - 40 = 80 - d2 - x
        //    x = (120 - d2 - d1) / 2
        //    y = d1 + x - 40
        //

        //
        println!("Corner A dist: {d1}, Corner B dist: {d2}");
        let x = (d1 - d2 + 40) / 2;
        let y = d1 - x;
        println!("   {x},{y} (bottom)");
        let x = (d2 + d1 - 40) / 2;
        let y = d2 - x;
        println!("   {x},{y} (left)");
        let x = (40 - d2 - d1) / 2;
        let y = x + 40 - d2;
        println!("   {x},{y} (top)");
        let x = (120 - d2 - d1) / 2;
        let y = d1 + x - 40;
        println!("   {x},{y} (right)");
    }
}

#[cfg(test)]
mod test {
    use super::*;

    const TEST_DATA: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";

    #[test]
    fn test_parse() {
        let mut lighting = Lighting::default();
        for line in TEST_DATA.lines() {
            lighting.add(line);
        }

        assert_eq!(6, lighting.find_center());
    }
}

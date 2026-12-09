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
        aoclib::output("unsolved")
    }
}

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

    fn find_center(&self) -> usize {
        let corners = self.corners();
        let first_corner = corners[0];

        let dists1 = self.find_dists(first_corner);
        let sidelen = self.side_length() - 1;
        let second_corner = if dists1[&corners[1]] == sidelen {
            corners[1]
        } else {
            corners[2]
        };

        let dists2 = self.find_dists(second_corner);

        for index in dists1.keys() {
            if dists1[index] == dists2[index] && dists1[index] == sidelen {
                return *index;
            }
        }

        panic!("not found");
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

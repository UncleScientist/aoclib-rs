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
        let solution = self
            .lighting
            .find_location(2026, &[(1, 47, 30), (2, 29, 59), (3, 56, 35)]);
        aoclib::output(format!("{},{}", solution.0, solution.1))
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

        // println!("   1: {} {}", dists1[&1], dists2[&1]);
        // println!("   2: {} {}", dists1[&2], dists2[&2]);
        // println!("   3: {} {}", dists1[&3], dists2[&3]);
        // println!("2026: {} {}", dists1[&2026], dists2[&2026]);

        for index in dists1.keys() {
            if dists1[index] == dists2[index] && dists1[index] == sidelen {
                return *index;
            }
        }

        panic!("not found");
    }

    //    1 -> [(13, 4), (27, 4), (13, 36), (27, 36), (4, 13), (36, 13), (4, 27), (36, 27)]
    //    2 -> [(31, 33), (9, 33), (31, 7), (9, 7), (33, 31), (7, 31), (33, 9), (7, 9)]
    //    3 -> [(4, 9), (36, 9), (4, 31), (36, 31), (9, 4), (31, 4), (9, 36), (31, 36)]
    // 2026 -> [(16, 26), (24, 26), (16, 14), (24, 14), (26, 16), (14, 16), (26, 24), (14, 24)]
    fn find_location(&self, unknown: usize, knowns: &[(usize, usize, usize)]) -> (isize, isize) {
        let corners = self.corners();
        let (dists1, dists2) = self.get_adjacent_dists(&corners);

        let mut coords = Vec::new();
        let mut positions = Vec::new();
        for (light, xpos, ypos) in knowns {
            let d1 = dists1[light] as isize;
            let d2 = dists2[light] as isize;
            coords.push(self.get_coords(d1, d2));
            positions.push((*xpos as isize, *ypos as isize));
        }

        let unknown1 = dists1[&unknown] as isize;
        let unknown2 = dists2[&unknown] as isize;
        let unknown_coords = self.get_coords(unknown1, unknown2);

        let positions = positions
            .windows(2)
            .map(|a| (a[1].0 - a[0].0, a[1].1 - a[0].1))
            .collect::<Vec<_>>();
        // println!("positions: {positions:?}");

        // println!("coordinates");
        let mut solution = None;
        for vec_pair in coords.windows(2) {
            for (idx, (a, b)) in vec_pair[0].iter().zip(vec_pair[1].iter()).enumerate() {
                // println!("a={a:?}, b={b:?}");
                let this_delta = (b.0 - a.0, b.1 - a.1);
                if this_delta == positions[0] {
                    // println!("{coords:?}");
                    // println!("Found @ {idx}");
                    solution = Some(idx);
                    break;
                }
            }
        }

        let Some(solution) = solution else {
            panic!("Not found");
        };

        // println!("{:?}", coords[0][solution]);
        // println!("{:?}", coords[1][solution + 1]);

        for (idx, vec_pair) in coords.windows(2).enumerate() {
            let first = vec_pair[0][solution];
            let second = vec_pair[1][solution];
            let this_delta = (second.0 - first.0, second.1 - first.1);
            // println!(" ->  pos={:?}, this={this_delta:?}", positions[idx]);
            assert_eq!(this_delta, positions[idx])
        }

        // println!("{:?}", knowns[0]);
        // println!("{:?}", coords[0][solution]);
        let x_offset = knowns[0].1 as isize - coords[0][solution].0;
        let y_offset = knowns[0].2 as isize - coords[0][solution].1;
        // println!("{x_offset}, {y_offset} ... {:?}", unknown_coords[solution]);

        (
            unknown_coords[solution].0 + x_offset,
            unknown_coords[solution].1 + y_offset,
        )
    }

    fn get_coords(&self, d1: isize, d2: isize) -> Vec<(isize, isize)> {
        // Calculating a representative pair (bottom left & right)
        //    x + y = d1; y = d1 - x
        //    (40 - x) + y = d2; y = d2 + x - 40
        //
        //    d1 - x = d2 + x - 40
        //    d1 = d2 + 2x - 40

        let sidelen = (self.side_length() - 1) as isize;
        let x1 = (d1 - d2 + sidelen) / 2;
        let y1 = d1 - x1;

        vec![
            (x1, y1),
            (sidelen - x1, y1),
            (x1, sidelen - y1),
            (sidelen - x1, sidelen - y1),
            (y1, x1),
            (sidelen - y1, x1),
            (y1, sidelen - x1),
            (sidelen - y1, sidelen - x1),
        ]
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

use aoclib::Runner;

#[derive(Default, Debug)]
pub struct Aoc2026_08 {
    seed: String,
    start: usize,
    length: usize,
}

impl Aoc2026_08 {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Runner for Aoc2026_08 {
    fn name(&self) -> (usize, usize) {
        (2026, 8)
    }

    fn parse(&mut self) {
        let lines = aoclib::read_lines("input/2026-08.txt");
        self.seed = lines[0].split_once(": ").unwrap().1.into();
        self.start = lines[1].split_once(": ").unwrap().1.parse().unwrap();
        self.length = lines[2].split_once(": ").unwrap().1.parse().unwrap();
        println!("{self:?}");
    }

    fn part1(&mut self) -> Vec<String> {
        aoclib::output(find(self.seed.clone(), self.start, self.length))
    }

    fn part2(&mut self) -> Vec<String> {
        aoclib::output("unsolved")
    }
}

fn find(seed: String, start: usize, length: usize) -> String {
    let mut current = seed.clone();
    let mut pos = 0;
    while current.len() < start + length {
        let get_len = pos + 1;
        let middle = current.as_str()[pos..pos + get_len].to_string();
        current.extend(middle.chars().rev());
        pos += 1;
    }
    current[start - 1..start - 1 + length].to_string()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!("dceadbed".to_string(), find("abcde".into(), 60, 8));
    }
}

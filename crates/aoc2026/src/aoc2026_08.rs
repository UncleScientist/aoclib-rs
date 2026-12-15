use aoclib::Runner;

const OFFSET: usize = 100_000_000_000_000;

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
    }

    fn part1(&mut self) -> Vec<String> {
        aoclib::output(find(self.seed.clone(), self.start, self.length))
    }

    fn part2(&mut self) -> Vec<String> {
        aoclib::output(find_by_addition(
            self.seed.clone(),
            OFFSET + self.start,
            self.length,
        ))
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

// option 1: buy more ram - 128TB?
// option 2: buy a bigger disk - 128TB?
// option 3: be clever about it (tricksy math)
//
// abcde
//      a
//       cb
//         edc
//            caed
//                ebcae
//                     cdebca
//                           ....
// 1......................i
//
// if i = 24, what is n?
// n(n+1)/2 = sum of numbers from 1..n?
//      1, 3, 6, 10, 15, 21
//      6, 8, 11, 15, 20, 26
fn find_by_addition(seed: String, start: usize, length: usize) -> String {
    let chars = seed.chars().collect::<Vec<_>>();
    let strlen = seed.len();
    let mut ans = String::new();

    for idx in 0..length {
        let mut next_char_pos = find_prev_index(strlen, start + idx);
        let ch = loop {
            if next_char_pos <= strlen {
                // println!("--inserting a {} character--\n", chars[next_char_pos - 1]);
                break chars[next_char_pos - 1];
            }
            next_char_pos = find_prev_index(strlen, next_char_pos);
        };
        ans.push(ch);
    }

    ans
}

fn find_prev_index(strlen: usize, start: usize) -> usize {
    // println!("Looking for source of char @ {start}");

    // Find the range of n that we're in
    let mut n = 1;
    while strlen + (n * (n + 1)) / 2 < start {
        n += 1;
    }
    // println!("  n = {n}");

    // calculate the lower bound of the range
    let lower_bound = strlen + n * (n - 1) / 2;

    // let _upper_bound = strlen + n * (n + 1) / 2;
    // println!("  New range in {lower_bound}..{_upper_bound}");

    // find the offset (in reverse!) within the range
    let next_start = 2 * n - (start - lower_bound);
    // println!("    Next char to find is @ {next_start}");

    next_start
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!("dceacbed".to_string(), find("abcde".into(), 60, 8));
    }

    #[test]
    fn test_part2_short() {
        assert_eq!(
            "dceacbed".to_string(),
            find_by_addition("abcde".into(), 60, 8)
        );
    }

    #[test]
    fn test_part2_long() {
        assert_eq!(
            "edebcaac".to_string(),
            find_by_addition("abcde".into(), OFFSET + 60, 8)
        );
    }
}

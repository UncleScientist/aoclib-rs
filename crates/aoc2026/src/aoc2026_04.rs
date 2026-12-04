use std::ops::Deref;

use aoclib::Runner;

#[derive(Default)]
pub struct Aoc2026_04 {
    data: Vec<String>,
}

impl Aoc2026_04 {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Runner for Aoc2026_04 {
    fn name(&self) -> (usize, usize) {
        (2026, 4)
    }

    fn parse(&mut self) {
        self.data = aoclib::read_lines("input/2026-04.txt");
    }

    fn part1(&mut self) -> Vec<String> {
        aoclib::output(
            self.data
                .iter()
                .map(|line| Barcode::new(line).min_seq())
                .sum::<usize>(),
        )
    }

    fn part2(&mut self) -> Vec<String> {
        aoclib::output(Barcode::new(self.data.join("")).min_seq())
    }
}

#[derive(Debug)]
struct Barcode(String);

impl Barcode {
    fn new<S: AsRef<str>>(code: S) -> Self {
        Self(code.as_ref().to_string())
    }

    fn min_seq(&self) -> usize {
        'next_len: for len in 1..self.len() {
            let mut found = vec!['?'; len];
            for (idx, ch) in self.chars().enumerate() {
                let idx = idx % len;
                //
                // found[idx]   ch   |  what should happen
                // ------------------+--------------------
                //   ?           ?   |  continue
                //   ?           C   |  C -> found @ idx
                //   C           ?   |  continue
                //   Ca          Cb  |  failed for this len, try next len
                //   Ca          Ca  |  continue
                //

                if ch == '?' {
                    continue;
                }
                if found[idx] == '?' {
                    found[idx] = ch;
                    continue;
                }

                if found[idx] != ch {
                    continue 'next_len;
                }
            }
            return len;
        }

        self.len()
    }
}

impl Deref for Barcode {
    type Target = String;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_create_barcode() {
        let bc = Barcode::new("o??v???y");
        assert_eq!(*bc, "o??v???y".to_string());
    }

    #[test]
    fn test_part1() {
        let test_input = [
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ];
        for (pattern, count) in test_input {
            let bc = Barcode::new(pattern);

            assert_eq!(count, bc.min_seq());
        }
    }

    #[test]
    fn test_part2() {
        let long_bc =
            Barcode::new("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r");
        assert_eq!(16, long_bc.min_seq());
    }
}

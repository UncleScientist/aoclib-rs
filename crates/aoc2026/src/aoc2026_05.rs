use std::{collections::HashSet, convert::Infallible, str::FromStr};

use aoclib::Runner;

#[derive(Default)]
pub struct Aoc2026_05 {
    buttons: Vec<Button>,
}

impl Aoc2026_05 {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Runner for Aoc2026_05 {
    fn name(&self) -> (usize, usize) {
        (2026, 5)
    }

    fn parse(&mut self) {
        let lines = aoclib::read_lines("input/2026-05.txt");
        self.buttons = lines[0]
            .split_whitespace()
            .map(|label| label.parse::<Button>().unwrap())
            .collect();
        println!("{:?}", self.buttons);
    }

    fn part1(&mut self) -> Vec<String> {
        aoclib::output(
            find_solutions(&self.buttons, SolutionType::Depth)
                .iter()
                .sum::<usize>(),
        )
    }

    fn part2(&mut self) -> Vec<String> {
        aoclib::output(
            find_solutions(&self.buttons, SolutionType::Digits)
                .iter()
                .sum::<usize>(),
        )
    }
}

fn find_solutions(buttons: &[Button], stype: SolutionType) -> HashSet<usize> {
    let mut result = HashSet::new();

    let mut stack = vec![(0, 1)];

    while let Some((val, depth)) = stack.pop() {
        let inserted = result.insert(val);
        match stype {
            SolutionType::Depth => {
                if depth <= 3 {
                    stack.extend(buttons.iter().map(|button| (button.push(val), depth + 1)));
                }
            }
            SolutionType::Digits => {
                if inserted {
                    stack.extend(buttons.iter().filter_map(|button| {
                        let result = button.push(val);
                        if result > 9999 {
                            None
                        } else {
                            Some((result, depth + 1))
                        }
                    }));
                }
            }
        }
    }

    result
}

#[derive(Debug, Copy, Clone)]
enum SolutionType {
    Depth,
    Digits,
}

#[derive(Debug, Copy, Clone, PartialEq)]
enum Button {
    Insert(usize),
    Multiply(usize),
    Divide(usize),
    Convert(usize, usize),
    Enoctalate,
    Backspace,
}

impl Button {
    fn push(&self, mut val: usize) -> usize {
        match self {
            Button::Insert(num) => val * 10 + num,
            Button::Multiply(num) => val * num,
            Button::Divide(num) => val / num,
            Button::Convert(from, to) => {
                if *from == val {
                    *to
                } else {
                    let mut stack = Vec::new();
                    while val > 0 {
                        let digit = val % 10;
                        val /= 10;
                        if digit == *from {
                            stack.push(*to);
                        } else {
                            stack.push(digit);
                        }
                    }
                    stack.iter().rev().fold(0, |num, digit| num * 10 + digit)
                }
            }
            Button::Enoctalate => {
                let mut stack = Vec::new();
                while val > 0 {
                    let digit = val % 8;
                    val /= 8;
                    stack.push(digit);
                }
                stack.iter().rev().fold(0, |num, digit| num * 10 + digit)
            }
            Button::Backspace => val / 10,
        }
    }
}

impl FromStr for Button {
    type Err = Infallible;

    fn from_str(line: &str) -> Result<Self, Self::Err> {
        let end = line.len() - 1;
        let second_char = line.chars().skip(1).take(1).next().unwrap();
        Ok(match second_char {
            '*' => Button::Multiply(line[2..end].parse().unwrap()),
            '/' => Button::Divide(line[2..end].parse().unwrap()),
            'o' => Button::Enoctalate,
            'b' => Button::Backspace,
            '0'..='9' => {
                if let Some(index) = line.find("->") {
                    let first = line[1..index].parse().unwrap();
                    let second = line[index + 2..end].parse().unwrap();
                    assert!(first < 10 && second < 10);
                    Button::Convert(first, second)
                } else {
                    let num = line[1..end].parse::<usize>().unwrap();
                    assert!(num < 10);
                    Button::Insert(num)
                }
            }
            _ => panic!("invalid button label '{line}'"),
        })
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_conversion() {
        let test_cases = [
            ("[9]", Button::Insert(9)),
            ("[*9]", Button::Multiply(9)),
            ("[/2]", Button::Divide(2)),
            ("[1->9]", Button::Convert(1, 9)),
            ("[oct]", Button::Enoctalate),
            ("[bksp]", Button::Backspace),
        ];

        for (input, result) in test_cases {
            let button: Button = input.parse().unwrap();
            assert_eq!(result, button);
        }
    }

    #[test]
    fn test_button_pushing() {
        let test_cases = [
            (0, Button::Insert(3), 3),
            (3, Button::Insert(3), 33),
            (0, Button::Multiply(11), 0),
            (123, Button::Multiply(11), 1353),
            (118, Button::Divide(7), 16),
            (16, Button::Divide(7), 2),
            (101, Button::Convert(1, 8), 808),
            (123, Button::Enoctalate, 173),
            (173, Button::Enoctalate, 255),
            (26, Button::Backspace, 2),
            (2, Button::Backspace, 0),
        ];
        for (start, button, result) in test_cases {
            assert_eq!(result, button.push(start));
        }
    }

    #[test]
    fn test_part1() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let buttons = input
            .split_whitespace()
            .map(|label| label.parse::<Button>().unwrap())
            .collect::<Vec<_>>();
        let solutions = find_solutions(&buttons, SolutionType::Depth);
        assert_eq!(4268, solutions.iter().sum::<usize>());
    }

    #[test]
    fn test_part2() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let buttons = input
            .split_whitespace()
            .map(|label| label.parse::<Button>().unwrap())
            .collect::<Vec<_>>();
        let solutions = find_solutions(&buttons, SolutionType::Digits);
        assert_eq!(35332647, solutions.iter().sum::<usize>());
    }
}

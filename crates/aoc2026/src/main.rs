use aoclib::{Runner, Selector};

mod aoc2026_01;
mod aoc2026_02;
// mod aoc2026_03;
// mod aoc2026_04;
// mod aoc2026_05;
// mod aoc2026_06;
// mod aoc2026_07;
// mod aoc2026_08;
// mod aoc2026_09;
// mod aoc2026_10;
// mod aoc2026_11;
// mod aoc2026_12;

use aoc2026_01::*;
use aoc2026_02::*;
// use aoc2026_03::*;
// use aoc2026_04::*;
// use aoc2026_05::*;
// use aoc2026_06::*;
// use aoc2026_07::*;
// use aoc2026_08::*;
// use aoc2026_09::*;
// use aoc2026_10::*;
// use aoc2026_11::*;
// use aoc2026_12::*;

fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    if args.len() == 1 {
        run_2026(Selector::Last);
    } else if let Ok(day) = args[1].parse::<usize>() {
        run_2026(Selector::One(day));
    } else if args[1] == "-a" || args[1] == "--all" {
        run_2026(Selector::All);
    }
}

fn run_2026(which: Selector) {
    let mut day01 = Aoc2026_01::new();
    let mut day02 = Aoc2026_02::new();
    // let mut day03 = Aoc2026_03::new();
    // let mut day04 = Aoc2026_04::new();
    // let mut day05 = Aoc2026_05::new();
    // let mut day06 = Aoc2026_06::new();
    // let mut day07 = Aoc2026_07::new();
    // let mut day08 = Aoc2026_08::new();
    // let mut day09 = Aoc2026_09::new();
    // let mut day10 = Aoc2026_10::new();
    // let mut day11 = Aoc2026_11::new();
    // let mut day12 = Aoc2026_12::new();

    let mut days: Vec<&mut dyn Runner> = vec![
        &mut day01,
        &mut day02, // &mut day03, &mut day04, &mut day05, &mut day06, &mut day07,
                   // &mut day08, &mut day09, &mut day10, &mut day11, &mut day12,
    ];

    match which {
        Selector::Last => {
            let last = days.len() - 1;
            let d = &mut days[last];
            aoclib::run_solution(*d);
        }
        Selector::All => {
            for d in days {
                aoclib::run_solution(d);
            }
        }
        Selector::One(num) => {
            let d = &mut days[num - 1];
            aoclib::run_solution(*d);
        }
    }
}

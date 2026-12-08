#!/usr/bin/env -S cargo +nightly -Zscript

pub mod part01 {
    use std::collections::BinaryHeap;

    #[derive(Debug)]
    pub enum Failure {
        Fatal,
        Partial { failed_pos: usize, unmatched: char }
    }

    #[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
    pub struct Instructions(String);

    impl Instructions {
        fn begin(input: &str) -> Self {
            Instructions(input.get(0..1).expect("empty input").to_string())
        }

        fn execute(self, input: &str) -> Result<String, Failure> {
            todo!()
        }
    }

    pub fn solve(input: &str) -> u64 {
        let input = "??bg?v??";

        let mut search: BinaryHeap<Instructions> = BinaryHeap::new();
        let mut solutions = BinaryHeap::new();

        search.push(Instructions::begin(input));

        while let Some(instructions) = search.pop() {
            match instructions.execute(input) {
                Ok(solution) => solutions.push(solution),
                Err(Failure::Fatal) => {},
                Err(Failure::Partial { failed_pos, unmatched }) => {
                    todo!("add branches");
                }
            }
        }

        todo!()
    }
}

pub mod part02 {
    pub fn solve(input: &str) -> u64 {
        todo!()
    }
}

fn main() {
    let input = include_str!("input.txt");

    println!("part 1: {}", part01::solve(&input.trim()));
    println!("part 2: {}", part02::solve(&input.trim()));
}

#[cfg(test)]
mod test {
    use super::{part01, part02};

    #[test]
    fn example_01() {
        let example_lines = [
            "rgbrgbrgbr",
            "?rv",
            "o??v???y",
            "??bg?v??",
            "??b?????",
            "???",
        ];
        let solutions = [3, 2, 5, 4, 1, 1];

        example_lines
            .iter()
            .zip(solutions.iter())
            .for_each(|(problem, solution)| {
                assert_eq!(part01::solve(problem), *solution);
            })
    }

    #[test]
    fn example_02() {
        todo!()
    }
}

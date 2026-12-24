#!/usr/bin/env -S cargo +nightly -Zscript
---cargo
[dependencies]
anyhow = "1.0"
pest = "2.9"
pest_derive = "2.9"
---

use pest::{Parser};

#[derive(pest_derive::Parser)]
#[grammar = "./aoc.pest"]
struct AocParser;

pub mod part01 {
    pub fn solve(input: &str) -> u64 {
        todo!()
    }
}

pub mod part02 {
    use crate::part01;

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
    use super::{part01, part02, AocParser};
    use crate::Rule;
    use pest::Parser;

    #[test]

    fn parsing() {
        let input = include_str!("example.txt");
        dbg!(AocParser::parse(Rule::file, input));
    }

    #[test]
    fn example_01() {
        todo!()
    }

    #[test]
    fn example_02() {
        todo!()
    }
}

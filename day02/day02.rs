#!/usr/bin/env -S cargo +nightly -Zscript
---
[package]
edition = "2024"
---

pub mod part01 {
    use std::cmp::Ordering;

    // r o y g b v
    pub const PATTERN_LENGTH: usize = 6;
    pub const PATTERN: [char; PATTERN_LENGTH] = ['r', 'o', 'y', 'g', 'b', 'v'];

    pub fn index(character: &char) -> usize {
        match character {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("bad character"),
        }
    }

    pub fn distance(pos: usize, next: usize) -> usize {
        dbg!((pos, next, pos.cmp(&next)));
        match pos.cmp(&next) {
            Ordering::Less => next - pos,
            Ordering::Greater => PATTERN_LENGTH - (pos - next),
            Ordering::Equal => PATTERN_LENGTH,
        }
    }

    pub const INITIAL_POS: usize = 0;
    pub const INITIAL_SUM: u64 = 0;

    pub fn solve(input: &str) -> u64 {
        input
            .chars()
            .fold(
                (INITIAL_POS, INITIAL_SUM),
                |(pos, sum): (usize, u64), instruction: char| {
                    let new_pos = index(&instruction);
                    let traveled = distance(pos, new_pos);

                    dbg!((pos, new_pos, traveled, (sum + traveled as u64)));

                    (new_pos, sum + (traveled as u64))
                },
            )
            .1
    }
}

pub mod part02 {
    use crate::part01::{distance, index, INITIAL_POS, INITIAL_SUM};
    use std::collections::HashMap;

    pub fn solve(input: &str) -> u64 {
        let chars: Vec<char> = input.chars().collect();
        let mut count: HashMap<usize, u64> = HashMap::new();
        for char in &chars {
            count
                .entry(index(char))
                .and_modify(|c| *c += 1)
                .or_insert(1);
        }

        let mut state = (INITIAL_POS, INITIAL_SUM);

        dbg!((&state, &chars, &count));

        while !count.is_empty() {
            // search for best candidate: start with the same position, then work backwards
            let mut candidate = state.0;

            loop {
                dbg!((&state, &candidate));

                if let Some(c) = count.get_mut(&candidate) {
                    // decrement remaining count of found candidate character
                    *c -= 1;
                    if *c == 0 {
                        count.remove(&candidate);
                    }
                    // update state with new position + distance
                    let (pos, sum) = state;
                    state = (candidate, sum + (distance(pos, candidate) as u64));

                    // start over with next character
                    break;
                } else {
                    // try another less valuable candidate
                    candidate = match candidate {
                        0 => 6,
                        x => x - 1,
                    }
                }
            }
        }

        state.1
    }
}

fn main() {
    let input = include_str!("input.txt");

    println!("part 1: {}", part01::solve(input.trim()));
    println!("part 2: {}", part02::solve(input.trim()));
}

#[cfg(test)]
mod test {
    use super::{part01, part02};

    #[test]
    fn example_01() {
        assert_eq!(part01::solve("obbvb"), 16);
        assert_eq!(part01::solve("roygbv"), 11);
        assert_eq!(part01::solve("vbgyor"), 30);
        assert_eq!(part01::solve("vvvvvv"), 35);
    }

    #[test]
    fn example_02() {
        assert_eq!(part02::solve("rybryb"), 32);
        assert_eq!(part02::solve("vrvbvg"), 33);
        assert_eq!(part02::solve("groovyyoyo"), 55);
        assert_eq!(part02::solve("roygbvroygbvroygbv"), 103);
    }
}

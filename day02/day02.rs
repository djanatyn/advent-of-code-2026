#!/usr/bin/env -S cargo +nightly -Zscript

pub mod part01 {
    use std::cmp::Ordering;

    // r o y g b v
    pub const PATTERN_LENGTH: usize = 6;
    fn index(character: &char) -> usize {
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

    fn distance(pos: usize, next: &char) -> (usize, usize) {
        let new_pos = index(next);
        dbg!((pos, next, new_pos, pos.cmp(&new_pos)));
        let traveled = match pos.cmp(&new_pos) {
            Ordering::Less => new_pos - pos,
            Ordering::Greater => PATTERN_LENGTH - (pos - new_pos),
            Ordering::Equal => PATTERN_LENGTH,
        };

        (traveled, new_pos)
    }

    const INITIAL_POS: usize = 0;
    const INITIAL_SUM: u64 = 0;

    pub fn solve(input: &str) -> u64 {
        input
            .chars()
            .fold(
                (INITIAL_POS, INITIAL_SUM),
                |(pos, sum): (usize, u64), instruction: char| {
                    let (traveled, new_pos) = distance(pos, &instruction);
                    dbg!((pos, new_pos, traveled, (sum + traveled as u64)));
                    (new_pos, sum + (traveled as u64))
                },
            )
            .1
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
    // println!("part 2: {}", part02::solve(&input));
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
}

#!/usr/bin/env -S cargo +nightly -Zscript

pub mod part01 {
    pub fn solve_line(input: &str) -> u64 {
        (1..=input.len())
            .find(|length| {
                let mut instructions: Vec<char> = input.chars().take(*length).collect();

                input
                    .chars()
                    .enumerate()
                    .try_fold(&mut instructions, |accum, (pos, next)| {

                        let instruction_index = pos.rem_euclid(*length);
                        let printed = accum[instruction_index];

                        match printed {
                            // replace '?' with occurence
                            '?' if next != '?' => {
                                accum[instruction_index] = next;
                                Some(accum)
                            }
                            // matching existing character
                            _ if next == printed || next == '?' => Some(accum),
                            // anything else is failure
                            _ => None,
                        }
                    })
                    .is_some()
            })
            .expect("failed to find solution") as u64
    }

    pub fn solve(input: &str) -> u64 {
        input.lines().map(|line| solve_line(line)).sum()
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
                assert_eq!(part01::solve_line(problem), *solution);
            });

        assert_eq!(part01::solve(&example_lines.join("\n")), 16);
    }

    #[test]
    fn example_02() {
        todo!()
    }
}

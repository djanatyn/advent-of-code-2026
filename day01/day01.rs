#!/usr/bin/env -S cargo +nightly -Zscript
---cargo
[dependencies]
anyhow = "1.0"
---
pub mod part01 {
    use std::collections::BTreeMap;

    pub fn solve(input: &str) -> u64 {
        let mut counts: BTreeMap<&str, u64> = BTreeMap::new();

        input.lines().for_each(|line| {
            counts.entry(line).and_modify(|c| *c += 1).or_insert(1);
        });

        let mut vector = counts.into_iter().collect::<Vec<_>>();
        vector.sort_by(|a, b| b.1.cmp(&a.1));
        vector[..3]
            .iter()
            .fold(1, |acc, (k, _)| acc * (*k).parse::<u64>().unwrap())
    }
}

fn main() -> anyhow::Result<()> {
    let input = include_str!("input01.txt");
    println!("part 1: {}", part01::solve(&input));

    Ok(())
}

#[cfg(test)]
mod test {
    use super::part01::solve;

    #[test]
    fn example_01() {
        let list: &str = include_str!("example01.txt");
        assert_eq!(solve(list), 186276);
    }
}

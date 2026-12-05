#!/usr/bin/env -S cargo +nightly -Zscript
---
[package]
edition = "2024"
---

use std::collections::btree_set::BTreeSet;

/// y * row_size + col
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub struct Tree(i64);

impl Tree {
    /// convert to grid coorindate
    pub fn coordinate(&self, (rows, _): (i64, i64)) -> (i64, i64) {
        (self.0.rem_euclid(rows), self.0.div_euclid(rows))
    }

    /// encode grid coordinate
    pub fn from_coordinate((x, y): (i64, i64), (rows, _): (i64, i64)) -> Tree {
        Tree(y * rows + x)
    }

    /// check if another tree is in the same row
    pub fn same_row(&self, other: &Tree, (rows, _): (i64, i64)) -> bool {
        self.0.div_euclid(rows) == other.0.div_euclid(rows)
    }
}

/// parsed trees encoded as coordinates
#[derive(Debug)]
pub struct Forest {
    trees: BTreeSet<Tree>,
    dimensions: (i64, i64),
}

/// accumulator for fold, tracking current row
#[derive(Debug)]
pub struct SquareCounter<'a> {
    current_row: Vec<&'a Tree>,
    squares_found: i64,
}

impl Forest {
    pub fn parse(input: &str, dimensions: (i64, i64)) -> Forest {
        let trees = input
            .lines()
            .enumerate()
            .flat_map(|(y, line)| {
                line.chars()
                    .enumerate()
                    .filter_map(move |(x, cell)| match cell {
                        '#' => Some(Tree::from_coordinate((x as i64, y as i64), dimensions)),
                        _ => None,
                    })
            })
            .collect();

        Forest { trees, dimensions }
    }

    pub fn height(&self) -> i64 {
        self.dimensions.1
    }

    pub fn width(&self) -> i64 {
        self.dimensions.0
    }

    pub fn square(&self, top_left: &Tree, top_right: &Tree) -> bool {
        let length = top_right.0 - top_left.0;
        let needed = &[
            Tree(top_right.0 + (length * self.height())),
            Tree(top_left.0 + (length * self.height())),
        ];

        needed.iter().all(|corner| self.trees.contains(corner))
    }

    pub fn count_squares(&self) -> i64 {
        let counter = SquareCounter {
            current_row: vec![],
            squares_found: 0,
        };

        self.trees
            .iter()
            .fold(counter, |mut counter, tree| {
                if let Some(previous) = counter.current_row.first() {
                    // are we still in the same row?
                    if previous.same_row(tree, self.dimensions) {
                        // check all previous trees in row for squares
                        counter.squares_found += counter
                            .current_row
                            .iter()
                            .filter_map(|candidate| self.square(candidate, tree).then_some(1))
                            .sum::<i64>();
                        counter.current_row.push(tree);
                    } else {
                        // new row
                        counter.current_row.clear();
                        counter.current_row.push(tree);
                    }
                } else {
                    // first tree
                    counter.current_row.push(tree);
                }

                counter
            })
            .squares_found
    }

    pub fn count_rotated_squares(&self) -> i64 {
        let mut seen = BTreeSet::new();

        self.trees.iter().for_each(|tree| {
            let (x, y) = tree.coordinate(self.dimensions);
            self.trees.iter().for_each(|candidate| {
                let (cx, cy) = candidate.coordinate(self.dimensions);
                // skip self, search for potential top-right corner
                if !(cx >= x && cy >= y && ((cx, cy) != (x, y))) {
                    return;
                }

                // rotate vector
                let (vx, vy) = (cx - x, cy - y);
                let (rx, ry) = (-vy, vx);

                let required = [(x + rx, y + ry), (cx + rx, cy + ry)];

                let corners_present: bool = required.iter().all(|&(x, y)| {
                    x >= 0
                        && x < self.width()
                        && y < self.height()
                        && self
                            .trees
                            .contains(&Tree::from_coordinate((x, y), self.dimensions))
                });

                if corners_present {
                    let mut square = [(x, y), (cx, cy), required[0], required[1]];
                    square.sort();
                    seen.insert(square);
                }
            });
        });

        seen.len() as i64
    }
}

pub mod part01 {
    use crate::Forest;

    pub fn solve(input: &str) -> i64 {
        let rows = input.chars().position(|char| char == '\n').unwrap() as i64;
        let cols = input.lines().count() as i64;
        Forest::parse(input, (rows, cols)).count_squares()
    }
}

pub mod part02 {
    use crate::Forest;

    pub fn solve(input: &str) -> i64 {
        let rows = input.chars().position(|char| char == '\n').unwrap() as i64;
        let cols = input.lines().count() as i64;
        Forest::parse(input, (rows, cols)).count_rotated_squares()
    }
}

fn main() {
    let input = include_str!("input.txt");

    println!("part 1: {}", part01::solve(input.trim()));
    println!("part 2: {}", part02::solve(input.trim()));
}

#[cfg(test)]
mod test {
    use super::{part01, part02, Forest};

    #[test]
    fn example_01() {
        // one square
        {
            let map = r#"
#...#
.....
.....
.....
#...#
            "#
            .trim();

            let forest = Forest::parse(map, (5, 5));
            assert_eq!(forest.count_squares(), 1);
        }
        {
            let map = r#"
.#..#
.....
.....
.#..#
.....
            "#
            .trim();

            let forest = Forest::parse(map, (5, 5));
            assert_eq!(forest.count_squares(), 1);
        }
        {
            let map = r#"
.....
.....
.##..
.##..
.....
            "#
            .trim();

            let forest = Forest::parse(map, (5, 5));
            assert_eq!(forest.count_squares(), 1);
        }
        {
            let map = r#"
#.###
.##.#
##.##
.#.#.
.##.#
            "#
            .trim();

            let forest = Forest::parse(map, (5, 5));
            assert_eq!(forest.count_squares(), 1);
        }
        // two squares
        {
            let map = r#"
#..#
.##.
.##.
#..#                
            "#
            .trim();

            let forest = Forest::parse(map, (4, 4));
            assert_eq!(forest.count_squares(), 2);
        }
    }

    #[test]
    fn example_02() {
        // one square
        {
            let map = r#"
#...#
.....
.....
.....
#...#
            "#
            .trim();

            let forest = Forest::parse(map, (5, 5));
            assert_eq!(forest.count_rotated_squares(), 1);
        }
        {
            let map = r#"
.#...
....#
.....
#....
...#.
            "#
            .trim();

            let forest = Forest::parse(map, (5, 5));
            assert_eq!(forest.count_rotated_squares(), 1);
        }
        {
            let map = r#"
..#..
.....
#...#
.....
..#..
            "#
            .trim();

            let forest = Forest::parse(map, (5, 5));
            assert_eq!(forest.count_rotated_squares(), 1);
        }
        {
            let map = r#"
....#..
.......
#......
.......
......#
.......
..#....
            "#
            .trim();

            let forest = Forest::parse(map, (7, 7));
            assert_eq!(forest.count_rotated_squares(), 1);
        }
        // two squares
        {
            let map = r#"
#..#
.##.
.##.
#..#                
            "#
            .trim();

            let forest = Forest::parse(map, (4, 4));
            assert_eq!(forest.count_rotated_squares(), 2);
        }
        {
            let map = r#"
#.###
.##.#
##.##
.#.#.
.##.#
            "#
            .trim();

            let forest = Forest::parse(map, (5, 5));
            assert_eq!(forest.count_rotated_squares(), 5);
        }
        {
            let map = r#"
#######
#######
#######
#######
#######
#######
#######
            "#
            .trim();

            let forest = Forest::parse(map, (7, 7));
            assert_eq!(forest.count_rotated_squares(), 196);
        }
    }
}

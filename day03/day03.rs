// #!/usr/bin/env -S cargo +nightly -Zscript

use std::collections::btree_set::BTreeSet;

/// y * row_size + col
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Tree(u64);

impl Tree {
    /// convert to grid coorindate
    pub fn coordinate(&self, row_size: u64) -> (u64, u64) {
        (self.0.div_euclid(row_size), self.0.rem_euclid(row_size))
    }

    /// encode grid coordinate
    pub fn from_coordinate(x: u64, y: u64, row_size: u64) -> Tree {
        Tree(y * row_size + x)
    }

    /// check if another tree is in the same row
    pub fn same_row(&self, other: &Tree, row_size: u64) -> bool {
        self.0.div_euclid(row_size) == other.0.div_euclid(row_size)
    }
}

/// parsed trees encoded as coordinates
#[derive(Debug)]
pub struct Forest {
    trees: BTreeSet<Tree>,
    row_size: u64,
}

/// accumulator for fold, tracking current row
#[derive(Debug)]
pub struct SquareCounter<'a> {
    current_row: Vec<&'a Tree>,
    squares_found: u64,
}

impl Forest {
    pub fn parse(input: &str, row_size: u64) -> Forest {
        let trees = input
            .lines()
            .enumerate()
            .flat_map(|(x, line)| {
                line.chars()
                    .enumerate()
                    .filter_map(move |(y, cell)| match cell {
                        '#' => Some(Tree::from_coordinate(
                            x as u64,
                            y as u64,
                            row_size.try_into().unwrap(),
                        )),
                        _ => None,
                    })
            })
            .collect();
        Forest { trees, row_size }
    }

    pub fn square(&self, top_left: &Tree, top_right: &Tree) -> bool {
        let length = top_right.0 - top_left.0;
        let needed = &[
            Tree(top_right.0 + (length * self.row_size)),
            Tree(top_left.0 + (length * self.row_size)),
        ];

        needed.iter().all(|corner| self.trees.contains(corner))
    }

    pub fn count_squares(&self) -> u64 {
        let mut counter = SquareCounter {
            current_row: vec![],
            squares_found: 0,
        };

        self.trees
            .iter()
            .fold(counter, |mut counter, tree| {
                if let Some(previous) = counter.current_row.first() {
                    // are we still in the same row?
                    if previous.same_row(tree, self.row_size) {
                        // check all previous trees in row for squares
                        counter.squares_found += counter
                            .current_row
                            .iter()
                            .filter_map(|candidate| self.square(candidate, tree).then_some(1))
                            .sum::<u64>();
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
}

// .#... (x, y)
// ....# (x + W, y + H) W = 3, H = 1
// .....
// #.... (x - H, y + W)
// ...#. (x + H, y + H + W)
//
// points.filter(|(cx, cy)| cx >= x).map(|(cx, cy)| let (w, h) = (cx - x, cy - y); /* ... */ )
//
// .#XXX (x, y)
// .XXXX (x + W, y + H) W = 3, H = 1
// .XXXX
// #XXXX (x - H, y + W)
// .XXXX (x + H, y + H + W)
//
// // used for finding right corners
// let horizontally_sorted = forest.iter().collect::<Vec<Tree>>();
// horizontally_sorted.sorted_by(|tree| tree.coordinate.0);
//
// // given a point, find all corner candidates
// horizontally_sorted.iter().take_while(|(cx, cy)| cx >= x && ((cx, cy) != (x, y))).map(|(cx, cy)| {
//   let (w, h) = (cx - x, cy - y);
//
//   let needed = &[
//     Tree((x - h) + (y + w) * row_size),
//     Tree((x + h) + (y + h + w) * row_size),
//   ];
//   needed.iter().all(|corner| self.trees.contains(corner)).then_some(1)
// }).then_some(1)

pub mod part01 {
    use crate::Forest;

    pub fn solve(input: &str) -> u64 {
        let row_size = input.chars().position(|char| char == '\n').unwrap();
        Forest::parse(input, row_size as u64).count_squares()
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

            let forest = Forest::parse(map, 5);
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

            let forest = Forest::parse(map, 5);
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

            let forest = Forest::parse(map, 5);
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

            let forest = Forest::parse(map, 5);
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

            let forest = Forest::parse(map, 4);
            assert_eq!(forest.count_squares(), 2);
        }
    }

    #[test]
    fn example_02() {
        todo!()
    }
}

#!/usr/bin/env -S cargo +nightly -Zscript
---cargo
[dependencies]
anyhow = "1.0"
pest = "2.9"
pest_derive = "2.9"
---

use std::collections::HashMap;

use pest::Parser;

#[derive(pest_derive::Parser)]
#[grammar = "./aoc.pest"]
struct AocParser;

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub struct Location(String);

#[derive(Debug, Clone, Copy)]
pub struct Coordinate((i64, i64));

#[derive(Debug, Clone, Copy)]
pub struct Offset((i64, i64));

impl Offset {
    pub fn apply(&self, start: &Coordinate) -> Coordinate {
        let (offset_x, offset_y) = self.0;
        let (start_x, start_y) = start.0;

        Coordinate((
            start_x + offset_x,
            start_y + offset_y,
        ))
    }
}



#[derive(Debug)]
pub enum Relation {
    AtCoordinate {
        location: Location,
        coordinate: Coordinate,
    },
    Offset {
        start: Location,
        offset: Offset,
        dest: Location,
    },
    Between {
        location: Location,
        start: Location,
        end: Location,
    },
}

impl Relation {
    pub fn mentions(&self, search: &Location) -> bool {
        match self {
            Relation::AtCoordinate { location, .. } => location == search,
            Relation::Offset { start, dest, .. } => start == search || dest == search,
            Relation::Between { location, start, end } => location == search || start == search || end == search,
        }
    }
}

pub enum RelationStatus {
    Resolved,
    Unresolved { unknown_locations: Vec<Location> },
}

#[derive(Debug)]
pub struct KnownLocations(HashMap<Location, Coordinate>);

impl KnownLocations {
    pub fn add_known_coordinate(&mut self, location: &Location, coordinate: &Coordinate) -> bool {
        self.0.insert(location.clone(), *coordinate).is_none()
    }

    pub fn process_query(&mut self, relation: &Relation) -> RelationStatus {
        match relation {
            Relation::AtCoordinate { location, coordinate } => {
                self.add_known_coordinate(location, coordinate);
                RelationStatus::Resolved
            },
            Relation::Offset { start, offset, dest } => {
                if let Some(start_coordinate) = self.0.get(start) {
                    if self.0.get(dest).is_none() {
                        self.add_known_coordinate(dest, &offset.apply(start_coordinate));
                    }
                    RelationStatus::Resolved
                } else if let Some(dest_coordinate) = self.0.get(dest) {
                    if self.0.get(start).is_none() {
                        self.add_known_coordinate(dest, &offset.apply(dest_coordinate));
                    }
                    RelationStatus::Resolved
                } else {
                    RelationStatus::Unresolved {
                        unknown_locations: vec![start.clone(), dest.clone()]
                    }
                }
            }
            Relation::Between { location, start, end } => {
                if let Some(start_coordinate) = self.0.get(start) {
                    // if location is known, we can calculate end
                    // if end is known, we can calculate location
                } else if let Some(end_coordinate) = self.0.get(end) {
                    // if location is known, we can calculate start
                    // if start is known, we can calculate location
                } else {
                    // if location is known, we need start + end
                    // if location is unknown, we need all 3
                }

                todo!()
            },
        }
    }
}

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
    use super::{AocParser, part01, part02};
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

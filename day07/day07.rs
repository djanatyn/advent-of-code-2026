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

        Coordinate((start_x + offset_x, start_y + offset_y))
    }
}

#[derive(Debug, Clone)]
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
    pub fn terms(&self) -> Vec<Location> {
        match self {
            Relation::AtCoordinate { location, .. } => vec![location.clone()],
            Relation::Offset { start, dest, .. } => vec![start.clone(), dest.clone()],
            Relation::Between {
                location,
                start,
                end,
            } => vec![location.clone(), start.clone(), end.clone()],
        }
    }

    pub fn mentions(&self, search: &Location) -> bool {
        self.terms().contains(search)
    }
}

#[derive(Debug)]
pub enum RelationStatus {
    Resolved,
    Unresolved { unknown_locations: Vec<Location> },
}

#[derive(Debug)]
pub struct RelationIndex(usize);

#[derive(Debug)]
pub struct KnowledgeBase {
    relations: Vec<Relation>,
    relation_index: HashMap<Location, Vec<RelationIndex>>,
    known_locations: HashMap<Location, Coordinate>,
}

impl KnowledgeBase {
    pub fn parse(input: &str) -> Self {
        let file = AocParser::parse(Rule::file, input)
            .expect("failed to parse")
            .next()
            .expect("failed to retrieve file");
        for description in file.into_inner() {
            dbg!(description);
        }
        todo!()
    }
    
    pub fn add_relation(&mut self, relation: Relation) {
        let terms = relation.terms();
        let index = self.relations.len();
        self.relations.push(relation);

        terms.iter().for_each(|t| {
            self.relation_index
                .entry(t.clone())
                .and_modify(|v| v.push(RelationIndex(index)))
                .or_insert(vec![RelationIndex(index)]);
        });
    }

    pub fn search(&self, term: &Location) -> Option<&Vec<RelationIndex>> {
        self.relation_index.get(term)
    }

    pub fn add_known_coordinate(&mut self, location: &Location, coordinate: &Coordinate) -> bool {
        self.known_locations
            .insert(location.clone(), *coordinate)
            .is_none()
    }

    pub fn resolve_relation(&mut self, index: RelationIndex) -> RelationStatus {
        let relation = self.relations[index.0].clone();
        match relation {
            Relation::AtCoordinate {
                location,
                coordinate,
            } => {
                self.add_known_coordinate(&location, &coordinate);
                RelationStatus::Resolved
            }
            Relation::Offset {
                start,
                offset,
                dest,
            } => {
                if let Some(start_coordinate) = self.known_locations.get(&start) {
                    if self.known_locations.get(&dest).is_none() {
                        self.add_known_coordinate(&dest, &offset.apply(start_coordinate));
                    }
                    RelationStatus::Resolved
                } else if let Some(dest_coordinate) = self.known_locations.get(&dest) {
                    if self.known_locations.get(&start).is_none() {
                        self.add_known_coordinate(&dest, &offset.apply(dest_coordinate));
                    }
                    RelationStatus::Resolved
                } else {
                    RelationStatus::Unresolved {
                        unknown_locations: vec![start.clone(), dest.clone()],
                    }
                }
            }
            Relation::Between {
                location,
                start,
                end,
            } => {
                let coordinates = [
                    self.known_locations.get(&location),
                    self.known_locations.get(&start),
                    self.known_locations.get(&end),
                ];

                match coordinates {
                    [
                        Some(location_coordinate),
                        Some(start_coordinate),
                        Some(end_coordinate),
                    ] => RelationStatus::Resolved,
                    [Some(location_coordinate), Some(start_coordinate), None] => {
                        let end_coordinate = todo!();
                        self.add_known_coordinate(&end, end_coordinate);
                        RelationStatus::Resolved
                    }
                    [Some(location_coordinate), None, Some(end_coordinate)] => {
                        let start_coordinate = todo!();
                        self.add_known_coordinate(&start, start_coordinate);
                        RelationStatus::Resolved
                    }
                    [Some(location_coordinate), None, None] => RelationStatus::Unresolved {
                        unknown_locations: todo!(),
                    },
                    [None, Some(start_coordinate), Some(end_coordinate)] => {
                        RelationStatus::Unresolved {
                            unknown_locations: todo!(),
                        }
                    }
                    [None, Some(start_coordinate), None] => RelationStatus::Unresolved {
                        unknown_locations: todo!(),
                    },
                    [None, None, Some(end_coordinate)] => RelationStatus::Unresolved {
                        unknown_locations: todo!(),
                    },
                    [None, None, None] => RelationStatus::Unresolved {
                        unknown_locations: todo!(),
                    },
                }
            }
        }
    }
}

#[derive(Debug)]
pub struct Search {
    pub kb: KnowledgeBase,
    pub goal: RelationIndex,
    pub search_space: Vec<RelationIndex>,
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
    use crate::{KnowledgeBase, Rule};
    use pest::Parser;

    #[test]

    fn parsing() {
        let input = include_str!("example.txt");
        dbg!(KnowledgeBase::parse(input));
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

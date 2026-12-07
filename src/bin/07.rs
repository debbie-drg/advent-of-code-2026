advent_of_code::solution!(7);
use Location::*;
use std::collections::{HashMap, VecDeque};
use std::fmt;
use std::ops::{Add, Sub};
use std::str::FromStr;

#[derive(Clone, Copy)]
struct Point {
    x: i64,
    y: i64,
}

impl Add for Point {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl Sub for Point {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

fn midpoint(point_1: Point, point_2: Point) -> Point {
    Point {
        x: (point_1.x + point_2.x) / 2,
        y: (point_1.y + point_2.y) / 2,
    }
}

enum Location {
    At(Point),
    From(Point, String),
    Between(String, String),
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

impl FromStr for Point {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (x, y) = s
            .trim()
            .split_once(',')
            .ok_or(format!("no comma in {s:?}"))?;
        Ok(Point {
            x: x.parse().map_err(|e| format!("bad x {x:?}: {e}"))?,
            y: y.parse().map_err(|e| format!("bad y {y:?}: {e}"))?,
        })
    }
}

impl FromStr for Location {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();
        if let Some(rest) = s.strip_prefix("is at ") {
            Ok(Location::At(rest.parse()?))
        } else if let Some(rest) = s.strip_prefix("is between ")
            && let Some((a, b)) = rest.split_once(" and ")
        {
            Ok(Location::Between(a.trim().to_owned(), b.trim().to_owned()))
        } else if let Some(rest) = s.strip_prefix("is ")
            && let Some((offset, other)) = rest.split_once(" from ")
        {
            Ok(Location::From(offset.parse()?, other.trim().to_owned()))
        } else {
            Err(format!("unrecognised location: {s:?}"))
        }
    }
}

fn solve(location: &Location, solved: &HashMap<String, Point>) -> Option<Point> {
    match location {
        At(point) => Some(*point),
        From(position, other) => {
            if solved.contains_key(other) {
                Some(*position + solved[other])
            } else {
                None
            }
        }
        Between(point_1, point_2) => {
            if solved.contains_key(point_1) && solved.contains_key(point_2) {
                Some(midpoint(solved[point_1], solved[point_2]))
            } else {
                None
            }
        }
    }
}

fn parse_line(line: &str) -> Option<(String, Location)> {
    let (name, rest) = line.split_once(" ")?;
    Some((name.to_owned(), rest.parse().ok()?))
}

fn solve_locations(input: &str, target_location: &str) -> Option<String> {
    let mut solved = HashMap::new();
    let mut pending = VecDeque::new();
    for (name, location) in input.trim().lines().filter_map(parse_line) {
        match location {
            At(point) => {
                solved.insert(name, point);
            }
            From(_, _) => {
                pending.push_back((name, location));
            }
            Between(_, _) => {
                pending.push_back((name, location));
            }
        }
    }
    while !pending.is_empty() {
        if let Some((next_name, next_location)) = pending.pop_front() {
            if solved.contains_key(&next_name) {continue}
            if let Some(point) = solve(&next_location, &solved) {
                if next_name == target_location {
                    return Some(format!("{point}"));
                }
                solved.insert(next_name, point);
            } else {
                pending.push_back((next_name, next_location));
            }
        }
    }
    None
}

pub fn part_one(input: &str) -> Option<String> {
    solve_locations(input, "SHOVEL")
}

pub fn part_two(input: &str) -> Option<String> {
    solve_locations(input, "X")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("10185,13797".to_owned()));
    }
}

advent_of_code::solution!(7);
use Location::*;
use std::collections::HashMap;
use std::fmt;
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Sub, SubAssign};
use std::str::FromStr;

#[derive(Clone, Copy)]
struct Point {
    x: f64,
    y: f64,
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

impl AddAssign for Point {
    fn add_assign(&mut self, other: Self) {
        *self = *self + other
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

impl SubAssign for Point {
    fn sub_assign(&mut self, other: Self) {
        *self = *self - other
    }
}

impl Mul<f64> for Point {
    type Output = Self;

    fn mul(self, value: f64) -> Self {
        Self {
            x: self.x * value,
            y: self.y * value,
        }
    }
}

impl MulAssign<f64> for Point {
    fn mul_assign(&mut self, value: f64) {
        *self = *self * value
    }
}

impl Div<f64> for Point {
    type Output = Self;

    fn div(self, value: f64) -> Self {
        Self {
            x: self.x / value,
            y: self.y / value,
        }
    }
}

impl DivAssign<f64> for Point {
    fn div_assign(&mut self, value: f64) {
        *self = *self / value
    }
}

enum Location {
    At(Point),
    From(Point, String),
    Between(String, String),
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.x.round() as i64, self.y.round() as i64)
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

struct Equation {
    coefficients: HashMap<String, f64>,
    position: Point,
}

impl Equation {
    fn from_location(name: &str, location: &Location) -> Equation {
        match location {
            At(point) => Equation {
                coefficients: HashMap::from([(name.to_owned(), 1.0)]),
                position: *point,
            },
            From(point, other_point) => Equation {
                coefficients: HashMap::from([(name.to_owned(), 1.0), (other_point.clone(), -1.0)]),
                position: *point,
            },
            Between(point, other_point) => Equation {
                coefficients: HashMap::from([
                    (name.to_owned(), 2.0),
                    (point.clone(), -1.0),
                    (other_point.clone(), -1.0),
                ]),
                position: Point { x: 0.0, y: 0.0 },
            },
        }
    }
}

fn parse_line(line: &str) -> Option<(String, Location)> {
    let (name, rest) = line.split_once(" ")?;
    Some((name.to_owned(), rest.parse().ok()?))
}

fn gauss_eliminate(eq_1: &mut Equation, eq_2: &Equation, point: &str) {
    if let Some(coef) = eq_1
        .coefficients
        .get(point)
        .copied()
        .filter(|coef| coef.abs() >= 1e-20)
    {
        for (node, value) in &eq_2.coefficients {
            *eq_1.coefficients.entry(node.to_string()).or_insert(0.0) -= value * coef;
        }
        eq_1.position -= eq_2.position * coef;
        eq_1.coefficients.retain(|_, v| v.abs() >= 1e-20);
    }
}

fn solve_linear(input: &str, target: &str) -> Option<String> {
    let parsed_lines: Vec<(String, Location)> =
        input.trim().lines().filter_map(parse_line).collect();
    let mut processed_rows: HashMap<String, Equation> = HashMap::new();
    for (point, location) in parsed_lines {
        let mut row_eq = Equation::from_location(&point, &location);
        for (other_point, other_row_eq) in &processed_rows {
            gauss_eliminate(&mut row_eq, other_row_eq, other_point);
        }
        if let Some((first_point, first_coef)) = row_eq
            .coefficients
            .iter()
            .find(|(_, coef)| coef.abs() >= 1e-20)
            .map(|(point, coef)| (point.clone(), *coef))
        {
            {
                for current_coef in row_eq.coefficients.values_mut() {
                    *current_coef /= first_coef;
                }
                row_eq.position /= first_coef;
            }
            for other_eq in processed_rows.values_mut() {
                gauss_eliminate(other_eq, &row_eq, &first_point);
            }
            processed_rows.insert(first_point.to_string(), row_eq);
        }
    }
    let solution = processed_rows[target].position;
    Some(format!("{solution}"))
}

pub fn part_one(input: &str) -> Option<String> {
    solve_linear(input, "SHOVEL")
}

pub fn part_two(input: &str) -> Option<String> {
    solve_linear(input, "X")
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

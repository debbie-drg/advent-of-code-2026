advent_of_code::solution!(10);
use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::collections::{HashMap, HashSet};
use std::ops::{Add, AddAssign, Sub};

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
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

impl AddAssign for Point {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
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

impl From<(i64, i64)> for Point {
    fn from(value: (i64, i64)) -> Self {
        Point {
            x: value.0,
            y: value.1,
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq)]
struct DijkstraState {
    cost: usize,
    position: Point,
}

impl Ord for DijkstraState {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .cost
            .cmp(&self.cost)
            .then_with(|| self.position.cmp(&other.position))
    }
}

impl PartialOrd for DijkstraState {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

const UP: Point = Point { x: -1, y: 0 };
const DOWN: Point = Point { x: 1, y: 0 };
const LEFT: Point = Point { x: 0, y: -1 };
const RIGHT: Point = Point { x: 0, y: 1 };

const ALL_DIRECTIONS: [Point; 4] = [UP, DOWN, LEFT, RIGHT];

fn neighbours(point: &Point) -> Vec<Point> {
    ALL_DIRECTIONS
        .iter()
        .map(|direction| *point + *direction)
        .collect()
}

type Grid = HashMap<Point, Vec<Point>>;
type Robots = Vec<Point>;
type Shelters = HashSet<Point>;

fn parse_region(input: &str) -> (Grid, Robots, Shelters) {
    let mut grid = HashMap::new();
    let mut robots = Vec::new();
    let mut shelters = HashSet::new();
    let mut points = HashSet::new();
    for (row, line) in input.trim().lines().enumerate() {
        for (col, tile) in line.bytes().enumerate() {
            if tile == b'#' {
                continue;
            };
            let current_point = Point::from((row as i64, col as i64));
            if tile == b'@' {
                shelters.insert(current_point);
            };
            if tile == b'S' {
                robots.push(current_point)
            }
            points.insert(current_point);
        }
    }
    for point in &points {
        let mut valid_neighbours = neighbours(point);
        valid_neighbours.retain(|neighbour| points.contains(neighbour));
        grid.insert(*point, valid_neighbours);
    }
    (grid, robots, shelters)
}

fn closest_shelter(grid: &Grid, start: Point, shelter: &Shelters) -> Option<usize> {
    let mut found_distances = HashMap::new();
    let mut heap = BinaryHeap::new();
    heap.push(DijkstraState {
        cost: 0,
        position: start,
    });
    while let Some(DijkstraState { cost, position }) = heap.pop() {
        if shelter.contains(&position) {
            return Some(cost);
        }
        if *found_distances.entry(position).or_insert(cost) < cost {
            continue;
        }
        for other_node in grid[&position].clone() {
            let next_state = DijkstraState {
                cost: cost + 1,
                position: other_node,
            };
            let best = found_distances
                .entry(next_state.position)
                .or_insert(usize::MAX);
            if *best > next_state.cost {
                *best = next_state.cost;
                heap.push(next_state);
            }
        }
    }
    None
}

fn solve_region(input: &str) -> usize {
    let (grid, robots, shelters) = parse_region(input);
    robots
        .iter()
        .filter_map(|start| closest_shelter(&grid, *start, &shelters))
        .sum()
}

pub fn part_one(input: &str) -> Option<usize> {
    Some(input.trim().split("\n\n").map(solve_region).product())
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(48384));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}

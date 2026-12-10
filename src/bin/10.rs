advent_of_code::solution!(10);
use rustc_hash::{FxHashMap, FxHashSet};
use std::cmp::Ordering;
use std::collections::hash_map::Entry;
use std::collections::{BinaryHeap, VecDeque};
use std::ops::{Add, AddAssign};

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

impl From<(i64, i64)> for Point {
    fn from(value: (i64, i64)) -> Self {
        Point {
            x: value.0,
            y: value.1,
        }
    }
}

#[derive(Clone, Eq, PartialEq)]
struct State {
    cost: usize,
    distance: usize,
    positions: Vec<Point>,
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .cost
            .cmp(&self.cost)
            .then_with(|| self.distance.cmp(&other.distance))
            .then_with(|| self.positions.cmp(&other.positions))
    }
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

const UP: Point = Point { x: -1, y: 0 };
const DOWN: Point = Point { x: 1, y: 0 };
const LEFT: Point = Point { x: 0, y: -1 };
const RIGHT: Point = Point { x: 0, y: 1 };

const ALL_DIRECTIONS: [Point; 4] = [UP, DOWN, LEFT, RIGHT];

type Grid = FxHashSet<Point>;
type Robots = Vec<Point>;
type Shelters = FxHashSet<Point>;
type DistancesShelters = FxHashMap<Point, usize>;

fn parse_region(input: &str) -> (Grid, Robots, Shelters) {
    let mut grid = FxHashSet::default();
    let mut robots = Vec::new();
    let mut shelters = FxHashSet::default();
    for (row, line) in input.trim().lines().enumerate() {
        for (col, tile) in line.bytes().enumerate() {
            if tile == b'#' {
                continue;
            };
            let current_point = Point::from((row as i64, col as i64));
            if tile == b'S' {
                shelters.insert(current_point);
            };
            if tile == b'@' {
                robots.push(current_point)
            }
            grid.insert(current_point);
        }
    }
    (grid, robots, shelters)
}

fn try_move(grid: &Grid, start: &Point, direction: &Point) -> Point {
    let next_point = *start + *direction;
    if grid.contains(&next_point) {
        next_point
    } else {
        *start
    }
}

fn distances_from_shelters(grid: &Grid, shelters: &Shelters) -> DistancesShelters {
    let mut remaining = VecDeque::new();
    let mut distances = FxHashMap::default();
    for shelter in shelters {
        distances.insert(*shelter, 0);
        remaining.push_back(*shelter);
    }
    while !remaining.is_empty() {
        let current = remaining.pop_front().unwrap();
        let current_distance = distances[&current];
        let next: Vec<Point> = ALL_DIRECTIONS
            .iter()
            .map(|direction| try_move(grid, &current, direction))
            .collect();
        for next_point in next {
            if let Entry::Vacant(vacant_entry) = distances.entry(next_point) {
                vacant_entry.insert(current_distance + 1);
                remaining.push_back(next_point);
            }
        }
    }
    distances
}

fn cost_distances_to_shelter(distances: &DistancesShelters, robots: &Robots) -> usize {
    robots.iter().map(|robot| distances[robot]).max().unwrap()
}

fn closest_shelter_broadcast(grid: &Grid, robots: &Robots, shelters: &Shelters) -> Option<usize> {
    let shelter_distances = distances_from_shelters(grid, shelters);
    let mut found_distances = FxHashMap::default();
    let mut heap = BinaryHeap::new();
    heap.push(State {
        cost: cost_distances_to_shelter(&shelter_distances, robots),
        distance: 0,
        positions: robots.clone(),
    });
    while let Some(State {
        cost: _,
        distance,
        positions,
    }) = heap.pop()
    {
        if positions.iter().all(|robot| shelters.contains(robot)) {
            return Some(distance);
        }
        if found_distances
            .get(&positions)
            .is_some_and(|&d| d < distance)
        {
            continue;
        }

        for direction in ALL_DIRECTIONS {
            let next_positions: Vec<Point> = positions
                .iter()
                .map(|robot| try_move(grid, robot, &direction))
                .collect();
            let next_state = State {
                cost: distance + 1 + cost_distances_to_shelter(&shelter_distances, &next_positions),
                distance: distance + 1,
                positions: next_positions.clone(),
            };
            let best = found_distances.entry(next_positions).or_insert(usize::MAX);
            if *best > next_state.distance {
                *best = next_state.distance;
                heap.push(next_state);
            }
        }
    }
    None
}

fn solve_region_individually(input: &str) -> usize {
    let (grid, robots, shelters) = parse_region(input);
    let distances = distances_from_shelters(&grid, &shelters);
    robots.iter().map(|robot| distances[robot]).sum()
}

fn solve_region_broadcast(input: &str) -> Option<usize> {
    let (grid, robots, shelters) = parse_region(input);
    closest_shelter_broadcast(&grid, &robots, &shelters)
}

pub fn part_one(input: &str) -> Option<usize> {
    Some(input.split("\n\n").map(solve_region_individually).product())
}

pub fn part_two(input: &str) -> Option<usize> {
    std::thread::scope(|scope| {
        let handles: Vec<_> = input
            .split("\n\n")
            .map(|region| scope.spawn(move || solve_region_broadcast(region)))
            .collect();
        handles
            .into_iter()
            .map(|handle| handle.join().unwrap())
            .product()
    })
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
        assert_eq!(result, Some(21 * 16 * 34));
    }
}

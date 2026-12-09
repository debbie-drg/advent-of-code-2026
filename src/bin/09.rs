advent_of_code::solution!(9);
use std::collections::HashMap;
use std::ops::Add;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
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

impl From<(i64, i64)> for Point {
    fn from(value: (i64, i64)) -> Self {
        Point {
            x: value.0,
            y: value.1,
        }
    }
}

type Grid = HashMap<Point, Vec<Point>>;

const UP: Point = Point { x: -1, y: 0 };
const DOWN: Point = Point { x: 1, y: 0 };
const LEFT: Point = Point { x: 0, y: -1 };
const RIGHT: Point = Point { x: 0, y: 1 };

const ALL_DIRECTIONS: [Point; 4] = [UP, DOWN, LEFT, RIGHT];

fn shape_direction(shape: u8) -> Option<[Point; 2]> {
    Some(match shape {
        b'|' => [UP, DOWN],
        b'-' => [LEFT, RIGHT],
        b'F' => [DOWN, RIGHT],
        b'7' => [DOWN, LEFT],
        b'L' => [UP, RIGHT],
        b'J' => [UP, LEFT],
        _ => return None,
    })
}

fn get_shape(point: Point, neighbours: &[Point]) -> Option<u8> {
    if neighbours.len() != 2 {
        return None;
    }
    b"|-F7LJ".iter().copied().find(|&shape| {
        let [dir_1, dir_2] = shape_direction(shape).unwrap();
        neighbours.contains(&(point + dir_1)) && neighbours.contains(&(point + dir_2))
    })
}

fn shape_cost(shape: u8) -> i64 {
    match shape {
        b'|' => 2,
        b'-' => 3,
        b'F' => 5,
        b'7' => 7,
        b'L' => 11,
        b'J' => 13,
        _ => 0,
    }
}

fn parse(input: &str) -> Grid {
    let mut grid = HashMap::new();
    for (row, line) in input.trim().lines().enumerate() {
        for (col, tile) in line.bytes().enumerate() {
            let point = Point::from((row as i64, col as i64));
            let neighbours: Vec<Point>;
            if let Some(directions) = shape_direction(tile) {
                neighbours = directions
                    .iter()
                    .map(|direction| *direction + point)
                    .collect();
            } else if tile == b'.' {
                neighbours = ALL_DIRECTIONS
                    .iter()
                    .map(|direction| *direction + point)
                    .collect();
            } else {
                continue;
            }
            grid.insert(point, neighbours);
        }
    }
    grid
}

fn is_decided(grid: &Grid, point: Point) -> bool {
    grid[&point].len() == 2
}

fn links_back(grid: &Grid, start: Point, end: Point) -> bool {
    grid.get(&end)
        .is_some_and(|neighbours| neighbours.contains(&start))
}

fn build_chain_from(start: Point, next: Point, grid: &Grid) -> Option<(Point, usize)> {
    let (mut previous, mut current, mut chain_length) = (start, next, 2);
    while current != start && is_decided(grid, current) {
        let next = grid[&current].iter().find(|&q| *q != previous)?;
        (previous, current, chain_length) = (current, *next, chain_length + 1);
    }
    Some((current, chain_length))
}

fn check_valid_neighbours(point: Point, grid: &Grid, check_chains: bool) -> Option<Vec<Point>> {
    let mut valid_neighbours: Vec<Point> = grid[&point]
        .iter()
        .copied()
        .filter(|neighbour| links_back(grid, point, *neighbour))
        .collect();
    let decided_neighbours: Vec<Point> = valid_neighbours
        .iter()
        .copied()
        .filter(|neighbour| is_decided(grid, *neighbour))
        .collect();

    if decided_neighbours.len() == 2 {
        return Some(decided_neighbours);
    }

    if check_chains && decided_neighbours.len() == 1 {
        let decided_neighbour = decided_neighbours[0];
        let (chain_end, chain_length) = build_chain_from(point, decided_neighbour, grid)?;
        if chain_length < grid.len() {
            valid_neighbours.retain(|neighbour| *neighbour != chain_end);
        }
    }
    Some(valid_neighbours)
}

fn fill_grid(grid: &mut Grid, check_chains: bool) {
    let mut positions: Vec<Point> = grid.keys().copied().collect();
    let mut changed = true;

    while changed {
        changed = false;
        positions.retain(|position| grid[position].len() > 2);
        for &point in &positions {
            if let Some(valid_neighbours) = check_valid_neighbours(point, grid, check_chains)
                && valid_neighbours != grid[&point]
            {
                grid.insert(point, valid_neighbours);
                changed = true;
            }
        }
    }
}

fn print_time(grid: &Grid) -> i64 {
    grid.iter()
        .filter_map(|(position, neighbours)| {
            Some(
                (position.x + 1 + position.y * 1000)
                    * shape_cost(get_shape(*position, neighbours)?),
            )
        })
        .sum()
}

pub fn part_one(input: &str) -> Option<i64> {
    let mut grid = parse(input);
    fill_grid(&mut grid, false);
    Some(print_time(&grid))
}

pub fn part_two(input: &str) -> Option<i64> {
    let mut grid = parse(input);
    fill_grid(&mut grid, true);
    Some(print_time(&grid))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(1853455));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(2663193));
    }
}

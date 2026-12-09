advent_of_code::solution!(9);
use std::collections::HashMap;

type Pos = (i64, i64);
type Grid = HashMap<Pos, Vec<Pos>>;

struct Shape {
    tile: u8,
    directions: [Pos; 2],
    cost: u64,
}

const UP: Pos = (-1, 0);
const DOWN: Pos = (1, 0);
const LEFT: Pos = (0, -1);
const RIGHT: Pos = (0, 1);

const ALL_DIRECTIONS: [Pos; 4] = [UP, DOWN, LEFT, RIGHT];

const SHAPES: [Shape; 6] = [
    Shape { tile: b'|', directions: [UP, DOWN], cost: 2 },
    Shape { tile: b'-', directions: [LEFT, RIGHT], cost: 3 },
    Shape { tile: b'F', directions: [DOWN, RIGHT], cost: 5 },
    Shape { tile: b'7', directions: [DOWN, LEFT], cost: 7 },
    Shape { tile: b'L', directions: [UP, RIGHT], cost: 11 },
    Shape { tile: b'J', directions: [UP, LEFT], cost: 13 },
];

fn step(p: Pos, direction: Pos) -> Pos {
    (p.0 + direction.0, p.1 + direction.1)
}

fn parse(input: &str) -> Grid {
    let mut grid = HashMap::new();
    for (row, line) in input.lines().enumerate() {
        for (col, tile) in line.bytes().enumerate() {
            let directions: &[Pos] = match SHAPES.iter().find(|shape| shape.tile == tile) {
                Some(shape) => &shape.directions,
                None if tile == b'.' => &ALL_DIRECTIONS,
                None => continue,
            };
            let p = (row as i64, col as i64);
            let neighbours = directions.iter().map(|&d| step(p, d)).collect();
            grid.insert(p, neighbours);
        }
    }
    grid
}

fn is_decided(grid: &Grid, p: Pos) -> bool {
    grid[&p].len() == 2
}

fn links_back(grid: &Grid, from: Pos, to: Pos) -> bool {
    grid.get(&to).is_some_and(|links| links.contains(&from))
}

fn chain_end(grid: &Grid, p: Pos, first: Pos) -> (Pos, usize) {
    let (mut previous, mut current, mut chain_length) = (p, first, 2);
    while current != p && is_decided(grid, current) {
        let next = grid[&current].iter().copied().find(|&q| q != previous).unwrap();
        (previous, current, chain_length) = (current, next, chain_length + 1);
    }
    (current, chain_length)
}

fn narrow_links(grid: &Grid, p: Pos, single_loop: bool) -> Vec<Pos> {
    let mut links: Vec<Pos> = grid[&p].iter().copied().filter(|&q| links_back(grid, p, q)).collect();
    let decided: Vec<Pos> = links.iter().copied().filter(|&q| is_decided(grid, q)).collect();

    if decided.len() == 2 {
        return decided;
    }

    if single_loop && decided.len() == 1 {
        let (end, chain_length) = chain_end(grid, p, decided[0]);
        let linking_to_end_leaves_tiles_out = chain_length < grid.len();
        if linking_to_end_leaves_tiles_out {
            links.retain(|&q| q != end);
        }
    }

    links
}

fn solve(grid: &mut Grid, single_loop: bool) {
    let positions: Vec<Pos> = grid.keys().copied().collect();
    let mut changed = true;

    while changed {
        changed = false;
        for &p in &positions {
            let links = narrow_links(grid, p, single_loop);
            if links != grid[&p] {
                grid.insert(p, links);
                changed = true;
            }
        }
    }
}

fn shape_of(p: Pos, links: &[Pos]) -> Option<&'static Shape> {
    if links.len() != 2 {
        return None;
    }
    SHAPES
        .iter()
        .find(|shape| shape.directions.iter().all(|&d| links.contains(&step(p, d))))
}

fn print_time(grid: &Grid) -> u64 {
    grid.iter()
        .filter_map(|(&(row, col), links)| {
            let shape = shape_of((row, col), links)?;
            let position_factor = 1 + row as u64 + 1000 * col as u64;
            Some(shape.cost * position_factor)
        })
        .sum()
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut grid = parse(input);
    solve(&mut grid, false);
    Some(print_time(&grid))
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut grid = parse(input);
    solve(&mut grid, true);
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

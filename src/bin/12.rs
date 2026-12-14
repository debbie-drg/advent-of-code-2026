advent_of_code::solution!(12, 1);
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

const UP: usize = 0;
const DOWN: usize = 1;
const LEFT: usize = 2;
const RIGHT: usize = 3;

const ALL_DOORS: [usize; 4] = [UP, DOWN, LEFT, RIGHT];

type DoorDistances = [[u64; 4]; 4];

struct Room {
    recursive: Vec<Vec<u8>>,
    mundane: Vec<Vec<bool>>,
}

fn parse_rooms(input: &str) -> Option<HashMap<u8, Room>> {
    input
        .trim()
        .split("\n\n\n")
        .map(|room| {
            let mut parts = room.split("\n\n");
            let name = parts.next()?.split('"').nth(1)?.as_bytes()[0];
            let recursive = parts
                .next()?
                .lines()
                .map(|line| line.as_bytes().to_vec())
                .collect();
            let mundane = parts
                .next()?
                .lines()
                .map(|line| line.bytes().map(|tile| tile == b'.').collect())
                .collect();
            Some((name, Room { recursive, mundane }))
        })
        .collect()
}

fn door_positions(grid_size: usize) -> [(usize, usize); 4] {
    let middle = grid_size / 2;
    [
        (0, middle),
        (grid_size - 1, middle),
        (middle, 0),
        (middle, grid_size - 1),
    ]
}

fn mundane_distances(grid: &[Vec<bool>]) -> DoorDistances {
    let grid_size = grid.len();
    let doors = door_positions(grid_size);
    let mut door_distances = [[u64::MAX; 4]; 4];
    for (from, &start) in doors.iter().enumerate() {
        let mut distances = vec![vec![u64::MAX; grid_size]; grid_size];
        distances[start.0][start.1] = 0;
        let mut remaining = VecDeque::from([start]);
        while let Some((row, col)) = remaining.pop_front() {
            let current_distance = distances[row][col];
            let neighbours = [
                (row.wrapping_sub(1), col),
                (row + 1, col),
                (row, col.wrapping_sub(1)),
                (row, col + 1),
            ];
            for (next_row, next_col) in neighbours {
                if next_row < grid_size
                    && next_col < grid_size
                    && grid[next_row][next_col]
                    && distances[next_row][next_col] == u64::MAX
                {
                    distances[next_row][next_col] = current_distance + 1;
                    remaining.push_back((next_row, next_col));
                }
            }
        }
        for (to, &(row, col)) in doors.iter().enumerate() {
            door_distances[from][to] = distances[row][col];
        }
    }
    door_distances
}

fn recursive_distances(layout: &[Vec<u8>], children: &HashMap<u8, DoorDistances>) -> DoorDistances {
    let grid_size = layout.len();
    let doors = door_positions(grid_size);
    let mut door_distances = [[u64::MAX; 4]; 4];
    for (from, &(start_row, start_col)) in doors.iter().enumerate() {
        let mut distances = vec![vec![[u64::MAX; 4]; grid_size]; grid_size];
        distances[start_row][start_col][from] = 0;
        let mut heap = BinaryHeap::from([(Reverse(0), start_row, start_col, from)]);
        while let Some((Reverse(distance), row, col, door)) = heap.pop() {
            if distance > distances[row][col][door] {
                continue;
            }
            let mut relax = |(next_row, next_col, next_door): (usize, usize, usize), cost: u64| {
                let next_distance = distance.saturating_add(cost);
                if next_distance < distances[next_row][next_col][next_door] {
                    distances[next_row][next_col][next_door] = next_distance;
                    heap.push((Reverse(next_distance), next_row, next_col, next_door));
                }
            };
            let child = &children[&layout[row][col]];
            for next_door in ALL_DOORS {
                relax((row, col, next_door), child[door][next_door]);
            }
            match door {
                UP if row > 0 => relax((row - 1, col, DOWN), 1),
                DOWN if row + 1 < grid_size => relax((row + 1, col, UP), 1),
                LEFT if col > 0 => relax((row, col - 1, RIGHT), 1),
                RIGHT if col + 1 < grid_size => relax((row, col + 1, LEFT), 1),
                _ => {}
            }
        }
        for (to, &(row, col)) in doors.iter().enumerate() {
            door_distances[from][to] = distances[row][col][to];
        }
    }
    door_distances
}

fn solve(input: &str, expansions: usize) -> Option<u64> {
    let rooms = parse_rooms(input)?;
    let mut distances: HashMap<u8, DoorDistances> = rooms
        .iter()
        .map(|(&name, room)| (name, mundane_distances(&room.mundane)))
        .collect();
    for _ in 0..=expansions {
        distances = rooms
            .iter()
            .map(|(&name, room)| (name, recursive_distances(&room.recursive, &distances)))
            .collect();
    }
    Some(distances[&b'T'][LEFT][RIGHT])
}

pub fn part_one(input: &str) -> Option<u64> {
    solve(input, 8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(19472200));
    }
}

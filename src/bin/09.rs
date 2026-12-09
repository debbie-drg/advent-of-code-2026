advent_of_code::solution!(9);
use std::collections::HashMap;

const fn time_cost(trace: u8) -> Option<u64> {
    match trace {
        b'|' => Some(2),
        b'-' => Some(3),
        b'F' => Some(5),
        b'7' => Some(7),
        b'L' => Some(11),
        b'J' => Some(13),
        _ => None,
    }
}

const fn shape(x_comp: Direction, y_comp: Direction) -> u8 {
    use Direction::*;
    match (x_comp, y_comp) {
        (Top, Bottom) => b'|',
        (Left, Right) => b'-',
        (Bottom, Right) => b'F',
        (Bottom, Left) => b'7',
        (Top, Right) => b'L',
        (Top, Left) => b'J',
        _ => unreachable!(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Direction {
    Top,
    Bottom,
    Left,
    Right,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Link {
    Must,
    May,
    Never,
}

impl Direction {
    const ALL: [Direction; 4] = [Self::Top, Self::Bottom, Self::Left, Self::Right];

    const fn delta(self) -> (i64, i64) {
        match self {
            Self::Top => (-1, 0),
            Self::Bottom => (1, 0),
            Self::Left => (0, -1),
            Self::Right => (0, 1),
        }
    }

    const fn allowed(self) -> [u8; 3] {
        match self {
            Self::Top => *b"|F7",
            Self::Bottom => *b"|LJ",
            Self::Left => *b"-LF",
            Self::Right => *b"-7J",
        }
    }
}

fn link(
    position: (i64, i64),
    direction: Direction,
    map: &HashMap<(i64, i64), u8>,
    size: (i64, i64),
) -> Link {
    let (dr, dc) = direction.delta();
    let next = (position.0 + dr, position.1 + dc);

    if !(0..size.0).contains(&next.0) || !(0..size.1).contains(&next.1) {
        return Link::Never;
    }

    match map.get(&next) {
        None => Link::May,
        Some(tile) if direction.allowed().contains(tile) => Link::Must,
        Some(_) => Link::Never,
    }
}

type Map = HashMap<(i64, i64), u8>;

#[allow(clippy::type_complexity)]
fn parse_map(input: &str) -> Option<(Map, Vec<(i64, i64)>, (i64, i64))> {
    let lines: Vec<&str> = input.trim().lines().collect();
    let size = (lines.len() as i64, lines.first()?.len() as i64);

    let mut map = HashMap::new();
    let mut damaged = Vec::new();
    for (row_index, row) in lines.iter().enumerate() {
        for (col_index, char) in row.bytes().enumerate() {
            let position = (row_index as i64, col_index as i64);
            if char == b'.' {
                damaged.push(position);
            } else {
                map.insert(position, char);
            }
        }
    }
    Some((map, damaged, size))
}

fn repair(map: &mut Map, mut damaged: Vec<(i64, i64)>, size: (i64, i64)) {
    loop {
        let before = damaged.len();
        damaged.retain(|&position| match deduce(position, map, size) {
            Some(tile) => {
                map.insert(position, tile);
                false
            }
            None => true,
        });
        if damaged.len() == before {
            break;
        }
    }
}

fn deduce(position: (i64, i64), map: &Map, size: (i64, i64)) -> Option<u8> {
    let mut must = Vec::new();
    let mut open = Vec::new();

    for direction in Direction::ALL {
        match link(position, direction, map, size) {
            Link::Must => {
                must.push(direction);
                open.push(direction);
            }
            Link::May => open.push(direction),
            Link::Never => {}
        }
    }

    let sides = if must.len() == 2 {
        must
    } else if open.len() == 2 {
        open
    } else {
        return None;
    };

    Some(shape(sides[0], sides[1]))
}

pub fn part_one(input: &str) -> Option<u64> {
    let (mut map, damaged, size) = parse_map(input)?;
    repair(&mut map, damaged, size);

    let total = map
        .iter()
        .filter_map(|(&(row, col), &tile)| {
            let factor = 1 + row as u64 + 1000 * col as u64;
            time_cost(tile).map(|cost| cost * factor)
        })
        .sum();
    Some(total)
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
        assert_eq!(result, Some(1853455));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}

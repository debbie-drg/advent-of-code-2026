use std::collections::HashSet;
advent_of_code::solution!(3);

pub fn parse_square_positions(input: &str) -> HashSet<(i64, i64)> {
    input
        .lines()
        .enumerate()
        .flat_map(|(row, line)| {
            line.chars()
                .enumerate()
                .filter(|&(_, c)| c == '#')
                .map(move |(col, _)| (row as i64, col as i64))
        })
        .collect()
}

pub fn is_square(position_1: (i64, i64), position_2: (i64, i64)) -> bool {
    position_1.0 - position_2.0 == position_1.1 - position_2.1
}

pub fn other_corners(
    position_1: (i64, i64),
    position_2: (i64, i64),
) -> Option<((i64, i64), (i64, i64))> {
    let (a, b) = position_1;
    let (c, d) = position_2;
    let diag_1 = c - a;
    let diag_2 = b - d;
    if (diag_1 + diag_2) % 2 != 0 {
        return None;
    }
    if !((diag_1 * diag_2 > 0) || diag_2 == 0) {
        return None;
    }
    let point_1 = ((a + c + diag_2) / 2, (diag_1 + b + d) / 2);
    let point_2 = ((a + c - diag_2) / 2, (-diag_1 + b + d) / 2);
    Some((point_1, point_2))
}

pub fn part_one(input: &str) -> Option<u64> {
    let corners = parse_square_positions(input);
    let mut corners_vec: Vec<(i64, i64)> = corners.iter().cloned().collect();
    let mut count: u64 = 0;
    while let Some(corner) = corners_vec.pop() {
        count += corners_vec
            .iter()
            .filter(|other_corner| is_square(corner, **other_corner))
            .filter(|other_corner| corners.contains(&(corner.0, other_corner.1)))
            .filter(|other_corner| corners.contains(&(other_corner.0, corner.1)))
            .count() as u64;
    }
    Some(count)
}

pub fn part_two(input: &str) -> Option<u64> {
    let corners = parse_square_positions(input);
    let mut corners_vec: Vec<(i64, i64)> = corners.iter().cloned().collect();
    let mut count: u64 = 0;
    while let Some(corner) = corners_vec.pop() {
        count += corners_vec
            .iter()
            .filter_map(|other_corner| other_corners(corner, *other_corner))
            .filter(|result_corners| corners.contains(&result_corners.0))
            .filter(|result_corners| corners.contains(&result_corners.1))
            .count() as u64;
    }
    Some(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let example_1 = "#.###
.##.#
##.##
.#.#.
.##.#";

        let example_2 = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";

        let example_3 = "#.#.#
.....
#.#.#
.....
#.#.#

";

        let example_4 = "#####
#####
#####
#####
#####";

        assert_eq!(part_one(example_1), Some(1));
        assert_eq!(part_one(example_2), Some(2));
        assert_eq!(part_one(example_3), Some(5));
        assert_eq!(part_one(example_4), Some(30));
    }

    #[test]
    fn test_part_two() {
        let example_1 = ".#...
....#
.....
#....
...#.";

        let example_2 = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

        let example_3 = "#.###
.##.#
##.##
.#.#.
.##.#";

        let example_4 = "#######
#######
#######
#######
#######
#######
#######";
        assert_eq!(part_two(example_1), Some(1));
        assert_eq!(part_two(example_2), Some(6));
        assert_eq!(part_two(example_3), Some(5));
        assert_eq!(part_two(example_4), Some(196));
    }
}

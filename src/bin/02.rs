use std::collections::HashMap;

advent_of_code::solution!(2);

const PATTERN: &str = "roygbv";

pub fn distance_next(current: char, next: char) -> i64 {
    let start_index = PATTERN.find(current).unwrap() as i64;
    let end_index = PATTERN.find(next).unwrap() as i64;
    let result = (end_index - start_index).rem_euclid(6);
    if result == 0 {
        PATTERN.len() as i64
    } else {
        result
    }
}

pub fn part_one(input: &str) -> Option<i64> {
    let mut input = input.trim().to_owned();
    input.insert(0, 'r');
    let char_vec = input.chars().collect::<Vec<char>>();
    Some(
        char_vec
            .windows(2)
            .map(|a| distance_next(a[0], a[1]))
            .sum::<i64>(),
    )
}

pub fn part_two(input: &str) -> Option<i64> {
    let mut counts = HashMap::new();
    for char in input.trim().chars() {
        *counts.entry(char).or_insert(0) += 1
    }
    counts.entry('r').or_insert(0);
    let mut current: char = 'r';
    let mut distance: i64 = 0;
    while !counts.is_empty() {
        distance += 6 * counts.remove(&current).unwrap();
        let mut current_dist = 0;
        let mut next = 'n';
        for remaining in counts.keys() {
            let distance = distance_next(current, *remaining);
            if distance > current_dist {
                next = *remaining;
                current_dist = distance;
            }
        }
        if next == 'n' {
            break;
        }
        current = next;
        distance += current_dist;
        *counts.get_mut(&next).unwrap() -= 1;
    }
    Some(distance)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one("roygbv"), Some(11));
        assert_eq!(part_one("vbgyor"), Some(30));
        assert_eq!(part_one("vvvvvv"), Some(35));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two("vrvbvg"), Some(33));
        assert_eq!(part_two("groovyyoyo"), Some(55));
        assert_eq!(part_two("roygbvroygbvroygbv"), Some(103));
    }
}

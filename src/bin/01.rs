use std::collections::HashMap;
advent_of_code::solution!(1);

pub fn parse_numbers(input: &str) -> Vec<u64> {
    input
        .split('\n')
        .filter_map(|line| line.parse::<u64>().ok())
        .collect()
}

pub fn get_counts(numbers: Vec<u64>) -> HashMap<u64, u64> {
    let mut counts: HashMap<u64, u64> = HashMap::new();
    for number in numbers {
        *counts.entry(number).or_insert(0) += 1;
    }
    counts
}

pub fn get_sorted_counts(numbers: Vec<u64>, reverse: bool) -> Vec<(u64, u64)> {
    let mut counts = get_counts(numbers).into_iter().collect::<Vec<_>>();
    if reverse {
        counts.sort_by_key(|a| a.1);
    } else {
        counts.sort_by_key(|a| std::cmp::Reverse(a.1));
    }
    counts
}

pub fn part_one(input: &str) -> Option<u64> {
    let counts = get_sorted_counts(parse_numbers(input), false);
    Some(counts[0].0 * counts[1].0 * counts[2].0)
}

pub fn part_two(input: &str) -> Option<u64> {
    let counts = get_sorted_counts(parse_numbers(input), true);
    Some(counts[0].0 * counts[1].0 * counts[2].0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}

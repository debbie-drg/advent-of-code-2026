advent_of_code::solution!(4);

pub fn populated_letters(line: &str) -> Vec<(usize, char)> {
    line.chars()
        .enumerate()
        .filter(|&(_, char)| char != '?')
        .collect()
}

pub fn check_validity(letters: &[(usize, char)], period: usize) -> bool {
    let mut slots = vec![None; period];
    letters
        .iter()
        .all(|&(pos, c)| *slots[pos % period].get_or_insert(c) == c)
}

pub fn min_dist(line: &str) -> usize {
    let letters = populated_letters(line);
    (1..=line.len())
        .find(|&period| check_validity(&letters, period))
        .unwrap_or(1)
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(input.trim().split("\n").map(min_dist).sum::<usize>() as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(min_dist(&input.replace("\n", "")) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(16));
    }
}

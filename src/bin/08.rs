advent_of_code::solution!(8);

fn parse_input(input: &str) -> Option<(String, usize, usize)> {
    let mut lines = input.lines();
    let seed = lines.next()?.split_once(" ")?.1.to_string();
    let start = lines
        .next()?
        .split_once(":")?
        .1
        .trim()
        .parse::<usize>()
        .ok()?;
    let length = lines
        .next()?
        .split_once(":")?
        .1
        .trim()
        .parse::<usize>()
        .ok()?;
    Some((seed, start, length))
}

fn find_index(index: usize, seed_len: usize) -> usize {
    let mut found_index = index;
    while found_index >= seed_len {
        let index_diff = found_index - seed_len;
        let triangle_sol = ((8 * index_diff + 1).isqrt() - 1) / 2;
        let diff_indexes = index_diff - (triangle_sol * (triangle_sol + 1) / 2);
        found_index = 2 * triangle_sol - diff_indexes;
    }
    found_index
}

fn find_pass(input: &str, extend: bool) -> Option<String> {
    let (pass, mut start, length) = parse_input(input)?;
    if extend {
        start += 100000000000000;
    }
    String::from_utf8(
        ((start - 1)..(start - 1 + length))
            .map(|index| find_index(index, pass.len()))
            .map(|index| pass.as_bytes()[index])
            .collect(),
    )
    .ok()
}

pub fn part_one(input: &str) -> Option<String> {
    find_pass(input, false)
}

pub fn part_two(input: &str) -> Option<String> {
    find_pass(input, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("edebcaac".to_string()));
    }
}

advent_of_code::solution!(5);
use std::collections::HashSet;

fn button_press(button: &str, value: i64) -> i64 {
    if button == "oct" {
        format!("{value:o}").parse::<i64>().unwrap()
    } else if button == "bksp" {
        value / 10
    } else if button.starts_with("/") {
        value / button.trim_prefix("/").parse::<i64>().unwrap()
    } else if button.starts_with("*") {
        value * button.trim_prefix("*").parse::<i64>().unwrap()
    } else if button.contains("->") {
        let mut split_button = button.split("->");
        let first = split_button.next().unwrap();
        let second = split_button.next().unwrap();
        format!("{value}")
            .replace(first, second)
            .parse::<i64>()
            .unwrap()
    } else {
        if value == 0 {
            button.parse::<i64>().unwrap()
        } else {
            format!("{value}{button}").parse::<i64>().unwrap()
        }
    }
}

pub fn parse_buttons(input: &str) -> Vec<&str> {
    input
        .trim()
        .split(" ")
        .map(|button| button.trim_prefix("[").trim_suffix("]"))
        .collect()
}

pub fn all_combinations(buttons: Vec<&str>, max_length: Option<usize>) -> HashSet<i64> {
    let mut previous_states: HashSet<i64> = HashSet::new();
    let mut next_states: HashSet<i64> = HashSet::new();
    let mut accessible_values: HashSet<i64> = HashSet::new();
    let stop_crit = max_length.unwrap_or_default();
    previous_states.insert(0);
    accessible_values.insert(0);
    let mut press_count = 0;
    while !previous_states.is_empty() {
        press_count += 1;
        for state in &previous_states {
            for button in &buttons {
                let next_state = button_press(button, *state);
                if next_state <= 9999 && !accessible_values.contains(&next_state) {
                    next_states.insert(next_state);
                }
            }
        }
        accessible_values.extend(next_states.clone());
        if 0 < stop_crit && stop_crit == press_count {
            previous_states = HashSet::new();
        } else {
            previous_states = next_states.clone();
        }
        next_states = HashSet::new();
    }
    accessible_values
}

pub fn part_one(input: &str) -> Option<i64> {
    Some(
        all_combinations(parse_buttons(input), Some(3))
            .into_iter()
            .sum::<i64>(),
    )
}

pub fn part_two(input: &str) -> Option<i64> {
    Some(
        all_combinations(parse_buttons(input), None)
            .into_iter()
            .sum::<i64>(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}

advent_of_code::solution!(5);
use Button::*;
use std::collections::HashSet;
use std::str::FromStr;

enum Button {
    Append(i64),
    Multiply(i64),
    Divide(i64),
    Replace(String, String),
    Octal,
    Backspace,
}

impl Button {
    fn press(&self, value: i64) -> Option<i64> {
        Some(match self {
            Append(a) => value * 10 + a,
            Multiply(a) => value * a,
            Divide(a) => value / a,
            Replace(a, b) => format!("{value}").replace(a, b).parse::<i64>().unwrap(),
            Octal => format!("{value:o}").parse::<i64>().unwrap(),
            Backspace => value / 10,
        })
    }
}

impl FromStr for Button {
    type Err = std::num::ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim_prefix('[').trim_suffix(']');
        Ok(match s {
            "oct" => Octal,
            "bksp" => Backspace,
            _ if let Some(n) = s.strip_prefix('/') => Divide(n.parse()?),
            _ if let Some(n) = s.strip_prefix('*') => Multiply(n.parse()?),
            _ if let Some((from, to)) = s.split_once("->") => Replace(from.into(), to.into()),
            _ => Append(s.parse()?),
        })
    }
}

fn parse_buttons(input: &str) -> Result<Vec<Button>, std::num::ParseIntError> {
    input.split_whitespace().map(str::parse).collect()
}

fn all_combinations(buttons: &[Button], max_presses: Option<usize>) -> Option<HashSet<i64>> {
    let mut previous_states: HashSet<i64> = HashSet::new();
    let mut next_states: HashSet<i64> = HashSet::new();
    let mut accessible_values: HashSet<i64> = HashSet::new();
    previous_states.insert(0);
    accessible_values.insert(0);
    for _ in 0..max_presses.unwrap_or(usize::MAX) {
        for state in &previous_states {
            for button in buttons {
                let next_state = button.press(*state)?;
                if next_state <= 9999 && !accessible_values.contains(&next_state) {
                    next_states.insert(next_state);
                }
            }
        }
        if next_states.is_empty() {
            break;
        }
        accessible_values.extend(&next_states);
        std::mem::swap(&mut previous_states, &mut next_states);
        next_states.clear();
    }
    Some(accessible_values)
}

pub fn part_one(input: &str) -> Option<i64> {
    let buttons = parse_buttons(input).ok()?;
    Some(
        all_combinations(&buttons, Some(3))?
            .into_iter()
            .sum::<i64>(),
    )
}

pub fn part_two(input: &str) -> Option<i64> {
    let buttons = parse_buttons(input).ok()?;
    Some(all_combinations(&buttons, None)?.into_iter().sum::<i64>())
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

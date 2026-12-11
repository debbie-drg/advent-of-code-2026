advent_of_code::solution!(11);
use DirectInstruction::*;
use std::str::FromStr;

#[derive(Clone, Copy)]
enum DirectInstruction {
    Add(i64),
    SubFrom(i64),
}

#[derive(Clone, Copy)]
enum ConditionalInstruction {
    IfGreater(i64, DirectInstruction),
    IfLesser(i64, DirectInstruction),
}

#[derive(Clone, Copy)]
enum Instruction {
    Direct(DirectInstruction),
    Conditional(ConditionalInstruction),
}

#[derive(Clone, Copy)]
struct Interval {
    left: i64,
    right: i64,
}

impl Interval {
    fn new(left: i64, right: i64) -> Option<Self> {
        (left <= right).then_some(Interval { left, right })
    }

    fn intersect(self, other: Interval) -> Option<Interval> {
        Interval::new(self.left.max(other.left), self.right.min(other.right))
    }

    fn count(self) -> i64 {
        self.right - self.left + 1
    }
}

fn merge(mut intervals: Vec<Interval>) -> Vec<Interval> {
    intervals.sort_by_key(|interval| interval.left);
    let mut merged: Vec<Interval> = Vec::with_capacity(intervals.len());
    for interval in intervals {
        match merged.last_mut() {
            Some(last) if interval.left <= last.right.saturating_add(1) => {
                last.right = last.right.max(interval.right)
            }
            _ => merged.push(interval),
        }
    }
    merged
}

impl FromStr for DirectInstruction {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let (_, instruction) = input
            .split_once('=')
            .ok_or_else(|| format!("missing '=' in {input:?}"))?;
        let instruction = instruction.trim();

        if let Some(n) = instruction.strip_prefix("acc +") {
            n.trim()
                .parse()
                .map(Add)
                .map_err(|e| format!("bad Add operand {n:?}: {e}"))
        } else if let Some(n) = instruction.strip_suffix("- acc") {
            n.trim()
                .parse()
                .map(SubFrom)
                .map_err(|e| format!("bad SubFrom operand {n:?}: {e}"))
        } else {
            Err(format!("unknown instruction {instruction:?}"))
        }
    }
}

impl FromStr for ConditionalInstruction {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let (instruction, condition) = input
            .split_once("if")
            .ok_or_else(|| format!("missing 'if' in {input:?}"))?;
        let instruction: DirectInstruction = instruction.parse()?;
        let parse_num = |value: &str| {
            value
                .trim()
                .parse::<i64>()
                .map_err(|e| format!("bad value {value:?}: {e}"))
        };

        if let Some((_, n)) = condition.split_once('>') {
            Ok(ConditionalInstruction::IfGreater(
                parse_num(n)?,
                instruction,
            ))
        } else if let Some((_, n)) = condition.split_once('<') {
            Ok(ConditionalInstruction::IfLesser(parse_num(n)?, instruction))
        } else {
            Err(format!("unknown comparison {condition:?}"))
        }
    }
}

impl FromStr for Instruction {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        if input.contains("if") {
            Ok(Instruction::Conditional(input.parse()?))
        } else {
            Ok(Instruction::Direct(input.parse()?))
        }
    }
}

impl DirectInstruction {
    fn compute(self, input: i64) -> i64 {
        match self {
            DirectInstruction::Add(number) => input + number,
            DirectInstruction::SubFrom(number) => number - input,
        }
    }

    fn inverse_interval(self, input: Interval) -> Interval {
        match self {
            DirectInstruction::Add(number) => Interval {
                left: input.left - number,
                right: input.right - number,
            },
            DirectInstruction::SubFrom(number) => Interval {
                left: number - input.right,
                right: number - input.left,
            },
        }
    }
}

impl ConditionalInstruction {
    fn compute(self, input: i64) -> i64 {
        match self {
            ConditionalInstruction::IfGreater(number, instruction) => {
                if input > number {
                    instruction.compute(input)
                } else {
                    input
                }
            }
            ConditionalInstruction::IfLesser(number, instruction) => {
                if input < number {
                    instruction.compute(input)
                } else {
                    input
                }
            }
        }
    }

    fn inverse_interval(self, input: Interval) -> Vec<Interval> {
        use ConditionalInstruction::*;
        let (active, inactive, instruction) = match self {
            IfGreater(threshold, ins) => (
                Interval {
                    left: threshold + 1,
                    right: i64::MAX,
                },
                Interval {
                    left: i64::MIN,
                    right: threshold,
                },
                ins,
            ),
            IfLesser(threshold, ins) => (
                Interval {
                    left: i64::MIN,
                    right: threshold - 1,
                },
                Interval {
                    left: threshold,
                    right: i64::MAX,
                },
                ins,
            ),
        };
        [
            instruction.inverse_interval(input).intersect(active),
            input.intersect(inactive),
        ]
        .into_iter()
        .flatten()
        .collect()
    }
}

impl Instruction {
    fn compute(self, input: i64) -> i64 {
        match self {
            Instruction::Conditional(instruction) => instruction.compute(input),
            Instruction::Direct(instruction) => instruction.compute(input),
        }
    }

    fn inverse_interval(self, input: Interval) -> Vec<Interval> {
        match self {
            Instruction::Direct(instruction) => vec![instruction.inverse_interval(input)],
            Instruction::Conditional(instruction) => instruction.inverse_interval(input),
        }
    }
}

fn parse_instructions(input: &str) -> Vec<Instruction> {
    input
        .trim()
        .lines()
        .map(Instruction::from_str)
        .collect::<Result<_, _>>()
        .expect("failed to parse input")
}

fn program_preimage(instructions: &[Instruction], input: Interval) -> Vec<Interval> {
    instructions
        .iter()
        .rev()
        .fold(vec![input], |current, instruction| {
            merge(
                current
                    .into_iter()
                    .flat_map(|input| instruction.inverse_interval(input))
                    .collect(),
            )
        })
}

pub fn part_one(input: &str) -> Option<i64> {
    let instructions = parse_instructions(input);
    let mut result = 2026;
    for instruction in instructions {
        result = instruction.compute(result);
    }
    Some(result)
}

pub fn part_two(input: &str) -> Option<i64> {
    let instructions = parse_instructions(input);
    Some(
        program_preimage(
            &instructions,
            Interval {
                left: 2026,
                right: 2026,
            },
        )
        .iter()
        .map(|interval| interval.count())
        .sum(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(3545));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(40));
    }
}

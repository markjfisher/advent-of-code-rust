use crate::util::hash::FastSet;

pub fn parse(input: &str) -> OneRegComputer {
    input.into()
}

pub fn part1(computer: &OneRegComputer) -> i64 {
    computer.calculate(2026)
}

pub fn part2(computer: &OneRegComputer) -> u64 {
    computer.reverse(2026).len() as u64
}

pub struct OneRegComputer {
    instructions: Vec<Instruction>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Instruction {
    Amend(i64, Option<Condition>),
    SubtractFrom(i64, Option<Condition>),
}

#[derive(Debug, PartialEq, Eq)]
pub enum Condition {
    LessThan(i64),
    GreaterThan(i64),
}

fn parse_condition(parts: &[&str]) -> Option<Condition> {
    match parts {
        [] => None,
        ["if", "acc", "<", value] => {
            Some(Condition::LessThan(value.parse().unwrap()))
        }
        ["if", "acc", ">", value] => {
            Some(Condition::GreaterThan(value.parse().unwrap()))
        }
        _ => panic!("Invalid condition: {parts:?}"),
    }
}

impl From<&str> for OneRegComputer {
    fn from(instruction_lines: &str) -> Self {
        let instructions = instruction_lines.lines()
            .map(|line| {
                let parts: Vec<&str> = line.split_whitespace().collect();
                let condition = parse_condition(&parts[5..]);

                match parts.as_slice() {
                    ["acc", "=", "acc", "+", value, ..] => {
                        Instruction::Amend(value.parse().unwrap(), condition)
                    },
                    ["acc", "=", value, "-", "acc", ..] => {
                        Instruction::SubtractFrom(value.parse().unwrap(), condition)
                    },
                    _ => panic!("Invalid instructions: {line}"),
                }

            })
            .collect();

        Self { instructions }
    }
}

fn condition_true(value: i64, condition: Option<&Condition>) -> bool {
    condition.is_none_or(|c| {
        match c {
            Condition::LessThan(limit) => value < *limit,
            Condition::GreaterThan(limit) => value > *limit,
        }
    })
}

fn add_predecessors(output: i64, predecessors: &mut Vec<i64>, condition: &Option<Condition>, executed_input: i64) {
    let condition = condition.as_ref();
    if condition_true(executed_input, condition) {
        predecessors.push(executed_input);
    }

    if !condition_true(output, condition) {
        predecessors.push(output);
    }
}

impl Instruction {
    pub fn apply(&self, value: i64) -> i64 {
        match self {
            // as_ref turns &Option<Condition> into Option<&Condition>
            Instruction::SubtractFrom(v, condition) => {
                if condition_true(value, condition.as_ref()) { *v - value } else { value }
            },
            Instruction::Amend(v, condition) => {
                if condition_true(value, condition.as_ref()) { value + *v } else { value }
            },
        }
    }

    pub fn predecessors(&self, output: i64) -> Vec<i64> {
        // return up to 2 valid input values
        let mut predecessors = vec![];
        match self {
            Instruction::SubtractFrom(v, condition) => {
                add_predecessors(output, &mut predecessors, condition, v - output);
            },
            Instruction::Amend(v, condition) => {
                add_predecessors(output, &mut predecessors, condition, output - v);
            },
        }
        predecessors
    }
}

impl OneRegComputer {
    pub fn calculate(&self, initial: i64) -> i64 {
        // apply the instructions over the current value
        let mut current = initial;
        for instruction in &self.instructions {
            current = instruction.apply(current);
        }

        current
    }

    pub fn reverse(&self, target: i64) -> Vec<i64> {
        let debug = std::env::var_os("AOC_DAY11_DEBUG").is_some();
        let mut possible = FastSet::from_iter([target]);
        for (index, instruction) in self.instructions.iter().enumerate().rev() {
            let before = possible.len();
            let started = std::time::Instant::now();
            if debug {
                eprintln!("day11 reverse: line {}/{}, {instruction:?}, starting with {before} candidates",
                    index + 1, self.instructions.len());
            }
            possible = possible
                .into_iter()
                .flat_map(|output| instruction.predecessors(output))
                .collect();
            if debug {
                eprintln!("day11 reverse: {before} -> {} candidates in {:?}", possible.len(), started.elapsed());
            }
        }
        let mut results: Vec<i64> = possible.into_iter().collect();
        if debug {
            eprintln!("day11 reverse: sorting {} results", results.len());
        }
        results.sort_unstable();
        results
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Predecessor order doesn't matter; compare sorted vectors without deduplicating.
    fn assert_predecessors(instruction: Instruction, output: i64, mut expected: Vec<i64>) {
        let mut actual = instruction.predecessors(output);
        actual.sort_unstable();
        expected.sort_unstable();
        assert_eq!(actual, expected, "{instruction:?}, output {output}");
    }

    #[test]
    fn predecessors_unconditional_addition() {
        // x + 10 = 105 -> x = 95. There is no skipped branch.
        assert_predecessors(Instruction::Amend(10, None), 105, vec![95]);
        assert_predecessors(Instruction::Amend(-8, None), 20, vec![28]);
        assert_predecessors(Instruction::Amend(10, None), 5, vec![-5]);
    }

    #[test]
    fn predecessors_unconditional_subtract_from() {
        // 20 - x = 5 -> x = 15 (not output - 20).
        assert_predecessors(Instruction::SubtractFrom(20, None), 5, vec![15]);
        assert_predecessors(Instruction::SubtractFrom(20, None), 25, vec![-5]);
    }

    #[test]
    fn predecessors_addition_less_than() {
        // acc = acc + 10 if acc < 100
        // Output 105: input 95 executes; input 105 skips. Both are valid.
        assert_predecessors(Instruction::Amend(10, Some(Condition::LessThan(100))), 105, vec![95, 105]);
        // Output 95: input 85 executes. Input 95 would execute too, producing 105.
        assert_predecessors(Instruction::Amend(10, Some(Condition::LessThan(100))), 95, vec![85]);
        // Output 1000: only the skipped branch works; input 990 fails the condition.
        assert_predecessors(Instruction::Amend(10, Some(Condition::LessThan(100))), 1000, vec![1000]);
        // Equality fails the strict '<' test, so input 100 is allowed to skip.
        assert_predecessors(Instruction::Amend(10, Some(Condition::LessThan(100))), 100, vec![90, 100]);
    }

    #[test]
    fn predecessors_can_be_empty() {
        // acc = acc - 10 if acc < 100 cannot produce 95:
        // input 105 would have to execute, but doesn't satisfy the condition;
        // input 95 would have to skip, but does satisfy the condition.
        assert_predecessors(Instruction::Amend(-10, Some(Condition::LessThan(100))), 95, vec![]);
    }

    #[test]
    fn predecessors_addition_greater_than() {
        // acc = acc + 10 if acc > 100
        // Output 115: input 105 executes; input 115 cannot skip.
        assert_predecessors(Instruction::Amend(10, Some(Condition::GreaterThan(100))), 115, vec![105]);
        // Output 95: input 85 cannot execute; input 95 skips.
        assert_predecessors(Instruction::Amend(10, Some(Condition::GreaterThan(100))), 95, vec![95]);
        // Output 105: input 95 cannot execute; input 105 cannot skip. No inputs work.
        assert_predecessors(Instruction::Amend(10, Some(Condition::GreaterThan(100))), 105, vec![]);
        // Equality is false: input 100 skips, while inverse candidate 90 cannot execute.
        assert_predecessors(Instruction::Amend(10, Some(Condition::GreaterThan(100))), 100, vec![100]);
        // The inverse candidate is exactly the boundary: 100 cannot execute to give 110.
        // Input 110 cannot skip either.
        assert_predecessors(Instruction::Amend(10, Some(Condition::GreaterThan(100))), 110, vec![]);

        // Change the addition to -10: acc = acc + -10 if acc > 100.
        // Output 95 now has TWO inputs: 105 executes, and 95 skips.
        assert_predecessors(Instruction::Amend(-10, Some(Condition::GreaterThan(100))), 95, vec![95, 105]);
    }

    #[test]
    fn predecessors_subtract_from_less_than() {
        // acc = 20 - acc if acc < 10
        // Output 15: input 5 executes (20 - 5 = 15); input 15 skips.
        assert_predecessors(Instruction::SubtractFrom(20, Some(Condition::LessThan(10))), 15, vec![5, 15]);
        // Output 5: input 15 cannot execute; input 5 cannot skip.
        assert_predecessors(Instruction::SubtractFrom(20, Some(Condition::LessThan(10))), 5, vec![]);
        // Equality is false: input 10 skips. It must appear exactly once.
        assert_predecessors(Instruction::SubtractFrom(20, Some(Condition::LessThan(10))), 10, vec![10]);
        // Negative inputs are valid: -5 executes (20 - -5 = 25); 25 skips.
        assert_predecessors(Instruction::SubtractFrom(20, Some(Condition::LessThan(10))), 25, vec![-5, 25]);

        // Move the threshold to distinguish the single-branch cases.
        // With < 15, input 12 executes to give 8; input 8 cannot skip.
        assert_predecessors(Instruction::SubtractFrom(20, Some(Condition::LessThan(15))), 8, vec![12]);
        // With < 5, input 12 cannot execute; input 8 skips.
        assert_predecessors(Instruction::SubtractFrom(20, Some(Condition::LessThan(5))), 8, vec![8]);
    }

    #[test]
    fn predecessors_subtract_from_greater_than() {
        // acc = 20 - acc if acc > 10
        // Input 15 executes to give 5; input 5 skips and remains 5.
        assert_predecessors(Instruction::SubtractFrom(20, Some(Condition::GreaterThan(10))), 5, vec![5, 15]);
        // Neither input 5 (execute) nor input 15 (skip) meets its branch condition.
        assert_predecessors(Instruction::SubtractFrom(20, Some(Condition::GreaterThan(10))), 15, vec![]);
        // At equality, only the skipped branch is valid: return 10 exactly once.
        assert_predecessors(Instruction::SubtractFrom(20, Some(Condition::GreaterThan(10))), 10, vec![10]);
        // Input 25 executes to give -5; input -5 skips.
        assert_predecessors(Instruction::SubtractFrom(20, Some(Condition::GreaterThan(10))), -5, vec![-5, 25]);

        // With > 5, input 12 executes to give 8; input 8 cannot skip.
        assert_predecessors(Instruction::SubtractFrom(20, Some(Condition::GreaterThan(5))), 8, vec![12]);
        // With > 15, input 12 cannot execute; input 8 skips.
        assert_predecessors(Instruction::SubtractFrom(20, Some(Condition::GreaterThan(15))), 8, vec![8]);
    }

    #[test]
    fn parses_conditions() {
        assert_eq!(parse_condition(&[]), None);
        assert_eq!(
            parse_condition(&["if", "acc", "<", "460"]),
            Some(Condition::LessThan(460)),
        );
        assert_eq!(
            parse_condition(&["if", "acc", ">", "-8"]),
            Some(Condition::GreaterThan(-8)),
        );
    }
}

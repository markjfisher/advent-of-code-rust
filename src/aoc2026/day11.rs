use std::ops::RangeInclusive;

pub fn parse(input: &str) -> OneRegComputer {
    input.into()
}

pub fn part1(computer: &OneRegComputer) -> i64 {
    computer.calculate(2026)
}

pub fn part2(computer: &OneRegComputer) -> u64 {
    computer.reverse(2026).iter()
        .map(|range| u64::try_from(range.end() - range.start() + 1).expect("Too many locations"))
        .try_fold(0u64, |total, count| total.checked_add(count))
        .expect("Too many locations")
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

// Inclusive intervals let us keep every candidate without storing each integer.
// Use wider endpoints so reversing i64 operands does not overflow at i64 boundaries.
fn merge_ranges(mut ranges: Vec<RangeInclusive<i128>>) -> Vec<RangeInclusive<i128>> {
    ranges.sort_unstable_by_key(|range| *range.start());
    let mut merged: Vec<RangeInclusive<i128>> = Vec::new();
    for range in ranges {
        if let Some(last) = merged.last_mut() {
            if *range.start() <= last.end().saturating_add(1) {
                *last = *last.start()..=(*last.end()).max(*range.end());
                continue;
            }
        }
        merged.push(range);
    }
    merged
}

// Keep just the inputs where the condition has the required truth value.
fn clip_condition(
    range: RangeInclusive<i128>,
    condition: Option<&Condition>,
    executed: bool,
) -> Option<RangeInclusive<i128>> {
    let (mut start, mut end) = range.into_inner();
    match (condition, executed) {
        (None, true) => {},
        (None, false) => return None,
        (Some(Condition::LessThan(limit)), true) => end = end.min(i128::from(*limit) - 1),
        (Some(Condition::LessThan(limit)), false) => start = start.max(i128::from(*limit)),
        (Some(Condition::GreaterThan(limit)), true) => start = start.max(i128::from(*limit) + 1),
        (Some(Condition::GreaterThan(limit)), false) => end = end.min(i128::from(*limit)),
    }
    (start <= end).then_some(start..=end)
}

impl Instruction {
    fn predecessor_ranges(&self, output: RangeInclusive<i128>) -> Vec<RangeInclusive<i128>> {
        let (start, end) = (*output.start(), *output.end());
        let (executed_input, condition) = match self {
            Self::Amend(value, condition) => {
                let value = i128::from(*value);
                (start - value..=end - value, condition.as_ref())
            }
            Self::SubtractFrom(value, condition) => {
                let value = i128::from(*value);
                // Reflection reverses the endpoints: the largest output gives the smallest input.
                (value - end..=value - start, condition.as_ref())
            }
        };
        // Exactly the same two branches as predecessors(): execute or pass through unchanged.
        [clip_condition(executed_input, condition, true), clip_condition(output, condition, false)]
            .into_iter().flatten().collect()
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

    /// Return sorted, disjoint inclusive ranges of starting values producing target.
    pub fn reverse(&self, target: i64) -> Vec<RangeInclusive<i128>> {
        let debug = std::env::var_os("AOC_DAY11_DEBUG").is_some();
        let mut possible = vec![i128::from(target)..=i128::from(target)];
        for (index, instruction) in self.instructions.iter().enumerate().rev() {
            let before = possible.len();
            let started = std::time::Instant::now();
            possible = merge_ranges(possible.into_iter()
                .flat_map(|output| instruction.predecessor_ranges(output))
                .collect());
            if debug {
                let count: i128 = possible.iter().map(|r| r.end() - r.start() + 1).sum();
                eprintln!("day11 reverse: line {}/{}, {instruction:?}, {before} -> {} ranges, {count} candidates in {:?}",
                    index + 1, self.instructions.len(), possible.len(), started.elapsed());
            }
            if possible.is_empty() {
                break;
            }
        }
        possible
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merging_ranges_preserves_gaps_and_removes_overlap() {
        assert_eq!(merge_ranges(vec![8..=10, 1..=3, 3..=5, 2..=2, 6..=6]), vec![1..=6, 8..=10]);
        assert!(merge_ranges(vec![]).is_empty());
    }

    #[test]
    fn interval_predecessors_match_individual_predecessors() {
        // Check every comparison and operation, including negative values and boundaries,
        // against the simpler implementation we already understand.
        for value in -3..=3 {
            for limit in -3..=3 {
                for condition in [None, Some(Condition::LessThan(limit)), Some(Condition::GreaterThan(limit))] {
                    check_ranges_against_values(&Instruction::Amend(value, condition));
                }
                for condition in [None, Some(Condition::LessThan(limit)), Some(Condition::GreaterThan(limit))] {
                    check_ranges_against_values(&Instruction::SubtractFrom(value, condition));
                }
            }
        }
    }

    fn check_ranges_against_values(instruction: &Instruction) {
        for start in -4..=4 {
            for end in start..=4 {
                let mut expected: Vec<i128> = (start..=end)
                    .flat_map(|output| instruction.predecessors(output))
                    .map(i128::from).collect();
                expected.sort_unstable();
                expected.dedup();
                let actual: Vec<_> = merge_ranges(instruction.predecessor_ranges(i128::from(start)..=i128::from(end)))
                    .into_iter().flatten().collect();
                assert_eq!(actual, expected, "{instruction:?}, outputs {start}..={end}");
            }
        }
    }

    #[test]
    fn reverse_merges_many_candidates_without_enumerating_them() {
        // Each conditional reflection doubles a contiguous set in reverse.
        // Forty instructions produce 2^40 locations, represented by ONE range.
        let instructions = (0..40).rev().map(|power| {
            let width = 1i64 << power;
            Instruction::SubtractFrom(2 * width - 1, Some(Condition::GreaterThan(width - 1)))
        }).collect();
        let computer = OneRegComputer { instructions };
        assert_eq!(computer.reverse(0), vec![0..=((1i128 << 40) - 1)]);
    }

    #[test]
    fn reverse_can_have_no_solution() {
        let computer = OneRegComputer::from("acc = acc + -10 if acc < 100");
        assert!(computer.reverse(95).is_empty());
    }

    #[test]
    fn inverse_endpoints_can_cross_i64_boundaries() {
        let instruction = Instruction::Amend(i64::MIN, None);
        assert_eq!(instruction.predecessor_ranges(0..=1), vec![(1i128 << 63)..=((1i128 << 63) + 1)]);
    }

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

use itertools::Itertools;

pub fn parse(input: &str) -> Vec<u32> {
    input
        .lines()
        .filter_map(|line| line.trim().parse::<u32>().ok())
        .counts()
        .into_iter()
        .sorted_unstable_by_key(|&(_, count)| count)
        .map(|(id, _)| id)
        .collect()
}

pub fn part1(ids: &[u32]) -> u32 {
    ids.iter().rev().take(3).product()
}

pub fn part2(ids: &[u32]) -> u32 {
    ids.iter().take(3).product()
}
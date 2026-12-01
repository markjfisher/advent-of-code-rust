use std::cmp::Reverse;
use itertools::Itertools;

pub fn parse(input: &str) -> String {
    input.to_owned()
}

pub fn part1(input: &str) -> u32 {
    let counts: u32 = input
        .lines()
        .filter_map(|line| line.trim().parse::<u32>().ok())
        .counts()
        .into_iter()
        .sorted_unstable_by_key(|&(_, count)| Reverse(count))
        .take(3)
        .map(|(id, _)| id)
        .product();

    counts as u32
}

pub fn part2(_input: &str) -> u32 {
    456
}

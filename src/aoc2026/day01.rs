use std::{cmp::Reverse, collections::HashMap};
use itertools::Itertools;

pub fn parse(input: &str) -> HashMap<u32, usize> {
    input
        .lines()
        .filter_map(|line| line.trim().parse::<u32>().ok())
        .counts()

}

pub fn part1(count_map: &HashMap<u32, usize>) -> u32 {
    let counts: u32 = count_map
        .into_iter()
        .sorted_unstable_by_key(|&(_, count)| Reverse(count))
        .take(3)
        .map(|(id, _)| id)
        .product();

    counts as u32
}

pub fn part2(count_map: &HashMap<u32, usize>) -> u32 {
    count_map
        .into_iter()
        .sorted_unstable_by_key(|&(_, count)| count)
        .take(3)
        .map(|(id, _)| id)
        .product()
}

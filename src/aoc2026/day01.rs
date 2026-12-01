use itertools::Itertools;

// The idea here is to sort the input by frequency of occurrence into a map.
// e.g. {76: 3, 78: 1, 45: 2, 43: 4, 57: 3}, ... etc (not representative of the actual input, just an example).
// Then sort the map based on the counts in ascending order.

// Originally I returned the Map, but I realized that I only needed the keys, so I just return a Vec of the keys sorted by frequency.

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

// Descending order of frequency, top 3
pub fn part1(ids: &[u32]) -> u32 {
    ids.iter().rev().take(3).product()
}

// Ascending order of frequency, top 3
pub fn part2(ids: &[u32]) -> u32 {
    ids.iter().take(3).product()
}
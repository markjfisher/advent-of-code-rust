use aoc::aoc2026::day09::*;

const EXAMPLE: &str = "\
...#..
......
F...F.
L..7..
......
...#..";

#[test]
fn part1_test() {
    let input = parse(EXAMPLE);
    assert_eq!(part1(&input), 290521);
}

#[test]
fn part2_test() {
    let input = parse(EXAMPLE);
    assert_eq!(part2(&input), 662985);
}

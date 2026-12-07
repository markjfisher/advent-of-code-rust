use aoc::aoc2026::day07::*;

const EXAMPLE: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

#[test]
fn part1_test() {
    let input = parse(EXAMPLE);
    assert_eq!(part1(&input), "10185,13797");
}

#[test]
fn part2_test() {
    let input = parse("X is +20,-59 from FRG\nQTVQCJ is +20,-59 from FRG\nQTVQCJ is between A and B\nA is at 10,20\nB is at 30,40");
    assert_eq!(part2(&input), "20,30");
}

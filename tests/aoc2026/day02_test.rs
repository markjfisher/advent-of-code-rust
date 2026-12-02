use aoc::aoc2026::day02::*;

#[test]
fn part1_test0() {
    let input = parse("obbvb");
    assert_eq!(part1(&input), 16);
}

#[test]
fn part1_test1() {
    let input = parse("roygbv");
    assert_eq!(part1(&input), 11);
}

#[test]
fn part1_test2() {
    let input = parse("vbgyor");
    assert_eq!(part1(&input), 30);
}

#[test]
fn part1_test3() {
    let input = parse("vvvvvv");
    assert_eq!(part1(&input), 35);
}

/////////////////////////////////////////////////

#[test]
fn part2_test0() {
    let input = parse("rybryb");
    assert_eq!(part2(&input), 32);
}

#[test]
fn part2_test1() {
    let input = parse("vrvbvg");
    assert_eq!(part2(&input), 33);
}
#[test]
fn part2_test2() {
    let input = parse("groovyyoyo");
    assert_eq!(part2(&input), 55);
}
#[test]
fn part2_test3() {
    let input = parse("roygbvroygbvroygbv");
    assert_eq!(part2(&input), 103);
}

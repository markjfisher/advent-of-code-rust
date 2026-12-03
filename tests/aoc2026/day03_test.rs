use aoc::aoc2026::day03::*;

const EXAMPLE1: &str = "\
#...#
.....
.....
.....
#...#";

const EXAMPLE2: &str = "\
.#..#
.....
.....
.#..#
.....";

const EXAMPLE3: &str = "\
#..#
.##.
.##.
#..#";

const EXAMPLE4: &str = "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#";

const EXAMPLE5: &str = "\
#.#.#
.....
#.#.#
.....
#.#.#";

const EXAMPLE6: &str = "\
#####
#####
#####
#####
#####";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(EXAMPLE1)), 1);
    assert_eq!(part1(&parse(EXAMPLE2)), 1);
    assert_eq!(part1(&parse(EXAMPLE3)), 2);
    assert_eq!(part1(&parse(EXAMPLE4)), 2);
    assert_eq!(part1(&parse(EXAMPLE5)), 5);
    assert_eq!(part1(&parse(EXAMPLE6)), 30);
}

#[test]
fn part2_test() {
    let input = parse(EXAMPLE1);
    assert_eq!(part2(&input), 456);
}

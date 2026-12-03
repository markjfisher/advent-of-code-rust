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

const EXAMPLE7: &str = "\
.#...
....#
.....
#....
...#.";

const EXAMPLE8: &str = "\
..#..
.....
#...#
.....
..#..";

const EXAMPLE9: &str = "\
....#..
.......
#......
.......
......#
.......
..#....";

const EXAMPLE10: &str = "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";

const EXAMPLE11: &str = "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

const EXAMPLE12: &str = "\
#.###
.##.#
##.##
.#.#.
.##.#";

const EXAMPLE13: &str = "\
#######
#######
#######
#######
#######
#######
#######";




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
    assert_eq!(part2(&parse(EXAMPLE1)), 1);
    assert_eq!(part2(&parse(EXAMPLE7)), 1);
    assert_eq!(part2(&parse(EXAMPLE8)), 1);
    assert_eq!(part2(&parse(EXAMPLE9)), 1);
    assert_eq!(part2(&parse(EXAMPLE10)), 6);
    assert_eq!(part2(&parse(EXAMPLE11)), 6);
    assert_eq!(part2(&parse(EXAMPLE12)), 5);
    assert_eq!(part2(&parse(EXAMPLE13)), 196);
}

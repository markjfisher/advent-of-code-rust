use aoc::aoc2026::day12::*;

const EXAMPLE: &str = r####"
Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##"####;

#[test]
fn example_mundane_room_distances() {
    let input = parse(EXAMPLE);
    let distances = input.mundane_distances();
    assert_eq!(distances.len(), 4);
    // Six moves across the mundane T room, plus the outgoing step.
    assert_eq!(distances[&b'T'].get(Door::Left, Door::Right), Some(7));
    // The sample does not satisfy the recursive centre-door assumption, so it
    // cannot validate the optimised solver for eight expansions.
}

#[test]
fn part1_eight_expansions_of_straight_corridors() {
    let input = parse("Room \"T\":\nTTT\nTTT\nTTT\n\n###\n...\n###");
    // Initial pattern + eight expansions + mundane substitution: width 3^10.
    assert_eq!(part1(&input), 3u64.pow(10) - 1);
}

#[test]
fn part2_test() {
    let input = parse(EXAMPLE);
    assert_eq!(part2(&input), 0);
}

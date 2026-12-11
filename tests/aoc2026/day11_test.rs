use aoc::aoc2026::day11::*;

const EXAMPLE: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

#[test]
fn part1_test() {
    let input = parse(EXAMPLE);
    assert_eq!(part1(&input), 3545);
}

#[test]
fn part2_test() {
    let input = parse(EXAMPLE);
    assert_eq!(part2(&input), 40);
}

#[test]
fn reverse_example_finds_exact_locations() {
    let computer = parse(EXAMPLE);
    let locations: Vec<_> = computer.reverse(2026).into_iter().flatten().collect();
    assert_eq!(locations, vec![
        412, 415, 416, 421, 422, 423, 424, 429, 430, 433,
        438, 441, 442, 447, 448, 449, 450, 455, 456, 459,
        460, 463, 464, 469, 470, 471, 472, 477, 478, 481,
        486, 489, 490, 495, 496, 497, 498, 503, 504, 507,
    ]);
    for location in locations {
        assert_eq!(computer.calculate(location as i64), 2026);
    }
}

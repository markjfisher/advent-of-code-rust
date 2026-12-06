use aoc::aoc2026::day06::*;

const EXAMPLE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

#[test]
fn part1_test() {
    let input = parse(EXAMPLE);
    assert_eq!(part1(&input), 6);
}

#[test]
fn part2_test() {
    // A 41x41 grid spanning absolute coordinates (20,25) through (60,65).
    let id = |x: i32, y: i32| -> u32 {
        match (x, y) {
            (47, 30) => 1,
            (29, 59) => 2,
            (56, 35) => 3,
            (40, 45) => 2026,
            _ => (10_000 + (y - 25) * 41 + x - 20) as u32,
        }
    };
    let mut data = String::new();
    for y in 25..=65 {
        for x in 20..=60 {
            if x < 60 {
                data.push_str(&format!("{}-{}\n", id(x, y), id(x + 1, y)));
            }
            if y < 65 {
                data.push_str(&format!("{}-{}\n", id(x, y), id(x, y + 1)));
            }
        }
    }

    assert_eq!(part2(&parse(&data)), "40,45");
}

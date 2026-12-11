use aoc::aoc2026::day10::*;
use aoc::util::point::Point;

const EXAMPLE: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";




#[test]
fn parsing_single_board_tile_types() {
    let board = IcyBoard::parse("#.@S");
    for (x, expected) in [IcyTile::Crystal, IcyTile::Path, IcyTile::Robot, IcyTile::Shelter]
        .into_iter().enumerate()
    {
        assert_eq!(board.get(Point::new(x as i32, 0)), Some(&expected));
    }
    assert_eq!(board.get(Point::new(4, 0)), None);
    assert_eq!(board.get(Point::new(0, 1)), None);
}


#[test]
fn steps_to_shelter_straight_paths_and_open_boundaries() {
    for (input, expected) in [("@S", 1), ("@...S", 4), ("@\n.\nS", 2)] {
        assert_eq!(IcyBoard::parse(input).steps_to_shelter(), expected);
    }
}

#[test]
fn steps_to_shelter_routes_around_crystal() {
    // The shelter is two columns away, but the crystal forces a four-step detour.
    let board = IcyBoard::parse("@#S\n...");
    assert_eq!(board.steps_to_shelter(), 4);
}

#[test]
fn steps_to_shelter_chooses_shortest_route_in_cyclic_area() {
    // Several routes and cycles exist; the direct top-row route is shortest.
    let board = IcyBoard::parse("@..S\n.##.\n....");
    assert_eq!(board.steps_to_shelter(), 3);
    // Repeated searches use independent state and preserve the starting marker.
    assert_eq!(board.steps_to_shelter(), 3);
    assert_eq!(board.get(Point::new(0, 0)), Some(&IcyTile::Robot));
}

#[test]
fn steps_to_shelter_other_robot_markers_are_traversable() {
    // 2 robots, one takes 2 steps, other 3. they can walk over each other
    let board = IcyBoard::parse("@@.S");
    assert_eq!(board.steps_to_shelter(), 5);
}

#[test]
#[should_panic(expected = "Robot cannot reach a shelter!")]
fn steps_to_shelter_unreachable_shelter() {
    // The reachable region contains a cycle, so visited tracking must terminate it.
    IcyBoard::parse("@..#S\n.#.##\n...##").steps_to_shelter();
}

#[test]
fn part1_test() {
    let input = parse(EXAMPLE);
    assert_eq!(part1(&input), 48384);
}

#[test]
fn part2_test() {
    let input = parse(EXAMPLE);
    assert_eq!(part2(&input), 21 * 16 * 34)
}

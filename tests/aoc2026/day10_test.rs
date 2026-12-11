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
fn parsing_example_boards() {
    let boards = parse(EXAMPLE);
    assert_eq!(boards.len(), 3);
    for ((board, text), (width, height)) in boards.iter()
        .zip(EXAMPLE.split("\n\n"))
        .zip([(19, 7), (25, 7), (25, 9)])
    {
        // Verify every cell, including the ordering of rows and columns.
        for (y, line) in text.lines().enumerate() {
            for (x, character) in line.chars().enumerate() {
                let expected = match character {
                    '#' => IcyTile::Crystal,
                    '.' => IcyTile::Path,
                    '@' => IcyTile::Robot,
                    'S' => IcyTile::Shelter,
                    _ => panic!("Unexpected example character"),
                };
                assert_eq!(board.get(Point::new(x as i32, y as i32)), Some(&expected));
            }
        }
        assert_eq!(board.get(Point::new(width - 1, height - 1)), Some(&IcyTile::Crystal));
        for point in [Point::new(-1, 0), Point::new(0, -1), Point::new(width, 0), Point::new(0, height)] {
            assert_eq!(board.get(point), None);
        }
    }
}

#[test]
fn parsing_example_robots_and_shelters() {
    let boards = parse(EXAMPLE);
    assert_eq!(boards.len(), 3);
    for (board, width, height, robot_columns, shelter_columns) in [
        (&boards[0], 19, 7, vec![1, 7, 13], vec![5, 11, 17]),
        (&boards[1], 25, 7, vec![1, 7, 13, 19], vec![5, 11, 17, 23]),
        (&boards[2], 25, 9, vec![1, 9, 17], vec![7, 15, 23]),
    ] {
        let mut robots = Vec::new();
        let mut shelters = Vec::new();
        for y in 0..height {
            for x in 0..width {
                match board.get(Point::new(x, y)) {
                    Some(IcyTile::Robot) => robots.push(Point::new(x, y)),
                    Some(IcyTile::Shelter) => shelters.push(Point::new(x, y)),
                    _ => {},
                }
            }
        }
        assert_eq!(robots, robot_columns.into_iter().map(|x| Point::new(x, 1)).collect::<Vec<_>>());
        assert_eq!(shelters, shelter_columns.into_iter().map(|x| Point::new(x, height - 2)).collect::<Vec<_>>());
    }
}

#[test]
fn parsing_crlf_and_trailing_blank_line() {
    let input = format!("{}\r\n\r\n", EXAMPLE.replace('\n', "\r\n"));
    let boards = parse(&input);
    let expected = parse(EXAMPLE);
    assert_eq!(boards.len(), 3);
    for ((board, expected), (width, height)) in boards.iter().zip(&expected)
        .zip([(19, 7), (25, 7), (25, 9)])
    {
        for y in 0..=height {
            for x in 0..=width {
                let point = Point::new(x, y);
                assert_eq!(board.get(point), expected.get(point));
            }
        }
    }
}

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
fn steps_to_shelter_first_robot_in_each_example_board() {
    // The current API uses the first robot and first shelter in each board.
    let boards = parse(EXAMPLE);
    let distances: Vec<_> = boards.iter().map(IcyBoard::steps_to_shelter).collect();
    assert_eq!(distances, vec![28, 36, 48]);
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
fn shelter_distances_routes_around_walls() {
    // Board:       Expected distances:
    // @#S          4  #  0
    // ...          3  2  1
    // The robot marker is traversable; reaching it requires going around '#'.
    let board = IcyBoard::parse("@#S\n...");
    let distances = board.shelter_distances;

    assert_eq!((distances.width, distances.height), (3, 2));
    assert_eq!(distances.bytes, vec![
        Some(4), None, Some(0),
        Some(3), Some(2), Some(1),
    ]);
}

#[test]
fn shelter_distances_uses_nearest_shelter() {
    // Both shelters start at zero; each cell gets its shortest distance to either.
    let board = IcyBoard::parse("@..S..S.");
    let distances = board.shelter_distances;

    assert_eq!((distances.width, distances.height), (8, 1));
    assert_eq!(distances.bytes, vec![
        Some(3), Some(2), Some(1), Some(0), Some(1), Some(1), Some(0), Some(1),
    ]);
}

#[test]
fn shelter_distances_marks_unreachable_cells_none() {
    // Board:       Expected distances:
    // S.#@         0  1  #  unreachable
    // ..##         1  2  #  #
    // Even cells never reached by BFS must have an entry in the output grid.
    let board = IcyBoard::parse("S.#@\n..##");
    let distances = board.shelter_distances;

    assert_eq!((distances.width, distances.height), (4, 2));
    assert_eq!(distances.bytes, vec![
        Some(0), Some(1), None, None,
        Some(1), Some(2), None, None,
    ]);
}

#[test]
fn part1_test() {
    let input = parse(EXAMPLE);
    assert_eq!(part1(&input), 48384);
}

#[test]
fn part2_test() {
    let input = parse(EXAMPLE);
    assert_eq!(part2(&input), 456);
    // assert_eq!(part2(&input), 21 * 16 * 34); // eventual answer
}

use std::collections::VecDeque;
use pathfinding::directed::astar::astar;

use crate::util::{grid::Grid, hash::FastSet, point::{ORTHOGONAL, Point}};

pub fn parse(input: &str) -> IcySolver {
    let boards = input.replace("\r\n", "\n").split("\n\n")
        .filter(|board| !board.trim().is_empty())
        .map(IcyBoard::parse)
        .collect();
    IcySolver::new(boards)
}

pub fn part1(solver: &IcySolver) -> u64 {
    solver.solve()
}

pub fn part2(solver: &IcySolver) -> u64 {
    solver.solve_p2()
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum IcyTile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

#[derive(Clone)]
pub struct IcyBoard {
    grid: Grid<IcyTile>,
    shelter_distances: Grid<Option<u64>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct State {
    robots: Vec<Point>,
}

impl IcyBoard {
    // just a single board's data, not whole puzzle
    pub fn parse(input: &str) -> Self {
        let g = Grid::parse(input);
        let tiles = g.bytes.into_iter().map(|byte| {
            match byte {
                b'#' => return IcyTile::Crystal,
                b'.' => return IcyTile::Path,
                b'@' => return IcyTile::Robot,
                b'S' => return IcyTile::Shelter,
                _ => unreachable!(),
            }
        }).collect();
        let grid = Grid { width: g.width, height: g.height, bytes: tiles };
        let shelter_distances = Self::calculate_shelter_distances(&grid);
        Self { grid, shelter_distances }
    }

    pub fn get(&self, point: Point) -> Option<&IcyTile> {
        if self.grid.contains(point) {
            Some(&self.grid[point])
        } else {
            None
        }
    }

    pub fn get_from(grid: &Grid<IcyTile>, point: Point) -> Option<&IcyTile> {
        if grid.contains(point) {
            Some(&grid[point])
        } else {
            None
        }
    }

    // reuse the distance map we need for part 2 in part 1, as the initial robot distances
    // are calculated in there for us rather than having to do FIFO work here too.
    // Slightly longer as the search from Robot to Shelter didn't have to calculate all
    // points, whereas the Shelter reaching out to all points does. But talking 125μs to 250μs
    pub fn steps_to_shelter(&self) -> u64 {
        self.grid
            .find_all(IcyTile::Robot)
            .map(|point| {
                self.shelter_distances[point].expect("Robot cannot reach a shelter!")
            })
            .sum()
    }

    // calculate the shelter distances to all points starting from the shelter outwards
    pub fn calculate_shelter_distances(grid: &Grid<IcyTile>) -> Grid<Option<u64>> {
        //// Syntactically, this is completely correct, version 1 using Vec and folding over it.
        //// Note the &p
        // let shelters = self.grid.find_all(IcyTile::Shelter).collect::<Vec<Point>>();
        // let (mut visited, mut queue): (FastSet<Point>, VecDeque<(Point, u64)>) =
        //     shelters.iter().fold(
        //         (FastSet::default(), VecDeque::new()),
        //         |(mut s, mut q), &p| {
        //             s.insert(p);
        //             q.push_back((p, 0));
        //             (s, q)
        //         },
        //     );

        //// Version 2, removing the intermediate vec, note again how we don't now need the &p
        // let (mut visited, mut queue): (FastSet<Point>, VecDeque<(Point, u64)>) =
        //     self.grid.find_all(IcyTile::Shelter).fold(
        //         (FastSet::default(), VecDeque::new()),
        //         |(mut s, mut q), p| {
        //             s.insert(p);
        //             q.push_back((p, 0));
        //             (s, q)
        //         },
        //     );

        // Now the simpler loop version
        let mut visited = FastSet::default();
        let mut queue = VecDeque::new();
        // Our eventual grid to return, start with every point being unreachable (None)
        let mut option_grid = grid.same_size_with(None);

        for p in grid.find_all(IcyTile::Shelter) {
            visited.insert(p);
            queue.push_back((p, Some(0u64)));
            option_grid[p] = Some(0);
        }

        // each shelter can only get to a single robot and is fully contained in the initial grid
        while let Some((location, valid_distance)) = queue.pop_front() {
            // find all possible connected points, if it's a crystal/wall we mark it as None
            ORTHOGONAL.into_iter()
                .map(|d| d + location)
                .filter(|p| Self::get_from(grid, *p).is_some())
                .for_each(|p| {
                    if visited.insert(p) {
                        let icy_tile = Self::get_from(grid, p).unwrap(); // we've already filtered out unreachable points on the grid itself
                        // only add this to the queue if it's not a wall
                        if *icy_tile != IcyTile::Crystal {
                            let new_distance = valid_distance.map(|v| v + 1);
                            queue.push_back((p, new_distance));
                            option_grid[p] = new_distance;
                        }
                    }
                });
        }
        option_grid
    }

    fn apply_command(&self, state: &State, direction: Point) -> State {
        // every robot moves if it can in the direction given for this board, else it stays still
        let new_robots: Vec<Point> = state.robots.iter().map(|&r| {
            let potential_loc = r + direction;

            // if the new location is valid and not a wall, then allow its movement to that place
            // else keep the old location
            if self.get(potential_loc).is_some_and(|tile| *tile != IcyTile::Crystal ) {
                potential_loc
            } else {
                r
            }
        }).collect();
        State { robots: new_robots }
    }

    fn successors(&self, state: &State) -> Vec<(State, u64)> {
        ORTHOGONAL
            .into_iter()
            // filter_map combines mapping and filtering! None are discarded in final collection
            .filter_map(|d| {
                let next = self.apply_command(state, d);
                if next == *state {
                    None
                } else {
                    // cost is 1 as we are finding the fewest shared commands needed to get robots to shelters.
                    // each successor represents 1 command, so path of RDD would be 3 cost
                    Some((next, 1))
                }
            })
            .collect()
    }

    fn heuristic(&self, state: &State) -> u64 {
        state.robots.iter().filter_map(|p| self.shelter_distances[*p]).max().unwrap()
    }

    fn all_robots_sheltered(&self, state: &State) -> bool {
        state.robots.iter().all(|r| self.get(*r).is_some_and(|tile| *tile == IcyTile::Shelter))
    }

    pub fn find_fixed_movement_solution(&self) -> u64 {
        // use astar to find a solution to moving all robots with same instruction so they get to the solution
        let initial_state = State { robots: self.grid.find_all(IcyTile::Robot).collect() };
        let (_solution, cost) = astar(
            &initial_state,
            |state| self.successors(state),
            |state| self.heuristic(state),
            |state| self.all_robots_sheltered(state)
        ).unwrap();
        cost
    }

}

pub struct IcySolver {
    boards: Vec<IcyBoard>,
}

impl IcySolver {
    pub fn new(boards: Vec<IcyBoard>) -> Self {
        let solver = Self { boards };
        solver
    }

    pub fn solve(&self) -> u64 {
        self.boards.iter().fold(1u64, |acc, board| {
            let steps = board.steps_to_shelter();
            acc * steps
        })
    }

    pub fn solve_p2(&self) -> u64 {
        self.boards.iter().fold(1u64, |acc, board| {
            let steps = board.find_fixed_movement_solution();
            acc * steps
        })
    }

}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::point::{UP, RIGHT, DOWN, LEFT};

    #[test]
    fn all_robots_sheltered_requires_every_current_position_to_be_a_shelter() {
        let board = IcyBoard::parse("@S#@S#@S");
        let sheltered = State {
            robots: vec![Point::new(1, 0), Point::new(4, 0), Point::new(7, 0)],
        };
        assert!(board.all_robots_sheltered(&sheltered));

        // Check each robot, including when the others are already sheltered.
        for index in 0..3 {
            let mut state = sheltered.clone();
            state.robots[index].x -= 1;
            assert!(!board.all_robots_sheltered(&state));
        }
    }

    #[test]
    fn all_robots_sheltered_rejects_other_tiles_and_outside_board() {
        let board = IcyBoard::parse("@.S#");
        for position in [
            Point::new(0, 0), Point::new(1, 0), Point::new(3, 0),
            Point::new(-1, 0), Point::new(4, 0), Point::new(2, 1),
        ] {
            assert!(!board.all_robots_sheltered(&State { robots: vec![position] }));
        }
    }

    #[test]
    fn find_fixed_movement_solution_for_single_robot() {
        for (input, expected) in [
            ("@S", 1),
            ("@...S", 4),
            // The wall forces a four-command detour: down, right, right, up.
            ("@#S\n...", 4),
        ] {
            assert_eq!(IcyBoard::parse(input).find_fixed_movement_solution(), expected);
        }
    }

    #[test]
    fn find_fixed_movement_solution_moves_robots_in_parallel() {
        let board = IcyBoard::parse("@..S#@.S#@S");
        // RRR solves all three corridors. Robots reaching their shelter early
        // are blocked on subsequent right commands, so the cost is 3, not 6.
        assert_eq!(board.find_fixed_movement_solution(), 3);
    }

    #[test]
    fn find_fixed_movement_solution_can_exceed_initial_heuristic() {
        let board = IcyBoard::parse("@.S##\n#####\n@####\n.####\nS####");
        // One robot needs RR, the other DD. Their corridors are separate:
        // horizontal commands cannot help the vertical robot, or vice versa.
        // Each individual distance is 2, but the shared solution needs 4 commands.
        assert_eq!(board.find_fixed_movement_solution(), 4);
    }

    #[test]
    fn find_fixed_movement_solution_matches_each_example_board() {
        let solver = parse(EXAMPLE);
        let costs: Vec<_> = solver.boards.iter()
            .map(IcyBoard::find_fixed_movement_solution)
            .collect();
        assert_eq!(costs, vec![21, 16, 34]);
    }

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
        let solver = parse(EXAMPLE);
        let boards = &solver.boards;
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
        let solver = parse(EXAMPLE);
        let boards = &solver.boards;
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
        let solver = parse(&input);
        let boards = &solver.boards;
        let expected_solver = parse(EXAMPLE);
        let expected = &expected_solver.boards;
        assert_eq!(boards.len(), 3);
        for ((board, expected), (width, height)) in boards.iter().zip(expected)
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
    fn steps_to_shelter_sums_all_robots_in_each_example_board() {
        // Each board sums the shortest distances for all of its robots.
        let solver = parse(EXAMPLE);
        let boards = &solver.boards;
        let distances: Vec<_> = boards.iter().map(IcyBoard::steps_to_shelter).collect();
        assert_eq!(distances, vec![28, 36, 48]);
    }

    #[test]
    fn heuristic_uses_largest_distance_not_sum() {
        // Three separate corridors, with robot distances 3, 2 and 1.
        // Shared commands can move all three, so the lower bound is 3, not 6.
        let board = IcyBoard::parse("@..S#@.S#@S");
        let state = State {
            robots: vec![Point::new(0, 0), Point::new(5, 0), Point::new(9, 0)],
        };
        assert_eq!(board.heuristic(&state), 3);

        // Use current positions, not the original robot markers.
        let moved = State {
            robots: vec![Point::new(2, 0), Point::new(6, 0), Point::new(10, 0)],
        };
        assert_eq!(board.heuristic(&moved), 1);
    }

    #[test]
    fn heuristic_is_zero_when_all_robots_are_sheltered() {
        let board = IcyBoard::parse("@S#@S#@S");
        let state = State {
            robots: vec![Point::new(1, 0), Point::new(4, 0), Point::new(7, 0)],
        };
        assert_eq!(board.heuristic(&state), 0);
    }

    #[test]
    fn heuristic_uses_route_distance_around_walls() {
        // Manhattan distance is 2, but the shortest traversable route takes 4.
        let board = IcyBoard::parse("@#S\n...");
        let state = State { robots: vec![Point::new(0, 0)] };
        assert_eq!(board.heuristic(&state), 4);
    }

    #[test]
    fn successors_contains_each_one_step_move_with_unit_cost() {
        let board = IcyBoard::parse("...\n.@.\n..S");
        let state = State { robots: vec![Point::new(1, 1)] };
        let successors = board.successors(&state);

        // Successor ordering is irrelevant to the search.
        assert_eq!(successors.len(), 4);
        for position in [
            Point::new(1, 0), Point::new(2, 1),
            Point::new(1, 2), Point::new(0, 1),
        ] {
            assert!(successors.contains(&(State { robots: vec![position] }, 1)));
        }
        assert_eq!(state.robots, vec![Point::new(1, 1)]);
    }

    #[test]
    fn successors_keeps_partially_blocked_commands_and_skips_unchanged_states() {
        let board = IcyBoard::parse("@S#@.S");
        // First robot is already sheltered; the second still needs two moves.
        let state = State { robots: vec![Point::new(1, 0), Point::new(3, 0)] };
        let successors = board.successors(&state);

        // Up/down change nothing. Right moves only the second robot.
        // Left moves the first robot OUT of its shelter and leaves the second blocked.
        assert_eq!(successors.len(), 2);
        assert!(successors.contains(&(State {
            robots: vec![Point::new(1, 0), Point::new(4, 0)],
        }, 1)));
        assert!(successors.contains(&(State {
            robots: vec![Point::new(0, 0), Point::new(3, 0)],
        }, 1)));
    }

    #[test]
    fn successors_shared_move_costs_one_even_when_all_robots_move() {
        let board = IcyBoard::parse("@S#@S#@S");
        let state = State {
            robots: vec![Point::new(0, 0), Point::new(3, 0), Point::new(6, 0)],
        };
        assert_eq!(board.successors(&state), vec![(State {
            robots: vec![Point::new(1, 0), Point::new(4, 0), Point::new(7, 0)],
        }, 1)]);
    }

    #[test]
    fn successors_is_empty_when_no_robot_can_move() {
        let board = IcyBoard::parse("S#S#S");
        let state = State {
            robots: vec![Point::new(0, 0), Point::new(2, 0), Point::new(4, 0)],
        };
        assert!(board.successors(&state).is_empty());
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
    fn apply_command_moves_one_cell_in_each_direction() {
        let board = IcyBoard::parse("...\n.@.\n..S");
        let state = State { robots: vec![Point::new(1, 1)] };
        for (direction, expected) in [
            (UP, Point::new(1, 0)),
            (RIGHT, Point::new(2, 1)),
            (DOWN, Point::new(1, 2)),
            (LEFT, Point::new(0, 1)),
        ] {
            assert_eq!(board.apply_command(&state, direction), State { robots: vec![expected] });
        }
    }

    #[test]
    fn apply_command_moves_unblocked_robots_independently() {
        // The left robot cannot move right; the right robot can.
        // On the following down command, both robots move.
        let board = IcyBoard::parse("@#@.\n....\nS..S");
        let state = State { robots: vec![Point::new(0, 0), Point::new(2, 0)] };
        let after_right = board.apply_command(&state, RIGHT);
        assert_eq!(after_right.robots, vec![Point::new(0, 0), Point::new(3, 0)]);

        let after_down = board.apply_command(&after_right, DOWN);
        assert_eq!(after_down.robots, vec![Point::new(0, 1), Point::new(3, 1)]);
        assert_eq!(state.robots, vec![Point::new(0, 0), Point::new(2, 0)]);
    }

    #[test]
    fn apply_command_stays_put_at_each_boundary() {
        let board = IcyBoard::parse("@S\n..");
        for (position, direction) in [
            (Point::new(0, 0), UP),
            (Point::new(0, 0), LEFT),
            (Point::new(1, 1), RIGHT),
            (Point::new(1, 1), DOWN),
        ] {
            let state = State { robots: vec![position] };
            assert_eq!(board.apply_command(&state, direction), state);
        }
    }

    #[test]
    fn apply_command_can_enter_and_leave_shelter_without_changing_board() {
        let board = IcyBoard::parse("@S.");
        let original_tiles = board.grid.bytes.clone();
        let original_distances = board.shelter_distances.bytes.clone();
        let start = State { robots: vec![Point::new(0, 0)] };
        let sheltered = board.apply_command(&start, RIGHT);
        assert_eq!(sheltered.robots, vec![Point::new(1, 0)]);
        let departed = board.apply_command(&sheltered, RIGHT);
        assert_eq!(departed.robots, vec![Point::new(2, 0)]);

        // The starting marker is ordinary traversable terrain too.
        assert_eq!(board.apply_command(&sheltered, LEFT), start);
        assert_eq!(board.grid.bytes, original_tiles);
        assert_eq!(board.shelter_distances.bytes, original_distances);
    }

    #[test]
    fn apply_command_all_blocked_is_unchanged() {
        let board = IcyBoard::parse("@#@#\nS.S.");
        let state = State { robots: vec![Point::new(0, 0), Point::new(2, 0)] };
        assert_eq!(board.apply_command(&state, RIGHT), state);
    }
}

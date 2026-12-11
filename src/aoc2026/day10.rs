use std::collections::VecDeque;

use crate::util::{grid::Grid, hash::FastSet, point::{ORTHOGONAL, Point}};

pub fn parse(input: &str) -> Vec<IcyBoard> {
    input.replace("\r\n", "\n").split("\n\n")
        .filter(|board| !board.trim().is_empty())
        .map(IcyBoard::parse)
        .collect()
}

pub fn part1(boards: &[IcyBoard]) -> u64 {
    let solver = IcySolver::new(boards);
    println!("solving for board count: {:?}", solver.boards.len());
    solver.solve_p1()
}

pub fn part2(_input: &[IcyBoard]) -> u64 {
    456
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
        let icy_grid = Grid { width: g.width, height: g.height, bytes: tiles };
        Self { grid: icy_grid }
    }

    pub fn get(&self, point: Point) -> Option<&IcyTile> {
        if self.grid.contains(point) {
            Some(&self.grid[point])
        } else {
            None
        }
    }

    // Simple BFS using FIFO queue for steps to the shelter
    pub fn steps_to_shelter(&self) -> u64 {
        let start_robots = self.grid.find_all(IcyTile::Robot).collect::<Vec<Point>>();
        let mut total_steps = 0u64;

        'robot_loop: for robot in start_robots {
            let mut visited: FastSet<Point> = FastSet::default();
            let mut queue = VecDeque::new();
            visited.insert(robot);
            queue.push_back((robot, 0 as u64));

            while let Some((robot, score)) = queue.pop_front() {
                // exit condition for a robot, and as we don't add more tiles, this will stop
                if *self.get(robot).unwrap() == IcyTile::Shelter { 
                    total_steps += score;
                    continue 'robot_loop;
                }

                ORTHOGONAL.into_iter()
                    .map(|d| d + robot)
                    .filter(|p| self.get(*p).is_some_and(|p| *p != IcyTile::Crystal))
                    .for_each(|p|{
                        // sucessful insert returns true, so duplicates are skipped. saves a look up
                        if visited.insert(p) {
                            queue.push_back((p, score + 1));
                        }
                    });
            }

            unreachable!("Robot did not visit shelter")

        }
        total_steps
    }
}

pub struct IcySolver<'a> {
    boards: &'a [IcyBoard],
}

impl<'a> IcySolver<'a> {
    pub fn new(boards: &'a [IcyBoard]) -> Self {
        let solver = Self { boards };
        solver
    }

    pub fn solve_p1(&self) -> u64 {
        self.boards.iter().fold(1u64, |acc, board| {
            let steps = board.steps_to_shelter();
            acc * steps
        })
    }
}

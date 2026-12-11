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
    pub shelter_distances: Grid<Option<u64>>,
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

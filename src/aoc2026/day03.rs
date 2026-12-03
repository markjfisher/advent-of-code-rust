use itertools::Itertools;

use crate::util::{grid::*, hash::*, point::*};

const TREE: u8 = b'#';

pub fn parse(input: &str) -> Grid<u8> {
    Grid::parse(input)
}

pub fn part1(input: &Grid<u8>) -> u32 {
    let trees = input.points().filter(|&p| input[p] == TREE);

    // now group the points by row.
    let mut trees_by_row: FastMap<i32, Vec<Point>> = FastMap::new();
    for p in trees {
        if p.y < input.height - 1 {
            trees_by_row.entry(p.y).or_default().push(p);
        }
    }

    // from the groups, for each point in a row, work out the max distance to the bottom of the grid (grid.height - 1) and find points up to that length away in the rows points
    // and find out if trees exists at the square the 2 points above form within the whole grid. If so, add one to the count and continue with the other points in the row, then down all groups.
    // to check the 3rd and 4th points, we can quickly lookup from the original grid if the point exists and is a tree. If so, we can add one to the count and continue with the other points in the row, then down all groups.
    let total = trees_by_row.iter()
        .map(|(&y, row_points)| {
            row_points.iter().map(|&p1| {
                let points_forward = row_points.iter().filter(|&&p2| p2.x > p1.x);
                let max_distance = input.height - 1 - y;
                points_forward.filter(|&&p2| {
                    let distance = p2.x - p1.x;
                    let p3 = Point::new(p1.x, p1.y + distance);
                    let p4 = Point::new(p2.x, p2.y + distance);
                    let is_square = distance <= max_distance && input[p3] == TREE && input[p4] == TREE;
                    // println!("Checking points: p1: {:?}, p2: {:?}, distance: {}, max_distance: {}, is_square: {}", p1, p2, distance, max_distance, is_square);
                    is_square
                }).count() as u32
            }).sum::<u32>()
        }).sum();

    total
}

pub fn part2(input: &Grid<u8>) -> u32 {
    // Now we have rotations, the algorithm is going to be:

    // Generate unique pairs of trees.
    // Calculate the delta.
    // Reject deltas outside the chosen quadrant.
    // Rotate the delta once.
    // Calculate the remaining corners.
    // Validate their bounds and tree occupancy.
    // Count.

    let squares_count = input.points()
        .filter(|&p| input[p] == TREE)
        .array_combinations::<2>()
        .filter(|[p1, p2]| {
            let delta = *p2 - *p1;
            let clockwise = delta.clockwise();
            let p3 = *p1 + clockwise;
            let p4 = *p2 + clockwise;
            // Only consider delta where x is strictly above 0 and y is on same row or below
            // and the 3rd and 4th points are within the grid and are trees.
            delta.x > 0 && delta.y >= 0 && input.contains(p3) && input.contains(p4) &&
            input[p3] == TREE && input[p4] == TREE
        }).count() as u32;

    squares_count

}

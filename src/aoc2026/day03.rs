use crate::util::{grid::*, hash::*, point::*};

const TREE: u8 = b'#';

pub fn parse(input: &str) -> Grid<u8> {
    Grid::parse(input)
}

pub fn part1(input: &Grid<u8>) -> u32 {
    let points = input.points().filter(|&p| input[p] == TREE);

    // now group the points by row.
    let mut groups: FastMap<i32, Vec<Point>> = FastMap::new();
    for p in points {
        if p.y < input.height - 1 {
            groups.entry(p.y).or_insert_with(Vec::new).push(p);
        }
    }

    // from the groups, for each point in a row, work out the max distance to the bottom of the grid (grid.height - 1) and find points up to that length away in the rows points
    // and find out if trees exists at the square the 2 points above form within the whole grid. If so, add one to the count and continue with the other points in the row, then down all groups.
    // to check the 3rd and 4th points, we can quickly lookup from the original grid if the point exists and is a tree. If so, we can add one to the count and continue with the other points in the row, then down all groups.
    let total = groups.iter()
        .map(|(&y, row_points)| {
            row_points.iter().map(|&p1| {
                let points_forward = row_points.iter().filter(|&&p2| p2.x > p1.x);
                let max_distance = input.height - 1 - y;
                points_forward.filter(|&&p2| {
                    let distance = p2.x - p1.x;
                    let p3 = Point::new(p1.x, p1.y + distance);
                    let p4 = Point::new(p2.x, p2.y + distance);
                    let is_square = distance > 0 && distance <= max_distance && input[p3] == TREE && input[p4] == TREE;
                    // println!("Checking points: p1: {:?}, p2: {:?}, distance: {}, max_distance: {}, is_square: {}", p1, p2, distance, max_distance, is_square);
                    is_square
                }).count() as u32
            }).sum::<u32>()
        }).sum();

    total
}

pub fn part2(_input: &Grid<u8>) -> u32 {
    456
}

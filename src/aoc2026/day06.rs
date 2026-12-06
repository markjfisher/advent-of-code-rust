use itertools::Itertools;
use std::collections::{hash_map::Entry, VecDeque};

use crate::util::{hash::{FastMap, FastMapBuilder, FastSet}};
use crate::util::point::Point;

pub fn parse(input: &str) -> PowerGrid {
    input.into()
}

pub fn part1(grid: &PowerGrid) -> u32 {
    grid.find_centre().unwrap()
}

pub fn part2(grid: &PowerGrid) -> String {
    let side_length = i32::try_from(grid.connections.len().isqrt()).unwrap();

    // grab any corner and mark it as A
    let corner_a = grid.corners().next().unwrap();
    let distances_a = grid.distances_from(corner_a);

    // grab an adjacent corner and mark it as B - doesn't matter which, we do translation from
    // the internal coordinate system to the external points via translation/rotation at the end
    let corner_b = grid.corners()
        .find(|id| distances_a.get(id) == Some(&(side_length - 1)))
        .unwrap();
    let distances_b = grid.distances_from(corner_b);

    // we now have distances from A and B to every location on the grid, which gives us
    // our coordinate system
    let position = |id| grid.local_position(id, &distances_a, &distances_b, side_length);

    // everything is going to be relative to light 1 (P1)
    let p1 = position(1);
    let delta2 = position(2) - p1;
    let delta3 = position(3) - p1;

    // this is the unknown position we're trying to work out after we orient P1/P2/P3
    let delta2026 = position(2026) - p1;

    // We don't know which rotation/mirror we have picked at random by picking A and B
    // BUT we know that our 3 points P1/P2/P3 need to map to exact values in the "real" coordinates
    let l1 = Point::new(47, 30);
    let l2 = Point::new(29, 59);
    let l3 = Point::new(56, 35);

    for mirrored in [false, true] {
        for rotations in 0..4 {
            let transform = |point| PowerGrid::transform(point, rotations, mirrored);
            if transform(delta2) == (l2 - l1) && transform(delta3) == (l3 - l1) {
                let l2026 = l1 + transform(delta2026);
                return format!("{},{}", l2026.x, l2026.y);
            }
        }
    }

    panic!("No grid orientation matches the three known light positions")
}

pub struct PowerGrid {
    pub connections: FastMap<u32, Vec<u32>>,
}

impl From<&str> for PowerGrid {
    fn from(value: &str) -> Self {
        // build the connections map
        let connections = value.lines().fold(FastMap::<u32, Vec<u32>>::new(), |mut map, line| {
            // line is of the form "1-2,3"
            let (id_str, edges_str) = line.split_once("-").unwrap();
            let id: u32 = id_str.parse().unwrap();

            for edge in edges_str.split(',').map(|c| c.parse::<u32>().unwrap()) {
                // bidirectional connections
                let forward = map.entry(id).or_default();
                if !forward.contains(&edge) {
                    forward.push(edge);
                }

                let backward = map.entry(edge).or_default();
                if !backward.contains(&id) {
                    backward.push(id);
                }
            }
            map
        });

        Self { connections }
    }
}

impl PowerGrid {
    // Shortest distances to reachable nodes. A missing start gives an empty map.
    pub fn distances_from(&self, start: u32) -> FastMap<u32, i32> {
        let mut distances = FastMap::new();
        if !self.connections.contains_key(&start) {
            return distances;
        }

        distances.insert(start, 0);
        let mut frontier = VecDeque::from([start]);

        while let Some(id) = frontier.pop_front() {
            let next_distance = distances[&id] + 1;
            for neighbour in self.neighbours(id) {
                if let Entry::Vacant(entry) = distances.entry(neighbour) {
                    entry.insert(next_distance);
                    frontier.push_back(neighbour);
                }
            }
        }

        distances
    }

    // Coordinates relative to adjacent corners A=(0, 0) and B=(N-1, 0).
    // `side_length` is N, the number of nodes along a side of the square grid.
    // Both distance maps must contain `id`.
    pub fn local_position(
        &self,
        id: u32,
        distances_a: &FastMap<u32, i32>,
        distances_b: &FastMap<u32, i32>,
        side_length: i32,
    ) -> Point {
        let d_a = distances_a[&id];
        let d_b = distances_b[&id];
        let length = side_length - 1;

        Point::new((d_a - d_b + length) / 2, (d_a + d_b - length) / 2)
    }

    // Reflect across the y-axis if requested, then rotate in clockwise quarter turns.
    // Uses Point's screen-coordinate convention (positive y points down).
    pub fn transform(mut point: Point, rotations: usize, mirrored: bool) -> Point {
        if mirrored {
            point.x = -point.x;
        }
        for _ in 0..rotations % 4 {
            point = point.clockwise();
        }
        point
    }

    pub fn neighbours(&self, id: u32) -> impl Iterator<Item = u32> + '_ {
        self.connections
            .get(&id)
            .into_iter()
            .flatten()
            .copied()
    }

    pub fn corners(&self) -> impl Iterator<Item = u32> + '_ {
        self.connections
            .iter()
            .filter(|(_, neighbours)| neighbours.len() == 2)
            .map(|(&id, _)| id)
    }

    pub fn perimeter(&self) -> impl Iterator<Item = u32> + '_ {
        self.connections
            .iter()
            .filter(|(_, neighbours)| neighbours.len() <= 3)
            .map(|(&id, _)| id)
    }

    pub fn find_centre(&self) -> Option<u32> {
        // start with perimeter as frontier, then do a BFS and keep iterating until there is only 1
        // frontier value, which will be the centre. Imagine peeling an onion.
        // If the grid has even sides, then there will be no unique centre
        let mut frontier = self.perimeter().collect_vec();
        let mut visited = FastSet::from_iter(frontier.iter().copied());

        while frontier.len() > 1 {
            frontier = frontier
                .into_iter()
                .flat_map(|id| self.neighbours(id))
                .filter(|&id| visited.insert(id))
                .collect();
        }

        frontier.first().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_DATA: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn test_distances_from() {
        let pg: PowerGrid = EXAMPLE_DATA.into();
        assert_eq!(pg.distances_from(4), FastMap::from_iter([
            (4, 0), (1, 1), (9, 1), (3, 2), (6, 2),
            (2, 2), (8, 3), (5, 3), (7, 4),
        ]));
        assert!(pg.distances_from(100).is_empty());
    }

    #[test]
    fn test_distances_from_disconnected_grid() {
        let pg: PowerGrid = "1-2\n3-4".into();
        assert_eq!(pg.distances_from(1), FastMap::from_iter([(1, 0), (2, 1)]));
    }

    #[test]
    fn test_local_position() {
        let pg: PowerGrid = EXAMPLE_DATA.into();
        let distances_a = pg.distances_from(4);
        let distances_b = pg.distances_from(3);

        for (id, x, y) in [
            (4, 0, 0), (1, 1, 0), (3, 2, 0),
            (9, 0, 1), (6, 1, 1), (8, 2, 1),
            (2, 0, 2), (5, 1, 2), (7, 2, 2),
        ] {
            assert_eq!(pg.local_position(id, &distances_a, &distances_b, 3), Point::new(x, y));
        }
    }

    #[test]
    fn test_transform() {
        let point = Point::new(2, 3);
        let expected = [(2, 3), (-3, 2), (-2, -3), (3, -2)];
        let mirrored = [(-2, 3), (-3, -2), (2, -3), (3, 2)];

        for rotations in 0..8 {
            let (x, y) = expected[rotations % 4];
            assert_eq!(PowerGrid::transform(point, rotations, false), Point::new(x, y));
            let (x, y) = mirrored[rotations % 4];
            assert_eq!(PowerGrid::transform(point, rotations, true), Point::new(x, y));
        }
    }

    #[test]
    fn test_parsing_input_keys() {
        let pg: PowerGrid = EXAMPLE_DATA.into();
        let mut keys: Vec<u32> = pg.connections.keys().copied().collect();
        keys.sort_unstable();
        assert_eq!(keys, vec![1, 2, 3, 4, 5, 6, 7, 8, 9]);
    }

    #[test]
    fn test_parsing_input() {
        let mut pg: PowerGrid = EXAMPLE_DATA.into();

        // Sort each adjacency list so edge order doesn't cause flaky tests
        for edges in pg.connections.values_mut() {
            edges.sort_unstable();
        }

        let expected = FastMap::from_iter([
            (1, vec![3, 4, 6]),
            (2, vec![5, 9]),
            (3, vec![1, 8]),
            (4, vec![1, 9]),
            (5, vec![2, 6, 7]),
            (6, vec![1, 5, 8, 9]),
            (7, vec![5, 8]),
            (8, vec![3, 6, 7]),
            (9, vec![2, 4, 6]),
        ]);

        assert_eq!(pg.connections, expected);
    }

    #[test]
    fn test_corners() {
        let pg: PowerGrid = EXAMPLE_DATA.into();
        let mut corners: Vec<u32> = pg.corners().collect();
        corners.sort_unstable();

        assert_eq!(corners, vec![2, 3, 4, 7]);
    }

    #[test]
    fn test_perimeter() {
        let pg: PowerGrid = EXAMPLE_DATA.into();
        let mut perimeter: Vec<u32> = pg.perimeter().collect();
        perimeter.sort_unstable();

        assert_eq!(perimeter, vec![1, 2, 3, 4, 5, 7, 8, 9]);
    }

    #[test]
    fn test_neighbours() {
        let pg: PowerGrid = EXAMPLE_DATA.into();

        // the centre
        let mut neighbours_of_6: Vec<u32> = pg.neighbours(6).collect();
        neighbours_of_6.sort_unstable();
        assert_eq!(neighbours_of_6, vec![1, 5, 8, 9]);

        // a corner
        let mut neighbours_of_4: Vec<u32> = pg.neighbours(4).collect();
        neighbours_of_4.sort_unstable();
        assert_eq!(neighbours_of_4, vec![1, 9]);

        // an edge
        let mut neighbours_of_5: Vec<u32> = pg.neighbours(5).collect();
        neighbours_of_5.sort_unstable();
        assert_eq!(neighbours_of_5, vec![2, 6, 7]);
    }

    #[test]
    fn test_find_centre() {
        let pg: PowerGrid = EXAMPLE_DATA.into();
        let centre: u32 = pg.find_centre().unwrap();
        assert_eq!(centre, 6);
    }


}

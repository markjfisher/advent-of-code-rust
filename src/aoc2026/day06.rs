use itertools::Itertools;

use crate::util::{hash::{FastMap, FastMapBuilder, FastSet}};

pub fn parse(input: &str) -> PowerGrid {
    input.into()
}

pub fn part1(grid: &PowerGrid) -> u32 {
    grid.find_centre().unwrap()
}

pub fn part2(_input: &PowerGrid) -> u32 {
    456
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
        // frontier value, which will be the centre.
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

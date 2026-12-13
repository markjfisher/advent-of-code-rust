use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::util::{
    grid::Grid,
    hash::FastMap,
    point::{Point, DOWN, LEFT, RIGHT, UP},
};

pub fn parse(input: &str) -> RoomSystem {
    let mut rooms = FastMap::default();
    for chunk in input.split("Room \"").skip(1) {
        let (label, patterns) = chunk.split_once("\":").expect("Room header");
        assert_eq!(label.len(), 1, "Room names must be one byte");
        let lines: Vec<_> = patterns.split_whitespace().collect();
        let size = lines[0].len();
        assert!(size % 2 == 1, "Rooms need a centre door");
        assert_eq!(lines.len(), size * 2, "Expected two square patterns");
        assert!(lines.iter().all(|line| line.len() == size));
        let room = Room {
            recursive: Grid::parse(&lines[..size].join("\n")),
            mundane: Grid::parse(&lines[size..].join("\n")),
        };
        assert!(
            rooms.insert(label.as_bytes()[0], room).is_none(),
            "Duplicate room"
        );
    }
    assert!(!rooms.is_empty(), "No rooms found");
    let size = rooms.values().next().unwrap().recursive.width;
    for room in rooms.values() {
        assert_eq!(room.recursive.width, size, "Room sizes must match");
        assert!(room
            .mundane
            .bytes
            .iter()
            .all(|tile| matches!(tile, b'.' | b'#')));
        assert!(
            room.recursive
                .bytes
                .iter()
                .all(|label| rooms.contains_key(label)),
            "Unknown child room"
        );
    }
    RoomSystem { rooms }
}

pub fn part1(input: &RoomSystem) -> u64 {
    input
        .shortest_path(b'T', 8)
        .expect("Room T has no left-to-right path")
}

// Day 12 has no second part; retain the runner's required entry point.
pub fn part2(_input: &RoomSystem) -> u64 {
    0
}

pub struct RoomSystem {
    rooms: FastMap<u8, Room>,
}

struct Room {
    recursive: Grid<u8>,
    mundane: Grid<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Door {
    Left,
    Right,
    Up,
    Down,
}

impl Door {
    const ALL: [Self; 4] = [Self::Left, Self::Right, Self::Up, Self::Down];

    fn direction(self) -> Point {
        match self {
            Self::Left => LEFT,
            Self::Right => RIGHT,
            Self::Up => UP,
            Self::Down => DOWN,
        }
    }

    fn opposite(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
            Self::Up => Self::Down,
            Self::Down => Self::Up,
        }
    }

    fn position(self, size: i32) -> Point {
        let middle = size / 2;
        match self {
            Self::Left => Point::new(0, middle),
            Self::Right => Point::new(size - 1, middle),
            Self::Up => Point::new(middle, 0),
            Self::Down => Point::new(middle, size - 1),
        }
    }
}

/// Cost from an entrance cell to one cell OUTSIDE an exit; None means unreachable.
/// Keeping the outgoing step makes costs compose across neighbouring rooms.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DoorDistances {
    costs: [[Option<u64>; 4]; 4],
}

impl DoorDistances {
    pub fn get(&self, entrance: Door, exit: Door) -> Option<u64> {
        self.costs[entrance as usize][exit as usize]
    }

    fn empty_cell() -> Self {
        let mut distances = Self {
            costs: [[None; 4]; 4],
        };
        for entrance in Door::ALL {
            for exit in Door::ALL {
                if entrance != exit {
                    distances.costs[entrance as usize][exit as usize] = Some(1);
                }
            }
        }
        distances
    }
}

impl RoomSystem {
    pub fn mundane_distances(&self) -> FastMap<u8, DoorDistances> {
        let steps = FastMap::from_iter([(b'.', DoorDistances::empty_cell())]);
        self.rooms
            .iter()
            .map(|(&label, room)| (label, collapse(&room.mundane, &steps)))
            .collect()
    }

    /// Assumes only centre doors are needed to connect different sides at every level.
    /// This is the puzzle's input-specific optimisation, not a general maze solver.
    pub fn shortest_path(&self, room: u8, expansions: usize) -> Option<u64> {
        let mut steps = self.mundane_distances();
        // The initial recursive pattern is already one layer of child-room labels.
        // Eight further expansions therefore require NINE recursive collapses.
        for _ in 0..=expansions {
            steps = self
                .rooms
                .iter()
                .map(|(&label, room)| (label, collapse(&room.recursive, &steps)))
                .collect();
        }
        // Stop on the final boundary cell rather than stepping outside the whole maze.
        steps
            .get(&room)?
            .get(Door::Left, Door::Right)
            .map(|cost| cost - 1)
    }
}

fn collapse(room: &Grid<u8>, steps: &FastMap<u8, DoorDistances>) -> DoorDistances {
    let mut result = DoorDistances {
        costs: [[None; 4]; 4],
    };
    for entrance in Door::ALL {
        let start = entrance.position(room.width);
        let mut distances = FastMap::default();
        // Dijkstra: collapsed rooms have different traversal costs, so plain BFS won't do.
        // The entrance side is part of the state: arriving from above differs from the left.
        let initial = (start.x, start.y, entrance as usize);
        distances.insert(initial, 0u64);
        let mut pending = BinaryHeap::from([Reverse((0u64, initial))]);
        while let Some(Reverse((cost, state @ (x, y, entering)))) = pending.pop() {
            if distances.get(&state) != Some(&cost) {
                continue;
            }
            let position = Point::new(x, y);
            if !room.contains(position) {
                continue;
            }
            let label = room[position];
            if label == b'#' {
                continue;
            }
            let child = steps.get(&label).expect("Missing child distances");
            for exit in Door::ALL {
                let Some(step_cost) = child.costs[entering][exit as usize] else {
                    continue;
                };
                let next_position = position + exit.direction();
                let next = (next_position.x, next_position.y, exit.opposite() as usize);
                let next_cost = cost.checked_add(step_cost).expect("Distance overflow");
                if distances.get(&next).is_none_or(|&old| next_cost < old) {
                    distances.insert(next, next_cost);
                    pending.push(Reverse((next_cost, next)));
                }
            }
        }
        for exit in Door::ALL {
            let outside = exit.position(room.width) + exit.direction();
            result.costs[entrance as usize][exit as usize] = distances
                .get(&(outside.x, outside.y, exit.opposite() as usize))
                .copied();
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mundane(pattern: &str) -> DoorDistances {
        collapse(
            &Grid::parse(pattern),
            &FastMap::from_iter([(b'.', DoorDistances::empty_cell())]),
        )
    }

    #[test]
    fn mundane_straight_corridor_counts_outgoing_step() {
        let distances = mundane("###\n...\n###");
        assert_eq!(distances.get(Door::Left, Door::Right), Some(3));
        assert_eq!(distances.get(Door::Right, Door::Left), Some(3));
        assert_eq!(distances.get(Door::Up, Door::Right), None);
    }

    #[test]
    fn mundane_turn_and_disconnected_doors() {
        let distances = mundane("#.###\n#..##\n##...\n#####\n#####");
        // Only centre doors count: the opening at x=1 on the top is not a door.
        assert_eq!(distances.get(Door::Up, Door::Right), None);
        let distances = mundane("#.#\n#..\n###");
        assert_eq!(distances.get(Door::Up, Door::Right), Some(3));
        assert_eq!(distances.get(Door::Left, Door::Right), None);
    }

    #[test]
    fn weighted_collapse_chooses_cheaper_detour() {
        let cheap = DoorDistances::empty_cell();
        let expensive = DoorDistances {
            costs: cheap.costs.map(|row| row.map(|cost| cost.map(|_| 100))),
        };
        let steps = FastMap::from_iter([(b'.', cheap), (b'X', expensive)]);
        let distances = collapse(&Grid::parse("...\n.X.\n..."), &steps);
        assert_eq!(distances.get(Door::Left, Door::Right), Some(5));
    }

    #[test]
    fn repeated_collapse_matches_explicit_corridor_lengths() {
        let system = parse("Room \"T\":\nTTT\nTTT\nTTT\n\n###\n...\n###");
        for expansions in 0..=3 {
            assert_eq!(
                system.shortest_path(b'T', expansions),
                Some(3u64.pow(expansions as u32 + 2) - 1)
            );
        }
    }

    #[test]
    fn parse_both_patterns_and_crlf() {
        let system = parse("Room \"T\":\r\nTTT\r\nTTT\r\nTTT\r\n\r\n###\r\n...\r\n###\r\n");
        assert_eq!(system.rooms.len(), 1);
        assert_eq!(system.rooms[&b'T'].recursive.bytes, b"TTTTTTTTT");
        assert_eq!(system.rooms[&b'T'].mundane.bytes, b"###...###");
    }
}

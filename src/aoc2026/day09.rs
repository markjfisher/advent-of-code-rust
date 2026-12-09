use std::collections::VecDeque;

use crate::{aoc2026::day09::{Direction::{East, North, South, West}}, util::{grid::Grid, point::{DOWN, LEFT, Point, RIGHT, UP}}};

pub fn parse(input: &str) -> Board {
    Board::parse(input)
}

pub fn part1(board: &Board) -> usize {
    let mut solver = Solver::new(board.clone());
    solver.solve();

    solver.board().print_time()
}

pub fn part2(board: &Board) -> usize {
    Solver::new(board.clone()).solve_single_loop()
        .expect("No single-loop solution exists")
        .print_time()
}


// ------------------------------------------------------------
// Shape and direction
// ------------------------------------------------------------

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Vertical   = 0, // |
    Horizontal = 1, // -
    NorthEast  = 2, // L
    NorthWest  = 3, // J
    SouthEast  = 4, // F
    SouthWest  = 5, // 7
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    pub const ALL: [Self; 4] = [North, East, South, West];

    pub fn opposite(self) -> Self {
        match self {
            Self::North => South,
            Self::South => North,
            Self::East => West,
            Self::West => East,
        }
    }
}

impl From<Direction> for Point {
    fn from(direction: Direction) -> Self {
        match direction {
            Direction::North => UP,
            Direction::East  => RIGHT,
            Direction::South => DOWN,
            Direction::West  => LEFT,
        }
    }
}

impl Shape {
    /// Base print time in microseconds, before applying the position factor.
    pub const fn base_print_time(self) -> usize {
        match self {
            Self::Vertical   => 2,
            Self::Horizontal => 3,
            Self::SouthEast  => 5,
            Self::SouthWest  => 7,
            Self::NorthEast  => 11,
            Self::NorthWest  => 13,
        }
    }

    pub const ALL: [Self; 6] = [
        Self::Vertical,
        Self::Horizontal,
        Self::NorthEast,
        Self::NorthWest,
        Self::SouthEast,
        Self::SouthWest,
    ];

    /// The two directions this trace connects.
    pub fn connections(self) -> [Direction; 2] {
        match self {
            Self::Vertical   => [North, South],
            Self::Horizontal => [West,  East],
            Self::NorthEast  => [North, East],
            Self::NorthWest  => [North, West],
            Self::SouthEast  => [South, East],
            Self::SouthWest  => [South, West],
        }
    }

    /// Whether this trace connects in the given direction.
    pub fn connects(self, direction: Direction) -> bool {
        self.connections().contains(&direction)
    }

    /// Convert the shape to its puzzle character.
    pub fn as_char(self) -> char {
        match self {
            Self::Vertical   => '|',
            Self::Horizontal => '-',
            Self::NorthEast  => 'L',
            Self::NorthWest  => 'J',
            Self::SouthEast  => 'F',
            Self::SouthWest  => '7',
        }
    }
}

// ------------------------------------------------------------
// ShapeSet: six possible shapes stored in a u8 bitmask
// ------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShapeSet(u8);

impl ShapeSet {
    pub const ALL: Self = Self(0b0011_1111);
    pub const EMPTY: Self = Self(0);

    /// A set containing exactly one shape.
    pub const fn single(shape: Shape) -> Self {
        Self(1 << shape as u8)
    }

    /// Whether this set contains the given shape.
    pub const fn contains(self, shape: Shape) -> bool {
        (1 << shape as u8) & self.0 != 0
    }

    /// Number of remaining possible shapes.
    pub fn len(self) -> u32 {
        self.0.count_ones()
    }

    /// Exactly one possible shape remains.
    pub fn is_solved(self) -> bool {
        self.len() == 1
    }

    /// Retain only shapes present in both sets.
    pub fn intersect(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }

    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub const fn difference(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Iterate over all shapes represented by this bitmask.
    pub fn iter(self) -> impl Iterator<Item = Shape> {
        Shape::ALL
            .into_iter()
            .filter(move |&shape| self.contains(shape))
    }

    /// All shapes that connect in the given direction.
    pub fn connecting(direction: Direction) -> Self {
        Shape::ALL
            .into_iter()
            .filter(|shape| shape.connects(direction))
            .fold(Self::EMPTY, |acc, shape| acc.union(Self::single(shape)))
    }

    /// All shapes that do not connect in the given direction.
    pub fn not_connecting(direction: Direction) -> Self {
        Self::ALL.difference(Self::connecting(direction))
    }

    /// Retain shapes compatible with at least one possibility
    /// in the neighbouring tile.
    ///
    /// `direction` is the direction FROM this tile TO its neighbour.
    ///
    /// Both tiles must agree on whether they connect across
    /// their shared edge, but they need not actually connect.
    pub fn compatible_with(
        self,
        neighbour: ShapeSet,
        direction: Direction,
    ) -> ShapeSet {
        self.iter()
            .filter(|shape| {
                neighbour.iter().any(|other| {
                    shape.connects(direction) == other.connects(direction.opposite())
                })
            })
            .fold(Self::EMPTY, |acc, shape| acc.union(Self::single(shape)))
    }
}

// ------------------------------------------------------------
// Tile: obstruction or trace with possible shapes
// ------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Obstruction,
    Trace(ShapeSet),
}

impl Tile {
    /// Return possible shapes, or None for an obstruction.
    pub fn possibilities(&self) -> Option<ShapeSet> {
        match self {
            Self::Obstruction => None,
            Self::Trace(shapes) => Some(*shapes),
        }
    }

    /// Whether this tile is a trace with exactly one shape.
    pub fn is_solved(&self) -> bool {
        match self {
            Self::Obstruction => false,
            Self::Trace(shapes) => shapes.is_solved(),
        }
    }

    /// Return the resolved shape, if uniquely determined.
    pub fn shape(&self) -> Option<Shape> {
        match self {
            // if it's solved, there's only one, so next is the first and only
            Self::Trace(shapes) if shapes.is_solved() => shapes.iter().next(),
            _ => None,
        }
    }
}

// ------------------------------------------------------------
// Board: grid state and queries
// ------------------------------------------------------------

#[derive(Clone)]
pub struct Board {
    grid: Grid<Tile>,
}

impl Board {
    /// Total microseconds for all uniquely known traces, including undamaged
    /// traces. Obstructions and traces without a unique shape contribute zero.
    pub fn print_time(&self) -> usize {
        self.grid.points()
            .filter_map(|point| {
                self.grid[point].shape().map(|shape| {
                    let position_factor = 1 + point.y as usize + 1000 * point.x as usize;
                    shape.base_print_time() * position_factor
                })
            })
            .sum()
    }

    /// Parse the puzzle input into a board.
    pub fn parse(input: &str) -> Self {
        let characters = Grid::parse(input);
        let bytes = characters.bytes.into_iter().map(|byte| {
            let shape = match byte {
                b'#' => return Tile::Obstruction,
                b'.' => return Tile::Trace(ShapeSet::ALL),
                b'|' => Shape::Vertical,
                b'-' => Shape::Horizontal,
                b'L' => Shape::NorthEast,
                b'J' => Shape::NorthWest,
                b'F' => Shape::SouthEast,
                b'7' => Shape::SouthWest,
                _ => panic!("Invalid board character: {}", byte as char),
            };
            Tile::Trace(ShapeSet::single(shape))
        }).collect();
        let grid = Grid { width: characters.width, height: characters.height, bytes };

        Self { grid }
    }

    /// Get a tile at a position, if within bounds.
    pub fn get(&self, point: Point) -> Option<&Tile> {
        if self.grid.contains(point) { Some(&self.grid[point]) } else { None }
    }

    /// Count all trace tiles with exactly one possible shape.
    /// Includes traces that were already known in the input.
    pub fn solved_count(&self) -> usize {
        todo!()
    }

    /// Count trace tiles that still have multiple possibilities.
    pub fn unsolved_count(&self) -> usize {
        todo!()
    }

}

// ------------------------------------------------------------
// Solver: constraint propagation and work queue
// ------------------------------------------------------------

pub struct Solver {
    board: Board,
    pending: VecDeque<Point>,
}

impl Solver {
    /// Construct the solver and initialise its work queue.
    pub fn new(board: Board) -> Self {
        let mut solver = Self { board, pending: VecDeque::new() };
        solver.initialise();
        solver
    }

    /// Initially queue every trace tile once.
    ///
    /// This is simple and ensures boundaries, obstructions
    /// and existing traces all influence the first pass.
    ///
    /// Subsequent processing only revisits neighbours
    /// whose constraints may have changed.
    fn initialise(&mut self) {
        for point in self.board.grid.points() {
            if matches!(self.board.grid[point], Tile::Trace(_)) {
                self.pending.push_back(point);
            }
            // alternate version using is_some and the possibilities function, but we can use matches! without a function call
            // if self.board.grid[point].possibilities().is_some() {
            //     self.pending.push_back(point);
            // }
        };
    }

    /// Process the queue until no further changes occur.
    pub fn solve(&mut self) {
        assert!(self.propagate_pending(), "Contradictory trace constraints");
    }

    /// Search for the first complete single loop. Failed guesses are ordinary
    /// branches to discard, rather than errors in the original puzzle.
    pub fn solve_single_loop(mut self) -> Option<Board> {
        // Prune this branch before guessing: propagate local constraints, then
        // reject disconnected traces (including a closed loop excluding other tiles).
        if !self.propagate_pending() || !self.can_form_single_loop() {
            return None;
        }

        // MRV (minimum remaining values): guess the unresolved tile with the
        // fewest possible shapes. This reduces branching; it does not rank shapes.
        let choice = self.board.grid.points()
            .filter_map(|point| {
                let shapes = self.board.grid[point].possibilities()?;
                (shapes.len() > 1).then_some((point, shapes))
            })
            .min_by_key(|(_, shapes)| shapes.len());

        let Some((point, shapes)) = choice else {
            // A connected, locally consistent graph of degree-two traces is one loop.
            return Some(self.board);
        };

        for shape in shapes.iter() {
            // Each guess owns a copy, leaving the parent board unchanged.
            // Failed guesses can be discarded without undoing individual changes.
            let mut branch = Self {
                board: self.board.clone(),
                pending: VecDeque::from([point]),
            };
            branch.board.grid[point] = Tile::Trace(ShapeSet::single(shape));
            branch.enqueue_neighbours(point);
            // DFS (depth-first search): fully explore this guess and its further
            // guesses before trying the next shape. Return the first valid solution.
            if let Some(solution) = branch.solve_single_loop() {
                return Some(solution);
            }
            // Backtrack: the recursive call returned None, so try the next shape.
        }
        // Every candidate failed; backtrack to the caller's earlier decision.
        None
    }

    /// A closed smaller loop is disconnected from all other traces in this
    /// possible-edge graph, so this check rejects it as well as separated regions.
    fn can_form_single_loop(&self) -> bool {
        let trace_count = self.board.grid.bytes.iter()
            .filter(|tile| matches!(tile, Tile::Trace(_))).count();
        let Some(start) = self.board.grid.points()
            .find(|&point| matches!(self.board.grid[point], Tile::Trace(_))) else {
            return false;
        };
        let mut visited = self.board.grid.same_size_with(false);
        let mut pending = vec![start];
        visited[start] = true;
        let mut reached = 0;
        while let Some(point) = pending.pop() {
            reached += 1;
            let shapes = self.board.grid[point].possibilities().unwrap();
            for direction in Direction::ALL {
                let neighbour = point + Point::from(direction);
                let Some(Tile::Trace(other)) = self.board.get(neighbour) else { continue };
                if !visited[neighbour]
                    && !shapes.intersect(ShapeSet::connecting(direction)).is_empty()
                    && !other.intersect(ShapeSet::connecting(direction.opposite())).is_empty()
                {
                    visited[neighbour] = true;
                    pending.push(neighbour);
                }
            }
        }
        reached == trace_count
    }

    /// Return false on a contradiction so search can try another branch.
    fn propagate_pending(&mut self) -> bool {
        while let Some(point) = self.pending.pop_front() {
            match self.propagate(point) {
                Some(true) => self.enqueue_neighbours(point),
                Some(false) => {},
                None => return false,
            }
        }
        true
    }

    /// Re-evaluate a tile's possible shapes.
    ///
    /// Returns Some(true) if reduced, Some(false) if unchanged, and None if
    /// the surrounding constraints eliminate every possible shape.
    fn propagate(&mut self, point: Point) -> Option<bool> {
        // must be a non-blocking tile, as it was insert into the pending list
        let current = self.board.get(point).unwrap().possibilities().unwrap();

        // what's all the new shapes after looking at neighbours
        let updated = current.intersect(self.allowed_shapes(point));

        if updated.is_empty() {
            return None;
        }

        if updated == current {
            return Some(false);
        }

        self.board.grid[point] = Tile::Trace(updated);
        Some(true)
    }

    /// Determine the set of shapes compatible with
    /// the current constraints of neighbouring tiles.
    ///
    /// Out-of-bounds positions and obstructions prohibit
    /// connections across their shared edges.
    fn allowed_shapes(&self, point: Point) -> ShapeSet {
        // we can check all 4 directions from this point, and validate that location to this location is compatible
        // and remove any that aren't.
        // e.g. if this point currently has all 6 possiblities, but the tile to the East has a connection (like J or -)
        // then we must have connections to the East, so we can remove any shapes from the current set that don't connect to East.
        // Similarly for edges on the top, they can't connect North.
        let mut allowed = ShapeSet::ALL;

        for direction in Direction::ALL {
            let neighbour_position = point + Point::from(direction);
            match self.board.get(neighbour_position) {
                Some(Tile::Trace(neighbour_shapes)) => {
                    allowed = allowed.compatible_with(*neighbour_shapes, direction);
                }
                Some(Tile::Obstruction) | None => {
                    allowed = allowed.intersect(ShapeSet::not_connecting(direction));
                }
            }
        }

        allowed
    }

    /// Add adjacent tiles to the queue after a change.
    fn enqueue_neighbours(&mut self, point: Point) {
        for direction in Direction::ALL {
            let neighbour = point + Point::from(direction);

            if matches!(self.board.get(neighbour), Some(Tile::Trace(_))) {
                self.pending.push_back(neighbour);
            }
        }
    }

    /// Borrow the current board.
    pub fn board(&self) -> &Board {
        &self.board
    }

    /// Consume the solver and return its board.
    pub fn into_board(self) -> Board {
        self.board
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Shape::{Horizontal, NorthEast, NorthWest, SouthEast, SouthWest, Vertical};

    fn shapes(values: &[Shape]) -> ShapeSet {
        values.iter().fold(ShapeSet::EMPTY, |set, &shape| set.union(ShapeSet::single(shape)))
    }

    #[test]
    fn test_single_loop_matches_completed_example() {
        let input = Board::parse("...#..\n......\nF...F.\nL..7..\n......\n...#..");
        let expected = Board::parse("F-7#F7\nL7|FJ|\nFJLJFJ\nL7F7L7\nFJ|L7|\nL-J#LJ");
        let solved = Solver::new(input.clone()).solve_single_loop().unwrap();
        assert_eq!(solved.grid.bytes, expected.grid.bytes);
        assert_eq!(solved.print_time(), 662_985);
        // Searches work on copies, so part 1 still sees only local deductions.
        assert_eq!(part1(&input), 290_521);
    }

    #[test]
    fn test_single_loop_accepts_existing_loop() {
        let input = Board::parse("F-7\n|#|\nL-J");
        let solved = Solver::new(input.clone()).solve_single_loop().unwrap();
        assert_eq!(solved.grid.bytes, input.grid.bytes);
        assert_eq!(solved.print_time(), 50_104);
    }

    #[test]
    fn test_single_loop_rejects_separate_loops() {
        let input = Board::parse("F7F7\nLJLJ");
        let mut solver = Solver::new(input);
        solver.solve(); // Locally valid, but globally two separate loops.
        assert!(!solver.can_form_single_loop());
        assert!(solver.solve_single_loop().is_none());
    }

    #[test]
    fn test_single_loop_rejects_closed_loop_beside_unresolved_region() {
        let mut solver = Solver::new(Board::parse("F7....\nLJ....\n##....\n##...."));
        assert!(solver.propagate_pending());
        assert!(solver.board.grid.bytes.iter().any(|tile|
            tile.possibilities().is_some_and(|shapes| shapes.len() > 1)));
        assert!(!solver.can_form_single_loop());
        assert!(solver.solve_single_loop().is_none());
    }

    #[test]
    fn test_single_loop_rejects_contradiction_and_empty_board() {
        assert!(Solver::new(Board::parse("|")).solve_single_loop().is_none());
        assert!(Solver::new(Board::parse("##\n##")).solve_single_loop().is_none());
    }

    #[test]
    fn test_board_parse_all_tile_types() {
        let board = Board::parse("|-LJ\nF7.#");
        assert_eq!((board.grid.width, board.grid.height), (4, 2));
        assert_eq!(board.grid.bytes, vec![
            Tile::Trace(ShapeSet::single(Vertical)),
            Tile::Trace(ShapeSet::single(Horizontal)),
            Tile::Trace(ShapeSet::single(NorthEast)),
            Tile::Trace(ShapeSet::single(NorthWest)),
            Tile::Trace(ShapeSet::single(SouthEast)),
            Tile::Trace(ShapeSet::single(SouthWest)),
            Tile::Trace(ShapeSet::ALL),
            Tile::Obstruction,
        ]);
    }

    #[test]
    fn test_board_parse_damaged_tiles_with_crlf() {
        let board = Board::parse(".#.\r\n.F.\r\n");
        let expected = vec![Point::new(0, 0), Point::new(2, 0), Point::new(0, 1), Point::new(2, 1)];
        assert_eq!((board.grid.width, board.grid.height), (3, 2));
        for &point in &expected {
            assert_eq!(board.grid[point], Tile::Trace(ShapeSet::ALL));
        }
    }

    #[test]
    fn test_board_parse_without_damage() {
        let board = Board::parse("F-7\n|#|\nL-J");
        assert!(board.grid.bytes.iter().all(|tile|
            matches!(tile, Tile::Obstruction) || tile.is_solved()));
        assert_eq!((board.grid.width, board.grid.height), (3, 3));
    }

    #[test]
    #[should_panic(expected = "Invalid board character: X")]
    fn test_board_parse_rejects_unknown_character() {
        Board::parse("X");
    }

    #[test]
    fn test_shape_base_print_times() {
        for (shape, time) in [
            (Vertical, 2), (Horizontal, 3), (SouthEast, 5),
            (SouthWest, 7), (NorthEast, 11), (NorthWest, 13),
        ] {
            assert_eq!(shape.base_print_time(), time);
        }
    }

    #[test]
    fn test_print_time_partially_solved_example() {
        let board = Board::parse("F-7#F7\nL.....\nF..JF.\nL..7..\nF.....\nL-J#LJ");
        assert_eq!(board.print_time(), 290_521);
    }

    #[test]
    fn test_print_time_tiny_board_example() {
        let board = Board::parse("F-7\n|#|\nL-J");
        assert_eq!(board.print_time(), 50_104);
    }

    #[test]
    fn test_print_time_position_factors() {
        assert_eq!(Board::parse("J").print_time(), 13); // Top-left factor is 1.
        let mut board = Board {
            grid: Grid::new(3, 26, Tile::Obstruction),
        };
        board.grid[Point::new(2, 25)] = Tile::Trace(ShapeSet::single(NorthWest));
        // 1 + 25 + 1000*2 = 2026; J costs 13*2026 = 26338.
        assert_eq!(board.print_time(), 26_338);
    }

    #[test]
    fn test_print_time_counts_known_and_repaired_traces_only() {
        let mut board = Board::parse("F..#");
        assert_eq!(board.print_time(), 5);
        // Resolve an originally damaged tile; leave the other ambiguous.
        board.grid[Point::new(1, 0)] = Tile::Trace(ShapeSet::single(Horizontal));
        board.grid[Point::new(2, 0)] = Tile::Trace(shapes(&[Vertical, Horizontal]));
        assert_eq!(board.print_time(), 5 + 3 * 1001);
        // An empty possibility set also has no uniquely known shape to print.
        board.grid[Point::new(2, 0)] = Tile::Trace(ShapeSet::EMPTY);
        assert_eq!(board.print_time(), 5 + 3 * 1001);
        assert_eq!(Board::parse(".#.").print_time(), 0);
    }

    #[test]
    fn test_tile_obstruction() {
        let tile = Tile::Obstruction;
        assert_eq!(tile.possibilities(), None);
        assert!(!tile.is_solved());
        assert_eq!(tile.shape(), None);
    }

    #[test]
    fn test_tile_empty_trace() {
        let tile = Tile::Trace(ShapeSet::EMPTY);
        // An empty trace is a contradiction, distinct from an obstruction.
        assert_eq!(tile.possibilities(), Some(ShapeSet::EMPTY));
        assert!(!tile.is_solved());
        assert_eq!(tile.shape(), None);
    }

    #[test]
    fn test_tile_ambiguous_trace() {
        for possibilities in [ShapeSet::ALL, shapes(&[NorthEast, SouthWest])] {
            let tile = Tile::Trace(possibilities);
            assert_eq!(tile.possibilities(), Some(possibilities));
            assert!(!tile.is_solved());
            // Taking the first shape would be wrong while alternatives remain.
            assert_eq!(tile.shape(), None);
        }
    }

    #[test]
    fn test_tile_solved_trace() {
        for shape in Shape::ALL {
            let possibilities = ShapeSet::single(shape);
            let tile = Tile::Trace(possibilities);
            assert_eq!(tile.possibilities(), Some(possibilities));
            assert!(tile.is_solved());
            assert_eq!(tile.shape(), Some(shape));
        }
    }

    #[test]
    fn test_directions() {
        assert_eq!(Direction::ALL, [North, East, South, West]);
        for (direction, opposite, offset) in [
            (North, South, Point::new(0, -1)),
            (East, West, Point::new(1, 0)),
            (South, North, Point::new(0, 1)),
            (West, East, Point::new(-1, 0)),
        ] {
            assert_eq!(direction.opposite(), opposite);
            assert_eq!(direction.opposite().opposite(), direction);
            assert_eq!(Point::from(direction), offset);
        }
    }

    #[test]
    fn test_shapes() {
        assert_eq!(Shape::ALL, [Vertical, Horizontal, NorthEast, NorthWest, SouthEast, SouthWest]);
        for (shape, character, connections) in [
            (Vertical, '|', [North, South]),
            (Horizontal, '-', [West, East]),
            (NorthEast, 'L', [North, East]),
            (NorthWest, 'J', [North, West]),
            (SouthEast, 'F', [South, East]),
            (SouthWest, '7', [South, West]),
        ] {
            assert_eq!(shape.as_char(), character);
            assert_eq!(shape.connections(), connections);
            for direction in Direction::ALL {
                assert_eq!(shape.connects(direction), connections.contains(&direction));
            }
        }
    }

    #[test]
    fn test_shape_set_empty_all_and_single() {
        assert!(ShapeSet::EMPTY.is_empty());
        assert!(!ShapeSet::EMPTY.is_solved());
        assert_eq!(ShapeSet::EMPTY.len(), 0);
        assert_eq!(ShapeSet::EMPTY.iter().count(), 0);
        assert!(!ShapeSet::ALL.is_empty());
        assert!(!ShapeSet::ALL.is_solved());
        assert_eq!(ShapeSet::ALL.len(), 6);
        assert_eq!(ShapeSet::ALL.iter().collect::<Vec<_>>(), Shape::ALL);

        for shape in Shape::ALL {
            let single = ShapeSet::single(shape);
            assert!(single.is_solved());
            assert!(!single.is_empty());
            assert_eq!(single.len(), 1);
            assert_eq!(single.iter().collect::<Vec<_>>(), vec![shape]);
            for other in Shape::ALL {
                assert_eq!(single.contains(other), shape == other);
                assert!(ShapeSet::ALL.contains(other));
                assert!(!ShapeSet::EMPTY.contains(other));
            }
        }
    }

    #[test]
    fn test_shape_set_operations() {
        let a = shapes(&[Vertical, NorthEast, SouthWest]);
        let b = shapes(&[Horizontal, NorthEast]);
        assert_eq!(a.len(), 3);
        assert!(!a.is_solved());
        assert_eq!(a.intersect(b), ShapeSet::single(NorthEast));
        assert_eq!(a.union(b), shapes(&[Vertical, Horizontal, NorthEast, SouthWest]));
        assert_eq!(a.difference(b), shapes(&[Vertical, SouthWest]));
        assert_eq!(b.difference(a), ShapeSet::single(Horizontal));
        assert_eq!(a.intersect(ShapeSet::EMPTY), ShapeSet::EMPTY);
        assert_eq!(a.intersect(ShapeSet::ALL), a);
        assert_eq!(a.union(ShapeSet::EMPTY), a);
        assert_eq!(a.union(a), a);
        assert_eq!(a.difference(a), ShapeSet::EMPTY);
        assert_eq!(a.difference(ShapeSet::EMPTY), a);
        assert_eq!(a.iter().collect::<Vec<_>>(), vec![Vertical, NorthEast, SouthWest]);
    }

    #[test]
    fn test_connecting_and_not_connecting() {
        for (direction, connecting, not_connecting) in [
            (North, [Vertical, NorthEast, NorthWest], [Horizontal, SouthEast, SouthWest]),
            (East, [Horizontal, NorthEast, SouthEast], [Vertical, NorthWest, SouthWest]),
            (South, [Vertical, SouthEast, SouthWest], [Horizontal, NorthEast, NorthWest]),
            (West, [Horizontal, NorthWest, SouthWest], [Vertical, NorthEast, SouthEast]),
        ] {
            assert_eq!(ShapeSet::connecting(direction), shapes(&connecting));
            assert_eq!(ShapeSet::not_connecting(direction), shapes(&not_connecting));
        }
    }

    #[test]
    fn test_compatible_with_shared_edge() {
        // A neighbour to the east with shape J connects west, requiring us to connect east.
        assert_eq!(ShapeSet::ALL.compatible_with(ShapeSet::single(NorthWest), East),
            shapes(&[Horizontal, NorthEast, SouthEast]));

        // L does not connect west: both sides must leave the shared edge closed.
        assert_eq!(ShapeSet::ALL.compatible_with(ShapeSet::single(NorthEast), East),
            shapes(&[Vertical, NorthWest, SouthWest]));

        // Compatibility only removes possibilities; it must never introduce new ones.
        assert_eq!(shapes(&[Vertical, Horizontal]).compatible_with(ShapeSet::single(NorthWest), East),
            ShapeSet::single(Horizontal));
    }

    #[test]
    fn test_compatible_with_each_direction() {
        for (direction, neighbour, expected) in [
            (North, SouthEast, [Vertical, NorthEast, NorthWest]),
            (East, NorthWest, [Horizontal, NorthEast, SouthEast]),
            (South, NorthEast, [Vertical, SouthEast, SouthWest]),
            (West, SouthEast, [Horizontal, NorthWest, SouthWest]),
        ] {
            assert_eq!(ShapeSet::ALL.compatible_with(ShapeSet::single(neighbour), direction),
                shapes(&expected));
        }
    }

    #[test]
    fn test_compatible_with_alternatives_and_empty_sets() {
        for direction in Direction::ALL {
            // Between them, these alternatives support either state of any edge.
            let alternatives = shapes(&[Vertical, Horizontal]);
            let candidates = shapes(&[NorthEast, SouthWest]);
            assert_eq!(candidates.compatible_with(alternatives, direction), candidates);
            assert_eq!(candidates.compatible_with(ShapeSet::ALL, direction), candidates);
            assert_eq!(candidates.compatible_with(ShapeSet::EMPTY, direction), ShapeSet::EMPTY);
            assert_eq!(ShapeSet::EMPTY.compatible_with(ShapeSet::ALL, direction), ShapeSet::EMPTY);
        }
    }
}

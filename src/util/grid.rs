//! Fast 2 dimensional Grid backed by a single `vec`. This module is designed to work with [`Point`].
//!
//! The traits [`Index`] and [`IndexMut`] are implemented for [`Point`] to allow usage like:
//!
//! ```
//!   # use aoc::util::grid::Grid;
//!   # use aoc::util::point::Point;
//!
//!   let mut grid = Grid::parse("1");
//!   let point = Point::new(0, 0);
//!
//!   let foo = grid[point];
//!   assert_eq!(foo, b'1');
//!
//!   grid[point] = foo + 1;
//!   assert_eq!(grid[point], b'2');
//! ```
//!
//! A convenience [`parse`] method creates a `Grid` directly from a 2 dimenionsal set of
//! ASCII characters, a common occurence in Advent of Code inputs. The [`same_size_with`] function
//! creates a grid of the same size, that can be used for in BFS algorithms for tracking visited
//! location or for tracking cost in Djikstra.
//!
//! [`Point`]: crate::util::point
//! [`parse`]: Grid::parse
//! [`same_size_with`]: Grid::same_size_with
use crate::util::hash::*;
use crate::util::point::*;
use std::ops::{Index, IndexMut};

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Grid<T> {
    pub width: i32,
    pub height: i32,
    pub bytes: Vec<T>,
}

impl Grid<u8> {
    #[inline]
    pub fn parse(input: &str) -> Self {
        let raw: Vec<_> = input.lines().map(str::as_bytes).collect();
        let width = raw[0].len() as i32;
        let height = raw.len() as i32;
        let mut bytes = Vec::with_capacity((width * height) as usize);
        raw.iter().for_each(|slice| bytes.extend_from_slice(slice));
        Grid {
            width,
            height,
            bytes,
        }
    }

    pub fn to_grid_string(&self) -> String {
        self.to_grid_string_with_map(None)
    }

    pub fn to_grid_string_with_map(&self, char_map: Option<&FastMap<u8, &str>>) -> String {
        let mut result = String::with_capacity((self.width * (self.height + 1)) as usize);
        for y in 0..self.height {
            if y > 0 {
                result.push('\n');
            }
            for x in 0..self.width {
                let b = self.bytes[(y * self.width + x) as usize];
                match char_map.and_then(|m| m.get(&b)) {
                    Some(s) => result.push_str(s),
                    None => result.push(b as char),
                }
            }
        }
        result
    }
}

impl<T: Copy + PartialEq> Grid<T> {
    /// Lazily yields matching points from left to right, then top to bottom.
    ///
    /// ```
    /// use aoc::util::{grid::Grid, point::Point};
    ///
    /// let grid = Grid::parse(".#.\n#.#");
    /// let points: Vec<_> = grid.find_all(b'#').collect();
    /// assert_eq!(points, vec![Point::new(1, 0), Point::new(0, 1), Point::new(2, 1)]);
    /// assert_eq!(grid.find_all(b'#').next(), grid.find(b'#'));
    /// ```
    #[inline]
    pub fn find_all(&self, needle: T) -> impl Iterator<Item = Point> + '_ {
        self.bytes
            .iter()
            .enumerate()
            .filter_map(move |(index, &value)| {
                (value == needle)
                    .then(|| Point::new((index as i32) % self.width, (index as i32) / self.width))
            })
    }

    #[inline]
    pub fn find(&self, needle: T) -> Option<Point> {
        let to_point = |index| {
            let x = (index as i32) % self.width;
            let y = (index as i32) / self.width;
            Point::new(x, y)
        };
        self.bytes.iter().position(|&h| h == needle).map(to_point)
    }
}

impl<T: Copy> Grid<T> {
    pub fn new(width: i32, height: i32, value: T) -> Grid<T> {
        Grid {
            width,
            height,
            bytes: vec![value; (width * height) as usize],
        }
    }
}

impl<T> Grid<T> {
    #[inline]
    pub fn same_size_with<U: Copy>(&self, value: U) -> Grid<U> {
        Grid {
            width: self.width,
            height: self.height,
            bytes: vec![value; (self.width * self.height) as usize],
        }
    }

    #[inline]
    pub fn contains(&self, point: Point) -> bool {
        point.x >= 0 && point.x < self.width && point.y >= 0 && point.y < self.height
    }

    pub fn points(&self) -> impl Iterator<Item = Point> + '_ {
        (0..self.height).flat_map(move |y| (0..self.width).map(move |x| Point::new(x, y)))
    }
}

impl<T> Index<Point> for Grid<T> {
    type Output = T;

    #[inline]
    fn index(&self, index: Point) -> &Self::Output {
        &self.bytes[(self.width * index.y + index.x) as usize]
    }
}

impl<T> IndexMut<Point> for Grid<T> {
    #[inline]
    fn index_mut(&mut self, index: Point) -> &mut Self::Output {
        &mut self.bytes[(self.width * index.y + index.x) as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn parse_rectangular_grid() {
        let grid = Grid::parse("abc\r\ndef\r\n");
        assert_eq!((grid.width, grid.height), (3, 2));
        assert_eq!(grid.bytes, b"abcdef");
        assert_eq!(grid.to_grid_string(), "abc\ndef");
    }

    #[test]
    fn new_fills_every_cell() {
        let grid = Grid::new(3, 2, 42);
        assert_eq!((grid.width, grid.height), (3, 2));
        assert_eq!(grid.bytes, vec![42; 6]);
    }

    #[test]
    fn same_size_with_can_change_element_type() {
        let grid = Grid::parse("abc\ndef");
        let mut visited = grid.same_size_with(false);
        assert_eq!((visited.width, visited.height), (3, 2));
        assert_eq!(visited.bytes, vec![false; 6]);
        visited[Point::new(2, 1)] = true;
        assert_eq!(grid.to_grid_string(), "abc\ndef");
    }

    #[test]
    fn indexing_reads_and_updates_points() {
        let mut grid = Grid::parse("abc\ndef");
        assert_eq!(grid[Point::new(2, 0)], b'c');
        assert_eq!(grid[Point::new(0, 1)], b'd');
        grid[Point::new(2, 1)] = b'!';
        assert_eq!(grid[Point::new(2, 1)], b'!');
        assert_eq!(grid.to_grid_string(), "abc\nde!");
    }

    #[test]
    fn contains_checks_all_boundaries() {
        let grid = Grid::new(3, 2, 0);
        for point in [
            Point::new(0, 0),
            Point::new(2, 0),
            Point::new(0, 1),
            Point::new(2, 1),
        ] {
            assert!(grid.contains(point));
        }
        for point in [
            Point::new(-1, 0),
            Point::new(0, -1),
            Point::new(3, 0),
            Point::new(0, 2),
        ] {
            assert!(!grid.contains(point));
        }
    }

    #[test]
    fn points_are_in_row_major_order() {
        let grid = Grid::new(3, 2, 0);
        assert_eq!(
            grid.points().collect::<Vec<_>>(),
            vec![
                Point::new(0, 0),
                Point::new(1, 0),
                Point::new(2, 0),
                Point::new(0, 1),
                Point::new(1, 1),
                Point::new(2, 1),
            ]
        );
    }

    #[test]
    fn string_mapping_preserves_unmapped_cells() {
        let grid = Grid::parse("#.\n.#");
        let mut map = FastMap::default();
        map.insert(b'#', "wall");
        assert_eq!(grid.to_grid_string_with_map(Some(&map)), "wall.\n.wall");
        assert_eq!(grid.to_grid_string_with_map(None), "#.\n.#");
    }

    #[test]
    fn find_returns_first_match_or_none() {
        let grid = Grid::parse(".##\n#.!");
        assert_eq!(grid.find(b'#'), Some(Point::new(1, 0)));
        assert_eq!(grid.find(b'!'), Some(Point::new(2, 1)));
        assert_eq!(grid.find(b'?'), None);
    }

    #[test]
    fn find_all_collects_matches_in_row_major_order() {
        let grid = Grid::parse(".##\n#.#");
        assert_eq!(
            grid.find_all(b'#').collect::<Vec<_>>(),
            vec![
                Point::new(1, 0),
                Point::new(2, 0),
                Point::new(0, 1),
                Point::new(2, 1),
            ]
        );
        assert_eq!(grid.find_all(b'?').next(), None);
        assert_eq!(grid.find_all(b'#').next(), grid.find(b'#'));
    }

    #[test]
    fn find_all_supports_next_and_iterator_adapters() {
        let grid = Grid::parse("#..\n.##");
        let mut matches = grid.find_all(b'#');
        assert_eq!(matches.next(), Some(Point::new(0, 0)));
        assert_eq!(matches.next(), Some(Point::new(1, 1)));
        assert_eq!(matches.next(), Some(Point::new(2, 1)));
        assert_eq!(matches.next(), None);
        assert_eq!(matches.next(), None);
        assert_eq!(grid.find_all(b'#').filter(|p| p.y == 1).count(), 2);
        assert_eq!(
            grid.find_all(b'#').take(1).collect::<Vec<_>>(),
            vec![Point::new(0, 0)]
        );
    }

    #[test]
    fn find_all_handles_generic_values_and_all_matching_cells() {
        let grid = Grid::new(2, 3, 42u32);
        assert_eq!(
            grid.find_all(42).collect::<Vec<_>>(),
            grid.points().collect::<Vec<_>>()
        );
        assert_eq!(grid.find_all(0).count(), 0);
    }

    #[test]
    fn empty_grids_have_no_points_or_matches() {
        for (width, height) in [(0, 0), (0, 2), (3, 0)] {
            let grid = Grid::new(width, height, b'#');
            assert!(!grid.contains(Point::new(0, 0)));
            assert_eq!(grid.points().next(), None);
            assert_eq!(grid.find(b'#'), None);
            assert_eq!(grid.find_all(b'#').next(), None);
        }
    }

    #[test]
    fn find_all_only_compares_as_iterator_advances() {
        #[derive(Clone, Copy)]
        struct Counted<'a> {
            value: u8,
            comparisons: &'a Cell<usize>,
        }

        impl PartialEq for Counted<'_> {
            fn eq(&self, other: &Self) -> bool {
                self.comparisons.set(self.comparisons.get() + 1);
                self.value == other.value
            }
        }

        let comparisons = Cell::new(0);
        let needle = Counted {
            value: 1,
            comparisons: &comparisons,
        };
        let grid = Grid {
            width: 3,
            height: 1,
            bytes: vec![
                Counted {
                    value: 0,
                    comparisons: &comparisons,
                },
                needle,
                needle,
            ],
        };
        let mut matches = grid.find_all(needle);
        assert_eq!(comparisons.get(), 0);
        assert_eq!(matches.next(), Some(Point::new(1, 0)));
        assert_eq!(comparisons.get(), 2);
        assert_eq!(matches.next(), Some(Point::new(2, 0)));
        assert_eq!(comparisons.get(), 3);
        assert_eq!(matches.next(), None);
        assert_eq!(comparisons.get(), 3);
    }
}

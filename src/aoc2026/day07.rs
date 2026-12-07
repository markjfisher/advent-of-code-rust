use crate::aoc2026::day07::Location::{At, Between, Relative};
use crate::util::point::Point;
use crate::util::{hash::{FastMap}};

pub fn parse<'a>(input: &'a str) -> TreasureMap<'a> {
    input.into()
}

pub fn part1(input: &TreasureMap) -> String {
    let shovel = input.solve("SHOVEL");
    format!("{},{}", shovel.x, shovel.y)
}

pub fn part2(input: &TreasureMap) -> String {
    let x_location = input.solve("X");
    format!("{},{}", x_location.x, x_location.y)
}

#[derive(Debug, PartialEq, Eq)]
pub enum Location<'a> {
    At(Point),
    Relative(&'a str, Point),
    Between(&'a str, &'a str),
}

pub struct TreasureMap<'a> {
    locations: FastMap<&'a str, Location<'a>>,
    // cache: FastMap<&'a str, Point>,
}

impl<'a> TreasureMap<'a> {
    pub fn solve(&self, name: &str) -> Point {
        match self.locations.get(name).unwrap_or_else(|| panic!("Location not found: {name}")) {
            At(point) => *point,
            Relative(reference, offset) => self.solve(reference) + *offset,
            Between(a, b) => self.solve(a).midpoint(self.solve(b)),
        }
    }
}

impl<'a> From<&'a str> for TreasureMap<'a> {
    fn from(value: &'a str) -> Self {
        let mut locations: FastMap<&str, Location> = FastMap::default();
        value.lines().for_each(|line| {
            // split the line by white space, and pull out the args
            let mut words = line.split_whitespace();
            let symbol = words.next().unwrap();

            match line {
                s if s.contains("is at") => {
                    let mut location_str_pair = words.last().unwrap().split(",");
                    let location_point = Point::new(
                        location_str_pair.next().unwrap().parse().unwrap(),
                        location_str_pair.next().unwrap().parse().unwrap()
                    );

                    locations.insert(symbol, At(location_point));
                },

                s if s.contains("from") => {
                    let relative_string = words.nth(1).unwrap();
                    let (x, y) = relative_string.split_once(',').unwrap();
                    let relative_point = Point::new(x.parse().unwrap(), y.parse().unwrap());
                    let from_location_name = words.last().unwrap();
                    locations.insert(symbol, Relative(from_location_name, relative_point));
                },

                s if s.contains("is between") => {
                    let between_a = words.nth(2).unwrap();
                    let between_b = words.nth(1).unwrap();
                    locations.insert(symbol, Between(between_a, between_b));
                }

                _ => unreachable!()
            }
        });

        Self { locations }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_absolute_locations() {
        for (line, name, point) in [
            ("A is at 10606,13707", "A", Point::new(10606, 13707)),
            ("E is at 10379,13888", "E", Point::new(10379, 13888)),
            ("F is at 9960,13817", "F", Point::new(9960, 13817)),
        ] {
            let map = TreasureMap::from(line);
            assert_eq!(map.locations, FastMap::from_iter([(name, At(point))]));
        }
    }

    #[test]
    fn test_from_relative_locations() {
        for (line, name, reference, offset) in [
            ("B is +17,-161 from A", "B", "A", Point::new(17, -161)),
            ("C is -91,+60 from D", "C", "D", Point::new(-91, 60)),
            ("G is +0,-0 from H", "G", "H", Point::new(0, 0)),
        ] {
            let map = TreasureMap::from(line);
            assert_eq!(map.locations, FastMap::from_iter([(name, Relative(reference, offset))]));
        }
    }

    #[test]
    fn test_from_between_locations() {
        for (line, name, a, b) in [
            ("SHOVEL is between F and C", "SHOVEL", "F", "C"),
            ("D is between E and B", "D", "E", "B"),
        ] {
            let map = TreasureMap::from(line);
            assert_eq!(map.locations, FastMap::from_iter([(name, Between(a, b))]));
        }
    }

    #[test]
    fn test_from_multiple_lines() {
        let map = TreasureMap::from("A is at 10606,13707\nB is +17,-161 from A\nC is -91,+60 from D\nE is at 10379,13888\nG is +0,-0 from H\nSHOVEL is between F and C\nF is at 9960,13817\nD is between E and B");
        assert_eq!(map.locations, FastMap::from_iter([
            ("A", At(Point::new(10606, 13707))),
            ("B", Relative("A", Point::new(17, -161))),
            ("C", Relative("D", Point::new(-91, 60))),
            ("E", At(Point::new(10379, 13888))),
            ("G", Relative("H", Point::new(0, 0))),
            ("SHOVEL", Between("F", "C")),
            ("F", At(Point::new(9960, 13817))),
            ("D", Between("E", "B")),
        ]));
    }
}
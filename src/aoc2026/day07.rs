use crate::aoc2026::day07::Location::{At, Between, Relative};
use crate::util::point::Point;
use crate::util::{hash::{FastMap}};

pub fn parse<'a>(input: &'a str) -> TreasureMap<'a> {
    input.into()
}

pub fn part1(input: &TreasureMap) -> String {
    let shovel = input.solve_p1("SHOVEL");
    format!("{},{}", shovel.x, shovel.y)
}

pub fn part2(input: &TreasureMap) -> String {
    let x_location = input.solve_p2("X");
    format!("{},{}", x_location.x, x_location.y)
}

#[derive(Debug, PartialEq, Eq)]
pub enum Location<'a> {
    At(Point),
    Relative(&'a str, Point),
    Between(&'a str, &'a str),
}

pub struct TreasureMap<'a> {
    locations: FastMap<&'a str, Vec<Location<'a>>>,
    // cache: FastMap<&'a str, Point>,
}

impl<'a> TreasureMap<'a> {
    pub fn solve_p1(&self, name: &str) -> Point {
        match *self.locations.get(name).unwrap().last().unwrap() {
            At(point) => point,
            Relative(reference, offset) => self.solve_p1(reference) + offset,
            Between(a, b) => self.solve_p1(a).midpoint(self.solve_p1(b)),
        }
    }

    pub fn solve_p2(&self, _name: &str) -> Point { Point::new(0, 0) }
}

impl<'a> From<&'a str> for TreasureMap<'a> {
    fn from(value: &'a str) -> Self {
        let mut locations: FastMap<&str, Vec<Location>> = FastMap::default();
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

                    locations.entry(symbol).or_default().push(At(location_point));
                },

                s if s.contains("from") => {
                    let relative_string = words.nth(1).unwrap();
                    let (x, y) = relative_string.split_once(',').unwrap();
                    let relative_point = Point::new(x.parse().unwrap(), y.parse().unwrap());
                    let from_location_name = words.last().unwrap();
                    locations.entry(symbol).or_default().push(Relative(from_location_name, relative_point));
                },

                s if s.contains("is between") => {
                    let between_a = words.nth(2).unwrap();
                    let between_b = words.nth(1).unwrap();
                    locations.entry(symbol).or_default().push(Between(between_a, between_b));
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
            assert_eq!(map.locations, FastMap::from_iter([(name, vec![At(point)])]));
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
            assert_eq!(map.locations, FastMap::from_iter([(name, vec![Relative(reference, offset)])]));
        }
    }

    #[test]
    fn test_from_between_locations() {
        for (line, name, a, b) in [
            ("SHOVEL is between F and C", "SHOVEL", "F", "C"),
            ("D is between E and B", "D", "E", "B"),
        ] {
            let map = TreasureMap::from(line);
            assert_eq!(map.locations, FastMap::from_iter([(name, vec![Between(a, b)])]));
        }
    }

    #[test]
    fn test_repeated_locations_preserve_order_and_part1_uses_latest() {
        let map = TreasureMap::from("A is at 2,4\nB is at 10,12\nSHOVEL is at 0,0\nSHOVEL is +1,-1 from A\nSHOVEL is between A and B\nA is at 6,8");

        assert_eq!(map.locations["A"], vec![At(Point::new(2, 4)), At(Point::new(6, 8))]);
        assert_eq!(map.locations["SHOVEL"], vec![
            At(Point::new(0, 0)),
            Relative("A", Point::new(1, -1)),
            Between("A", "B"),
        ]);
        assert_eq!(part1(&map), "8,10");
    }

    #[test]
    fn test_part1_uses_latest_relative_location() {
        let map = TreasureMap::from("A is at 2,4\nSHOVEL is at 0,0\nSHOVEL is +1,-1 from A\nA is at 6,8");

        assert_eq!(part1(&map), "7,7");
    }

    #[test]
    fn test_from_multiple_lines() {
        let map = TreasureMap::from("A is at 10606,13707\nB is +17,-161 from A\nC is -91,+60 from D\nE is at 10379,13888\nG is +0,-0 from H\nSHOVEL is between F and C\nF is at 9960,13817\nD is between E and B");
        assert_eq!(map.locations, FastMap::from_iter([
            ("A", vec![At(Point::new(10606, 13707))]),
            ("B", vec![Relative("A", Point::new(17, -161))]),
            ("C", vec![Relative("D", Point::new(-91, 60))]),
            ("E", vec![At(Point::new(10379, 13888))]),
            ("G", vec![Relative("H", Point::new(0, 0))]),
            ("SHOVEL", vec![Between("F", "C")]),
            ("F", vec![At(Point::new(9960, 13817))]),
            ("D", vec![Between("E", "B")]),
        ]));
    }
}

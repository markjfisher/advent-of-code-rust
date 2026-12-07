use crate::aoc2026::day07::Location::{At, Between, Relative};
use crate::util::point::Point;
use crate::util::{frac::Frac, gauss};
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

    pub fn solve_p2(&self, name: &str) -> Point {
        let names = self.variable_names();
        let columns: FastMap<_, _> = names.iter().enumerate()
            .map(|(column, &symbol)| (symbol, column)).collect();
        let target = *columns.get(name)
            .expect("Requested location does not occur in the constraints");

        let equations = self.equations_for_coordinates(&names, &columns);
        let solutions = gauss::solve_many(&equations, names.len(), 2);
        Self::debug_solution_summary(name, &solutions, equations.len(), names.len());
        Point::new(
            Self::resolved_coordinate(name, target, &solutions[0]),
            Self::resolved_coordinate(name, target, &solutions[1]),
        )
    }

    /// Express relationships as exact real-valued constraints, one axis at a time.
    /// Other locations may be fractional; only the requested Point must be integral.
    pub fn solve_p2_z3(&self, name: &str) -> Point {
        use z3::{ast::Real, SatResult, Solver};

        let names = self.variable_names();
        let solve_axis = |coordinate: fn(Point) -> i32| {
            let solver = Solver::new();
            let variables: FastMap<_, _> = names.iter()
                .map(|&symbol| (symbol, Real::new_const(symbol)))
                .collect();
            let target = variables.get(name)
                .expect("Requested location does not occur in the constraints");

            for (&subject, locations) in &self.locations {
                let subject = &variables[subject];
                for location in locations {
                    let constraint = match *location {
                        At(point) => subject.eq(Real::from_rational(i64::from(coordinate(point)), 1)),
                        Relative(reference, offset) => {
                            subject.eq(&variables[reference] + Real::from_rational(i64::from(coordinate(offset)), 1))
                        }
                        // Express the exact midpoint without rounding.
                        Between(a, b) => (subject * Real::from_rational(2, 1)).eq(&variables[a] + &variables[b]),
                    };
                    solver.assert(constraint);
                }
            }

            match solver.check() {
                SatResult::Sat => {},
                SatResult::Unsat => panic!("Inconsistent location constraints"),
                SatResult::Unknown => panic!("Z3 could not solve location constraints"),
            }
            let model = solver.get_model().expect("Expected a satisfying model");
            let value = model.eval(target, true).expect("Expected target coordinate");

            // A model supplies one possible answer. Prove the target is fixed by
            // asking whether any solution can give it a different value.
            solver.assert(target.eq(&value).not());
            match solver.check() {
                SatResult::Unsat => {},
                SatResult::Sat => panic!("Cannot resolve {name}: coordinate is not uniquely determined"),
                SatResult::Unknown => panic!("Z3 could not establish uniqueness for {name}"),
            }

            let (numerator, denominator) = value.as_rational()
                .expect("Coordinate does not fit in an i64 fraction");
            assert_eq!(denominator, 1, "Location {name} has a non-integer coordinate");
            i32::try_from(numerator).expect("Coordinate does not fit in a Point")
        };

        Point::new(solve_axis(|p| p.x), solve_axis(|p| p.y))
    }

    /// Every named location is a variable, including reference-only names.
    fn variable_names(&self) -> Vec<&'a str> {
        let mut names = Vec::new();
        for (&subject, locations) in &self.locations {
            names.push(subject);

            // extract any named location from the rules. At offers nothing, but Relative has 1 var, and Between has 2.
            for location in locations {
                match *location {
                    At(_) => {},
                    Relative(reference, _) => names.push(reference),
                    Between(a, b) => names.extend([a, b]),
                }
            }
        }
        names.sort_unstable();
        names.dedup();
        names
    }

    /// Translate relationships into shared coefficients followed by x and y RHSs.
    fn equations_for_coordinates(
        &self,
        names: &[&str],
        columns: &FastMap<&str, usize>,
    ) -> Vec<Vec<Frac>> {
        let mut equations = Vec::new();
        for &subject in names {
            let Some(locations) = self.locations.get(subject) else { continue };
            for location in locations {
                let mut row = vec![Frac::zero(); names.len() + 2];
                let mut add = |symbol: &str, coefficient| {
                    let column = columns[symbol];
                    row[column] = row[column] + Frac::from_i64(coefficient);
                };
                let rhs = match *location {
                    At(point) => {
                        // e.g. "A is at 100,200" becomes
                        // A = (100, 200), contributing a RHS for each axis
                        add(subject, 1);
                        point
                    }
                    Relative(reference, offset) => {
                        // e.g. "C is -91,+60 from D" becomes
                        // C - D = (-91,60)
                        // i.e. "subject - reference = offset"
                        add(subject, 1);
                        add(reference, -1);
                        offset
                    }
                    Between(a, b) => {
                        // e.g. "A is between B and C" becomes
                        // 2A - B - C = 0, because A is midpoint of B and C.
                        // i.e. "2*subject - a - b = 0" (exact midpoint).
                        add(subject, 2);
                        add(a, -1);
                        add(b, -1);
                        Point::new(0, 0)
                    }
                };
                // Both axes share the coefficients; their values occupy the last two columns.
                row[names.len()] = Frac::from_i64(i64::from(rhs.x));
                row[names.len() + 1] = Frac::from_i64(i64::from(rhs.y));
                equations.push(row);
            }
        }
        equations
    }

    /// Print shared matrix statistics once, rather than once per coordinate.
    fn debug_solution_summary(name: &str, solutions: &[gauss::Solution], equations: usize, variables: usize) {
        if std::env::var_os("AOC_DAY07_DEBUG").is_none() {
            return;
        }
        if solutions.iter().any(|solution| matches!(solution, gauss::Solution::Inconsistent)) {
            eprintln!("day07 {name}: inconsistent coordinates (x={}, y={})",
                matches!(solutions[0], gauss::Solution::Inconsistent),
                matches!(solutions[1], gauss::Solution::Inconsistent));
        } else if let Some(summary) = solutions[0].summary() {
            eprintln!(
                "day07 {name}.(x,y): {equations} equations, {variables} variables, 2 RHSs, rank {}, \
                 {} degrees of freedom per axis, {} fixed, {} varying, {} redundant equations",
                summary.rank, summary.degrees_of_freedom, summary.fixed_count(),
                summary.varying_count(), equations - summary.rank,
            );
        }
    }

    /// Require a unique integer value for the target in one solved RHS.
    fn resolved_coordinate(name: &str, target: usize, solution: &gauss::Solution) -> i32 {
        assert!(!matches!(solution, gauss::Solution::Inconsistent), "Inconsistent location constraints");
        let value = solution.fixed_value(target)
            .unwrap_or_else(|| panic!("Cannot resolve {name}: coordinate is not uniquely determined"));
        assert!(value.is_integer(), "Location {name} has a non-integer coordinate");
        i32::try_from(value.to_i64()).expect("Coordinate does not fit in a Point")
    }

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
    fn test_solve_p2_z3_allows_fractional_intermediate_locations() {
        // M=(1/2, 1/2), and M is also the midpoint of X and A.
        // Thus X=(1,1), even though requiring every location to be integral
        // would incorrectly make the entire system unsatisfiable.
        let map = TreasureMap::from("A is at 0,0\nB is at 1,1\nM is between A and B\nM is between X and A");
        assert_eq!(map.solve_p2_z3("X"), Point::new(1, 1));
        assert_eq!(map.solve_p2_z3("X"), map.solve_p2("X"));
    }

    #[test]
    fn test_solve_p2_z3_matches_gauss() {
        for (input, name, expected) in [
            ("X is between A and B\nM is between A and B\nM is at 12,8", "X", Point::new(12, 8)),
            ("X is +20,-59 from FRG\nQTVQCJ is +20,-59 from FRG\nQTVQCJ is between A and B\nA is at 10,20\nB is at 30,40", "X", Point::new(20, 30)),
            ("M is between A and B\nM is at 2,5\nB is at 10,8", "A", Point::new(-6, 2)),
            ("M is between A and B\nM is at 2,5\nA is at -6,2", "B", Point::new(10, 8)),
            ("X is between A and A\nA is at 3,7\nX is +0,+0 from X", "X", Point::new(3, 7)),
        ] {
            let map = TreasureMap::from(input);
            assert_eq!(map.solve_p2_z3(name), expected);
            assert_eq!(map.solve_p2_z3(name), map.solve_p2(name));
        }
    }

    #[test]
    #[should_panic(expected = "coordinate is not uniquely determined")]
    fn test_solve_p2_z3_rejects_ambiguous_target() {
        TreasureMap::from("X is +1,-1 from A").solve_p2_z3("X");
    }

    #[test]
    #[should_panic(expected = "Inconsistent location constraints")]
    fn test_solve_p2_z3_rejects_contradictions() {
        TreasureMap::from("X is at 1,2\nX is at 1,3").solve_p2_z3("X");
    }

    #[test]
    #[should_panic(expected = "non-integer coordinate")]
    fn test_solve_p2_z3_rejects_fractional_midpoint() {
        TreasureMap::from("X is between A and B\nA is at 0,0\nB is at 1,2").solve_p2_z3("X");
    }

    #[test]
    fn test_solve_p2_combines_constraints_with_unknown_endpoints() {
        // A -------- X = M -------- B
        //             (12, 8)
        //
        // Both names describe the same midpoint. Neither endpoint has a known
        // position, so evaluating each relationship independently cannot find X.
        let map = TreasureMap::from("X is between A and B\nM is between A and B\nM is at 12,8");

        // References A and B still need columns, even without defining lines.
        let names = map.variable_names();
        assert_eq!(names, vec!["A", "B", "M", "X"]);
        let columns: FastMap<_, _> = names.iter().enumerate()
            .map(|(column, &name)| (name, column)).collect();

        // In sorted subject order, the augmented matrix with two RHS columns is:
        //
        //       A   B   M   X | RHS x | RHS y
        //      ---------------+-------+------
        // R1   -1  -1   2   0 |   0   |   0    2M - A - B = 0
        // R2    0   0   1   0 |  12   |   8     M = (12, 8)
        // R3   -1  -1   0   2 |   0   |   0    2X - A - B = 0
        //
        // R3 - R1 eliminates the unknown endpoints: 2X - 2M = 0.
        // Substituting R2 gives X.x = 12 and X.y = 8.
        let equations = map.equations_for_coordinates(&names, &columns);
        let expected_rows = [
            [-1, -1, 2, 0, 0, 0],
            [0, 0, 1, 0, 12, 8],
            [-1, -1, 0, 2, 0, 0],
        ];
        assert_eq!(equations.len(), expected_rows.len());
        for (row, expected_row) in equations.iter().zip(expected_rows) {
            assert_eq!(row.len(), expected_row.len());
            for (&value, expected_value) in row.iter().zip(expected_row) {
                assert!((value - Frac::from_i64(expected_value)).is_zero());
            }
        }

        // Eliminate coefficients once, applying each row operation to BOTH RHSs.
        let solutions = gauss::solve_many(&equations, names.len(), 2);
        assert_eq!(solutions.len(), 2);
        for (solution, expected) in solutions.iter().zip([12, 8]) {
            // A + B is fixed, but A and B individually are not. For example,
            // A=(0,0), B=(24,16) and A=(2,4), B=(22,12) both work.
            // Infinite solutions for the whole system can still fix X uniquely.
            assert!(matches!(solution, gauss::Solution::Infinite { .. }));
            assert!(solution.fixed_value(columns["A"]).is_none());
            assert!(solution.fixed_value(columns["B"]).is_none());
            assert_eq!(solution.fixed_value(columns["M"]).unwrap().to_i64(), expected);
            assert_eq!(solution.fixed_value(columns["X"]).unwrap().to_i64(), expected);
        }

        assert_eq!(map.solve_p2("X"), Point::new(12, 8));
    }

    #[test]
    fn test_solve_p2_accumulates_repeated_variables() {
        let map = TreasureMap::from("X is between A and A\nA is at 3,7\nX is +0,+0 from X");
        assert_eq!(map.solve_p2("X"), Point::new(3, 7));
    }

    #[test]
    #[should_panic(expected = "Inconsistent location constraints")]
    fn test_solve_p2_rejects_contradictions() {
        TreasureMap::from("X is at 1,2\nX is at 1,3").solve_p2("X");
    }

    #[test]
    #[should_panic(expected = "non-integer coordinate")]
    fn test_solve_p2_rejects_fractional_coordinate() {
        TreasureMap::from("X is between A and B\nA is at 0,0\nB is at 1,2").solve_p2("X");
    }

    #[test]
    fn test_solve_p2_absolute_and_relative() {
        let map = TreasureMap::from("A is at 10,20\nB is +3,-5 from A");
        assert_eq!(map.solve_p2("A"), Point::new(10, 20));
        assert_eq!(map.solve_p2("B"), Point::new(13, 15));

        let map = TreasureMap::from("B is at 13,15\nB is +3,-5 from A");
        assert_eq!(map.solve_p2("A"), Point::new(10, 20));
    }

    #[test]
    fn test_solve_p2_between_in_each_direction() {
        for (input, target, expected) in [
            ("M is between A and B\nA is at -6,2\nB is at 10,8", "M", Point::new(2, 5)),
            ("M is between A and B\nM is at 2,5\nB is at 10,8", "A", Point::new(-6, 2)),
            ("M is between A and B\nM is at 2,5\nA is at -6,2", "B", Point::new(10, 8)),
        ] {
            assert_eq!(TreasureMap::from(input).solve_p2(target), expected);
        }
    }

    #[test]
    fn test_solve_p2_repeated_constraints_and_reference_only_name() {
        let input = "X is +20,-59 from FRG\nQTVQCJ is +20,-59 from FRG\nQTVQCJ is between NWRD and QJNBV\nNWRD is at 10,20\nQJNBV is at 30,40";
        for data in [input.to_string(), input.lines().rev().collect::<Vec<_>>().join("\n")] {
            let map = TreasureMap::from(data.as_str());
            assert_eq!(map.solve_p2("FRG"), Point::new(0, 89));
            assert_eq!(map.solve_p2("X"), Point::new(20, 30));
        }
    }

    #[test]
    fn test_solve_p2_ignores_unresolved_unrelated_constraints() {
        let map = TreasureMap::from("X is at 1,2\nA is +1,-1 from B\nB is -1,+1 from A");
        assert_eq!(map.solve_p2("X"), Point::new(1, 2));
    }

    #[test]
    #[should_panic(expected = "Cannot resolve X: coordinate is not uniquely determined")]
    fn test_solve_p2_stops_on_unanchored_cycle() {
        TreasureMap::from("X is +1,-1 from A\nA is -1,+1 from X").solve_p2("X");
    }

    #[test]
    #[should_panic(expected = "Requested location does not occur in the constraints")]
    fn test_solve_p2_stops_on_missing_target() {
        TreasureMap::from("A is at 1,2").solve_p2("X");
    }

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

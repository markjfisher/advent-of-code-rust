pub fn parse<'a>(input: &'a str) -> PuzzleInput<'a> {
    input.into()
}

pub fn part1(input: &PuzzleInput) -> String {
    input.generator.password(input.start, input.length)
}

pub fn part2(input: &PuzzleInput) -> String {
    input.generator.password(input.start + 100000000000000, input.length)
}

pub struct PuzzleInput<'a> {
    generator: PasswordGen<'a>,
    start: u64,
    length: usize,
}

impl<'a> From<&'a str> for PuzzleInput<'a> {
    fn from(value: &'a str) -> Self {
        // Input is of the form:
        // ---
        // Seed: abcde
        // Password start: 60
        // Password length: 8
        // ---
        // Each arg is the last one on each line, so map them first:
        let mut fields = value
            .lines()
            .map(|line| line.split_whitespace().next_back().unwrap());

        // now we have ["abcde", "60", "8"] to iterate over
        // and as we know the puzzle input is good, we can just unwrap them
        let seed = fields.next().unwrap();
        let start = fields.next().unwrap().parse().unwrap();
        let length = fields.next().unwrap().parse().unwrap();

        Self {
            generator: PasswordGen::from(seed.as_bytes()),
            start,
            length,
        }
    }
}


pub struct PasswordGen<'a> {
    seed: &'a [u8],
}

impl<'a> From<&'a [u8]> for PasswordGen<'a> {
    fn from(seed: &'a [u8]) -> Self {
        Self { seed }
    }
}

impl<'a> PasswordGen<'a> {
    /// Resolve an absolute position back to an index within the seed.
    /// The input and result are 1-based index values into the seed
    fn seed_index(&self, position: u64) -> usize {
        assert!(position > 0, "Invalid 1-based index position into seed");
        if position <= self.seed.len() as u64 { return position as usize; }
        // println!("finding index for position: {:?}", position);

        let seed_len = self.seed.len() as u128;
        
        let mut index: u128 = position as u128;
        // we loop until the index lands inside the length of the seed.
        while index > seed_len {
            let p_wide = index - seed_len;
            // m is the group of triange numbers this number comes from calculated
            // from bounds on (position - seed_len) from triangle formula for n-1 and n.

            // Since `ceil((sqrt(N) - 1) / 2) == floor((isqrt(N - 1) + 1) / 2)` for N = 8x + 1
            // we use the following and keep to integer square roots, which are fast.
            let m = ((8 * p_wide).isqrt() + 1) / 2;

            // this calculates the index of the shifted triangle numbers that are reversed for the puzzle conditions.
            // e.g. 4th group is length 4, and has values 7, 6, 5, 4 (i.e. reverse of m, m+1, ... 2m-1)
            index = (m * (m + 3)) / 2 - p_wide;
            // println!("p_wide, m, index: {:?}, {:?}, {:?}", p_wide, m, index);
        }
        index as usize // still 1 based here.
    }

    /// Retrieve a single character from the expanded sequence.
    pub fn char_at(&self, position: u64) -> char {
        // convert from 1 based to 0 based for the seed
        self.seed[self.seed_index(position) - 1] as char
    }

    /// Retrieve a password from the expanded sequence.
    pub fn password(&self, start: u64, length: usize) -> String {
        let upper: u64 = start + length as u64;
        (start..upper).map(|n|{
            self.char_at(n)
        }).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_password_from_known_characters() {
        let generator = PasswordGen::from(b"abcde".as_slice());
        // Expected characters come from test_seed_index/test_char_at, rather
        // than calling either function to build the expected passwords.
        for (start, length, expected) in [
            (1, 5, "abcde"),
            (1, 15, "abcdeacbedccaed"),
            (4, 5, "deacb"), // Crosses the seed/expanded-sequence boundary.
            (6, 5, "acbed"),
            (11, 5, "ccaed"),
            (61, 1, "c"),
            (999, 1, "e"),
        ] {
            assert_eq!(generator.password(start, length), expected,
                "failed at start={start}, length={length}");
        }
    }

    #[test]
    fn test_password_from_puzzle_example() {
        let puzzle = PuzzleInput::from("Seed: abcde\nPassword start: 60\nPassword length: 8");
        assert_eq!(puzzle.generator.password(puzzle.start, puzzle.length), "dceacbed");
    }

    #[test]
    fn test_password_empty() {
        let generator = PasswordGen::from(b"abcde".as_slice());
        assert_eq!(generator.password(1, 0), "");
        assert_eq!(generator.password(999, 0), "");
    }

    #[test]
    #[should_panic(expected = "Invalid 1-based index position into seed")]
    fn test_password_rejects_zero_start_for_nonempty_password() {
        PasswordGen::from(b"abcde".as_slice()).password(0, 1);
    }

    #[test]
    fn test_puzzle_input_from_example() {
        let input = "Seed: abcde\nPassword start: 60\nPassword length: 8";
        let puzzle = PuzzleInput::from(input);

        assert_eq!(puzzle.generator.seed, b"abcde");
        assert_eq!(puzzle.start, 60);
        assert_eq!(puzzle.length, 8);
    }

    #[test]
    fn test_puzzle_input_numeric_boundaries() {
        for (input, expected_start, expected_length) in [
            ("Seed: z\nPassword start: 0\nPassword length: 0", 0, 0),
            ("Seed: z\nPassword start: 18446744073709551615\nPassword length: 1", u64::MAX, 1),
        ] {
            let puzzle = PuzzleInput::from(input);
            assert_eq!(puzzle.generator.seed, b"z");
            assert_eq!(puzzle.start, expected_start);
            assert_eq!(puzzle.length, expected_length);
        }
    }

    #[test]
    fn test_puzzle_input_whitespace_and_crlf() {
        let input = "Seed:  abcde \r\nPassword start:\t60 \r\nPassword length: 8\r\n";
        let puzzle = PuzzleInput::from(input);

        assert_eq!(puzzle.generator.seed, b"abcde");
        assert_eq!(puzzle.start, 60);
        assert_eq!(puzzle.length, 8);
    }

    #[test]
    fn test_puzzle_input_borrows_seed_from_owned_string() {
        // Keep the String alive while PuzzleInput holds a slice into it.
        let input = String::from("Seed: abcde\nPassword start: 60\nPassword length: 8");
        let puzzle = PuzzleInput::from(input.as_str());
        let original_seed = &input.as_bytes()[6..11];

        assert_eq!(puzzle.generator.seed, b"abcde");
        assert!(std::ptr::eq(puzzle.generator.seed, original_seed));
    }

    #[test]
    fn test_password_gen_borrows_supplied_seed() {
        let seed = b"abcde".to_vec();
        let generator = PasswordGen::from(seed.as_slice());

        assert_eq!(generator.seed, b"abcde");
        assert!(std::ptr::eq(generator.seed, seed.as_slice()));
    }

    #[test]
    fn test_char_at() {
        let generator = PasswordGen::from(b"abcde".as_slice());
        // The same positions as test_seed_index, translating its expected
        // 1-based indices through 1=a, 2=b, 3=c, 4=d, 5=e.
        // Keep these expectations independent of the seed_index implementation.
        let expected = [
            (1, 'a'),
            (2, 'b'),
            (3, 'c'),
            (4, 'd'),
            (5, 'e'),
            (6, 'a'),
            (7, 'c'),
            (8, 'b'),
            (9, 'e'),
            (10, 'd'),
            (11, 'c'),
            (12, 'c'),
            (13, 'a'),
            (14, 'e'),
            (15, 'd'),
            (61, 'c'),
            (999, 'e'),
        ];

        for (position, want) in expected {
            assert_eq!(generator.char_at(position), want, "failed at position={position}");
        }
    }

    #[test]
    fn test_seed_index() {
        let seed = b"abcde".to_vec();
        let generator = PasswordGen::from(seed.as_slice());
        let expected = [
            // the numbers inside the seed length point to themselves
            (1, 1),
            (2, 2),
            (3, 3),
            (4, 4),
            (5, 5),

            // outside of the range of the seed length
            (6, 1),
            (7, 3),
            (8, 2),
            (9, 5),
            (10, 4),
            (11, 3),
            (12, 3), // 7 -> 3
            (13, 1), // 6 -> 1
            (14, 5), // 5 as is
            (15, 4), // 4 as is
            (61, 3), // 61 -> 21 -> 11 -> 3
            (999, 5), // 999 -> 86 -> 23 -> 9 -> 5
        ];

        for (x, want) in expected {
            assert_eq!(generator.seed_index(x), want, "failed at x={x}");
        }
    }
}

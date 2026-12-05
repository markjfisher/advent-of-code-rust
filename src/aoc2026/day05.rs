use crate::util::hash::*;

pub fn parse(input: &str) -> Microwave {
    input.into()        // uses the "From" trait of Microwave which provides an "into()" method that calls from()
}

pub fn part1(input: &Microwave) -> u64 {
    input.reachable_values(3).iter().sum()
}

pub fn part2(input: &Microwave) -> u64 {
    input.all_reachable_values(9999).iter().sum()
}

pub struct Microwave {
    buttons: Vec<Button>
}

impl From<&str> for Microwave {
    fn from(buttons_string: &str) -> Self {
        let buttons = buttons_string
            .split_whitespace()
            .map(Button::parse)
            .collect();

        Self { buttons }
    }    
}

impl Microwave {
    /// Returns every reachable display value, up to and including `max_display`,
    /// with no limit on the number of button presses.
    pub fn all_reachable_values(&self, max_display: u64) -> FastSet<u64> {
        let mut visited = FastSet::from_iter([0]);
        let mut frontier = vec![0];

        while !frontier.is_empty() {
            frontier = frontier
                .into_iter()
                .flat_map(|display| self.next_values(display, Some(max_display)))
                // insert has the nice property that if there was an insertion, it returns true, i.e. new nodes
                .filter(|&value| visited.insert(value))
                .collect();
        }

        visited
    }

    fn reachable_values(&self, max_presses: usize) -> FastSet<u64> {
        let mut visited = FastSet::new();
        let mut frontier = vec![0];

        visited.insert(0);

        for _ in 0..max_presses {
            frontier = frontier
                .into_iter()
                .flat_map(|display| self.next_values(display, None))
                // insert has the nice property that if there was an insertion, it returns true, i.e. new nodes
                .filter(|&value| visited.insert(value))
                .collect();

            if frontier.is_empty() {
                break;
            }
        }

        visited
    }

    fn next_values(&self, display: u64, max_display: Option<u64>) -> impl Iterator<Item = u64> + '_ {
       self.buttons
           .iter()
           .map(move |button| {
                let new_value = button.apply(display);
                if max_display.is_some_and(|max| new_value > max) {
                    display
                } else {
                    new_value
                }
            })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u8, u8),
    Octal,
    Backspace,
}


impl Button {
    // Use slice pattern matching to match the input string.
    // Alternates:
    //  - massive if/else
    //  - complex regex
    //  - match guard (actually quite nice, e.g. `s if s.contains("->") => ...`)

    // This only takes a single "[...]" value to parse and returns the appropriate Button
    fn parse(input: &str) -> Self {
        let digit = |b: u8| (b - b'0') as u64;

        match input.trim().as_bytes() {
            b"[oct]" => Self::Octal,
            b"[bksp]" => Self::Backspace,

            [b'[', a @ b'0'..=b'9', b']'] =>
                Self::Append(digit(*a)),

            [b'[', b'*', a @ b'0'..=b'9', b']'] =>
                Self::Multiply(digit(*a)),

            [b'[', b'/', a @ b'0'..=b'9', b']'] =>
                Self::Divide(digit(*a)),

            [b'[', a @ b'0'..=b'9', b'-', b'>', b @ b'0'..=b'9', b']'] =>
                Self::Replace(digit(*a) as u8, digit(*b) as u8),

            // not production code!
            _ => unreachable!("Invalid button: {input}"),
        }
    }

    fn apply(&self, display: u64) -> u64 {
        match *self {
            Self::Append(n) => display * 10 + n,
            Self::Multiply(n) => display * n,
            Self::Divide(n) => display / n,
            Self::Replace(from, to) => {
                // e.g. 1050 replace(1->3) == 3050
                display.to_string().replace(&from.to_string(), &to.to_string()).parse().unwrap()
            },
            Self::Octal => {
                format!("{display:o}").parse().unwrap()
            },
            Self::Backspace => {
                display / 10
            },
        }
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parsing_buttons() {
        assert_eq!(Button::parse("[oct]"), Button::Octal);
        assert_eq!(Button::parse("[bksp]"), Button::Backspace);
        assert_eq!(Button::parse("[0]"), Button::Append(0));
        assert_eq!(Button::parse("[1]"), Button::Append(1));
        assert_eq!(Button::parse("[2]"), Button::Append(2));
        assert_eq!(Button::parse("[3]"), Button::Append(3));
        assert_eq!(Button::parse("[4]"), Button::Append(4));
        assert_eq!(Button::parse("[5]"), Button::Append(5));
        assert_eq!(Button::parse("[6]"), Button::Append(6));
        assert_eq!(Button::parse("[7]"), Button::Append(7));
        assert_eq!(Button::parse("[8]"), Button::Append(8));
        assert_eq!(Button::parse("[9]"), Button::Append(9));
        assert_eq!(Button::parse("[1->2]"), Button::Replace(1, 2));
        assert_eq!(Button::parse("[*5]"), Button::Multiply(5));
        assert_eq!(Button::parse("[/6]"), Button::Divide(6));
    }

    #[test]
    #[should_panic(expected = "Invalid button: foo")]
    fn test_bad_input() {
        Button::parse("foo");
    }

    #[test]
    fn test_multiply() {
        assert_eq!(Button::Multiply(9).apply(9), 81);
        assert_eq!(Button::Multiply(9).apply(0), 0);
    }

    #[test]
    fn test_divide() {
        assert_eq!(Button::Divide(7).apply(117), 16);
        assert_eq!(Button::Divide(7).apply(16), 2);
    }

    #[test]
    fn test_append() {
        assert_eq!(Button::Append(1).apply(0), 1);
        assert_eq!(Button::Append(5).apply(1), 15);
        assert_eq!(Button::Append(2).apply(10), 102);
        assert_eq!(Button::Append(3).apply(555), 5553);
    }

    #[test]
    fn test_replace() {
        assert_eq!(Button::Replace(1, 2).apply(1020), 2020);
        assert_eq!(Button::Replace(9, 8).apply(12345), 12345);
        assert_eq!(Button::Replace(0, 1).apply(0), 1);
    }

    #[test]
    fn test_octal() {
        assert_eq!(Button::Octal.apply(42), 52);
        assert_eq!(Button::Octal.apply(0), 0);
        assert_eq!(Button::Octal.apply(123), 173);
        assert_eq!(Button::Octal.apply(173), 255);
    }

    #[test]
    fn test_backspace() {
        assert_eq!(Button::Backspace.apply(42), 4);
        assert_eq!(Button::Backspace.apply(123456789), 12345678);
        assert_eq!(Button::Backspace.apply(0), 0);
    }


    #[test]
    fn test_all_reachable_values() {
        let microwave = Microwave::from("[9] [*9]");

        assert_eq!(
            microwave.all_reachable_values(999),
            FastSet::from_iter([0, 9, 81, 99, 729, 819, 891, 999]),
        );
    }

    #[test]
    fn test_all_reachable_values_full_display_range() {
        let microwave = Microwave::from("[0] [1] [2] [3] [4] [5] [6] [7] [8] [9]");

        assert_eq!(microwave.all_reachable_values(99), FastSet::from_iter(0..=99));
    }

    #[test]
    fn test_all_reachable_values_cycle() {
        let microwave = Microwave::from("[0->1] [1->0] [0->1]");

        assert_eq!(microwave.all_reachable_values(99), FastSet::from_iter([0, 1]));
    }

    #[test]
    fn test_all_reachable_values_no_buttons() {
        assert_eq!(Microwave::from("").all_reachable_values(99), FastSet::from_iter([0]));
    }

    #[test]
    fn test_all_reachable_values_zero_limit() {
        assert_eq!(Microwave::from("[9]").all_reachable_values(0), FastSet::from_iter([0]));
    }

    #[test]
    fn test_no_presses() {
        let microwave = Microwave::from("[9] [*9] [bksp]");
        let values = microwave.reachable_values(0);

        assert_eq!(values.len(), 1);
        assert!(values.contains(&0));
    }

    #[test]
    fn test_two_presses() {
        let microwave = Microwave::from("[9] [*9] [bksp]");
        let values = microwave.reachable_values(2);

        assert_eq!(values.len(), 4);
        assert!(values.contains(&0));
        assert!(values.contains(&9));
        assert!(values.contains(&81));
        assert!(values.contains(&99));
    }

    #[test]
    fn test_no_buttons() {
        let microwave = Microwave::from("");

        assert_eq!(microwave.reachable_values(10), FastSet::from_iter([0]));
    }

    #[test]
    fn test_reachable_values_cycle() {
        let microwave = Microwave::from("[0->1] [1->0] [0->1]");

        assert_eq!(microwave.reachable_values(10), FastSet::from_iter([0, 1]));
    }

    #[test]
    fn test_next_values_max_display() {
        let microwave = Microwave::from("[9] [*9] [bksp]");

        let values: Vec<_> = microwave.next_values(9, Some(81)).collect();

        // Appending 9 exceeds the limit and leaves the display unchanged;
        // multiplying by 9 reaches the limit exactly and is allowed.
        assert_eq!(values, vec![9, 81, 0]);
    }

    #[test]
    fn test_next_values_p1() {
        let microwave = Microwave::from("[9] [*9] [bksp]");

        let values: Vec<_> = microwave.next_values(9, None).collect();

        assert_eq!(values, vec![99, 81, 0]);
    }

}

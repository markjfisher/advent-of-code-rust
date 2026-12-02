pub fn distance_between_colours(from: char, to: char) -> u32 {
    let colours = "roygbv";
    let from_index = colours.find(from).unwrap();
    let to_index = colours.find(to).unwrap();
    let distance = if to_index > from_index {
        to_index - from_index
    } else {
        colours.len() - (from_index - to_index)
    };
    distance as u32
}

pub fn parse(input: &str) -> Vec<char> {
    input.chars().collect()
}

pub fn part1(input: &[char]) -> u32 {
    let mut total_distance = 0;
    let mut current_colour = 'r'; // starting color
    for &next_colour in input {
        total_distance += distance_between_colours(current_colour, next_colour);
        // print!("{} -> {}: {} steps\n", current_colour, next_colour, distance_between_colours(current_colour, next_colour));
        current_colour = next_colour;
    }

    total_distance
}

pub fn part2(input: &[char]) -> u32 {
    // sort the input chars to rvbgyo order and run as normal
    let mut sorted_input = input.to_vec();
    sorted_input.sort_by_key(|&c| "rvbgyo".find(c).unwrap());
    // print!("Sorted input: {:?}\n", sorted_input);
    part1(&sorted_input)
}

// tests for distance_between_colors
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_distance_between_colors() {
        assert_eq!(distance_between_colours('r', 'o'), 1);
        assert_eq!(distance_between_colours('r', 'y'), 2);
        assert_eq!(distance_between_colours('r', 'g'), 3);
        assert_eq!(distance_between_colours('r', 'b'), 4);
        assert_eq!(distance_between_colours('r', 'v'), 5);
        assert_eq!(distance_between_colours('r', 'r'), 6);
        assert_eq!(distance_between_colours('o', 'y'), 1);
        assert_eq!(distance_between_colours('o', 'g'), 2);
        assert_eq!(distance_between_colours('o', 'b'), 3);
        assert_eq!(distance_between_colours('o', 'v'), 4);
        assert_eq!(distance_between_colours('o', 'r'), 5);
        assert_eq!(distance_between_colours('o', 'o'), 6);
        assert_eq!(distance_between_colours('y', 'g'), 1);
        assert_eq!(distance_between_colours('y', 'b'), 2);
        assert_eq!(distance_between_colours('y', 'v'), 3);
        assert_eq!(distance_between_colours('y', 'r'), 4);
        assert_eq!(distance_between_colours('y', 'o'), 5);
        assert_eq!(distance_between_colours('y', 'y'), 6);
        assert_eq!(distance_between_colours('g', 'b'), 1);
        assert_eq!(distance_between_colours('g', 'v'), 2);
        assert_eq!(distance_between_colours('g', 'r'), 3);
        assert_eq!(distance_between_colours('g', 'o'), 4);
        assert_eq!(distance_between_colours('g', 'y'), 5);
        assert_eq!(distance_between_colours('g', 'g'), 6);
        assert_eq!(distance_between_colours('b', 'v'), 1);
        assert_eq!(distance_between_colours('b', 'r'), 2);
        assert_eq!(distance_between_colours('b', 'o'), 3);
        assert_eq!(distance_between_colours('b', 'y'), 4);
        assert_eq!(distance_between_colours('b', 'g'), 5);
        assert_eq!(distance_between_colours('b', 'b'), 6);
        assert_eq!(distance_between_colours('v', 'r'), 1);
        assert_eq!(distance_between_colours('v', 'o'), 2);
        assert_eq!(distance_between_colours('v', 'y'), 3);
        assert_eq!(distance_between_colours('v', 'g'), 4);
        assert_eq!(distance_between_colours('v', 'b'), 5);
        assert_eq!(distance_between_colours('v', 'v'), 6);
    }
}
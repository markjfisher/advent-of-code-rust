// Day 2: Colourful Steps
// Part 1: Calculate the total distance travelled based on the sequence of colours.
// Part 2: Calculate the total distance travelled based on the sequence of colours, but with the loss from the last colour visited.

// Part 2 was originally written as a rearrangement of the input (sorting to correct order to visit)
// and then running part 1 over that sorted input. Which works, but there is a simpler solution
// when realising that the loss is just the last colour visited, and the maximum distance is the length of the input * 6 (the number of colours).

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

//// This works but isn't optimal for the puzzle, and realising that the puzzle is just about the last colour visited being the loss from a theoretical maximum.
// pub fn part2(input: &[char]) -> u32 {
//     // sort the input chars to rvbgyo order and run as normal
//     let mut sorted_input = input.to_vec();
//     // This works by using a custom sort key that finds the index of each character in the string "rvbgyo".
//     // The characters are then sorted based on their index in this string,
//     // effectively sorting them in the desired order.
//     // e.g. obbvb (52212) -> vbbbo (12225).
//     // find(c) returns an Option, and unwrap() gets index value, panicing if the character is not found,
//     // but we know all characters are in the string.
//     sorted_input.sort_by_key(|&c| "rvbgyo".find(c).unwrap());
//     // print!("Sorted input: {:?}\n", sorted_input);
//     part1(&sorted_input)
// }


pub fn part2(input: &[char]) -> u32 {
    let loss = ['r', 'v', 'b', 'g', 'y', 'o']
        .iter()
        // this is a function that iterates the array in reverse order (so 'o' first) and continues until it gets a true value.
        // thus if there are orange chars, it will stop, and the value will be Some(5) which is the index of 'o' in the array.
        .rposition(|c| input.contains(c))
        .unwrap_or(0);

    input.len() as u32 * 6 - loss as u32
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
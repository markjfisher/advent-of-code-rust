use itertools::Itertools;

pub fn parse(input: &str) -> String {
    input.to_owned()
}

// My original implementation looking at all values in a window checking if any are already allocated
// Runs in about 1300 micros for both parts. Down from an original 2700 micros.
pub fn _part1_orig(input: &str) -> u32 {
    // Start with l = unique_chars(input), excluding wildcards. - LATER: just start with 1
    // Iterate over the original characters, retaining their original indices.
    // Ignore ? characters.
    // Calculate index % l.
    // If that position has no assigned colour, assign it.
    // If it already has the same colour, continue.
    // If it has a different colour, reject this length and try the next one.

    input.lines()
        .map(|line| {

            // THIS IS AN OVER OPTIMIZATION and led to a slower solution, as the hashing to find a count between 1-6 operates on whole string.
            // It's simply faster to start at 1, and increment
            // let mut candidate_len = line.chars().filter(|&c| c != '?').unique().count().max(1); // max(1) ensures that when it's all wildcards, we still have a candidate length of 1

            let mut candidate_len = 1;
            let mut assigned = vec![b'?'; line.len()]; // use sentient for the unmarked value. happens to match the '?' value
            
            // repeat until we find a candidate length that works, this will always terminate.
            'candidate_loop: loop {
                for (c, pos) in line.bytes().zip((0..candidate_len).cycle()) {
                    if c == b'?' {
                        continue; // ignore wildcards
                    }
                    match assigned[pos] {
                        b'?' => {
                            // Not seen before in this position, so assign it.
                            assigned[pos] = c;
                        }
                        existing if existing == c => {
                            // Continue if the colour is the same
                        }
                        _ => {
                            // For any other case, a conflict was found - we need to try the next candidate length
                            candidate_len += 1;
                            assigned[..candidate_len].fill(b'?'); // reset only the part of the vector that was used so far
                            continue 'candidate_loop; // break out of the for loop to try the next candidate length
                        }
                    }

                }
                break 'candidate_loop candidate_len as u32;

            }

        })
        .sum()

}

// Implementation that does no allocation, implementing the original idea of comparing slices/windows and checking each column is fully unique in colours matched 
pub fn part1(input: &str) -> u32 {
    input.lines()
        .map(|line| {
            // Find the smallest repeating pattern length that matches the input.
            (1..).find(|&candidate_len| {
                // Every column of the repeating pattern must be valid.
                (0..candidate_len).all(|column| {
                    line.as_bytes()
                        .iter()
                        // Start at the current column.
                        .skip(column)
                        // Visit the same column in each repetition of the pattern.
                        .step_by(candidate_len)
                        // Ignore wildcards, as they can represent any colour.
                        .filter(|c| **c != b'?')
                        // All remaining colours must agree (empty columns are valid).
                        .all_equal()
                })
            // A valid pattern always exists: at worst, the entire line.
            }).unwrap() as u32
        })
        .sum()
}

pub fn part2(input: &str) -> u32 {
    // just concatenate the input into one long string and do part 1 on it.
    part1(&input.lines().collect::<String>())
}

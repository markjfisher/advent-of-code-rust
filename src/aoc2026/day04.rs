use itertools::Itertools;

pub fn parse(input: &str) -> String {
    input.to_owned()
}

pub fn part1(input: &str) -> u32 {
    // Start with l = unique_chars(input), excluding wildcards.
    // Iterate over the original characters, retaining their original indices.
    // Ignore ? characters.
    // Calculate index % l.
    // If that position has no assigned colour, assign it.
    // If it already has the same colour, continue.
    // If it has a different colour, reject this length and try the next one.

    input.lines()
        .map(|line| {
            let line_len = line.len();
            // set candidate_length to the number of unique non-wildcard characters in the line
            let mut candidate_len = line.chars().filter(|&c| c != '?').unique().count().max(1); // max(1) ensures that when it's all wildcards, we still have a candidate length of 1

            let mut assigned = vec![None; line_len];
            
            // repeat until we find a candidate length that works, this will always terminate.
            let mut found_candidate = false;

            while !found_candidate {
                found_candidate = true;
                // iterate over the characters in the line, retaining their original indices
                for (index, c) in line.chars().enumerate() {
                    if c == '?' {
                        continue; // ignore wildcards
                    }
                    let pos = index % candidate_len;
                    match assigned[pos] {
                        None => {
                            assigned[pos] = Some(c);
                        }
                        Some(existing) if existing == c => {
                            // Continue if the colour is the same
                        }
                        Some(_) => {
                            // Conflict found - we need to try the next candidate length
                            found_candidate = false;
                            candidate_len += 1;
                            assigned = vec![None; line_len];
                            break; // break out of the for loop to try the next candidate length
                        }
                    }
                }

            }

            candidate_len as u32
        })
        .sum()

}

pub fn part2(input: &str) -> u32 {
    let combined = input.lines().collect::<String>();
    part1(&combined)
}

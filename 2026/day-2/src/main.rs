use std::fs;
use std::path::Path;
use std::error::Error;
use std::collections::HashMap;


fn main() -> Result<(), Box<dyn Error>> {
    // Read File
    let file_path = Path::new("src/input.txt");
    let contents = fs::read_to_string(file_path)?;

    // Enumerate input colors
    let dirs = HashMap::from([
        ("r", 1),
        ("o", 2),
        ("y", 3),
        ("g", 4),
        ("b", 5),
        ("v", 6),
    ]);

    // Track how many of each color appear in the input
    let mut counts = HashMap::new();

    let mut curr: u32 = 1;
    let mut sum: u32 = 0;

    for c in contents.chars() {
        let c2 = c.to_string();
        let next = dirs.get(c2.as_str()).copied().unwrap_or(0);

        // Update color counts
        *counts.entry(next).or_insert(0) += 1;

        // Calculate distance to next color
        let diff = if next <= curr {
            6 - curr + next
        } else {
            next - curr
        };

        sum += diff;
        curr = next;
    }

    println!("Part 1 Sum: {}\n", sum);

    // Part 2
    // Do all of each color in order r, v, b, g, y, o
    let mut countsv: Vec<_> = counts.iter().collect();
    countsv.sort_by_key(|a| a.0);

    countsv[1..].reverse();

    curr = 1;
    sum = 0;

    for (n, c) in countsv {

        for i in 1..=*c {
            let diff = if *n <= curr {
                6 - curr + *n
            } else {
                *n - curr
            };

            sum += diff;
            curr = *n;
        }
    }

    println!("Part 2 Sum: {}\n", sum);

    Ok(())
}

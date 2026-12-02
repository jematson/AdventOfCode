use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::collections::HashMap;
use std::error::Error;


fn main() -> Result<(), Box<dyn Error>> {
    // Read File
    let file_path = Path::new("src/input.txt");
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);

    // Hashmap storing { ids : occurrances }
    let mut values = HashMap::new();

    // Iterate over input file lines
    for l in reader.lines() {
        let line = l?;
        
        let num: i32 = match line.trim().parse(){
            Ok(n) => n,
            Err(_) => {
                eprintln!("Line not parsed \"{}\" as a number.", line.trim());
                continue;
            }
        };

        // Insert 0 if new value and increment by 1
        *values.entry(num).or_insert(0) += 1;
    }

    // Get vector of hashmap keys, values
    let mut vec_values: Vec<_> = values.iter().collect();

    // Sort vector by values (ascending)
    vec_values.sort_by_key(|a| a.1);

    // Get 3 highest occurring (last 3)
    let top_3 = &vec_values[vec_values.len().saturating_sub(3)..];

    let mut product: i32 = 1;

    for (key, value) in top_3.iter() {
        println!("{}, {}", key, value);
        product *= *key;
    }
    
    println!("Top Product: {}\n", product);

    // Get 3 least occurring (first 3)
    let low_3 = &vec_values[..3];

    let mut p2: i32 = 1;

    for (key, value) in low_3.iter() {
        println!("{}, {}", key, value);
        p2 *= *key;
    }

    println!("Low Product: {}", p2);

    Ok(())
}

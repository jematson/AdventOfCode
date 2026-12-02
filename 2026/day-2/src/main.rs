use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::error::Error;


fn main() -> Result<(), Box<dyn Error>> {
    // Read File
    let file_path = Path::new("src/input.txt");
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);



    // Iterate over input file lines
    for l in reader.lines() {
        let line = l?;
        
        // Parse each line

    }


    Ok(())
}

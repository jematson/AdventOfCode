use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::error::Error;


fn main() -> Result<(), Box<dyn Error>> {
    // Read File
    let file_path = Path::new("src/input.txt");
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);

    let mut matrix: Vec<Vec<_>> = vec![];

    // Iterate over input file lines
    for l in reader.lines() {
        let line = l?;

        let mut row: Vec<_> = vec![];
        
        // Parse each line
        for c in line.chars() {
            if c == '#' {
                row.push(1);
            } else {
                row.push(0);
            }
        }

        matrix.push(row);
    }


    let mut count: i32 = 0;
    let mut count2: i32 = 0;

    for row in 0..matrix.len() {
        let len = matrix[row].len();
        for col in 0..len {

            if matrix[row][col] == 1 {

                // PART 1
                // Current char is top left corner
                // Search rest of row for top right corners
                for c in (col + 1)..len {

                    if matrix[row][c] == 1 {
                        let diff = c - col;
                        let next_row = row + diff;

                        if next_row < matrix.len() {

                            if matrix[next_row][col] == 1 &&
                               matrix[next_row][c] == 1 {
                                count += 1;
                                count2 += 1;
                            }
                        }
                    }
                }

                // PART 2
                // Current char is top left corner
                // Search right/down for top right corners
                for r2 in (row + 1)..matrix.len() {
                    for c2 in (col + 1)..len {

                        if matrix[r2][c2] == 1 {

                            let row_diff = r2 - row;
                            let col_diff = c2 - col;

                            let llr = row + col_diff;
                            let llc = match col.checked_sub(row_diff) {
                                Some(result) => result,
                                None => continue,
                            };
                            let lrr = r2 + col_diff;
                            let lrc = match c2.checked_sub(row_diff) {
                                Some(result) => result,
                                None => continue,
                            };

                            
                            // Check if lower corners are in field
                            if (llr < matrix.len()) &&
                               (lrr < matrix.len()) {

                                if matrix[llr][llc] == 1 &&
                                   matrix[lrr][lrc] == 1 {
                                    count2 += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    println!("Part 1 Square Count: {}\n", count);

    println!("Part 2 Square Count: {}", count2);

    Ok(())
}

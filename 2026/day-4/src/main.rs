use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::error::Error;


fn main() -> Result<(), Box<dyn Error>> {
    // Read File
    let file_path = Path::new("src/input.txt");
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);

    let mut count = 0;

    let mut barcode = String::new();

    // Iterate over input file lines
    for l in reader.lines() {
        let mut line = l?;

        barcode += &line;
        
        let mut inum = 1;

        'out: loop {
            let mut stack: Vec<Vec<_>> = vec![];
            let mut row: Vec<_> = vec![];

            // Pad line to make length a multiple of inum
            let extra = inum - (line.len() % inum);
            line.push_str(&"?".repeat(extra));

            for c in line.chars() {
                row.push(c);
                if row.len() == inum {
                    stack.push(row);
                    row = vec![];
                }
            }

            // stack should now contain inum length chunks of line
            // Ex. line: o??v???y?
            //     inum: 3
            //     stack: [[o??]
            //             [v??]
            //             [?y?]]
            

            for i in 0..inum {
                let mut colchar = '?';

                for row in &stack {
                    let c = row[i];

                    if c != '?' {
                        if colchar == '?' {
                            colchar = c;

                        } else if c != colchar {
                            // MISMATCH, need larger pattern
                            inum += 1;
                            continue 'out;
                        }
                    }
                }
            }

            break;
        }
        count += inum;
    }

    println!("Part 1 Count: {}", count);

    // PART 2

    let mut inum = 1;

    'out: loop {
        let mut stack: Vec<Vec<_>> = vec![];
        let mut row: Vec<_> = vec![];

        for c in barcode.chars() {
            row.push(c);
            if row.len() == inum {
                stack.push(row);
                row = vec![];
            }
        }

        // Pad last row with ? if needed
        if row.len() > 0 {
            let extra = inum - row.len();
            
            for _ in 0..extra {
                row.push('?');
            }
            stack.push(row);
        }

        // stack should now contain inum length chunks of line
        // Ex. line: o??v???y?
        //     inum: 3
        //     stack: [[o??]
        //             [v??]
        //             [?y?]]
        

        for i in 0..inum {
            let mut colchar = '?';

            for row in &stack {
                let c = row[i];

                if c != '?' {
                    if colchar == '?' {
                        colchar = c;

                    } else if c != colchar {
                        // MISMATCH, need larger pattern
                        inum += 1;
                        continue 'out;
                    }
                }
            }
        }

        break;
    }

    println!("Part 2 num: {}", inum);


    Ok(())
}
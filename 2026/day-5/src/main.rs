use std::fs;
use std::path::Path;
use std::error::Error;
use regex::Regex;
use std::collections::HashSet;


fn main() -> Result<(), Box<dyn Error>> {
    // Read File
    let file_path = Path::new("src/input.txt");
    let contents = fs::read_to_string(file_path)?;

    let buttons: Vec<_> = contents.split_whitespace().collect();

    let num_re = Regex::new(r"\[[0-9]\]").unwrap();
    let mult_re = Regex::new(r"\[\*[0-9]\]").unwrap();
    let div_re = Regex::new(r"\[\/[0-9]\]").unwrap();
    let swap_re = Regex::new(r"\[[0-9]->[0-9]\]").unwrap();

    let operate = |op: &str, num: &str| -> String {
        if num_re.is_match(op) {
            let r = if num == "0" {&op[1..2]} else {&(num.to_string() + &op[1..2])};
            return r.to_string();
        }
        if mult_re.is_match(op) {
            let n: i32 = num.parse().expect("Eh");
            let m: i32 = op[2..3].parse().expect("Eh");

            let r = (n * m).to_string();
            return r;
        }
        if div_re.is_match(op) {
            let n: i32 = num.parse().expect("Eh");
            let m: i32 = op[2..3].parse().expect("Eh");

            let r = (n / m).to_string();
            return r;
        }
        if swap_re.is_match(op) {
            let a = &op[1..2];
            let b = &op[4..5];

            let r = num.replace(a, b);
            return r;
        }
        if op == "[oct]" {
            let n: i32 = num.parse().expect("Eh");

            let r = format!("{:o}", n).to_string();
            return r;
        }
        if op == "[bksp]" {

            if num.len() == 1 {
                return "0".to_string();
            } else {
                let mut r = num.to_string();
                r.pop();
                return r;
            }
        }

        num.to_string()
    };

    let mut num_buttons: Vec<_> = vec![];
    let mut op_buttons: Vec<_> = vec![];

    for button in buttons {
        if num_re.is_match(button) || swap_re.is_match(button) {
            num_buttons.push(button);
            op_buttons.push(button);
        } else {
            op_buttons.push(button);
        }
    }

    let mut nums: HashSet<i32> = HashSet::new();

    for b1 in num_buttons {
        let num = "0";
        
        println!("{} = {}", b1, num);

        let n1 = operate(b1, num);

        nums.insert(num.parse().expect("Eh"));

        for b2 in &op_buttons {

            let n2 = operate(b2, &n1);
            nums.insert(n2.parse().expect("Eh"));
            println!("{} {} = {}", b1, b2, n2);

            for b3 in &op_buttons {
                let n3 = operate(b3, &n2);
                nums.insert(n3.parse().expect("Eh"));
                println!("{} {} {} = {}", b1, b2, b3, n3);
            }
        }
    }

    let total: i32 = nums.iter().sum();

    println!("Part 1 Sum: {}", total);

    Ok(())
}
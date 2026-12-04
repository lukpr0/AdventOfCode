
pub fn main() {
    let input = include_str!("../inputs/4.txt");
    part_one(input.lines().collect());
    part_two(input);
}

fn part_one(barcodes: Vec<&str>) {
    let instruction_count: usize = barcodes
        .iter()
        .map(|barcode| find_instructions(barcode))
        .sum();
    println!("{instruction_count}");
}

fn find_instructions(barcode: &str) -> usize {
    let mut instructions = Vec::new();
    for i in 1 ..= barcode.len() {
        instructions = vec!["?"; i];
        let unsatisfied = barcode.chars().filter(|char| *char != '?').count();
        if unsatisfied > 0 {
            let mut new = true;
            for j in 0 .. barcode.len() {
                let index = j % instructions.len();
                if instructions[index] == "?" {
                    if &barcode[j..j+1] != "?" {
                        instructions[index] = &barcode[j..j+1];
                    }
                } else {
                    if &barcode[j..j+1] == instructions[index] || &barcode[j..j+1] == "?" {
                    } else {
                        new = false;
                        break;
                    }
                }
            }
            if !new {
                continue;
            }  
        }
        break;
    }
    instructions.len()
}

fn part_two(input: &str) {
    let barcode = input.replace("\n", "");
    let result = find_instructions(&barcode);
    println!("{result}");
}
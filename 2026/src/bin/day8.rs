use regex::Regex;


fn main() {
    let input = include_str!("../inputs/8.txt");
    let (seed, start, length) = parse(input);
    part_one(&seed, start, length);
    part_two(&seed, start, length);
}

fn parse(input: &str) -> (String, usize, usize) {
    let pattern = Regex::new(r"Seed: (\w*)\nPassword start: (\d*)\nPassword length: (\d*)").unwrap();
    let captures = pattern.captures(input).unwrap();
    let seed = captures[1].to_string();
    let start = captures[2].parse::<usize>().unwrap();
    let length = captures[3].parse::<usize>().unwrap();
    (seed, start, length)
}

fn part_one(seed: &String, start: usize, length: usize) {
    let mut pattern = String::from(seed);
    let mut step = 0;
    while pattern.len() < start+length {
        let extend = pattern[step..=step+step].chars().rev().collect::<String>();
        pattern.push_str(&extend);
        step += 1;
    }
    let password = &pattern[start-1..start+length-1];
    println!("{}", password);

}

fn part_two(seed: &String, start: usize, length: usize) {
    let chars = seed.chars().collect::<Vec<char>>();
    let mut password = String::new();
    let start = start + 10usize.pow(14);
    for i in start-1 .. start+length-1 {
        let original = find_original(i, seed.len());
        let char = chars[original];
        password.push(char);
    }
    println!("{}", password);
}

fn find_original(index: usize, start: usize) -> usize {
    if index >= start {
        let n = (-1./2. + (1./4.+2.*(index-start) as f64).sqrt()).floor() as usize;
        let pos_in_interval = index - start - (n*n+n)/2;
        let original = 2 * n - pos_in_interval;
        find_original(original, start)
    } else {
        index
    }
}
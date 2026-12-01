use std::collections::HashMap;

fn main() {
    part_one();
    part_two();
}

fn part_one() {
    let input = include_str!("../inputs/1.txt");
    let mut map = HashMap::new();
    for line in input.lines() {
        let old = map.get(line).unwrap_or(&0);
        map.insert(line, old+1);
    }
    let mut most_common = Vec::new();
    for _ in 0 .. 3 {
        let mut max_value = 0;
        let mut max_key = "";
        for (&key, &value) in map.iter() {
            if value > max_value {
                max_value = value;
                max_key = key;
            }
        }
        most_common.push(max_key);
        map.remove(max_key);
    }
    let mut result = 1;
    for num in most_common {
        let parsed_num = num.parse::<i32>().unwrap();
        result *= parsed_num;
    }
    println!("{}", result);
}

fn part_two() {
    let input = include_str!("../inputs/1.txt");
    let mut map = HashMap::new();
    for line in input.lines() {
        let old = map.get(line).unwrap_or(&0);
        map.insert(line, old+1);
    }
    let mut most_common = Vec::new();
    for _ in 0 .. 3 {
        let mut min_value = i32::MAX;
        let mut min_key = "";
        for (&key, &value) in map.iter() {
            if value < min_value {
                min_value = value;
                min_key = key;
            }
        }
        most_common.push(min_key);
        map.remove(min_key);
    }
    let mut result = 1;
    for num in most_common {
        let parsed_num = num.parse::<i32>().unwrap();
        result *= parsed_num;
    }
    println!("{}", result);
}
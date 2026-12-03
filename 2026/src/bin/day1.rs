use std::{collections::HashMap};

pub fn main() {
    let input = include_str!("../inputs/1.txt");
    let mut list = parse_input(input);
    part_one(&mut list);
    part_two(&mut list);
}

fn part_one(list: &mut Vec<(i32, i32)>) {
    let most_common = extract(list, -1);
    let result = multiply(most_common);
    println!("{}", result)
}

fn part_two(list: &mut Vec<(i32, i32)>) {
    let least_common = extract(list, 1);
    let result = multiply(least_common);
    println!("{}", result);
}

fn parse_input(input: &str) -> Vec<(i32, i32)> {
    let mut map = HashMap::new();
    for line in input.lines() {
        let num = line.parse::<i32>().unwrap();
        let old = map.get(&num).unwrap_or(&0);
        map.insert(num, old+1);
    }
    let list: Vec<_> = map.into_iter().collect();
    return list;
}

fn extract(list: &mut Vec<(i32, i32)>, sign: i32) -> Vec<i32> {
    let (least_common, _, _) = list.select_nth_unstable_by_key(3, |a| sign * a.1);
    return least_common.iter().map(|&(a, _)| a).collect();
}

fn multiply(nums: Vec<i32>) -> i32 {
    let result = nums.iter()
        .fold(1, |a,b| a*b);
    return result;
}

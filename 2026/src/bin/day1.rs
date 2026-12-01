use std::{collections::HashMap};

fn main() {
    let input = include_str!("../inputs/1.txt");
    let mut list = parse_input(input);
    part_one(&mut list);
    part_two(&mut list);
}

fn part_one(list: &mut Vec<(&str, i32)>) {
    let most_common = extract(list, -1);
    let result = multiply(most_common);
    println!("{}", result)
}

fn part_two(list: &mut Vec<(&str, i32)>) {
    let least_common = extract(list, 1);
    let result = multiply(least_common);
    println!("{}", result);
}

fn parse_input(input: &str) -> Vec<(&str, i32)> {
    let mut map = HashMap::new();
    for line in input.lines() {
        let old = map.get(line).unwrap_or(&0);
        map.insert(line, old+1);
    }
    let list: Vec<_> = map.into_iter().collect();
    return list;
}

fn extract<'a>(list: &mut Vec<(&'a str, i32)>, sign: i32) -> Vec<&'a str> {
    let (least_common, _, _) = list.select_nth_unstable_by_key(3, |a| sign * a.1);
    return least_common.iter().map(|&(a, _)| a).collect();
}

fn multiply(nums: Vec<&str>) -> i32 {
    let result = nums.iter()
        .map(|&num| num.parse::<i32>().unwrap())
        .fold(1, |a,b| a*b);
    return result;
}

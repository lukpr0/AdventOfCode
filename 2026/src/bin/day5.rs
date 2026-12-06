use std::{collections::HashSet};

use regex::Regex;


pub fn main() {
    let input = include_str!("../inputs/5.txt");
    let buttons = parse(input);
    part_one(&buttons);
    part_two(&buttons);
}

#[derive(Debug, Clone)]
enum Buttons {
    Digit(i32),
    Multiply(i32),
    Divide(i32),
    Replace(i32, i32),
    Oct,
    Bksp
}

fn part_one(buttons: &Vec<Buttons>) {
    let mut reachable_numbers = HashSet::<i32>::new();
    reachable_numbers.insert(0);
    for _ in 0 .. 3 {
        let mut new_numbers = HashSet::new();
        for value in reachable_numbers.iter() {
            for button in buttons.iter() {
                let new_value = update_value(*value, button);
                new_numbers.insert(new_value);
            }
        }
        new_numbers.into_iter().for_each(|num| { reachable_numbers.insert(num); });
    }
    let sum = reachable_numbers.iter().sum::<i32>();
    println!("{}", sum);
}

fn part_two(buttons: &Vec<Buttons>) {
    let mut reachable_numbers = HashSet::<i32>::new();
    reachable_numbers.insert(0);
    loop {
        let mut new_numbers = HashSet::new();
        for value in reachable_numbers.iter() {
            for button in buttons.iter() {
                let new_value = update_value(*value, button);
                if new_value < 10000 {
                    new_numbers.insert(new_value);
                }
            }
        }
        let count_before = reachable_numbers.len();
        new_numbers.into_iter().for_each(|num| { reachable_numbers.insert(num); });
        let count_after = reachable_numbers.len();
        if count_before == count_after {
            break;
        }
    }
    let sum = reachable_numbers.iter().sum::<i32>();
    println!("{}", sum);
}

fn update_value(value: i32, button: &Buttons) -> i32 {
    match button {
        Buttons::Digit(digit) => value * 10 + *digit,
        Buttons::Multiply(digit) => value * *digit,
        Buttons::Divide(digit) => value.div_euclid(*digit),
        Buttons::Replace(from, to) => {
            let s = value.to_string();
            s.replace(&from.to_string(), &to.to_string()).parse::<i32>().unwrap()
        },
        Buttons::Oct => {
            let s = format!("{:o}", value); 
            s.parse::<i32>().unwrap()
        }
        Buttons::Bksp => value.div_euclid(10)
    }
}

fn parse(input: &str) -> Vec<Buttons> {
    let mut buttons = Vec::new();
    let digit = Regex::new(r"\[(\d)\]").unwrap();
    let multiply =  Regex::new(r"\[\*(\d)\]").unwrap();
    let divide =  Regex::new(r"\[/(\d)\]").unwrap();
    let replace =  Regex::new(r"\[(\d)->(\d)\]").unwrap();
    let oct =  Regex::new(r"\[oct\]").unwrap();
    let bksp =  Regex::new(r"\[bksp\]").unwrap();
    for digit in digit.captures_iter(input) {
        let button = Buttons::Digit(digit[1].parse::<i32>().unwrap());
        buttons.push(button);
    }
    for multiply in multiply.captures_iter(input) {
        let button = Buttons::Multiply(multiply[1].parse::<i32>().unwrap());
        buttons.push(button);
    }
    for divide in divide.captures_iter(input) {
        let button = Buttons::Divide(divide[1].parse::<i32>().unwrap());
        buttons.push(button);
    }
    for replace in replace.captures_iter(input) {
        let from = replace[1].parse::<i32>().unwrap();
        let to = replace[2].parse::<i32>().unwrap();
        let button = Buttons::Replace(from, to);
        buttons.push(button);
    }
    if oct.is_match(input) {
        buttons.push(Buttons::Oct);
    }
    if bksp.is_match(input) {
        buttons.push(Buttons::Bksp);
    }
    return buttons;
}

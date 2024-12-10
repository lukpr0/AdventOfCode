use std::fs;

pub fn part_one() {
    let file = fs::read_to_string("./2.txt").unwrap();
    let x = file.lines()
        .into_iter()
        .map(|line| line.split_whitespace())
        .map(|line| line.map(|split| split.parse::<i32>().unwrap()))
        .map(|nums| nums.map(|num| (Direction::NONE, num)))
        .map(|nums| nums.reduce(|acc, num|check(acc, num)).unwrap())
        .filter(|report| report.0 != Direction::ERROR)
        .count();
    println!("The Answer is {}", x);
}

pub fn part_two() {
    let file = fs::read_to_string("./2.txt").unwrap();
    let x = file.lines()
        .into_iter()
        .map(|line| line.split_whitespace())
        .map(|line| line.map(|split| split.parse::<i32>().unwrap()))
        //.map(|nums| nums.map(|num| (Direction::NONE, num, true)))
        .map(|mut nums|  check2(&mut nums))
        .filter(|report| *report)
        .count();
    println!("The Answer is {}", x);
}

fn check((dir, last ): (Direction, i32), (_, current): (Direction, i32)) -> (Direction, i32) {
    if i32::abs(last-current) > 3 {
        return (Direction::ERROR, current)
    }
    match (dir, last, current)  {
        (Direction::NONE, last, current) if last > current =>
            (Direction::DESC, current),
        (Direction::NONE, last, current) if current > last =>
            (Direction::ASC, current),
        (Direction::ASC, last, current) if current > last => 
            (Direction::ASC, current),
        (Direction::DESC, last, current) if current < last =>
            (Direction::DESC, current),
        (_, _, _) => 
            (Direction::ERROR, current)
    } 
}

fn check2<I>(nums: &mut I) -> bool where I: Iterator<Item = i32> {
    let nums_copy = nums.collect::<Vec<i32>>();
    let size = nums_copy.len();
    return (0..size).into_iter().filter(|num| check_without( nums_copy.iter(), &num)).any(|_| true);
}

fn check_without<'a>(nums: impl Iterator<Item = &'a i32>, n: &usize) -> bool{
    nums.enumerate()
        .filter(|&(i, _)| i!=*n)
        .map(|(_, elt)| elt)
        .map(|num| (Direction::NONE, *num))
        .reduce(|acc, num| check(acc, num))
        .filter(|report| report.0 != Direction::ERROR)
        .is_some()
}

#[derive(PartialEq, Eq)]
enum Direction {
    NONE,
    ASC,
    DESC,
    ERROR
}
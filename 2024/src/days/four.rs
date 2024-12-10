use std::fs;


pub fn part_one() {
    let file = fs::read_to_string("./4.txt").unwrap();

    let s: Vec<Vec<char>> = file.lines()
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect();

    let res = s.iter()
        .enumerate()
        .map(|(line, chars)| chars.iter()
            .enumerate()
            .filter(|(_, char)| **char == 'X')
            .map(|(col, _)| check_xmas(&s, &line, &col))
            .sum::<i32>()
        ).sum::<i32>();

    println!("the result is {res}");
}

fn check_xmas(map: &Vec<Vec<char>>, line: &usize, col: &usize) -> i32 {
    let lines = map.len();
    let cols = map[0].len();

    let res = [-1, 0, 1]
        .map(|x| (x, get_dirs(&x, line, &lines)))
        .iter()
        .filter_map(|(x, xs)| xs.map(|v| (x, v)))
        .map(|(x, xs)| [-1, 0, 1]
            .iter()
            .filter(|y| **y != 0 || *x != 0)
            .map(|y| get_dirs(y, col, &cols))
            .filter_map(|ys|ys)
            .filter(|ys| map[xs[0]][ys[0]] == 'M' && map[xs[1]][ys[1]] == 'A' && map[xs[2]][ys[2]] == 'S')
            .count()
        )
        .sum::<usize>();

    return res as i32;
}

fn get_dirs(dir: &isize, pos: &usize, bound: &usize) -> Option<[usize; 3]> {
    let vs: Vec<usize> = [1,2,3]
        .map(|num| num*dir)
        .map(|num| pos.checked_add_signed(num))
        .iter()
        .filter_map(|&num| num)
        .filter(|&num| num < *bound)
        .collect();
    if vs.len() < 3 {
        None
    } else {
        Some([vs[0], vs[1], vs[2]])
    }
}

pub fn part_two() {

    let file = fs::read_to_string("./4.txt").unwrap();

    let s: Vec<Vec<char>> = file.lines()
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect();

    let lines = s.len();
    let cols = s[0].len();

    let res = s.iter()
        .enumerate()
        .filter(|(num, _)| *num != 0 && num+1 != lines)
        .map(|(line, chars)| chars.iter()
            .enumerate()
            .filter(|(num, _)| *num != 0 && num+1 != cols)
            .filter(|(_, char)| **char == 'A')
            .map(|(col, _)| check_x_mas(&s, &line, &col))
            .sum::<i32>()
        )
        .sum::<i32>();

    println!("the result is {res}");
}

fn check_x_mas(map: &Vec<Vec<char>>, line: &usize, col: &usize ) -> i32 {


    let up = line.checked_sub(1).unwrap();
    let down = line.checked_add(1).unwrap();
    let left = col.checked_sub(1).unwrap();
    let right = col.checked_add(1).unwrap();

    match (map[up][left], map[down][right], map[up][right], map[down][left]) {
            ('M', 'S', 'M', 'S')
        |   ('M', 'S', 'S', 'M')
        |   ('S', 'M', 'M', 'S')
        |   ('S', 'M', 'S', 'M') => 1,
        _ => 0
    }
}
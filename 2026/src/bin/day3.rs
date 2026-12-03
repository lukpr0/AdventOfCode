
pub fn main() {
    let input = include_str!("../inputs/3.txt");
    let map = parse_input(input);
    part_one(&map);
    part_two(&map);
}

fn parse_input(map: &str) -> Vec<Vec<char>>{
    map.lines()
        .map(|line| line.chars().collect())
        .collect()
}

fn part_one(map: &Vec<Vec<char>>) {
    let y_max = map.len() - 1;
    let x_max = map.get(0).unwrap().len() - 1;
    let mut squares = 0;
    for (y, row) in map.iter().enumerate() {
        for (x, column) in row.iter().enumerate() {
            if *column != '#' {
                continue;
            }
            let remain = usize::min(y_max - y, x_max - x);
            for i in 1..=remain {
                squares += check_square(&map, x, y, i);
            }
        }
    }
    println!("{}", squares);
}


fn part_two(map: &Vec<Vec<char>>) {
    let y_max = map.len() - 1;
    let x_max = map.get(0).unwrap().len() - 1;
    let mut squares = 0;
    for (y, row) in map.iter().enumerate() {
        for (x, column) in row.iter().enumerate() {
            if *column != '#' {
                continue;
            }

            for dy in y..=y_max {
                for dx in (x+1)..=x_max {
                    if map[dy][dx] != '#' {
                        continue;
                    }
                    squares += check_square_rotated(&map, x as isize, y as isize, dx as isize, dy as isize);
                }
            }
        }
    }
    println!("{}", squares);
}

fn check_square(map: &Vec<Vec<char>>, pos_x: usize, pos_y: usize, size: usize) -> i32 {
    let corner_y = map[pos_y][pos_x+size];
    if corner_y != '#' {
        return 0;
    } 
    let corner_x = map[pos_y+size][pos_x];
    if corner_x != '#' {
        return 0;
    } 
    let corner_xy = map[pos_y+size][pos_x+size];
    if corner_xy != '#' {
        return 0;
    } 
    return 1;
}

fn check_square_rotated(map: &Vec<Vec<char>>, first_x: isize, first_y: isize, second_x: isize, second_y: isize) -> i32 {

    let (dy, dx) = (second_y - first_y, second_x - first_x);

    let (third_y, third_x) = (second_y + dx, second_x - dy);
    if !is_inbounds(map, third_x, third_y) {
        return 0;
    }
    
    let third_corner = map[third_y as usize][third_x as usize];
    if third_corner != '#' {
        return 0;
    } 

    let (fourth_y, fourth_x) = (first_y + dx, first_x - dy);
    if !is_inbounds(map, fourth_x, fourth_y) {
        return 0;
    }

    let fourth_corner = map[fourth_y as usize][fourth_x as usize];
    if fourth_corner != '#' {
        return 0;
    } 
    return 1;
}

fn is_inbounds(map: &Vec<Vec<char>>, x: isize, y: isize) -> bool {
    let y_max = (map.len() - 1) as isize;
    let x_max = (map.get(0).unwrap().len() - 1) as isize;
    !(y < 0 || x < 0 || y > y_max || x > x_max)
}

/* idea: run on list of points instead of grid */
use std::collections::HashMap;

pub fn main() {
    let input = include_str!("../inputs/2.txt");
    part_one(input);
    part_two(input);
}

fn part_one(program: &str) {
    let waypoints = "roygbv";
    let mut pos = 0;

    for c in program.chars() {
        //let mut index = pos % waypoints.len();
        loop {
            pos += 1;
            let index = pos % waypoints.len();
            if &waypoints[index..index+1] == c.to_string() {
                break;
            }

        }
        //if &waypoints[index..index+1] == c.to_string() {
        //    pos += 1;
        //    index = pos % waypoints.len();
        //}
        //while &waypoints[index..index+1] != c.to_string() {
        //    pos += 1;
        //    index = pos % waypoints.len();
        //}
    }
    println!("{}", pos);
}

fn part_two(program: &str) {
    let mut map = HashMap::new();
    for c in program.chars() {
        let old = map.get(&c).unwrap_or(&0);
        map.insert(c, old+1);
    }

    let mut last = 'r';
    let mut new = String::new();
    while map.len() > 0 {
        let best = optimal_instruction(last);
        for c in best {
            if let Some(remain) = map.get(c) {
                if *remain > 1 {
                    map.insert(*c, remain-1);
                } else {
                    map.remove(c);
                }
                new.push(*c);
                last = *c;
                break;
            }
        }
    }
    part_one(&new);
}

fn optimal_instruction(c: char) -> &'static [char] {
    match c {
        'r' => &['r', 'v', 'b', 'g', 'y', 'o'],
        'o' => &['o', 'r', 'v', 'b', 'g', 'y'],
        'y' => &['y', 'o', 'r', 'v', 'b', 'g'],
        'g' => &['g', 'y', 'o', 'r', 'v', 'b'],
        'b' => &['b', 'g', 'y', 'o', 'r', 'v'],
        'v' => &['v', 'b', 'g', 'y', 'o', 'r'],
        _ => panic!()
    }
}
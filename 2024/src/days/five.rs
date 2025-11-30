use std::collections::{HashMap, HashSet, VecDeque};

pub fn part_one() {
    let (updates, rules) = parse_input();

    let mut res = 0;
    for update in updates {
        let mut invalid = false;
        for i in 0..update.len() {
            if invalid {
                continue
            }
            for j in i+1..update.len() {
                if invalid {
                    continue
                }
                let key = update.get(i).unwrap();
                let ahead = update.get(j).unwrap();
                if rules.get(key).get_or_insert(&HashSet::new()).contains(ahead) {
                    invalid = true;
                }
            }
        }
        if !invalid {
            let middle = update.len() >> 1;
            res += update.get(middle).unwrap();
        }

    }
    println!("The results is {res}");
}

pub fn part_two() {

    let (updates, rules) = parse_input();

    let mut res = 0;
    for mut update in updates {
        let mut invalid = false;
        for i in 0..update.len() {
            for j in i+1..update.len() {
                let key = update.get(i).unwrap();
                let ahead = update.get(j).unwrap();
                if rules.get(key).get_or_insert(&HashSet::new()).contains(ahead) {
                    invalid = true;
                    update.swap(i, j);
                }
            }
        }
        if invalid {
            let middle = update.len() >> 1;
            res += update.get(middle).unwrap();
        }
    }
    println!("The results is {res}");
}

fn parse_input() -> (Vec<Vec<i32>>, HashMap<i32, HashSet<i32>>) {
    let file = include_str!("inputs/5.txt");

    let mut in_rules = true;
    let mut updates = Vec::new();
    let mut rules : HashMap<i32, HashSet<i32>> = HashMap::new();
    for line in file.lines() {
        if line == "" {
            in_rules = false;
            continue;
        }

        if in_rules {
            let nums: Vec<&str> = line.split('|').collect();
            let rule = (nums[0].parse::<i32>().unwrap(), nums[1].parse::<i32>().unwrap());
            rules
                .entry(rule.1)
                .or_insert(HashSet::new())
                .insert(rule.0);
        } else {
            let nums = line.split(',')
                .map(|x| x.parse::<i32>().unwrap())
                .collect::<Vec<i32>>();
            updates.push(nums);
        }
    }

    return (updates, rules)
}
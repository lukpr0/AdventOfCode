use std::fs;

use regex::Regex;


pub fn part_one() {
    let file = fs::read_to_string("./3.txt").unwrap();
    let re = Regex::new(r"mul\((\d{1,3}),(\d{1,3})\)").unwrap();
    let res: i32 = re.find_iter(file.as_str())
        .map(|m| m.as_str())
        .map(|m| re.captures_iter(m).next().unwrap())
        .map(|gs| &gs[1].parse::<i32>().unwrap() * &gs[2].parse::<i32>().unwrap()).sum();   
    println!("The result is {res}");
}

pub fn part_two() {
    let file = fs::read_to_string("./3.txt").unwrap();
    //let file = "xmul(2,4)&mul[3,7]!^don't()_mul(5,5)+mul(32,64](mul(11,8)undo()?mul(8,5))";
    let mut state = State::Ws;
    let mut res = 0;
    let mut on = true;
    let mut num1 = 0;
    let mut num2 = 0;
    for c in file.chars() {

        match (&state, c) {
            (State::Ws, _) => {
                num1 = 0;
                num2 = 0;
            }
            (State::MulLbncnRb, _) => {
                if on {
                    res += num1 * num2;
                }
                num1 = 0;
                num2 = 0;
            },
            (State::DoLbRb, _) => {
                on = true;
                num1 = 0;
                num2 = 0;
            },
            (State::DontRb, _) => {
                on = false;
                num1 = 0;
                num2 = 0;
            }, _ => ()
        }

        state = match (&state, c) {
            (State::Ws | State::MulLbncnRb | State::DoLbRb | State::DontRb, 'm') => State::M,
            (State::Ws | State::MulLbncnRb | State::DoLbRb | State::DontRb, 'd') => State::D,
            (State::M, 'u') => State::Mu,
            (State::Mu, 'l') => State::Mul,
            (State::Mul, '(') => State::MulLb,
            (State::MulLb, c) => {
                if c.is_ascii_digit() {
                    num1 = num1 * 10 + c.to_digit(10).unwrap();
                    State::MulLbn
                } else {
                    State::Ws
                }
            },
            (State::MulLbn, c) => {
                if c.is_ascii_digit() {
                    num1 = num1 * 10 + c.to_digit(10).unwrap();
                    State::MulLbnn
                } else if c == ',' {
                    State::MulLbnc
                } else {
                    State::Ws
                }
            },
            (State::MulLbnn, c) => {
                if c.is_ascii_digit() {
                    num1 = num1 * 10 + c.to_digit(10).unwrap();
                    State::MulLbnnn
                } else if c == ',' {
                    State::MulLbnc
                } else {
                    State::Ws
                }
            },
            (State::MulLbnnn, c) => {
                if c == ',' {
                    State::MulLbnc
                } else {
                    State::Ws
                }
            }
            (State::MulLbnc, c) => {
                if c.is_ascii_digit() {
                    num2 = num2 * 10 + c.to_digit(10).unwrap();
                    State::MulLbncn
                } else {
                    State::Ws
                }
            },
            (State::MulLbncn, c) => {
                if c.is_ascii_digit() {
                    num2 = num2 * 10 + c.to_digit(10).unwrap();
                    State::MulLbncnn
                } else if c == ')' {
                    State::MulLbncnRb
                } else {
                    State::Ws
                }
            },
            (State::MulLbncnn, c) => {
                if c.is_ascii_digit() {
                    num2 = num2 * 10 + c.to_digit(10).unwrap();
                    State::MulLbncnnn
                } else if c == ')' {
                    State::MulLbncnRb
                } else {
                    State::Ws
                }
            },
            (State::MulLbncnnn, c) => {
                if c == ')' {
                    State::MulLbncnRb
                } else {
                    State::Ws
                }
            }
            (State::D, 'o') => State::Do,
            (State::Do, '(') => State::DoLb,
            (State::Do, 'n') => State::Don,
            (State::DoLb, ')') => State::DoLbRb,
            (State::Don,'\'') => State::DonAp,
            (State::DonAp, 't') => State::Dont,
            (State::Dont, '(') => State::DontLb,
            (State::DontLb, ')') => State::DontRb,
            (_, _) => State::Ws,
        }
    }
    println!("the result is {res}")
}

#[derive(Debug)]
enum State {
    Ws,
    M,
    Mu,
    Mul,
    MulLb,
    MulLbn,
    MulLbnn,
    MulLbnnn,
    MulLbnc,
    MulLbncn,
    MulLbncnn,
    MulLbncnnn,
    MulLbncnRb,
    D,
    Do,
    DoLb,
    DoLbRb,
    Don,
    DonAp,
    Dont,
    DontLb,
    DontRb
}
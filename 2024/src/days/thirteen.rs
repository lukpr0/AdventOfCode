use itertools::Itertools;
use regex::Regex;


struct Machine {
    A: [i64; 2],
    B: [i64; 2],
    Prize: [i64; 2]
}

pub fn part_one() {
    let input = include_str!("inputs/13.txt");
    let mut res = 0;
    let mut iter = input.lines().peekable();
    while iter.peek().is_some() {
        let a = iter.next().unwrap();
        let b = iter.next().unwrap();
        let prize = iter.next().unwrap();
        let _ = iter.next();
        let ab = parse_xy(a);
        let bb = parse_xy(b);
        let p = parse_xy(prize);

        let machine = Machine {
            A: [ab.0, ab.1],
            B: [bb.0, bb.1],
            Prize: [p.0, p.1],
        };
        let (a, b) = machine.solve();
        if a != -1 && b != -1 {
            res += 3*a + b;
        }
    }

    println!("The answer is {res}");

}

pub fn part_two() {
    let input = include_str!("inputs/13.txt");
    let mut res = 0;
    let mut iter = input.lines().peekable();
    while iter.peek().is_some() {
        let a = iter.next().unwrap();
        let b = iter.next().unwrap();
        let prize = iter.next().unwrap();
        let _ = iter.next();
        let ab = parse_xy(a);
        let bb = parse_xy(b);
        let p = parse_xy(prize);
        let px = (p.0+10000000000000, p.1+10000000000000);

        let machine = Machine {
            A: [ab.0, ab.1],
            B: [bb.0, bb.1],
            Prize: [px.0, px.1],
        };
        let (a, b) = machine.solve();
        if a != -1 && b != -1 {
            res += 3*a + b;
        }
    }

    println!("The answer is {res}");

}

fn parse_xy(button: &str) -> (i64, i64) {
    let re = Regex::new(r"(?:Prize|Button (?:A|B)): X[+=](\d*), Y[+=](\d*)").unwrap();
    //println!("{button}");
    let cap = re.captures(button).unwrap();
    let x = cap.get(1).unwrap().as_str().parse::<i64>().unwrap();
    let y = cap.get(2).unwrap().as_str().parse::<i64>().unwrap();
    (x, y)
}

impl Machine {
    fn solve(&self) -> (i64, i64) {
        let d = self.B[0] * self.A[1] - self.A[0] * self.B[1];
        let an = self.B[0] * self.Prize[1] - self.Prize[0] * self.B[1];
        let bn= self.A[1] * self.Prize[0] - self.Prize[1] * self.A[0];
        let a = if an % d == 0 {an/d} else {-1};
        let b = if bn % d == 0 {bn/d} else {-1};
        (a, b)
    }
}


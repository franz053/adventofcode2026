use std::collections::HashSet;
use std::fs;
use std::str::FromStr;

enum Operation {
    APPEND,
    MULTIPLY,
    DIVIDE,
    REPLACE,
    OCTALIZE,
    BACKSPACE,
}

struct Button{
    operation: Operation,
    op1: usize,
    op2: usize,
}
impl Button {
    fn press(&self, mut number: usize) -> usize {
        match self.operation {
            Operation::APPEND => {number*10 + self.op1},
            Operation::MULTIPLY => {number * self.op1},
            Operation::DIVIDE => {number / self.op1},
            Operation::REPLACE => {
                if number == 0 && self.op1 == 0 {return self.op2;}
                let mut shifter = 1;
                while shifter < number {
                    let tmp = number / shifter;
                    if tmp % 10 == self.op1 {
                        number -= self.op1 * shifter;
                        number += self.op2 * shifter;
                    }
                    shifter *=10;
            }
            number
            }
            Operation::OCTALIZE => {
                format!("{number:o}").parse().expect("Should be parseable")
            }
            Operation::BACKSPACE => { number / 10}
        }
    }
}
impl FromStr for Button {
    type Err = &'static str;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut operation = Operation::APPEND;
        let mut op1 = 0;
        let mut op2 = 0;
        if s.chars().nth(0) == Some('*') {
            operation = Operation::MULTIPLY;
            op1 = s[1..].parse().expect("Could not parse op1");
        } else if s.chars().nth(0) == Some('/') {
            operation = Operation::DIVIDE;
            op1 = s[1..].parse().expect("Could not parse op1");
        } else if s == "oct" {
            operation = Operation::OCTALIZE;
        } else if s == "bksp" {
            operation = Operation::BACKSPACE;
        } else if s.contains("->") {
            operation = Operation::REPLACE;
            (op1, op2) = s.split_once("->")
                .map( | (a, s) | (a.parse::<usize>().unwrap(), s.parse::<usize>().unwrap()))
                .expect("Could not parse operands");
        } else {
            op1 = s.parse::<usize>().expect("Could not parse op1");
        }
        Ok(Button{operation,op1,op2})
    }
}


fn main() {
    let in_path = concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/day5.txt");
    let file_str = fs::read_to_string(in_path).expect("Could not open file");

    let mut result_set: HashSet<usize> = HashSet::new();
    result_set.insert(0);

    let buttons : Vec<Button> = file_str[1..file_str.len()-1].split("] [").map(|s| {
        s.parse().expect("Could not parse button")
    }).collect();

    loop {
        let mut tmp_set = result_set.clone();
        for value in result_set.iter() {
            for button in buttons.iter() {
                let res = button.press(*value);
                if res <= 9999 {tmp_set.insert(res);};
            }
        }
        if result_set == tmp_set {break;} //nothing was added
        result_set.extend(tmp_set);
    }
    println!("{}", result_set.iter().sum::<usize>());
}
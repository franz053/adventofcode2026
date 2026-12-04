use std::fs;

fn main() {
    let in_path = concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/day2.txt");
    let file_str = fs::read_to_string(in_path).expect("Could not open file");
    println!("{}", (file_str.len() * 6) - get_sub(&file_str) as usize);
}

fn get_sub(file_str: &str) -> u8 {
    let mut max: u8 = 0;
    for c in file_str.chars() {
        let n = match c {
            'r' => 0,
            'v' => 1,
            'b' => 2,
            'g' => 3,
            'y' => 4,
            'o' => 5,
            _ => panic!("unexpected character")
        };
        max = std::cmp::max(max,n);
        if max == 5 {break;}
    }
    max
}
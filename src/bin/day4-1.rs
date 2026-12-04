use std::fs;
use std::io::{BufRead, BufReader};
fn main() {
    let in_path = concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/day4.txt");
    let file = fs::File::open(in_path).expect("Could not open file");

    let mut result: usize = 0;
    for line in BufReader::new(file)
        .split(b'\n')
        .map(|l| l.expect("can not read line"))
    {
        result += calc_len(&line) as usize;
    }

    println!("{}", result);
}

fn calc_len(line: &Vec<u8>) -> u8 {
    let mut pattern_len: u8 = 1;

    loop {
        let mut pattern: Vec<u8> = line[0..pattern_len as usize].to_vec();
        let mut mismatch = false;

        'pattern: for chunk in line.chunks(pattern_len as usize).skip(1) {
            for pos in 0..chunk.len() {
                if pattern[pos] == b'?' {
                    pattern[pos] = chunk[pos];
                }
                if chunk[pos] != b'?' && chunk[pos] != pattern[pos] {
                    mismatch = true;
                    pattern_len += 1;
                    break 'pattern;
                }
            }
        }
        if !mismatch {
            return pattern_len;
        };
    }
}

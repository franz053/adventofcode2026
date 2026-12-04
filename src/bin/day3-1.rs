use std::fs;

fn main() {
    let in_path = concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/day3.txt");
    let file_str = fs::read_to_string(in_path).expect("Could not open file");

    let forest: Vec<&[u8]> = file_str.lines().map(|l| l.as_bytes()).collect();

    let mut result: usize = 0;

    for row1 in 0..forest.len()-1 {
        for row2 in row1+1..forest.len() {
            let sidelen = row2-row1;
            for col in 0..forest[0].len()-sidelen {
                if forest[row1][col] != b'#' {continue;}
                if forest[row1][col+sidelen] != b'#' {continue;}
                if forest[row2][col] != b'#' {continue;}
                if forest[row2][col+sidelen] != b'#' {continue;}
                result += 1;
            }
        }
    }
    println!("{}", result);
}

use std::fs;

fn main() {
    let in_path = concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/day3.txt");
    let file_str = fs::read_to_string(in_path).expect("Could not open file");

    let lines: Vec<&[u8]> = file_str.lines().map(|l| l.as_bytes()).collect();

    let mut result = 0;
    for line in 0..lines.len()-1 {
        for column in 0..lines[line].len()-1 {
            for side_len in 1..lines[0].len()-column {
                if side_len > lines.len()-line-1 {break;}
                for variant in 0..side_len {
                    if lines[line][column+variant] != b'#' {continue;}
                    if lines[line+variant][column+side_len] != b'#' {continue;}
                    if lines[line+side_len][column+side_len-variant] != b'#' {continue;}
                    if lines[line+side_len-variant][column] != b'#' {continue;}
                    result +=1;
                }
            }
        }
    }
    println!("{}", result);
}

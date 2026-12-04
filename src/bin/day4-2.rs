use std::fs;
fn main() {
    let in_path = concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/day4.txt");
    let mut file = fs::read(in_path).expect("Could not open file");
    file.retain(|&x| x != b'\n'); // removes linebreaks

    let result: usize = calc_len(&file);

    println!("{}", result);
}

fn calc_len(line: &Vec<u8>) -> usize {
    let mut pattern_len: usize = 1;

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

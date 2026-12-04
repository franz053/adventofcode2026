use std::fs;

// r = 0, o = 1, y = 2, g = 3, b = 4, v = 5
// Step Size = ((5+(b-a))% 6) + 1

fn main() {
    let in_path = concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/day2.txt");
    let file_str = fs::read_to_string(in_path).expect("Could not open file");

    let mut distance: usize = 0;
    let mut wp_a: i8 = 0; // 'r' starting pos
    
    for c in file_str.chars() {
        let wp_b = match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("invalud input"),
        };
        distance += (((5 + (wp_b - wp_a)) % 6) + 1) as usize;
        wp_a = wp_b;
    }

    println!("{}", distance);
}

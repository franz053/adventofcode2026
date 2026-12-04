use std::{collections::HashMap, fs};

fn main() {
    let in_path = concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/day1.txt");

    let file_str = fs::read_to_string(in_path).expect("Could not open file");

    let mut counts: HashMap<usize, usize> = HashMap::new();

    for id in file_str
        .lines()
        .map(|l| l.parse::<usize>().expect("line is not a number"))
    {
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut entries: Vec<(usize, usize)> = counts.into_iter().collect();
    entries.sort_by(|x, y| x.1.cmp(&y.1).reverse());

    let res: usize = entries.iter().take(3).map(|e| e.0).product();

    println!("{}", res);
}

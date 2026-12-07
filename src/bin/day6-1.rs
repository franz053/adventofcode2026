use std::fs;
use std::collections::{HashMap, HashSet};

fn main() {
    let in_path = concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/day6.txt");
    let file_str = fs::read_to_string(in_path).expect("Could not open file");

    let mut lights : HashMap<usize, HashSet<usize>> = HashMap::new();

    for line in file_str.lines() {
        let (id, targets): (usize,HashSet<usize>)  = line.split_once('-')
        .map(|(l,r)| (l.parse::<usize>().unwrap(), r.split(',').map(|n| n.parse::<usize>().unwrap()).collect())).expect("corrupt line");

        if let Some(val) = lights.get_mut(&id) { val.extend(targets.clone()); }
        else {lights.insert(id, targets.clone());}

        for other in targets {
            if let Some(val) = lights.get_mut(&other) { val.insert(id); }
            else {lights.insert(other, HashSet::from_iter(vec![id].into_iter()));}
        }
    }

    
    let mut l1 = 1;
    let mut l2 = 1;
    
    //find a random corner to start at
    let corner = lights.iter().find(|element| element.1.len() == 2).expect("no corner found");
    
    
    let mut it = corner.1.iter();
    let (mut dir1, mut dir2) = (it.next().unwrap(), it.next().unwrap());
    
    while lights[dir1].len() == 3 {
        dir1 = lights[dir1].iter().find(|element| lights[element].len() == 2).expect("Not a square");
        l1 += 1;
    }
    while lights[dir2].len() == 3 {
        dir2 = lights[dir2].iter().find(|element| lights[element].len() == 2).expect("Not a square");
        l2 += 1;
    }

    

}


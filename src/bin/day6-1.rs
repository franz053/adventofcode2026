use std::collections::{HashMap, HashSet};
use std::fs;

fn main() {
    let in_path = concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/day6.txt");
    let file_str = fs::read_to_string(in_path).expect("Could not open file");

    let mut lights: HashMap<usize, HashSet<usize>> = HashMap::new();

    //construct graph
    for line in file_str.lines() {
        let (id, targets): (usize, HashSet<usize>) = line
            .split_once('-')
            .map(|(l, r)| {
                (
                    l.parse::<usize>().unwrap(),
                    r.split(',').map(|n| n.parse::<usize>().unwrap()).collect(),
                )
            })
            .expect("corrupt line");

        if let Some(val) = lights.get_mut(&id) {
            val.extend(targets.clone());
        } else {
            lights.insert(id, targets.clone());
        }

        for other in targets {
            if let Some(val) = lights.get_mut(&other) {
                val.insert(id);
            } else {
                lights.insert(other, HashSet::from_iter(vec![id].into_iter()));
            }
        }
    }

    let mut l1 = 1;
    let mut l2 = 1;

    //find a random corner to start at
    let mut current = *lights
        .iter()
        .find(|&element| element.1.len() == 2)
        .expect("no corner found")
        .0;


    //measure side lengths
    let mut last = current;
    for x in [&mut l1, &mut l2] {
        loop {
            let next = *lights[&current]
                .iter()
                .find(|&element| lights[element].len() <= 3 && *element != last)
                .expect("Not a square");

            last = current;
            current = next;

            *x += 1;
            if lights[&current].len() == 2 {
                break;
            }
        }
    }

    //walk on one edge to half the distance  (has to be odd, so rounds down automatically)
    for _ in 0..l1/2 {
        let next = *lights[&current]
            .iter()
            .find(|&element| lights[element].len() == 3 && *element != last)
            .expect("Not a square");
        last = current;
        current = next;
    }

    // walk to centre
    last = current;
    for _ in 0..l2/2 {
        let next = *lights[&current].iter().find(|&element| {
            if lights[element].len() != 4 {return false;}
            if *element == last {return false;}

            // not neighbour of neighbours of last
            for neighbour in &lights[&last] {
                if *neighbour == current {continue;}
                if lights[&neighbour].contains(element) {
                    return false;
                }
            }
            return true;
        } ).expect("Not a grid");
        last = current;
        current = next;
    }
    println!("{}", current);
}

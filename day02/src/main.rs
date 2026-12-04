use std::fs::read_to_string;
use std::path::PathBuf;
use std::collections::HashMap;

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
const REVERSE_COLORS: [char; 6] = ['r', 'v', 'b', 'g', 'y', 'o'];

fn read_input() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("input.txt");
    let whole_input = read_to_string(path).expect("Fucked the read up!");
    whole_input.trim().to_string()
}

fn main() {
    let cycle = read_input();
    let mut steps = cycle.chars();
    let mut markers = COLORS.iter().cycle();
    markers.next();
    let mut counter = 0;
    
    while let Some(step) = steps.next() {
        loop {
            let marker = markers.next().unwrap();
            counter += 1;

            if *marker == step{
                break;
            }
        }
    }
    println!("Part 1 distance: {counter}");

    let mut counts: HashMap<char, usize> = HashMap::new();
    let mut counter2 = 0;

    for c in cycle.chars() {
        *counts.entry(c).or_insert(0) += 1;
    }
    let mut remaining: usize = counts.values().sum();

    for color in REVERSE_COLORS {
        if remaining == 0 {
            break;
        }

        if let Some(count) = counts.get(&color) {
                counter2 += 6 * *count;
                remaining -= *count;
        } else {
            counter2 -= 1;
        }        
    }
    if counts.contains_key(&'r') {
    counter2 -= counts.len() -1;
        } else {
    counter2 -= counts.len();
        }
    println!("Part 2 distance: {counter2}");
}


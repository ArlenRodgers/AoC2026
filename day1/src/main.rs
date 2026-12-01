use std::collections::HashMap;
use std::fs::read_to_string;
use std::path::PathBuf;


fn read_input() -> Vec<i32> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("input1.txt");
    let whole_input = read_to_string(path).expect("Fucked the read up!");
    whole_input.lines().map(|x| x.parse::<i32>().unwrap()).collect()
}
fn main() {
    let input = read_input();
    let mut counts: HashMap<i32, usize> = HashMap::new();
    for num in &input{
        *counts.entry(*num).or_insert(0) += 1;
    }
    // println!("{:#?}", counts);
    let mut pairs: Vec<(&i32, &usize)> = counts.iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(a.1));
    let top_three: Vec<i32> = pairs.iter()
        .take(3)
        .map(|pair| *pair.0)
        .collect();
    // println!("{pairs:#?}");
    // println!("{top_three:?}");
    let x: i32 = top_three.iter().product();
    let bottom_three: Vec<i32> = pairs.iter()
        .rev()
        .take(3)
        .map(|pair| *pair.0)
        .collect();
    let y: i32 = bottom_three.iter().product();
    println!("Most common answer: {x}");
    println!("Least common answer: {y}");
}

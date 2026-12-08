use std::fs::read_to_string;
use std::path::PathBuf;
use std::collections::HashMap;

fn read_input() -> HashMap<String, String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("input.txt");
    let whole_input = read_to_string(path).expect("Fucked hte read up!");
    let mut params: HashMap <String, String> = HashMap::new();
    whole_input.trim().to_string();
    for line in whole_input.lines() {
        let (key, val) = line.split_once(':').unwrap();
        params.insert(key.trim().to_string(), val.trim().to_string());
    }

    params
}

fn extended_length(seed_length: u64, n: u64) -> u64 {
    seed_length + n * (n + 1) / 2
}

fn find_step(seed_length: u64, index: u64) -> u64 {
    let mut low = 1;
    let mut high = 1;

    while extended_length(seed_length, high) <= index {
        high *= 2;
    }

    while low < high {
        let mid = (low + high) / 2;

        if extended_length(seed_length, mid) <= index {
            low = mid + 1;
        } else {
            high = mid;
        }
    }

    low
}

fn find_char(seed: &str, mut index: u64) -> char {
    let seed_length = seed.len() as u64;

    while index >= seed_length {
        let n = find_step(seed_length, index);
        let previous_length = extended_length(seed_length, n - 1);

        let offset = index - previous_length;

        index = 2 * n - 2 - offset;
    }

    seed.as_bytes()[index as usize] as char
}

fn main() {
    let input = read_input();

    let seed = &input["Seed"];
    let start: usize = input["Password start"].parse().unwrap();
    let length: usize = input["Password length"].parse().unwrap();

    let mut s = seed.clone();
    let mut n: usize = 1;
    let end = start + length - 1;

    while s.len() < end {
        let substring = &s[n - 1..2 * n - 1];
        let reversed: String = substring.chars().rev().collect();
        s.push_str(&reversed);
        n += 1;
    }
    let password = &s[start - 1..end];
    println!("Part 1: {password}");
    let start2 = start as u64 + 100_000_000_000_000;
    let end2 = start2 + length as u64 - 1;

    let mut password2 = String::new();

    for index in start2 - 1..end2 {
        password2.push(find_char(seed, index));
    }

    println!("Part 2: {password2}");
}

use rangemap::RangeInclusiveSet;
use std::fs::read_to_string;
use std::path::PathBuf;

fn read_input() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("input.txt");
    let whole_input = read_to_string(path).expect("Fucked hte read up!");
    whole_input.trim().to_string()
}

fn part1(input: &str) -> i64 {
    let mut acc: i64 = 2026;
    for line in input.lines() {
        let tokens: Vec<&str> = line.split_whitespace().collect();

        if tokens.len() > 5 {
            let y: i64 = tokens[8].parse().unwrap();

            let condition = match tokens[7] {
                "<" => acc < y,
                ">" => acc > y,
                _ => unreachable!(),
            };

            if !condition {
                continue;
            }
        }

        match tokens[3] {
            "+" => acc += tokens[4].parse::<i64>().unwrap(),
            "-" => acc = tokens[2].parse::<i64>().unwrap() - acc,
            _ => unreachable!(),
        }
    }

    acc
}

fn part2(input: &str) -> u64 {
    let mut possible = RangeInclusiveSet::from([2026i64..=2026]);

    for line in input.lines().rev() {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        let mut previous = RangeInclusiveSet::new();

        for range in possible.iter() {
            let low = *range.start();
            let high = *range.end();

            let (mut a, mut b) = match tokens[3] {
                "+" => {
                    let x: i64 = tokens[4].parse().unwrap();
                    (low - x, high - x)
                }
                "-" => {
                    let x: i64 = tokens[2].parse().unwrap();
                    (x - high, x - low)
                }
                _ => unreachable!(),
            };

            if tokens.len() == 5 {
                previous.insert(a..=b);
                continue;
            }

            let y: i64 = tokens[8].parse().unwrap();

            let (c, d) = match tokens[7] {
                "<" => {
                    b = b.min(y - 1);
                    (low.max(y), high)
                }
                ">" => {
                    a = a.max(y + 1);
                    (low, high.min(y))
                }
                _ => unreachable!(),
            };

            if a <= b {
                previous.insert(a..=b);
            }

            if c <= d {
                previous.insert(c..=d);
            }
        }

        possible = previous;
    }

    possible
        .iter()
        .map(|r| (*r.end() - *r.start() + 1) as u64)
        .sum()
}
fn main() {
    let input = read_input();

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#!/usr/bin/env bash
# Scaffold an Advent of Code year: ./new-year.sh 2027
# Creates <year>/dayNN crates (12 days) wired to the abstractions crate, with
# empty input.txt / example.txt. Refuses to touch an existing year directory.
set -euo pipefail

year="${1:-}"
if [[ ! "$year" =~ ^[0-9]{4}$ ]]; then
    echo "usage: $0 <year>   (e.g. $0 2027)" >&2
    exit 1
fi

root="$(cd "$(dirname "$0")" && pwd)"
dest="$root/$year"
if [[ -e "$dest" ]]; then
    echo "$dest already exists; refusing to overwrite" >&2
    exit 1
fi

for day in $(seq -w 1 12); do
    dir="$dest/day$day"
    mkdir -p "$dir/src"
    cat > "$dir/Cargo.toml" <<TOML
[package]
name = "day$day"
version = "0.1.0"
edition = "2024"

[dependencies]
aoc = { path = "../../abstractions" }
TOML
    cat > "$dir/src/main.rs" <<'RS'
use aoc::{example, input};

fn part1(input: &str) -> u64 {
    todo!()
}

fn part2(input: &str) -> u64 {
    todo!()
}

fn main() {
    let input = input!();
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "fill in the expected example answer"]
    fn part1_example() {
        assert_eq!(part1(&example!()), todo!());
    }
}
RS
    : > "$dir/input.txt"
    : > "$dir/example.txt"
done

echo "Created $dest with 12 day crates."
echo "Next: paste example.txt / input.txt, then: cargo test -p day01 -- --ignored"

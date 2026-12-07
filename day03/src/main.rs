use std::collections::HashSet;
use std::fs::read_to_string;
use std::path::PathBuf;

fn read_input() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("input.txt");
    let whole_input = read_to_string(path).expect("Fucked hte read up!");
    whole_input.trim().to_string()
}

fn part1(grid: &[Vec<bool>]) -> usize {
    let (rows, cols) = (grid.len(), grid[0].len());
    let mut count = 0;
    for r in 0..rows {
        for c in 0..cols {
            if !grid[r][c] {
                continue;
            }
            for d in 1..(rows - r).min(cols - c) {
                if grid[r + d][c] && grid[r][c + d] && grid[r + d][c + d] {
                    count += 1
                }
            }
        }
    }
    count
}

fn part2(grid: &[Vec<bool>]) -> usize {
    let points: Vec<(i32, i32)> = grid
        .iter()
        .enumerate()
        .flat_map(|(r, row)| {
            row.iter()
                .enumerate()
                .filter(|&(_, &t)| t)
                .map(move |(c, _)| (r as i32, c as i32))
        })
        .collect();
    let lookup: HashSet<(i32, i32)> = points.iter().copied().collect();
    let mut seen: HashSet<[(i32, i32); 4]> = HashSet::new();

    for i in 0..points.len() {
        for j in i + 1..points.len() {
            let (a, b) = (points[i], points[j]);
            let (dr, dc) = (b.0 - a.0, b.1 - a.1);
            let u = (dc, -dr);
            let c = (a.0 + u.0, a.1 + u.1);
            let d = (b.0 + u.0, b.1 + u.1);

            if lookup.contains(&c) && lookup.contains(&d) {
                let mut corners = [a, b, c, d];
                corners.sort();
                seen.insert(corners);
            }
        }
    }
    seen.len()
}

fn main() {
    let input = read_input();
    let grid: Vec<Vec<bool>> = input
        .lines()
        .map(|l| l.bytes().map(|b| b == b'#').collect())
        .collect();
    let trees1 = part1(&grid);
    println!("{trees1}");
    let trees2 = part2(&grid);
    println!("{trees2}")
}

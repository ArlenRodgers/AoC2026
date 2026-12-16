use std::collections::HashSet;
use std::fs::read_to_string;
use std::path::PathBuf;

fn read_input() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("input.txt");
    let whole_input = read_to_string(path).expect("Fucked hte read up!");
    whole_input.trim().to_string()
}

const UP: [char; 3] = ['|', 'L', 'J'];
const DOWN: [char; 3] = ['|', 'F', '7'];
const LEFT: [char; 3] = ['-', '7', 'J'];
const RIGHT: [char; 3] = ['-', 'F', 'L'];

fn constraint(tile: &[char], direction: &[char]) -> Option<bool> {
    if tile.iter().all(|c| direction.contains(c)) {
        Some(true)
    } else if tile.iter().all(|c| !direction.contains(c)) {
        Some(false)
    } else {
        None
    }
}

fn apply_constraint(tile: &mut Vec<char>, direction: &[char], rule: Option<bool>) -> bool {
    match rule {
        Some(true) => tile.retain(|c| direction.contains(c)),
        Some(false) => tile.retain(|c| !direction.contains(c)),
        None => {}
    }

    !tile.is_empty()
}

fn count_possibilities(grid: &[Vec<Vec<char>>]) -> usize {
    grid.iter().flatten().map(|tile| tile.len()).sum()
}

fn propagate(grid: &mut Vec<Vec<Vec<char>>>) -> bool {
    let rows = grid.len();
    let cols = grid[0].len();

    loop {
        let previous_count = count_possibilities(grid);

        for row in 0..rows {
            for col in 0..cols {
                let tile = grid[row][col].clone();

                if row > 0 {
                    let rule = constraint(&tile, &UP);
                    if !apply_constraint(&mut grid[row - 1][col], &DOWN, rule) {
                        return false;
                    }
                }

                if row < rows - 1 {
                    let rule = constraint(&tile, &DOWN);
                    if !apply_constraint(&mut grid[row + 1][col], &UP, rule) {
                        return false;
                    }
                }

                if col > 0 {
                    let rule = constraint(&tile, &LEFT);
                    if !apply_constraint(&mut grid[row][col - 1], &RIGHT, rule) {
                        return false;
                    }
                }

                if col < cols - 1 {
                    let rule = constraint(&tile, &RIGHT);
                    if !apply_constraint(&mut grid[row][col + 1], &LEFT, rule) {
                        return false;
                    }
                }
            }
        }

        if count_possibilities(grid) == previous_count {
            return true;
        }
    }
}
fn has_small_loop(grid: &[Vec<Vec<char>>], trace_count: usize) -> bool {
    let rows = grid.len();
    let cols = grid[0].len();

    let mut visited = HashSet::new();

    for row in 0..rows {
        for col in 0..cols {
            if grid[row][col].len() != 1
                || grid[row][col][0] == '#'
                || visited.contains(&(row, col))
            {
                continue;
            }

            let mut stack = vec![(row, col)];
            let mut size = 0;
            let mut closed = true;

            while let Some((r, c)) = stack.pop() {
                if grid[r][c].len() != 1 {
                    closed = false;
                    continue;
                }

                if !visited.insert((r, c)) {
                    continue;
                }

                size += 1;
                let tile = grid[r][c][0];

                if UP.contains(&tile) && r > 0 {
                    stack.push((r - 1, c));
                }

                if DOWN.contains(&tile) && r < rows - 1 {
                    stack.push((r + 1, c));
                }

                if LEFT.contains(&tile) && c > 0 {
                    stack.push((r, c - 1));
                }

                if RIGHT.contains(&tile) && c < cols - 1 {
                    stack.push((r, c + 1));
                }
            }

            if closed && size < trace_count {
                return true;
            }
        }
    }

    false
}

fn test_shape(
    grid: &[Vec<Vec<char>>],
    row: usize,
    col: usize,
    shape: char,
    trace_count: usize,
) -> bool {
    let mut test_grid = grid.to_vec();

    test_grid[row][col] = vec![shape];

    if !propagate(&mut test_grid) {
        return false;
    }

    if has_small_loop(&test_grid, trace_count) {
        return false;
    }

    true
}

fn main() {
    let input = read_input();
    let mut grid: Vec<Vec<Vec<char>>> = input
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| {
                    if c == '.' {
                        vec!['|', '-', 'F', '7', 'L', 'J']
                    } else {
                        vec![c]
                    }
                })
                .collect()
        })
        .collect();
    let rows = grid.len();
    let cols = grid[0].len();

    let trace_count = grid.iter().flatten().filter(|tile| tile[0] != '#').count();

    for col in 0..cols {
        grid[0][col].retain(|c| !UP.contains(c));
        grid[rows - 1][col].retain(|c| !DOWN.contains(c));
    }

    for row in 0..rows {
        grid[row][0].retain(|c| !LEFT.contains(c));
        grid[row][cols - 1].retain(|c| !RIGHT.contains(c));
    }

    propagate(&mut grid);

    let mut total: u64 = 0;

    for row in 0..rows {
        for col in 0..cols {
            let tile = &grid[row][col];

            if tile.len() != 1 {
                continue;
            }

            let cost = match tile[0] {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            };

            let factor = 1 + row as u64 + 1000 * col as u64;

            total += cost * factor;
        }
    }

    println!("Part 1: {total}");
    loop {
        let previous_count = count_possibilities(&grid);

        for row in 0..rows {
            for col in 0..cols {
                if grid[row][col].len() <= 1 {
                    continue;
                }

                let shapes = grid[row][col].clone();

                for shape in shapes {
                    if !test_shape(&grid, row, col, shape, trace_count) {
                        grid[row][col].retain(|c| *c != shape);

                        assert!(propagate(&mut grid));
                    }
                }
            }
        }

        let current_count = count_possibilities(&grid);

        println!("Excess possibilities: {}", current_count - rows * cols);

        if current_count == previous_count {
            break;
        }
    }
    assert_eq!(count_possibilities(&grid), rows * cols);
    assert!(!has_small_loop(&grid, trace_count));

    total = 0;

    for row in 0..rows {
        for col in 0..cols {
            let cost = match grid[row][col][0] {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            };

            let factor = 1 + row as u64 + 1000 * col as u64;

            total += cost * factor;
        }
    }

    println!("Part 2: {total}");
}

use nalgebra::DMatrix;
use std::collections::HashMap;
use std::fs::read_to_string;
use std::path::PathBuf;

fn read_input() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("input.txt");
    let whole_input = read_to_string(path).expect("Fucked hte read up!");
    whole_input.trim().to_string()
}

fn part_one(input: &str) -> (i64, i64) {
    let mut locations: HashMap<&str, (i64, i64)> = HashMap::new();

    loop {
        let previous_count = locations.len();

        for line in input.lines() {
            let words: Vec<&str> = line.split_whitespace().collect();
            if locations.contains_key(words[0]) {
                continue;
            }

            match words[2] {
                "at" => {
                    let (x, y) = words[3].split_once(',').unwrap();
                    let x: i64 = x.parse().unwrap();
                    let y: i64 = y.parse().unwrap();
                    locations.insert(words[0], (x, y));
                }
                "between" => {
                    if !(locations.contains_key(words[3]) && locations.contains_key(words[5])) {
                        continue;
                    }

                    let (x1, y1) = locations[words[3]];
                    let (x2, y2) = locations[words[5]];
                    locations.insert(words[0], ((x1 + x2) / 2, (y1 + y2) / 2));
                }
                _ => {
                    if !locations.contains_key(words[4]) {
                        continue;
                    }

                    let (dx, dy) = words[2].split_once(',').unwrap();
                    let dx: i64 = dx.parse().unwrap();
                    let dy: i64 = dy.parse().unwrap();

                    let (x, y) = locations[words[4]];
                    locations.insert(words[0], (x + dx, y + dy));
                }
            }
        }

        if locations.len() == previous_count {
            break;
        }
    }

    locations["SHOVEL"]
}

fn part_two(input: &str) -> (f64, f64) {
    // Every all-caps word is a location name. Give each one a column number, in order of
    // first appearance. The result works like a dict of name -> column index.
    let mut indices: HashMap<&str, usize> = HashMap::new();

    for word in input.split_whitespace() {
        if word.chars().all(|c| c.is_ascii_uppercase()) {
            let index = indices.len();
            indices.entry(word).or_insert(index);
        }
    }

    // Each line of input becomes one equation, so this is A @ s = b with one row per line and
    // one column per location. b has two columns because x and y never interact: it's two
    // independent systems sharing the same A, the same as handing np.linalg.lstsq a 2-D b.
    let rows = input.lines().count();
    let cols = indices.len();

    // np.zeros((rows, cols)) and np.zeros((rows, 2)). Rust variables are immutable unless
    // declared `mut`, which also covers writing into them by index.
    let mut a = DMatrix::<f64>::zeros(rows, cols);
    let mut b = DMatrix::<f64>::zeros(rows, 2);

    for (row, line) in input.lines().enumerate() {
        let words: Vec<&str> = line.split_whitespace().collect();
        // `words` is line.split(). The location being defined is always the first word.
        let col = indices[words[0]];

        match words[2] {
            // "N is at x,y" says outright that N = (x, y).
            // `a[(row, col)]` is a[row, col]. `.parse::<f64>()` is float(), and it returns a
            // success-or-error value that `.unwrap()` opens, panicking on bad input.
            "at" => {
                let (x, y) = words[3].split_once(',').unwrap();

                a[(row, col)] = 1.0;
                b[(row, 0)] = x.parse::<f64>().unwrap();
                b[(row, 1)] = y.parse::<f64>().unwrap();
            }
            // "N is between P and Q" means N = (P + Q) / 2. Doubling both sides and moving
            // everything left gives 2N - P - Q = 0, so this row of b stays zero. Unlike part
            // one there's no integer division here, so the midpoint is exact.
            "between" => {
                a[(row, col)] += 2.0;
                a[(row, indices[words[3]])] -= 1.0;
                a[(row, indices[words[5]])] -= 1.0;
            }
            // Everything else is "N is dx,dy from M", i.e. N - M = (dx, dy). `_` is the
            // default case of the match, like `case _:` in Python.
            _ => {
                let (dx, dy) = words[2].split_once(',').unwrap();

                a[(row, col)] += 1.0;
                a[(row, indices[words[4]])] -= 1.0;

                b[(row, 0)] = dx.parse::<f64>().unwrap();
                b[(row, 1)] = dy.parse::<f64>().unwrap();
            }
        }
    }

    // Least squares through the SVD, like np.linalg.lstsq or np.linalg.pinv(a) @ b. The two
    // `true`s ask for U and V^T, which solve() needs (it returns an error without them, hence
    // the unwrap). Singular values below 1e-10 are treated as zero. That's an absolute cutoff,
    // not one relative to the largest singular value like numpy's rcond. If the system is
    // underdetermined, this gives the minimum-norm solution, as lstsq does.
    // `a` is consumed by the call and can't be used afterwards. `&b` only borrows b.
    let solution = a.svd(true, true).solve(&b, 1e-10).unwrap();

    // solution has shape (cols, 2): row i holds the (x, y) of the location with column i.
    let x = indices["X"];

    (solution[(x, 0)], solution[(x, 1)])
}

fn main() {
    let input = read_input();

    let (x, y) = part_one(&input);
    println!("SHOVEL: {x},{y}");

    let (x, y) = part_two(&input);
    println!("X: {x},{y}");
}

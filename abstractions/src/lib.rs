//! Shared helpers for the daily crates. Zero dependencies.
//!
//! Use from a day crate with `aoc = { path = "../aoc" }`.
//!
//! ```
//! use aoc::{Grid, signed_ints};
//!
//! assert_eq!(signed_ints("p=-3,7 v=2,-4"), vec![-3, 7, 2, -4]);
//!
//! let grid = Grid::from_text("..#\n...", |c| c == '#');
//! let dist = grid.bfs((0, 0), |wall| !wall);
//! assert_eq!(dist[&(1, 2)], 3);
//! ```

use std::collections::{HashMap, VecDeque};
use std::ops::{Index, IndexMut};

/// Reads a file and trims surrounding whitespace. Panics with the path on failure.
/// Public only so the macros can reach it; call `input!()` / `example!()` instead.
#[doc(hidden)]
pub fn read_trimmed(path: &str) -> String {
    std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("failed to read {path}: {e}"))
        .trim()
        .to_string()
}

/// `input.txt` from the calling crate's directory, trimmed.
#[macro_export]
macro_rules! input {
    () => {
        $crate::read_trimmed(concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt"))
    };
}

/// `example.txt` from the calling crate's directory, trimmed.
#[macro_export]
macro_rules! example {
    () => {
        $crate::read_trimmed(concat!(env!("CARGO_MANIFEST_DIR"), "/example.txt"))
    };
}

/// Every integer in `line`, in order. A `-` is a sign only when it doesn't follow
/// a letter or digit, so `"12-34"` gives `[12, 34]` but `"x=-5"` gives `[-5]`.
pub fn signed_ints(line: &str) -> Vec<i64> {
    let b = line.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let sign = b[i] == b'-'
            && b.get(i + 1).is_some_and(u8::is_ascii_digit)
            && (i == 0 || !b[i - 1].is_ascii_alphanumeric());
        if b[i].is_ascii_digit() || sign {
            let start = i;
            i += 1;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
            out.push(line[start..i].parse().expect("integer overflows i64"));
        } else {
            i += 1;
        }
    }
    out
}

/// `(row, col)`.
pub type Pos = (usize, usize);

const DIRS4: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

/// Rectangular 2D grid, row-major. Index with `grid[(row, col)]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid<T> {
    cells: Vec<Vec<T>>,
}

impl<T> Grid<T> {
    /// One cell per character, one row per line. Panics on ragged rows.
    pub fn from_text(text: &str, f: impl Fn(char) -> T) -> Self {
        let cells: Vec<Vec<T>> = text
            .lines()
            .map(|line| line.chars().map(&f).collect())
            .collect();
        let width = cells.first().map_or(0, Vec::len);
        assert!(
            cells.iter().all(|row| row.len() == width),
            "ragged grid: rows differ in length"
        );
        Grid { cells }
    }

    pub fn rows(&self) -> usize {
        self.cells.len()
    }

    pub fn cols(&self) -> usize {
        self.cells.first().map_or(0, Vec::len)
    }

    pub fn get(&self, (r, c): Pos) -> Option<&T> {
        self.cells.get(r)?.get(c)
    }

    /// Every cell with its position, row-major.
    pub fn iter(&self) -> impl Iterator<Item = (Pos, &T)> + '_ {
        self.cells
            .iter()
            .enumerate()
            .flat_map(|(r, row)| row.iter().enumerate().map(move |(c, cell)| ((r, c), cell)))
    }

    /// In-bounds up/down/left/right neighbours. Never wraps at the edges.
    pub fn neighbors4(&self, (r, c): Pos) -> impl Iterator<Item = Pos> + '_ {
        DIRS4.into_iter().filter_map(move |(dr, dc)| {
            let pos = (r.checked_add_signed(dr)?, c.checked_add_signed(dc)?);
            self.get(pos).map(|_| pos)
        })
    }

    /// Unit-cost shortest distances from `start`, moving only through cells where
    /// `passable` holds. `start` is distance 0 regardless of its own cell. Unreached
    /// cells are absent from the map.
    pub fn bfs(&self, start: Pos, passable: impl Fn(&T) -> bool) -> HashMap<Pos, usize> {
        let mut dist = HashMap::from([(start, 0)]);
        let mut queue = VecDeque::from([start]);
        while let Some(pos) = queue.pop_front() {
            let d = dist[&pos];
            for next in self.neighbors4(pos) {
                if dist.contains_key(&next) || !passable(&self[next]) {
                    continue;
                }
                dist.insert(next, d + 1);
                queue.push_back(next);
            }
        }
        dist
    }
}

impl<T> Index<Pos> for Grid<T> {
    type Output = T;
    fn index(&self, (r, c): Pos) -> &T {
        &self.cells[r][c]
    }
}

impl<T> IndexMut<Pos> for Grid<T> {
    fn index_mut(&mut self, (r, c): Pos) -> &mut T {
        &mut self.cells[r][c]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_ints_handles_signs_and_separators() {
        assert_eq!(signed_ints("Button A: X+94, Y+34"), vec![94, 34]);
        assert_eq!(signed_ints("p=-3,7 v=2,-4"), vec![-3, 7, 2, -4]);
        assert_eq!(signed_ints("12-34"), vec![12, 34]);
        assert_eq!(signed_ints("no numbers here -"), Vec::<i64>::new());
    }

    #[test]
    fn neighbors_do_not_wrap() {
        let grid = Grid::from_text("...\n...", |_| ());
        let mut corner: Vec<Pos> = grid.neighbors4((0, 0)).collect();
        corner.sort();
        assert_eq!(corner, vec![(0, 1), (1, 0)]);
        assert_eq!(grid.neighbors4((1, 2)).count(), 2);
    }

    #[test]
    fn bfs_routes_around_walls() {
        // Direct path is blocked; the detour through the top row is 6 steps.
        let grid = Grid::from_text(".#.\n.#.\n...", |c| c == '#');
        let dist = grid.bfs((0, 0), |wall| !wall);
        assert_eq!(dist[&(0, 2)], 6);
        assert!(!dist.contains_key(&(0, 1)));
    }

    #[test]
    fn index_and_iter_agree() {
        let mut grid = Grid::from_text("ab\ncd", |c| c);
        assert_eq!((grid.rows(), grid.cols()), (2, 2));
        grid[(1, 0)] = 'X';
        let cells: Vec<(Pos, char)> = grid.iter().map(|(p, c)| (p, *c)).collect();
        assert_eq!(cells[2], ((1, 0), 'X'));
        assert_eq!(grid.get((2, 0)), None);
    }
}

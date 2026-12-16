//! Shared helpers for the daily crates.
//!
//! Use from a day crate with `aoc = { path = "../../abstractions" }`.
//!
//! ```
//! use aoc::{Grid, signed_ints};
//! use petgraph::algo::dijkstra;
//!
//! assert_eq!(signed_ints("p=-3,7 v=2,-4"), vec![-3, 7, 2, -4]);
//!
//! let grid = Grid::from_text("..#\n...", |c| c == '#');
//! let graph = grid.to_graph(|wall| !wall);
//! let dist = dijkstra(&graph, (0, 0), None, |_| 1u64);
//! assert_eq!(dist[&(1, 2)], 3);
//! ```

use petgraph::graphmap::UnGraphMap;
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

/// Cardinal direction. Grid rows grow downward, so `Up` is row - 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Dir {
    Up,
    Right,
    Down,
    Left,
}

impl Dir {
    pub const ALL: [Dir; 4] = [Dir::Up, Dir::Right, Dir::Down, Dir::Left];

    /// Unit step in `Point` coordinates (x = col, y = row).
    pub fn delta(self) -> Point {
        match self {
            Dir::Up => Point { x: 0, y: -1 },
            Dir::Right => Point { x: 1, y: 0 },
            Dir::Down => Point { x: 0, y: 1 },
            Dir::Left => Point { x: -1, y: 0 },
        }
    }

    pub fn turn_right(self) -> Dir {
        match self {
            Dir::Up => Dir::Right,
            Dir::Right => Dir::Down,
            Dir::Down => Dir::Left,
            Dir::Left => Dir::Up,
        }
    }

    pub fn turn_left(self) -> Dir {
        match self {
            Dir::Up => Dir::Left,
            Dir::Left => Dir::Down,
            Dir::Down => Dir::Right,
            Dir::Right => Dir::Up,
        }
    }

    pub fn opposite(self) -> Dir {
        self.turn_right().turn_right()
    }
}

/// Signed 2D point for unbounded coordinates. `x` is column, `y` is row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Point {
    pub x: i64,
    pub y: i64,
}

impl Point {
    pub fn manhattan(self, other: Point) -> u64 {
        (self.x - other.x).unsigned_abs() + (self.y - other.y).unsigned_abs()
    }

    /// `None` if either coordinate is negative.
    pub fn to_pos(self) -> Option<Pos> {
        Some((usize::try_from(self.y).ok()?, usize::try_from(self.x).ok()?))
    }
}

impl From<Pos> for Point {
    fn from((row, col): Pos) -> Self {
        Point {
            x: col as i64,
            y: row as i64,
        }
    }
}

impl std::ops::Add for Point {
    type Output = Point;
    fn add(self, other: Point) -> Point {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl std::ops::Sub for Point {
    type Output = Point;
    fn sub(self, other: Point) -> Point {
        Point {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

/// Applies `step` until the state stops changing, and returns that state.
/// Compares whole states, so it costs one equality check per iteration.
pub fn fixpoint<S: PartialEq>(mut state: S, mut step: impl FnMut(&S) -> S) -> S {
    loop {
        let next = step(&state);
        if next == state {
            return state;
        }
        state = next;
    }
}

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

    /// The cell one step from `pos` in `dir`, if it's inside the grid. Never wraps.
    pub fn step(&self, pos: Pos, dir: Dir) -> Option<Pos> {
        let next = (Point::from(pos) + dir.delta()).to_pos()?;
        self.get(next).map(|_| next)
    }

    /// In-bounds up/down/left/right neighbours.
    pub fn neighbors4(&self, pos: Pos) -> impl Iterator<Item = Pos> + '_ {
        Dir::ALL
            .into_iter()
            .filter_map(move |dir| self.step(pos, dir))
    }

    /// Undirected graph of the passable cells, with edges between orthogonally
    /// adjacent passable cells. Feed it to petgraph's algorithms, e.g. `dijkstra`.
    pub fn to_graph(&self, passable: impl Fn(&T) -> bool) -> UnGraphMap<Pos, ()> {
        let mut graph = UnGraphMap::new();
        for (pos, cell) in self.iter() {
            if !passable(cell) {
                continue;
            }
            graph.add_node(pos);
            for next in self.neighbors4(pos) {
                if passable(&self[next]) {
                    graph.add_edge(pos, next, ());
                }
            }
        }
        graph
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
    use petgraph::algo::dijkstra;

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
    fn dir_turns_and_opposites() {
        assert_eq!(Dir::Up.turn_right(), Dir::Right);
        assert_eq!(Dir::Up.turn_left(), Dir::Left);
        assert_eq!(Dir::Left.opposite(), Dir::Right);
        for d in Dir::ALL {
            assert_eq!(d.turn_right().turn_left(), d);
            assert_eq!(
                d.opposite().delta(),
                Point {
                    x: -d.delta().x,
                    y: -d.delta().y
                }
            );
        }
    }

    #[test]
    fn grid_step_respects_bounds() {
        let grid = Grid::from_text("...\n...", |_| ());
        assert_eq!(grid.step((0, 0), Dir::Up), None);
        assert_eq!(grid.step((0, 0), Dir::Left), None);
        assert_eq!(grid.step((0, 0), Dir::Right), Some((0, 1)));
        assert_eq!(grid.step((1, 2), Dir::Down), None);
        assert_eq!(grid.step((1, 2), Dir::Up), Some((0, 2)));
    }

    #[test]
    fn point_arithmetic_and_pos_conversion() {
        let a = Point { x: 3, y: -4 };
        let b = Point { x: -1, y: 2 };
        assert_eq!(a + b, Point { x: 2, y: -2 });
        assert_eq!(a - b, Point { x: 4, y: -6 });
        assert_eq!(a.manhattan(b), 10);
        assert_eq!(Point::from((5, 7)), Point { x: 7, y: 5 });
        assert_eq!(Point { x: 7, y: 5 }.to_pos(), Some((5, 7)));
        assert_eq!(a.to_pos(), None);
    }

    #[test]
    fn fixpoint_runs_until_stable() {
        assert_eq!(fixpoint(100u64, |&x| x / 2), 0);
        assert_eq!(fixpoint(5u64, |&x| x), 5);
    }

    #[test]
    fn graph_routes_around_walls() {
        // Direct path is blocked; the detour through the top row is 6 steps.
        let grid = Grid::from_text(".#.\n.#.\n...", |c| c == '#');
        let graph = grid.to_graph(|wall| !wall);
        let dist = dijkstra(&graph, (0, 0), None, |_| 1u64);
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

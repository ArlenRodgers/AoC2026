use petgraph::algo::dijkstra;
use petgraph::graphmap::UnGraphMap;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::HashMap;
use std::fs::read_to_string;
use std::path::PathBuf;

fn read_input() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("input.txt");
    let whole_input = read_to_string(path).expect("Fucked hte read up!");
    whole_input.trim().to_string()
}

fn build_graph(grid: &[Vec<char>]) -> UnGraphMap<(usize, usize), ()> {
    let mut graph = UnGraphMap::new();

    let rows = grid.len();
    let cols = grid[0].len();

    for row in 0..rows {
        for col in 0..cols {
            if grid[row][col] == '#' {
                continue;
            }

            graph.add_node((row, col));

            if row + 1 < rows && grid[row + 1][col] != '#' {
                graph.add_edge((row, col), (row + 1, col), ());
            }

            if col + 1 < cols && grid[row][col + 1] != '#' {
                graph.add_edge((row, col), (row, col + 1), ());
            }
        }
    }

    graph
}

const DIRECTIONS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

fn part1(input: &str) -> u64 {
    let regions: Vec<&str> = input.split("\n\n").collect();

    // println!("Regions: {}", regions.len());
    let mut total: u64 = 1;
    for region in &regions {
        let grid: Vec<Vec<char>> = region.lines().map(|line| line.chars().collect()).collect();
        let graph = build_graph(&grid);
        let rows = grid.len();
        let cols = grid[0].len();

        let mut robots = Vec::new();
        let mut shelters = Vec::new();

        for row in 0..rows {
            for col in 0..cols {
                match grid[row][col] {
                    '@' => robots.push((row, col)),
                    'S' => shelters.push((row, col)),
                    _ => {}
                }
            }
        }
        let mut region_total: u64 = 0;

        for robot in &robots {
            let distances = dijkstra(&graph, *robot, None, |_| 1u64);

            for shelter in &shelters {
                if let Some(distance) = distances.get(shelter) {
                    region_total += *distance;

                    eprintln!("{robot:?} -> {shelter:?}: {distance}");
                }
            }
        }

        eprintln!("Region total: {region_total}");
        total *= region_total;
        eprintln!("Nodes: {}", graph.node_count());
        eprintln!("Edges: {}", graph.edge_count());
        eprintln!("Grid: {} x {}", grid.len(), grid[0].len());
    }
    total
}

fn broadcast(
    robots: &[(usize, usize)],
    direction: (isize, isize),
    graph: &UnGraphMap<(usize, usize), ()>,
) -> Vec<(usize, usize)> {
    let mut next = Vec::new();

    for &(row, col) in robots {
        let new_row = (row as isize + direction.0) as usize;
        let new_col = (col as isize + direction.1) as usize;

        if graph.contains_edge((row, col), (new_row, new_col)) {
            next.push((new_row, new_col));
        } else {
            next.push((row, col));
        }
    }

    next
}

fn part2(input: &str) -> u64 {
    let regions: Vec<&str> = input.split("\n\n").collect();
    let mut total: u64 = 1;

    for region in &regions {
        let grid: Vec<Vec<char>> = region.lines().map(|line| line.chars().collect()).collect();

        let graph = build_graph(&grid);
        let mut robots = Vec::new();
        let mut shelters = Vec::new();

        for row in 0..grid.len() {
            for col in 0..grid[row].len() {
                match grid[row][col] {
                    '@' => robots.push((row, col)),
                    'S' => shelters.push((row, col)),
                    _ => {}
                }
            }
        }
        let distances: Vec<_> = shelters
            .iter()
            .map(|shelter| dijkstra(&graph, *shelter, None, |_| 1u64))
            .collect();
        let heuristic = |positions: &[(usize, usize)]| -> u64 {
            positions
                .iter()
                .zip(distances.iter())
                .map(|(robot, distance)| distance[robot])
                .max()
                .unwrap()
        };
        let mut queue = BinaryHeap::new();
        let mut visited = HashMap::new();

        queue.push(Reverse((heuristic(&robots), 0u64, robots.clone())));
        visited.insert(robots.clone(), 0u64);
        let region_total = loop {
            let Reverse((_, cost, positions)) = queue.pop().expect("Oh no you're stupid :(");

            if cost > visited[&positions] {
                continue;
            }

            if positions == shelters {
                break cost;
            }

            for direction in DIRECTIONS {
                let next = broadcast(&positions, direction, &graph);
                let next_cost = cost + 1;

                if visited.get(&next).is_some_and(|c| *c <= next_cost) {
                    continue;
                }

                visited.insert(next.clone(), next_cost);

                let priority = next_cost + heuristic(&next);

                queue.push(Reverse((priority, next_cost, next)));
            }
        };

        total *= region_total;
    }

    total
}

fn main() {
    let input = read_input();

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

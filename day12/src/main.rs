use petgraph::algo::dijkstra;
use petgraph::graphmap::UnGraphMap;
use std::collections::HashMap;
use std::fs::read_to_string;
use std::path::PathBuf;

type Door = (usize, usize, usize);
struct Room {
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<char>>,
}

fn read_input() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("input.txt");
    let whole_input = read_to_string(path).expect("Fucked the read up!");
    whole_input.trim().to_string()
}

fn parse_input(input: &str) -> HashMap<char, Room> {
    let mut rooms = HashMap::new();

    for block in input.split("Room \"").skip(1) {
        let mut lines = block.lines();

        let name = lines.next().unwrap().chars().next().unwrap();

        let grids: Vec<Vec<char>> = lines
            .filter(|line| !line.trim().is_empty())
            .map(|line| line.chars().collect())
            .collect();

        let midpoint = grids.len() / 2;

        rooms.insert(
            name,
            Room {
                recursive: grids[..midpoint].to_vec(),
                mundane: grids[midpoint..].to_vec(),
            },
        );
    }

    rooms
}

fn mundane_distances(grid: &[Vec<char>]) -> [[Option<u64>; 4]; 4] {
    let mut graph: UnGraphMap<(usize, usize), ()> = UnGraphMap::new();
    let size = grid.len();

    for row in 0..size {
        for col in 0..size {
            if grid[row][col] == '#' {
                continue;
            }

            graph.add_node((row, col));

            if row + 1 < size && grid[row + 1][col] == '.' {
                graph.add_edge((row, col), (row + 1, col), ());
            }

            if col + 1 < size && grid[row][col + 1] == '.' {
                graph.add_edge((row, col), (row, col + 1), ());
            }
        }
    }

    let middle = size / 2;

    let doors = [
        (0, middle),
        (middle, size - 1),
        (size - 1, middle),
        (middle, 0),
    ];

    let mut matrix = [[None; 4]; 4];

    for (i, &door) in doors.iter().enumerate() {
        let distances = dijkstra(&graph, door, None, |_| 1u64);

        for (j, &destination) in doors.iter().enumerate() {
            matrix[i][j] = distances.get(&destination).copied();
        }
    }

    matrix
}

fn mundane_graph(grid: &[Vec<char>]) -> UnGraphMap<Door, u64> {
    let matrix = mundane_distances(grid);
    let size = grid.len();
    let middle = size / 2;

    let doors = [
        (0, middle, 0),
        (middle, size - 1, 1),
        (size - 1, middle, 2),
        (middle, 0, 3),
    ];

    let mut graph: UnGraphMap<Door, u64> = UnGraphMap::new();

    for i in 0..4 {
        for j in (i + 1)..4 {
            if let Some(distance) = matrix[i][j] {
                graph.add_edge(doors[i], doors[j], distance);
            }
        }
    }

    graph
}

fn recursive_graph(
    template: &[Vec<char>],
    graphs: &HashMap<char, UnGraphMap<Door, u64>>,
    child_size: usize,
) -> UnGraphMap<Door, u64> {
    let mut graph: UnGraphMap<Door, u64> = UnGraphMap::new();

    for (row, line) in template.iter().enumerate() {
        for (col, name) in line.iter().enumerate() {
            let child = &graphs[name];

            for (a, b, weight) in child.all_edges() {
                let a = (a.0 + row * child_size, a.1 + col * child_size, a.2);

                let b = (b.0 + row * child_size, b.1 + col * child_size, b.2);

                graph.add_edge(a, b, *weight);
            }
        }
    }

    let nodes: Vec<Door> = graph.nodes().collect();

    for (row, col, direction) in nodes {
        let neighbor = match direction {
            1 => (row, col + 1, 3),
            2 => (row + 1, col, 0),
            _ => continue,
        };

        if graph.contains_node(neighbor) {
            graph.add_edge((row, col, direction), neighbor, 1);
        }
    }

    graph
}

fn compress_graph(graph: &UnGraphMap<Door, u64>, size: usize) -> UnGraphMap<Door, u64> {
    let doors: Vec<Door> = graph
        .nodes()
        .filter(|&(row, col, direction)| match direction {
            0 => row == 0,
            1 => col == size - 1,
            2 => row == size - 1,
            3 => col == 0,
            _ => false,
        })
        .collect();

    let mut compressed: UnGraphMap<Door, u64> = UnGraphMap::new();

    for (i, &door) in doors.iter().enumerate() {
        let distances = dijkstra(graph, door, None, |edge| *edge.2);

        for &destination in &doors[i + 1..] {
            if let Some(&distance) = distances.get(&destination) {
                compressed.add_edge(door, destination, distance);
            }
        }
    }

    compressed
}

fn part1(input: &str) -> u64 {
    let rooms = parse_input(input);
    let mut size = rooms[&'T'].mundane.len();

    let mut graphs: HashMap<char, UnGraphMap<Door, u64>> = rooms
        .iter()
        .map(|(&name, room)| (name, mundane_graph(&room.mundane)))
        .collect();

    for _ in 0..9 {
        let next_size = size * rooms[&'T'].recursive.len();

        graphs = rooms
            .iter()
            .map(|(&name, room)| {
                let graph = recursive_graph(&room.recursive, &graphs, size);

                (name, compress_graph(&graph, next_size))
            })
            .collect();

        size = next_size;
    }

    graphs[&'T']
        .all_edges()
        .filter(|(a, b, _)| (a.2 == 3 && b.2 == 1) || (a.2 == 1 && b.2 == 3))
        .map(|(_, _, weight)| *weight)
        .min()
        .expect("No path found")
}


fn main() {
    let input = read_input();

    println!("Part 1: {}", part1(&input));
}

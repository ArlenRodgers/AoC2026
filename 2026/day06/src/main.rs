use petgraph::algo::dijkstra;
use petgraph::graphmap::UnGraphMap;
use std::fs::read_to_string;
use std::path::PathBuf;

fn read_input() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("input.txt");
    let whole_input = read_to_string(path).expect("Fucked hte read up!");
    whole_input.trim().to_string()
}

fn main() {
    let mut graph: UnGraphMap<u64, ()> = UnGraphMap::new();
    let input: String = read_input();

    for line in input.lines() {
        let (key, vals) = line.split_once('-').unwrap();
        let key: u64 = key.parse().unwrap();

        for val in vals.split(',') {
            let val: u64 = val.parse().unwrap();
            graph.add_edge(key, val, ());
        }
    }

    let corners: Vec<u64> = graph
        .nodes()
        .filter(|n| graph.neighbors(*n).count() == 2)
        .collect();

    let distances: Vec<_> = corners
        .iter()
        .map(|corner| dijkstra(&graph, *corner, None, |_| 1))
        .collect();

    for node in graph.nodes() {
        if distances.iter().all(|d| d[&node] == 40) {
            println!("Center: {node}");
            break;
        }
    }
    let a = corners[0];
    let da = dijkstra(&graph, a, None, |_| 1i32);

    let b = *corners.iter().find(|c| da[*c] == 40).unwrap();

    let db = dijkstra(&graph, b, None, |_| 1i32);

    let coordinates = |n: u64| {
        let x = (da[&n] - db[&n] + 40) / 2;
        let y = da[&n] - x;
        (x, y)
    };

    for swap in [false, true] {
        for dx in [-1i32, 1] {
            for dy in [-1i32, 1] {
                let transform = |n: u64| {
                    let (x, y) = coordinates(n);
                    let (x, y) = if swap { (y, x) } else { (x, y) };
                    (x * dx, y * dy)
                };

                let (x1, y1) = transform(1);

                let offset_x = 47 - x1;
                let offset_y = 30 - y1;

                let (x2, y2) = transform(2);
                let (x3, y3) = transform(3);

                if (x2 + offset_x, y2 + offset_y) == (29, 59)
                    && (x3 + offset_x, y3 + offset_y) == (56, 35)
                {
                    let (x, y) = transform(2026);

                    println!("Coordinates: {},{}", x + offset_x, y + offset_y);
                }
            }
        }
    }
}

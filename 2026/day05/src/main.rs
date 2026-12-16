use petgraph::graphmap::DiGraphMap;
use std::collections::BTreeSet;
use std::fs::read_to_string;
use std::path::PathBuf;

fn read_input() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("input.txt");
    let whole_input = read_to_string(path).expect("Fucked hte read up!");
    whole_input.trim().to_string()
}

fn multiply(n: u64, m: u64) -> u64 {
    n * m
}

fn octal(n: u64) -> u64 {
    format!("{n:o}").parse::<u64>().unwrap()
}

fn divide(n: u64, m: u64) -> u64 {
    n / m
}

fn bksp(n: u64) -> u64 {
    n / 10
}

fn append(n: u64, a: u64) -> u64 {
    format!("{n}{a}").parse::<u64>().unwrap()
}

fn replace(n: u64, a: u64, b: u64) -> u64 {
    n.to_string()
        .replace(&a.to_string(), &b.to_string())
        .parse::<u64>()
        .unwrap()
}

fn press(n: u64, button: &str) -> u64 {
    match button {
        "[0->9]" => replace(n, 0, 9),
        "[oct]" => octal(n),
        "[1->9]" => replace(n, 1, 9),
        "[*6]" => multiply(n, 6),
        "[7]" => append(n, 7),
        "[bksp]" => bksp(n),
        "[5]" => append(n, 5),
        "[*9]" => multiply(n, 9),
        "[/2]" => divide(n, 2),
        _ => panic!("Oh fuck, that's not a button!: {button}"),
    }
}

/// Every value reachable from 0 using at most `max_presses` presses of `buttons`.
fn reachable_numbers(buttons: &[&str]) -> BTreeSet<u64> {
    let mut graph: DiGraphMap<u64, &str> = DiGraphMap::new();
    graph.add_node(0);

    let mut current: BTreeSet<u64> = BTreeSet::new();
    current.insert(0);

    loop {
        let previous_count = graph.node_count();
        let mut next: BTreeSet<u64> = BTreeSet::new();
        for n in &current {
            for button in buttons {
                let mut result = press(*n, button);

                if result > 9999 {
                    result = *n;
                }
                graph.add_edge(*n, result, *button);
                next.insert(result);
            }
        }
        // println!("Starting nodes: {current:?}");
        // println!("Resulting nodes: {next:?}");
        // println!("Total graph nodes: {}", graph.node_count());
        current = next;
        if graph.node_count() == previous_count {
            break;
        }
    }
    // for node in graph.nodes() {
    // println!("{node}");

    graph.nodes().collect()
}

fn main() {
    let input = read_input();
    let buttons: Vec<&str> = input.split_whitespace().collect();
    let nums = reachable_numbers(&buttons);
    let total: u64 = nums.iter().sum();

    println!("{total}");
}

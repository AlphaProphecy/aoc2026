use std::collections::{HashSet, HashMap};
use std::env;
use std::fs::File;
use std::io::{self, Read};

#[derive(Debug)]
struct Node {
    #[allow(dead_code)]
    value: usize,
    edges: HashSet<usize>,
}

impl Node {
    fn new(value: usize) -> Self {
        Node {
            value,
            edges: HashSet::new()
        }
    }
}

#[derive(Debug)]
struct Graph {
    nodes: HashMap<usize, Node>
}

impl Graph {
    fn new() -> Self {
        Graph { nodes: HashMap::new() }
    }

    fn insert_pair(&mut self, from: usize, to: usize) {
        self.insert_direction(from, to);

        self.insert_direction(to, from);
    }

    fn insert_direction(&mut self, from: usize, to: usize) {
        self.nodes
            .entry(from)
            .or_insert_with(move || Node::new(from))
            .edges
            .insert(to);
    }
}

fn line_to_pairs(line: &str) -> Option<Vec<(usize, usize)>> {
    let mut elements = line.split("-");

    let from: usize = elements.next()?.parse::<usize>().ok()?;

    Some(elements
        .next()?
        .split(",")
        .filter_map(|to| to.parse::<usize>().ok())
        .map(move |to| (from, to))
        .collect())
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let filename = &args[1];
    let mut file = File::open(filename)?;

    let mut contents = String::new();

    file.read_to_string(&mut contents)?;

    let mut graph = Graph::new();

    let mut remaining_keys = HashSet::new();
    for line in contents.split("\n") {
        let Some(pairs) = line_to_pairs(line) else {
            continue;
        };

        for (from, to) in pairs {
            remaining_keys.insert(from);
            remaining_keys.insert(to);
            graph.insert_pair(from, to);
        }
    }

    while remaining_keys.len() > 1 {
        let mut to_remove = Vec::new();

        let mut min_connected = 3;
        for key in remaining_keys.clone() {
            let Some(node) = graph.nodes.get(&key) else {
                continue;
            };

            let connected = node.edges.iter().filter(|&to| remaining_keys.contains(&to)).count();
            if connected < min_connected {
                min_connected = connected;
            }

            if connected <= min_connected {
                to_remove.push((key, connected));
            }
        }

        for (key, connected) in to_remove {
            if connected <= min_connected {
                remaining_keys.remove(&key);
            }
        }
    }

    println!("centre node: {}", remaining_keys.iter().next().unwrap());

    Ok(())
}
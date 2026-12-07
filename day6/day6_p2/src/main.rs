use std::collections::hash_map::Entry::Vacant;
use std::collections::{HashMap, HashSet, VecDeque};
use std::env;
use std::fs;
use std::io;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Point {
    x: i64,
    y: i64,
}

#[derive(Debug, Clone, Default)]
struct NeighboursDirectional {
    north: Option<usize>,
    south: Option<usize>,
    east: Option<usize>,
    west: Option<usize>,
}

#[derive(Debug, Clone, Default)]
struct Node {
    edges: HashSet<usize>,
    position: Option<Point>,
    neighbours: NeighboursDirectional,
}

#[derive(Debug, Clone, Default)]
struct Graph {
    nodes: HashMap<usize, Node>,
}

impl Graph {
    fn insert_pair(&mut self, from: usize, to: usize) {
        self.nodes.entry(from).or_default().edges.insert(to);
        self.nodes.entry(to).or_default().edges.insert(from);
    }

    fn distances_from(&self, start: usize) -> HashMap<usize, i64> {
        let mut distances = HashMap::from([(start, 0)]);
        let mut queue = VecDeque::from([start]);
        while let Some(id) = queue.pop_front() {
            let next_distance = distances[&id] + 1;
            for &neighbour in &self.nodes[&id].edges {
                if let Vacant(entry) = distances.entry(neighbour)
                {
                    entry.insert(next_distance);
                    queue.push_back(neighbour);
                }
            }
        }
        distances
    }

    fn local_positions(&self) -> Result<HashMap<usize, Point>, String> {
        let mut corners: Vec<_> = self
            .nodes
            .iter()
            .filter_map(|(&id, node)| (node.edges.len() == 2).then_some(id))
            .collect();
        corners.sort_unstable();
        if corners.len() != 4 {
            return Err("expected a rectangular grid with four corners".into());
        }

        let start = corners[0];
        let distances = self.distances_from(start);
        if distances.len() != self.nodes.len() {
            return Err("graph is disconnected".into());
        }
        let mut other_corners = corners[1..].to_vec();
        other_corners.sort_unstable_by_key(|id| distances[id]);
        let diagonal = other_corners[2];
        if distances[&other_corners[0]] + distances[&other_corners[1]] != distances[&diagonal] {
            return Err("corner distances do not describe a rectangular grid".into());
        }

        let mut start_neighbours: Vec<_> = self.nodes[&start].edges.iter().copied().collect();
        start_neighbours.sort_unstable();
        let first = start_neighbours[0];
        let second = start_neighbours[1];
        let first_distances = self.distances_from(first);
        let x_corners: Vec<_> = other_corners[..2]
            .iter()
            .copied()
            .filter(|id| first_distances[id] + 1 == distances[id])
            .collect();
        if x_corners.len() != 1 {
            return Err("cannot determine the grid directions from the corner".into());
        }
        let x_corner = x_corners[0];
        let y_corner = *other_corners[..2]
            .iter()
            .find(|&&id| id != x_corner)
            .unwrap();
        let width = distances[&x_corner];
        let height = distances[&y_corner];
        if (width + 1) * (height + 1) != self.nodes.len() as i64 {
            return Err("graph does not contain a complete rectangular grid".into());
        }

        let mut positions = HashMap::new();
        let mut occupied = HashMap::new();
        assign_position(&mut positions, &mut occupied, start, Point { x: 0, y: 0 })?;
        assign_position(&mut positions, &mut occupied, first, Point { x: 1, y: 0 })?;
        assign_position(&mut positions, &mut occupied, second, Point { x: 0, y: 1 })?;

        loop {
            let count = positions.len();
            let known: Vec<_> = positions.keys().copied().collect();
            for id in known {
                let point = positions[&id];
                let expected: Vec<_> = [
                    Point {
                        x: point.x - 1,
                        y: point.y,
                    },
                    Point {
                        x: point.x + 1,
                        y: point.y,
                    },
                    Point {
                        x: point.x,
                        y: point.y - 1,
                    },
                    Point {
                        x: point.x,
                        y: point.y + 1,
                    },
                ]
                .into_iter()
                .filter(|p| p.x >= 0 && p.x <= width && p.y >= 0 && p.y <= height)
                .collect();
                let node = &self.nodes[&id];
                if node.edges.len() != expected.len() {
                    return Err(format!("node {id} has an invalid number of neighbours"));
                }
                let known_neighbours: Vec<_> = node
                    .edges
                    .iter()
                    .filter_map(|neighbour| positions.get(neighbour).map(|&p| (*neighbour, p)))
                    .collect();
                if known_neighbours.iter().any(|(_, p)| !expected.contains(p)) {
                    return Err(format!("node {id} has a neighbour in an invalid position"));
                }

                // Complete each square whose two sides from this node are known.
                for (index, &(a, a_pos)) in known_neighbours.iter().enumerate() {
                    for &(b, b_pos) in &known_neighbours[index + 1..] {
                        if (a_pos.x - point.x) * (b_pos.x - point.x)
                            + (a_pos.y - point.y) * (b_pos.y - point.y)
                            != 0
                        {
                            continue;
                        }
                        let shared: Vec<_> = self.nodes[&a]
                            .edges
                            .intersection(&self.nodes[&b].edges)
                            .copied()
                            .filter(|&neighbour| neighbour != id)
                            .collect();
                        if shared.len() != 1 {
                            return Err(format!("cannot complete the square at node {id}"));
                        }
                        let opposite = Point {
                            x: a_pos.x + b_pos.x - point.x,
                            y: a_pos.y + b_pos.y - point.y,
                        };
                        assign_position(&mut positions, &mut occupied, shared[0], opposite)?;
                    }
                }

                // A node with one unknown neighbour has only one direction left.
                let unknown: Vec<_> = node
                    .edges
                    .iter()
                    .filter(|id| !positions.contains_key(id))
                    .collect();
                let open: Vec<_> = expected
                    .iter()
                    .filter(|p| !node.edges.iter().any(|id| positions.get(id) == Some(*p)))
                    .collect();
                if unknown.len() == 1 && open.len() == 1 {
                    assign_position(&mut positions, &mut occupied, *unknown[0], *open[0])?;
                }
            }
            if positions.len() == self.nodes.len() {
                break;
            }
            if positions.len() == count {
                return Err("could not propagate positions across the whole grid".into());
            }
        }

        // Check every node, including nodes assigned on the last pass.
        for (&id, node) in &self.nodes {
            let point = positions[&id];
            let adjacent: HashSet<_> = [
                Point {
                    x: point.x - 1,
                    y: point.y,
                },
                Point {
                    x: point.x + 1,
                    y: point.y,
                },
                Point {
                    x: point.x,
                    y: point.y - 1,
                },
                Point {
                    x: point.x,
                    y: point.y + 1,
                },
            ]
            .iter()
            .filter_map(|p| occupied.get(p).copied())
            .collect();
            if node.edges != adjacent {
                return Err(format!(
                    "node {id} does not have the expected grid neighbours"
                ));
            }
        }
        Ok(positions)
    }

    fn assign_positions(&mut self, anchors: &[(usize, Point)]) -> Result<(), String> {
        let local = self.local_positions()?;
        let &(anchor_id, anchor_position) = anchors.first().ok_or("no known positions supplied")?;
        let &local_anchor = local
            .get(&anchor_id)
            .ok_or_else(|| format!("unknown node {anchor_id}"))?;
        for &(id, _) in anchors {
            if !local.contains_key(&id) {
                return Err(format!("unknown node {id}"));
            }
        }

        let mut candidates = Vec::new();
        for swap in [false, true] {
            for x_sign in [1, -1] {
                for y_sign in [1, -1] {
                    let transform = |point: Point| {
                        let (x, y) = if swap {
                            (point.y, point.x)
                        } else {
                            (point.x, point.y)
                        };
                        Point {
                            x: x * x_sign,
                            y: y * y_sign,
                        }
                    };
                    let origin = transform(local_anchor);
                    let position = |point: Point| {
                        let transformed = transform(point);
                        Point {
                            x: transformed.x - origin.x + anchor_position.x,
                            y: transformed.y - origin.y + anchor_position.y,
                        }
                    };
                    if anchors.iter().all(|&(id, p)| position(local[&id]) == p) {
                        let candidate: HashMap<_, _> =
                            local.iter().map(|(&id, &p)| (id, position(p))).collect();
                        if candidate.values().all(|p| p.x >= 0 && p.y >= 0) {
                            candidates.push(candidate);
                        }
                    }
                }
            }
        }
        if candidates.is_empty() {
            return Err("no orientation matches the known positions".into());
        }
        if candidates.len() != 1 {
            return Err("known positions do not determine a unique orientation".into());
        }
        let positions = candidates.pop().unwrap();
        for (&id, node) in &mut self.nodes {
            let point = positions[&id];
            node.position = Some(point);
            node.neighbours = NeighboursDirectional::default();
            for neighbour in &node.edges {
                let other = positions[neighbour];
                match (other.x - point.x, other.y - point.y) {
                    (0, -1) => node.neighbours.north = Some(*neighbour),
                    (0, 1) => node.neighbours.south = Some(*neighbour),
                    (1, 0) => node.neighbours.east = Some(*neighbour),
                    (-1, 0) => node.neighbours.west = Some(*neighbour),
                    _ => return Err(format!("edge {id}-{neighbour} has an invalid direction")),
                }
            }
        }
        Ok(())
    }
}

fn assign_position(
    positions: &mut HashMap<usize, Point>,
    occupied: &mut HashMap<Point, usize>,
    id: usize,
    point: Point,
) -> Result<(), String> {
    if positions
        .get(&id)
        .is_some_and(|&existing| existing != point)
        || occupied.get(&point).is_some_and(|&existing| existing != id)
    {
        return Err(format!("conflicting position for node {id} at {point:?}"));
    }
    positions.insert(id, point);
    occupied.insert(point, id);
    Ok(())
}

fn parse_graph(contents: &str) -> Result<Graph, String> {
    let mut graph = Graph::default();
    for (index, line) in contents.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let (from, targets) = line
            .split_once('-')
            .ok_or_else(|| format!("invalid line {}", index + 1))?;
        let from = from
            .parse::<usize>()
            .map_err(|_| format!("invalid node on line {}", index + 1))?;
        for target in targets.split(',') {
            let to = target
                .parse::<usize>()
                .map_err(|_| format!("invalid node on line {}", index + 1))?;
            if from == to {
                return Err(format!("self-edge on line {}", index + 1));
            }
            graph.insert_pair(from, to);
        }
    }
    Ok(graph)
}

fn main() -> io::Result<()> {
    let filename = env::args()
        .nth(1)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "provide an input filename"))?;
    let contents = fs::read_to_string(filename)?;
    let mut graph =
        parse_graph(&contents).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    let known_positions = [
        (1, Point { x: 30, y: 47 }),
        (2, Point { x: 59, y: 29 }),
        (3, Point { x: 35, y: 56 }),
    ];
    graph
        .assign_positions(&known_positions)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

    println!("{:?}", graph.nodes.get(&2026).unwrap().position);

    Ok(())
}

use std::env;
use std::fs;
use std::io;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, Copy)]
struct Vector {
    x: i32,
    y: i32,
}

impl Vector {
    fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    fn inverse(&self) -> Self {
        Self { x: -self.x, y: -self.y }
    }
}

#[derive(Clone, Debug)]
struct KnownLocation {
    point: Vector,
    id: String,
    // ids of locations this location is related to
    relations: Vec<String>
}

fn parse_vector_part(s: &str) -> i32 {
    if s.starts_with('+') {
        s.strip_prefix('+').unwrap().parse::<i32>().unwrap()
    } else {
        s.parse::<i32>().unwrap()
    }
}

impl KnownLocation {
    fn from_str(id: String, s: &str) -> Self {
        let parts = s.split(",").collect::<Vec<&str>>();
        let x = parse_vector_part(parts[0]);
        let y = parse_vector_part(parts[1]);

        Self {
            point: Vector::new(x, y),
            id,
            relations: Vec::new(),
        }
    }
}

#[derive(Clone, Debug)]
struct RelativeLocation {
    id: String,
    relative_to: String,
    vector: Vector,
}

impl RelativeLocation {
    fn from_str(id: String, s: &str) -> Self {
        let parts = s.split(" from ").collect::<Vec<&str>>();
        let vector_parts = parts[0].split(",").collect::<Vec<&str>>();
        let x = parse_vector_part(vector_parts[0]);
        let y = parse_vector_part(vector_parts[1]);

        Self {
            id,
            relative_to: parts[1].to_string(),
            vector: Vector::new(x, y),
        }
    }

    fn inverse(&self) -> Self {
        Self {
            id: self.relative_to.clone(),
            relative_to: self.id.clone(),
            vector: self.vector.inverse(),
        }
    }
}

#[derive(Clone, Debug)]
struct BetweenLocation {
    id: String,
    between: (String, String),
}

impl BetweenLocation {
    fn from_str(id: String, s: &str) -> Self {
        let parts = s.split(" and ").collect::<Vec<&str>>();
        Self {
            id,
            between: (parts[0].to_string(), parts[1].to_string()),
        }
    }
}

#[derive(Clone, Debug)]
struct AfterLocation {
    id: String,
    edge: String,
    centre: String,
}

#[derive(Clone, Debug)]
enum Location {
    Known(KnownLocation),
    Relative(RelativeLocation),
    Between(BetweenLocation),
    After(AfterLocation),
}

#[derive(Clone, Debug)]
struct StoredLocation {
    id: String,
    known_location: Option<KnownLocation>,
    relative_locations: Vec<RelativeLocation>,
    between_locations: Vec<BetweenLocation>,
    after_locations: Vec<AfterLocation>,
}

impl StoredLocation {
    fn from_known(id: &str, known_location: KnownLocation) -> Self {
        StoredLocation {
            id: id.to_string(),
            known_location: Some(known_location),
            relative_locations: Vec::new(),
            between_locations: Vec::new(),
            after_locations: Vec::new(),
        }
    }

    fn from_between(id: &str, between_location: BetweenLocation) -> Self {
        StoredLocation {
            id: id.to_string(),
            known_location: None,
            relative_locations: Vec::new(),
            between_locations: vec![between_location],
            after_locations: Vec::new(),
        }
    }

    fn from_relative(id: &str, relative_location: RelativeLocation) -> Self {
        StoredLocation {
            id: id.to_string(),
            known_location: None,
            relative_locations: vec![relative_location.clone()],
            between_locations: Vec::new(),
            after_locations: Vec::new(),
        }
    }

    fn from_after(id: &str, after_location: AfterLocation) -> Self {
        StoredLocation {
            id: id.to_string(),
            known_location: None,
            relative_locations: Vec::new(),
            between_locations: Vec::new(),
            after_locations: vec![after_location],
        }
    }
}

fn find_position_recursive(
    id: &str,
    locations: &HashMap<String, StoredLocation>,
    known_locations: &mut HashMap<String, KnownLocation>,
    current_chain: &mut Vec<String>,
    depth: i32,
) -> Option<Vector> {
    //println!("Finding position for id: {}, depth: {}", id, depth);
    let depth = depth + 1;
    if let Some(kl) = known_locations.get(id) {
        return Some(kl.point);
    }

    let Some(location) = locations.get(id) else {
        return None;
    };

    // Try relative location first
    for relative in &location.relative_locations {
        if current_chain.contains(&relative.relative_to) {
            continue;
        }
        current_chain.push(relative.relative_to.clone());

        let result = find_position_recursive(
            &relative.relative_to,
            locations,
            known_locations,
            current_chain,
            depth,
        );
        current_chain.pop();

        if let Some(pos) = result {
            let new_pos = Vector::new(
                pos.x + relative.vector.x,
                pos.y + relative.vector.y,
            );
            known_locations.insert(id.to_string(), KnownLocation {
                id: id.to_string(),
                point: new_pos,
                relations: Vec::new(),
            });
            return Some(new_pos);
        }
    }

    // Try between location
    for between in &location.between_locations {
        if current_chain.contains(&between.between.0) {
            continue;
        }
        current_chain.push(between.between.0.clone());
        let pos1 = find_position_recursive(
            &between.between.0,
            locations,
            known_locations,
            current_chain,
            depth,
        );
        current_chain.pop();

        if current_chain.contains(&between.between.1) {
            continue;
        }

        current_chain.push(between.between.1.clone());
        let pos2 = find_position_recursive(
            &between.between.1,
            locations,
            known_locations,
            current_chain,
            depth,
        );
        current_chain.pop();

        if let (Some(p1), Some(p2)) = (pos1, pos2) {
            let new_pos = Vector::new(
                (p1.x + p2.x) / 2,
                (p1.y + p2.y) / 2,
            );
            known_locations.insert(id.to_string(), KnownLocation {
                id: id.to_string(),
                point: new_pos,
                relations: Vec::new(),
            });
            return Some(new_pos);
        }
    }

    // Try after location
    for after in &location.after_locations {
        if current_chain.contains(&after.edge) {
            //println!("Already visited edge: {}, skipping to avoid cycle", after.edge);
            continue;
        }
        current_chain.push(after.edge.clone());

        let edge_pos = find_position_recursive(
            &after.edge,
            locations,
            known_locations,
            current_chain,
            depth,
        );
        current_chain.pop();

        if current_chain.contains(&after.centre) {
            //println!("Already visited centre: {}, skipping to avoid cycle", after.centre);
            continue;
        }

        current_chain.push(after.centre.clone());
        let centre_pos = find_position_recursive(
            &after.centre,
            locations,
            known_locations,
            current_chain,
            depth,
        );
        current_chain.pop();

        if let (Some(edge_pos), Some(centre_pos)) = (edge_pos, centre_pos) {
            let new_pos = Vector::new(
                centre_pos.x + (centre_pos.x - edge_pos.x),
                centre_pos.y + (centre_pos.y - edge_pos.y),
            );
            known_locations.insert(id.to_string(), KnownLocation {
                id: id.to_string(),
                point: new_pos,
                relations: Vec::new(),
            });
            return Some(new_pos);
        }
    }

    if let Some(kl) = known_locations.get(id) {
        return Some(kl.point);
    }

    None
}

fn main() -> io::Result<()> {
    let filename = env::args()
        .nth(1)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "provide an input filename"))?;

    let contents = fs::read_to_string(filename)?;

    let mut locations: HashMap<String, StoredLocation> = HashMap::new();
    let mut known_locations: HashMap<String, KnownLocation> = HashMap::new();

    for line in contents.lines() {
        let parts = line.split(" is ");
        let id = parts.clone().nth(0).unwrap();

        let sub_parts = parts.clone().nth(1).unwrap().split(" ").collect::<Vec<&str>>();
        match sub_parts[0] {
            "at" => {
                let known_location = KnownLocation::from_str(id.to_string(), &sub_parts[1]);
                known_locations.insert(id.to_string(), known_location.clone());
                locations.entry(id.to_string()).and_modify(
                    |stored| {
                        stored.known_location = Some(known_location.clone());
                    }
                ).or_insert(StoredLocation::from_known(id, known_location));
            },
            "between" => {
                let between_location = BetweenLocation::from_str(id.to_string(), &sub_parts[1..].join(" "));
                locations.entry(id.to_string()).and_modify(
                    |stored| {
                        stored.between_locations.push(between_location.clone());
                    }
                ).or_insert(StoredLocation::from_between(id, between_location.clone()));

                for (id, edge) in [(&between_location.between.0, &between_location.between.1), (&between_location.between.1, &between_location.between.0)] {
                    let after_location =  AfterLocation {
                        id: id.clone(),
                        edge: edge.clone(),
                        centre: between_location.clone().id
                    };

                    locations.entry(id.clone()).and_modify(
                        |stored| {
                            stored.after_locations.push(after_location.clone())
                        }
                    ).or_insert(StoredLocation::from_after(id, after_location.clone()));
                }
            },
            _ => {
                let relative_location = RelativeLocation::from_str(id.to_string(), &sub_parts[0..].join(" "));
                locations.entry(id.to_string()).and_modify(
                    |stored| {
                        stored.relative_locations.push(relative_location.clone());
                    }
                ).or_insert(StoredLocation::from_relative(id, relative_location.clone()));

                locations.entry(relative_location.relative_to.clone()).and_modify(
                    |stored| {
                        stored.relative_locations.push(relative_location.inverse());
                    }
                ).or_insert(StoredLocation::from_relative(&relative_location.relative_to.clone(), relative_location.inverse()));
            },
        }
    }

    let starting_point = "SHOVEL";

    let mut previous_previous_known_locations_count = 0;

    let mut target_position = None;
    println!("Inital Known locations count: {}", known_locations.len());
    while target_position.is_none() && previous_previous_known_locations_count < known_locations.len() {
        previous_previous_known_locations_count = known_locations.len();
        target_position = find_position_recursive(
            starting_point,
            &locations,
            &mut known_locations,
            &mut vec!["X".to_string()],
            0
        );
    }

    if let Some(pos) = target_position {
        println!("Found position for {}: ({}, {})", starting_point, pos.x, pos.y);
    } else {
        println!("Could not find position for {}", starting_point);
    }

    Ok(())
}

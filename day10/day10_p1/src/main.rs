use std::collections::BinaryHeap;
use std::collections::HashMap;
use std::collections::HashSet;
use std::env;
use std::fmt;
use std::fs;
use std::io;

#[derive(Hash, Eq, PartialEq, Debug, Clone, Copy)]
struct Point {
    x: i64,
    y: i64,
}

impl Point {
    fn get_vector_to(&self, other: &Point) -> Vector {
        Vector {
            x: other.x - self.x,
            y: other.y - self.y,
        }
    }
}

#[derive(Debug, Clone, Hash)]
struct PathNode {
    position: Point,
    previous: Option<Box<PathNode>>,
    cost: i64,
    steps: i64,
}

impl Eq for PathNode {}

impl Ord for PathNode {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.cost.cmp(&self.cost)
    }
}

impl PartialOrd for PathNode {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for PathNode {
    fn eq(&self, other: &Self) -> bool {
        self.cost == other.cost
    }
}

#[derive(Hash, Eq, PartialEq, Debug, Clone, Copy)]
struct Vector {
    x: i64,
    y: i64,
}

#[derive(Debug, Clone, Hash, Eq, PartialEq)]
struct Robot {
    position: Point,
    moves: Vec<Vector>,
}

#[derive(Hash, Eq, PartialEq, Debug, Clone)]
enum Object {
    Crystal,
    Shelter,
    Robot(Robot),
    Path,
}

impl Object {
    fn new(c: char, position: Point) -> Option<Object> {
        match c {
            '#' => Some(Object::Crystal),
            'S' => Some(Object::Shelter),
            '@' => Some(Object::Robot(Robot {
                position,
                moves: Vec::new(),
            })),
            '.' => Some(Object::Path),
            _ => None,
        }
    }

    fn to_char(&self) -> char {
        match self {
            Object::Crystal => '#',
            Object::Shelter => 'S',
            Object::Robot(_) => '@',
            Object::Path => '.',
        }
    }
}

#[derive(Debug, Clone)]
struct Map {
    /// Mapping from points to traces on the map, if not present the point is damaged (represented by '.')
    data: HashMap<Point, Object>,
    robots: Vec<Robot>,
    shelters: Vec<Point>,
    x_min: i64,
    x_bound: i64,
    y_min: i64,
    y_bound: i64,
}

impl Map {
    fn from_str(text: &str) -> Map {
        let mut data = HashMap::new();
        let mut x_bound = 0;
        let mut y_bound = 0;

        let mut robots = Vec::new();
        let mut shelters = Vec::new();

        for (y, line) in text.lines().enumerate() {
            for (x, c) in line.chars().enumerate() {
                let point = Point {
                    x: x as i64,
                    y: y as i64,
                };
                if let Some(object) = Object::new(c, point) {
                    match object {
                        Object::Robot(ref robot) => robots.push(robot.clone()),
                        Object::Shelter => shelters.push(point),
                        _ => {}
                    }
                    data.insert(point, object);
                }
                x_bound = x_bound.max(x as i64);
            }
            y_bound = y_bound.max(y as i64);
        }

        Map {
            data,
            robots,
            shelters,
            x_min: 0,
            x_bound,
            y_min: 0,
            y_bound,
        }
    }

    fn neighbors(&self, point: Point, filter_robots: bool) -> Vec<Point> {
        let mut neighbors = Vec::new();
        let deltas = [(-1, 0), (1, 0), (0, -1), (0, 1)];
        for (dx, dy) in deltas.iter() {
            let neighbour = Point {
                x: point.x + dx,
                y: point.y + dy,
            };
            if !(neighbour.x >= self.x_min && neighbour.x <= self.x_bound && neighbour.y >= self.y_min && neighbour.y <= self.y_bound) {
                continue;
            }

            match self.data.get(&neighbour) {
                None | Some(Object::Crystal) => continue,
                Some(Object::Robot(_)) if filter_robots => continue,
                _ => {}
            }
            neighbors.push(neighbour);
        }
        neighbors
    }

    fn display_section(&self) {
        for y in self.y_min-1..=self.y_bound+1 {
            for x in self.x_min-1..=self.x_bound+1 {
                let point = Point { x, y };
                let c = match self.data.get(&point) {
                    Some(object) => object.to_char(),
                    None => '#',
                };
                print!("{}", c);
            }
            println!();
        }
    }
}

impl fmt::Display for Map {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for y in 0..=self.y_bound {
            for x in 0..=self.x_bound {
                let point = Point { x, y };
                let c = match self.data.get(&point) {
                    Some(object) => object.to_char(),
                    None => '#',
                };
                write!(f, "{}", c)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

fn heuristic(a: Point, b: Point) -> i64 {
    (a.x - b.x).abs() + (a.y - b.y).abs()
}

fn find_path_a_star_with_cap(start: Point, goal: Point, map: &Map, cap: Option<i64>) -> Option<Vec<Point>> {
    let mut open = BinaryHeap::new();
    let mut best_steps = HashMap::new();

    let initial_cost = heuristic(start, goal);
    if cap.is_some_and(|limit| initial_cost > limit) {
        return None;
    }

    open.push(PathNode {
        position: start,
        previous: None,
        steps: 0,
        cost: initial_cost,
    });
    best_steps.insert(start, 0);

    while let Some(current) = open.pop() {
        // Ignore an older heap entry if a shorter route was found.
        if current.steps > best_steps[&current.position] {
            continue;
        }

        if current.position == goal {
            let mut path = Vec::new();
            let mut node = Some(current);

            while let Some(n) = node {
                path.push(n.position);
                node = n.previous.map(|previous| *previous);
            }

            path.reverse();
            return Some(path);
        }

        for neighbour in map.neighbors(current.position, true) {
            let steps = current.steps + 1;
            let cost = steps + heuristic(neighbour, goal);

            if cap.is_some_and(|limit| cost > limit) {
                continue;
            }

            if best_steps.get(&neighbour).is_some_and(|&best| steps >= best) {
                continue;
            }

            best_steps.insert(neighbour, steps);
            open.push(PathNode {
                position: neighbour,
                previous: Some(Box::new(current.clone())),
                steps,
                cost,
            });
        }
    }

    None
}

fn split_map_into_sections(map: &Map) -> Vec<Map> {
    let mut sections = Vec::new();
    // Implement logic to split the map into connected sections

    let mut visited = HashSet::new();
    let mut to_visit = HashSet::new();

    for y in 0..=map.y_bound {
        for x in 0..=map.x_bound {
            let point = Point { x, y };
            match map.data.get(&point) {
                Some(Object::Crystal) => continue,
                _ => {}
            }
            to_visit.insert(point);
        }
    }

    while !to_visit.is_empty() {
        let &start = to_visit.iter().next().unwrap();
        let mut section = Map {
            x_bound: map.x_bound,
            y_bound: map.y_bound,
            x_min: 0,
            y_min: 0,
            data: HashMap::new(),
            robots: Vec::new(),
            shelters: Vec::new(),
        };
        let mut stack = vec![start];
        while let Some(point) = stack.pop() {
            if visited.contains(&point) {
                continue;
            }
            visited.insert(point);
            to_visit.remove(&point);
            if let Some(obj) = map.data.get(&point) {
                section.data.insert(point, obj.clone());
                match obj {
                    Object::Robot(robot) => section.robots.push(robot.clone()),
                    Object::Shelter => section.shelters.push(point),
                    _ => {}
                }
            }
            for neighbour in map.neighbors(point, false) {
                if !visited.contains(&neighbour) {
                    stack.push(neighbour);
                }
            }
        }

        // Recalculate the bounds of the section based on the points it contains
        let mut min_x = map.x_bound;
        let mut min_y = map.y_bound;
        let mut max_x = 0;
        let mut max_y = 0;

        for point in section.data.keys() {
            if point.x < min_x {
                min_x = point.x;
            }
            if point.y < min_y {
                min_y = point.y;
            }
            if point.x > max_x {
                max_x = point.x;
            }
            if point.y > max_y {
                max_y = point.y;
            }
        }

        section.x_bound = max_x;
        section.y_bound = max_y;
        section.x_min = min_x;
        section.y_min = min_y;

        sections.push(section);
    }

    sections
}

fn create_combination_lists(robots: &[Robot], shelters: &[Point]) -> impl Iterator<Item = Vec<(Robot, Point)>> {
    fn generate(
        robots: &[Robot],
        shelters: &[Point],
        used: &mut [bool],
        current: &mut Vec<(Robot, Point)>,
        combinations: &mut Vec<Vec<(Robot, Point)>>,
    ) {
        if current.len() == robots.len() {
            combinations.push(current.clone());
            return;
        }

        let robot = &robots[current.len()];
        for (index, &shelter) in shelters.iter().enumerate() {
            if used[index] {
                continue;
            }
            used[index] = true;
            current.push((robot.clone(), shelter));
            generate(robots, shelters, used, current, combinations);
            current.pop();
            used[index] = false;
        }
    }

    let mut combinations = Vec::new();
    generate(
        robots,
        shelters,
        &mut vec![false; shelters.len()],
        &mut Vec::new(),
        &mut combinations,
    );
    combinations.sort_by_cached_key(|combination| {
        combination.iter().map(|(robot, shelter)| heuristic(robot.position, *shelter)).sum::<i64>()
    });
    combinations.into_iter()
}

fn main() -> io::Result<()> {
    let filename = env::args()
        .nth(1)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "provide an input filename"))?;

    let contents = fs::read_to_string(filename)?;


    let maps = contents.split("\n\n").map(|s| Map::from_str(s)).collect::<Vec<_>>();

    let mut best_scores = Vec::new();
    for map in maps {
        let sections = split_map_into_sections(&map);

        // For each section find the smallest soloution so all robots can reach a shelter

        let mut map_total_best_score = None;
        for (index, section) in sections.iter().enumerate() {
            // Find the smallest solution so all robots can reach a shelter within this section
            // create all combinations of robots to shelters, ordered by heuristic to start
            if section.robots.len() > section.shelters.len() {
                eprintln!("Section {index} has more robots than shelters");
                continue;
            }

            let mut best_score = None;
            for combination in create_combination_lists(&section.robots, &section.shelters) {
                let Some(score) = combination.iter()
                    .map(|(robot, shelter)| {
                        find_path_a_star_with_cap(robot.position, *shelter, section, best_score)
                            .map(|path| path.len().saturating_sub(1) as i64)
                    })
                    .sum::<Option<i64>>()
                else {
                    continue;
                };

                if best_score.is_none() || score < best_score.unwrap() {
                    best_score = Some(score);
                }
                //println!("  {score}: {combination:?}");
            }
            if let Some(score) = best_score {
                map_total_best_score = Some(map_total_best_score.unwrap_or(0) + score);
            }
        }

        if let Some(score) = map_total_best_score {
            best_scores.push(score);
        }
    }

    println!("Total {:?}", best_scores.iter().copied().reduce(|a, b| a * b));

    Ok(())
}

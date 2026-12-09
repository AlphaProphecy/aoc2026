use std::collections::HashMap;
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

#[derive(Hash, Eq, PartialEq, Debug, Clone, Copy)]
struct Vector {
    x: i64,
    y: i64,
}

impl Vector {
    // Order is important for matching vectors to traces correctly.
    fn all() -> [Vector; 4] {
        [
            Vector { x: -1, y: 0 },
            Vector { x: 1, y: 0 },
            Vector { x: 0, y: -1 },
            Vector { x: 0, y: 1 },
        ]
    }

    fn inverse(&self) -> Vector {
        Vector {
            x: -self.x,
            y: -self.y,
        }
    }
}

#[derive(Hash, Eq, PartialEq, Debug, Clone, Copy)]
enum Trace {
    Vertical,
    Horizontal,
    F,
    Seven,
    L,
    J,
    Obstruction,
}

impl Trace {
    fn from_char(c: char) -> Option<Trace> {
        match c {
            '|' => Some(Trace::Vertical),
            '-' => Some(Trace::Horizontal),
            'F' => Some(Trace::F),
            '7' => Some(Trace::Seven),
            'L' => Some(Trace::L),
            'J' => Some(Trace::J),
            '#' => Some(Trace::Obstruction),
            _ => None,
        }
    }

    fn to_char(&self) -> char {
        match self {
            Trace::Vertical => '|',
            Trace::Horizontal => '-',
            Trace::F => 'F',
            Trace::Seven => '7',
            Trace::L => 'L',
            Trace::J => 'J',
            Trace::Obstruction => '#',
        }
    }

    fn to_vectors(&self) -> Option<[Vector; 2]> {
        match self {
            Trace::Vertical => Some([Vector { x: 0, y: -1 }, Vector { x: 0, y: 1 }]),
            Trace::Horizontal => Some([Vector { x: -1, y: 0 }, Vector { x: 1, y: 0 }]),
            Trace::F => Some([Vector { x: 1, y: 0 }, Vector { x: 0, y: 1 }]),
            Trace::Seven => Some([Vector { x: -1, y: 0 }, Vector { x: 0, y: 1 }]),
            Trace::L => Some([Vector { x: 1, y: 0 }, Vector { x: 0, y: -1 }]),
            Trace::J => Some([Vector { x: -1, y: 0 }, Vector { x: 0, y: -1 }]),
            Trace::Obstruction => None,
        }
    }

    fn from_vectors(vectors: [Vector; 2]) -> Option<Trace> {
        match vectors {
            [Vector { x: 0, y: -1 }, Vector { x: 0, y: 1 }] => Some(Trace::Vertical),
            [Vector { x: -1, y: 0 }, Vector { x: 1, y: 0 }] => Some(Trace::Horizontal),
            [Vector { x: 1, y: 0 }, Vector { x: 0, y: 1 }] => Some(Trace::F),
            [Vector { x: -1, y: 0 }, Vector { x: 0, y: 1 }] => Some(Trace::Seven),
            [Vector { x: 1, y: 0 }, Vector { x: 0, y: -1 }] => Some(Trace::L),
            [Vector { x: -1, y: 0 }, Vector { x: 0, y: -1 }] => Some(Trace::J),
            _ => None,
        }
    }

    fn print_time(&self) -> i64 {
        match self {
            Trace::Vertical => 2,
            Trace::Horizontal => 3,
            Trace::F => 5,
            Trace::Seven => 7,
            Trace::L => 11,
            Trace::J => 13,
            Trace::Obstruction => 0,
        }
    }
}

#[derive(Debug)]
struct Map {
    /// Mapping from points to traces on the map, if not present the point is damaged (represented by '.')
    data: HashMap<Point, Trace>,
    x_bound: i64,
    y_bound: i64,
}

impl Map {
    fn from_string(s: &str) -> Map {
        let mut data = HashMap::new();
        for (y, line) in s.lines().enumerate() {
            for (x, c) in line.chars().enumerate() {
                let point = Point {
                    x: x as i64,
                    y: y as i64,
                };
                let Some(trace) = Trace::from_char(c) else {
                    continue;
                };
                data.insert(point, trace);
            }
        }
        let x_bound = s
            .lines()
            .next()
            .map_or(0, |line| line.chars().count() as i64);
        let y_bound = s.lines().count() as i64;
        Map {
            data,
            x_bound,
            y_bound,
        }
    }

    fn is_on_boundary(&self, point: &Point) -> bool {
        point.x == 0 || point.y == 0 || point.x == self.x_bound - 1 || point.y == self.y_bound - 1
    }

    fn is_in_bounds(&self, point: &Point) -> bool {
        point.x >= 0 && point.x < self.x_bound && point.y >= 0 && point.y < self.y_bound
    }

    fn corners(&self) -> [Point; 4] {
        [
            Point { x: 0, y: 0 },
            Point {
                x: 0,
                y: self.y_bound - 1,
            },
            Point {
                x: self.x_bound - 1,
                y: 0,
            },
            Point {
                x: self.x_bound - 1,
                y: self.y_bound - 1,
            },
        ]
    }

    fn get_available_vectors(&self, point: &Point) -> Vec<Vector> {
        let mut available_vectors = Vec::new();
        let mut connected_vectors = Vec::new();

        for vector in Vector::all() {
            let new_point = Point {
                x: point.x + vector.x,
                y: point.y + vector.y,
            };
            if !self.is_in_bounds(&new_point) {
                continue;
            }

            let Some(trace) = self.data.get(&new_point) else {
                available_vectors.push(vector);
                continue;
            };

            let Some(vectors) = trace.to_vectors() else {
                continue;
            };

            if !vectors.contains(&vector.inverse()) {
                continue;
            }

            connected_vectors.push(vector);
            available_vectors.push(vector);
        }

        // If we don't have exactly two connected vectors, return all available vectors.
        if connected_vectors.len() != 2 {
            return available_vectors;
        }

        connected_vectors
    }

    fn try_figure_out_trace(&self, point: &Point) -> Option<Trace> {
        let available_vectors = self.get_available_vectors(point);
        if available_vectors.len() != 2 {
            return None;
        }

        Trace::from_vectors([available_vectors[0], available_vectors[1]])
    }

    fn get_trace(&self, point: &Point) -> Option<&Trace> {
        self.data.get(point)
    }

    fn get_adjacent_points(&self, point: &Point) -> Vec<Point> {
        let mut adjacent_points = Vec::new();
        for vector in Vector::all() {
            let new_point = Point {
                x: point.x + vector.x,
                y: point.y + vector.y,
            };
            if self.is_in_bounds(&new_point) {
                adjacent_points.push(new_point);
            }
        }
        adjacent_points
    }

    fn set_trace(&mut self, point: Point, trace: Option<Trace>) {
        match trace {
            Some(trace) => self.data.insert(point, trace),
            None => self.data.remove(&point),
        };
    }

    fn update_point_recursive(&mut self, point: &Point, updated_count: &mut usize) -> usize {
        if self.get_trace(&point).is_none() {
            let Some(trace) = self.try_figure_out_trace(&point) else {
                return *updated_count;
            };

            self.set_trace(point.clone(), Some(trace));

            *updated_count += 1;
        }

        // Update adjacent points to reflect the new trace if possible.
        let mut updated_points = Vec::new();
        for (adjacent_point, adjacent_trace) in self
            .get_adjacent_points(point)
            .iter()
            .filter(|p| p != &point)
            .filter(|p| self.get_trace(p).is_none())
            .filter_map(|p| self.try_figure_out_trace(p).map(|t| (p.clone(), Some(t))))
        {
            updated_points.push((adjacent_point, adjacent_trace));
        }

        for (point, trace) in updated_points.clone() {
            self.set_trace(point, trace);
            *updated_count += 1;
        }

        for (point, _) in updated_points {
            *updated_count += self.update_point_recursive(&point, updated_count);
        }

        *updated_count
    }

    fn print_time(&self) -> i64 {
        self.data.iter().fold(0, |acc, (point, trace) | {
            //println!("Point: ({}, {}), Trace time: {}", point.x, point.y, trace.print_time());
            acc + trace.print_time() * (1 + point.x * 1000 + point.y)
        })
    }
}

impl fmt::Display for Map {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for y in 0..self.y_bound {
            for x in 0..self.x_bound {
                let point = Point { x, y };
                let c = match self.data.get(&point) {
                    Some(trace) => trace.to_char(),
                    _ => '.',
                };
                write!(f, "{}", c)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

fn main() -> io::Result<()> {
    let filename = env::args()
        .nth(1)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "provide an input filename"))?;

    let contents = fs::read_to_string(filename)?;

    let mut map = Map::from_string(&contents);

    // fill Corners
    for corner in map.corners() {
        map.update_point_recursive(&corner, &mut 0);
    }

    let mut updated_count = 1;
    while updated_count > 0 {
        updated_count = 0;
        let points: Vec<Point> = map.data.keys().copied().collect();
        for point in points {
            updated_count += map.update_point_recursive(&point, &mut 0);
        }
    }

    println!("{}",  map.print_time());

    Ok(())
}

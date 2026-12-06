use std::env;
use std::fs::File;
use std::io::{self, Read};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug)]
struct Point {
    x: i32,
    y: i32
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let filename = &args[1];
    let mut file = File::open(filename)?;

    let mut contents = String::new();

    file.read_to_string(&mut contents)?;


    let points: Vec<Point> = contents
        .split("\n")
        .zip(0..i32::MAX)
        .map(
            |(a, y)|
                a.split("").filter(|b| !b.is_empty())
                    .zip(0..i32::MAX)
                    .filter(|(b, _)| *b == "#")
                    .map(move |(_, x)| Point { x, y })
        )
        .flatten()
        .collect();

    let mut max = 0;

    let mut point_map: HashMap<i32, HashSet<i32>> = HashMap::new();
    for Point { x, y }in &points {
        point_map
            .entry(*y)
            .or_default()
            .insert(*x);

        if *x > max {
            max = *x;
        }

        if *y > max {
            max = *y;
        }
    }

    let mut squares = 0;

    for first in &points {
        for second in &points {
            let delta = (second.x - first.x, second.y - first.y);

            if delta == (0, 0) {
                continue;
            }

            let candidate_point_1 = rotate_by_90(first, delta);

            if !check_point_exists(&point_map, candidate_point_1) {
                continue;
            }

            let candidate_point_2 = rotate_by_90(second, delta);

            if !check_point_exists(&point_map, candidate_point_2) {
                continue;
            }

            squares += 1;
        }
    }

    println!("{:?}", squares);
    Ok(())
}

fn rotate_by_90(point: &Point, delta: (i32, i32)) -> Point {
    Point {
        x: point.x + delta.1,
        y: point.y - delta.0,
    }
}

fn check_point_exists(point_map: &HashMap<i32, HashSet<i32>>, point: Point) -> bool {
    let Some(side_row) = point_map.get(&point.y) else {
        return false;
    };

    return side_row.contains(&point.x)
}
use std::env;
use std::fs::File;
use std::io::{self, Read};
use std::collections::{HashMap, HashSet};

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let filename = &args[1];
    let mut file = File::open(filename)?;

    let mut contents = String::new();

    file.read_to_string(&mut contents)?;


    let points: Vec<(usize, usize)> = contents
        .split("\n")
        .zip(0..usize::MAX)
        .map(
            |(a, line)|
                a.split("").filter(|b| !b.is_empty())
                    .zip(0..usize::MAX)
                    .filter(|(b, _)| *b == "#")
                    .map(move |(_, x)| (x, line))
        )
        .flatten()
        .collect();

    let mut max = 0;

    let mut point_map: HashMap<usize, HashSet<usize>> = HashMap::new();
    for (x, y) in points {
        point_map
            .entry(y)
            .or_default()
            .insert(x);

        if x > max {
            max = x;
        }

        if y > max {
            max = y;
        }
    }

    let mut squares = 0;

    for (&y, row) in &point_map {
        for &x in row {
            for &x2 in row.iter().filter(|x2| **x2 > x) {
                let side_y = y + x2 - x;

                if side_y > max {
                    continue;
                }

                let Some(side_row) = point_map.get(&side_y) else {
                    continue;
                };

                if !side_row.contains(&x) || !side_row.contains(&x2) {
                    continue;
                }

                squares += 1;
            }
        }
    }

    println!("{:?}", squares);
    Ok(())
}
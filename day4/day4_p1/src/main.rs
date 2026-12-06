use std::env;
use std::fs::File;
use std::io::{self, Read};
use itertools::Itertools;

#[derive(Clone, Copy, PartialEq, Debug, Eq, Hash)]
enum Colour {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet
}

impl Colour {
    fn from_str(s: char) -> Option<Colour> {
        match s {
            'r'  => Some(Colour::Red),
            'o' => Some(Colour::Orange),
            'y' => Some(Colour::Yellow),
            'g' => Some(Colour::Green),
            'b' => Some(Colour::Blue),
            'v' => Some(Colour::Violet),
            '?' => None,
            _ => panic!("Unknown colour {}", s)
        }
    }
}

#[derive(Debug)]
struct Parabola {
    colours: Vec<Colour>,
    parabola: Vec<Option<Colour>>,
    length: usize,
}

impl Parabola {
    fn from_row(row: impl Iterator<Item=char>) -> Parabola {
        let parabola: Vec<Option<Colour>> = row.map(|c| Colour::from_str(c)).collect();

        let colours: Vec<Colour> = parabola.iter().filter_map(|&c| c).unique().collect();
        let length = parabola.len();

        Parabola { colours, parabola, length }
    }
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let filename = &args[1];
    let mut file = File::open(filename)?;

    let mut contents = String::new();

    file.read_to_string(&mut contents)?;

    let rows = contents
        .split("\n")
        .filter(|row| !row.is_empty())
        .map(
            |row| row
                .chars()
                .filter(|cell| !cell.is_whitespace())
        )
        .map(Parabola::from_row);

    let mut count = 0;

    for row in rows {
        // Simple case: only 1 or 0 distinct colours in the row
        if row.colours.len() <= 1 {
            count += 1;
            continue;
        }

        let mut found = false;

        'outer: for length in row.colours.len()..=row.length {
            for perm in   std::iter::repeat(row.colours.iter().copied())
                .take(length)
                .multi_cartesian_product()
                .filter(|perm| perm.iter().unique().count() == row.colours.len())
            {
                let mut index = 0;
                let permutation_length = perm.len();
                loop {
                    let Some(candidate_colour) = perm.get(index  % permutation_length) else {
                        break;
                    };

                    if index >= row.length {
                        break;
                    }

                    let next = &row.parabola[index];

                    if next.is_some() && *candidate_colour != next.unwrap() {
                        break;
                    }

                    if index == row.length - 1 {
                        found = true;
                        count += length;
                        break 'outer;
                    }

                    index += 1;
                }
            }
        }

        if !found {
            println!("No valid permutation found for row: {:?}", row.parabola);
        }
    }


    println!("Count: {}", count);
    Ok(())
}
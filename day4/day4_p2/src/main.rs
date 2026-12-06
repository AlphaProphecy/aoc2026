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

fn shortest_period(row: &Parabola) -> usize {
    if row.colours.len() <= 1 {
        return 1;
    }

    for length in row.colours.len()..=row.length {
        let mut slots = vec![None; length];
        let mut valid = true;

        for (index, &colour) in row.parabola.iter().enumerate() {
            if let Some(colour) = colour {
                let slot = &mut slots[index % length];
                if slot.is_some() && *slot != Some(colour) {
                    valid = false;
                    break;
                }
                *slot = Some(colour);
            }
        }

        if valid {
            return length;
        }
    }

    unreachable!("The full row length is always a valid period")
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let filename = &args[1];
    let mut file = File::open(filename)?;

    let mut contents = String::new();

    file.read_to_string(&mut contents)?;


    let rows = Parabola::from_row(contents
        .chars().filter(|c| !c.is_whitespace() || !c.is_ascii()));

    let mut count = 0;

    for row in std::iter::once(rows) {
        println!("length: {}", row.length);
        count += shortest_period(&row);
    }


    println!("Count: {}", count);
    Ok(())
}

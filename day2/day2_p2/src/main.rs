use std::env;
use std::fs::File;
use std::io::{self, Read};

#[derive(PartialEq)]
enum Colour {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet
}

impl Colour {
    fn from_text(char: &str) -> Self {
        match char {
           "r" => Colour::Red,
           "o" => Colour::Orange,
           "y" => Colour::Yellow,
           "g" => Colour::Green,
           "b" => Colour::Blue,
           "v" => Colour::Violet,
           _ => panic!("unknown colour value: {}", char)
        }
    }

    fn next(&self) -> Self {
        match self {
            Colour::Red => Colour::Orange,
            Colour::Orange => Colour::Yellow,
            Colour::Yellow => Colour::Green,
            Colour::Green => Colour::Blue,
            Colour::Blue => Colour::Violet,
            Colour::Violet => Colour::Red
        }
    }

    fn value(&self) -> usize {
        match self {
            Colour::Red => 0,
            Colour::Orange => 5,
            Colour::Yellow => 4,
            Colour::Green => 3,
            Colour::Blue => 2,
            Colour::Violet => 1,
        }
    }
}



struct State {
    current: Colour,
    distance: usize,
}

impl State {
    fn next(&mut self) -> &mut State {
        self.distance += 1;
        self.current = self.current.next();
        self
    }
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let filename = &args[1];
    let mut file = File::open(filename)?;

    let mut contents = String::new();
    file.read_to_string(&mut contents)?;

    let mut state = State {
        current: Colour::Red,
        distance: 0
    };

    let mut colours = contents
        .split("")
        .filter(|a| !(a.is_empty()))
        .map(|a| Colour::from_text(a))
        .collect::<Vec<Colour>>();

    colours.sort_by(|a, b| a.value().cmp(&b.value()));

    for waypoint in colours.iter() {
        while &state.next().current != waypoint {
        }
    }

    println!("{}", state.distance);
    Ok(())
}
use std::collections::HashSet;
use std::env;
use std::fs::File;
use std::io::{self, Read};
use std::ops::Div;

#[derive(Debug, Clone, Copy)]
enum Operation {
    Insert(i32),
    Multiply(i32),
    Divide(i32),
    Replace((i32, i32)),
    Oct,
    Backspace,
}

impl Operation {
    fn operate(&self, value: i32) -> i32 {
        match self {
            Operation::Insert(input) => insert(value, *input),
            Operation::Multiply(input) => value * *input,
            Operation::Divide(input) => value.div(*input),
            Operation::Replace((initial, replacement)) =>
                combine_integer_parts(
                    get_integer_parts(value)
                        .into_iter()
                        .map(|a| if a == *initial { *replacement } else { a })
                ),
            Operation::Oct => {
                let mut power = 0;
                let mut result = 0;
                let mut current = value;
                while current != 0 {
                    result += (current % 8) * (10 as i32).pow(power);
                    current = current / 8;
                    power += 1;
                }

                result
            },
            Operation::Backspace => {
                let mut parts = get_integer_parts(value);
                parts.pop();
                combine_integer_parts(parts.into_iter())
            },
        }
    }
}

impl std::str::FromStr for Operation {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let text = input
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .ok_or_else(|| format!("invalid operation token: {input}"))?;

        match text {
            "bksp" => Ok(Self::Backspace),
            "oct" => Ok(Self::Oct),
            _ => {
                if let Some((from, to)) = text.split_once("->") {
                    let from = from.parse::<i32>()
                        .map_err(|e| format!("invalid replacement in {input}: {e}"))?;
                    let to = to.parse::<i32>()
                        .map_err(|e| format!("invalid replacement in {input}: {e}"))?;
                    Ok(Self::Replace((from, to)))
                } else if let Some(value) = text.strip_prefix('/') {
                    Ok(Self::Divide(value.parse::<i32>()
                        .map_err(|e| format!("invalid division in {input}: {e}"))?))
                } else if let Some(value) = text.strip_prefix('*') {
                    Ok(Self::Multiply(value.parse::<i32>()
                        .map_err(|e| format!("invalid multiplication in {input}: {e}"))?))
                } else {
                    Ok(Self::Insert(text.parse::<i32>()
                        .map_err(|e| format!("invalid operation in {input}: {e}"))?))
                }
            }
        }
    }
}

fn accumulate_place_value(base: u32) -> impl Fn(i32, (usize, i32)) -> i32 {
    move |acc, (index, value)| acc + (base.pow(index as u32) as i32) * value
}

fn insert(initial: i32, input: i32) -> i32 {
    if initial == 0 {
        return input;
    }

    let mut parts = get_integer_parts(initial);
    parts.push(input);
    combine_integer_parts(parts.into_iter())
}

fn get_integer_parts(mut value: i32) -> Vec<i32> {
    if value == 0 {
        return vec![0];
    }

    let mut parts = Vec::new();

    while value != 0 {
        parts.insert(0, value % 10);
        value = value / 10;
    }

    parts
}

fn combine_integer_parts(parts: impl DoubleEndedIterator<Item = i32>) -> i32 {
    parts
        .rev()
        .enumerate()
        .fold(0, accumulate_place_value(10))
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let filename = &args[1];
    let mut file = File::open(filename)?;

    let mut contents = String::new();

    file.read_to_string(&mut contents)?;

    let operations = contents
        .split_whitespace()
        .map(str::parse::<Operation>)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;

    let mut known_values: HashSet<i32> = HashSet::new();
    let mut unknown_values: HashSet<i32> = HashSet::new();

    unknown_values.insert(0);

    while !unknown_values.is_empty() {
        for value in unknown_values.clone() {
            for op in &operations {
                let result = op.operate(value);
                if result <= 9999 &&!known_values.contains(&result) {
                    unknown_values.insert(result);
                }
            }
            known_values.insert(value);
        }
        unknown_values.retain(|v| !known_values.contains(v));
    }

    let sum = known_values.iter().sum::<i32>();
    println!("Sum of unique results: {}", sum);

    Ok(())
}

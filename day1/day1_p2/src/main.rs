use std::env;
use std::fs::File;
use std::io::{self, Read};
use std::collections::HashMap;

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let filename = &args[1];
    let mut file = File::open(filename)?;

    let mut contents = String::new();

    file.read_to_string(&mut contents)?;

    let mut map = HashMap::new();
    contents.split('\n').filter(|line| !line.is_empty()).fold((), |_, line| {
        *map.entry(line).or_insert(0) += 1;
    });

    let mut top_3: Vec<(&str, i32)> = Vec::new();
    for (key, &value) in &map {
        if top_3.len() < 3 {
            top_3.push((*key, value));
            sort_vec(&mut top_3);
        } else {
            if top_3.get(0).unwrap().1 > value {
                top_3.remove(0);
                top_3.insert(0, (key, value));
                sort_vec(&mut top_3);
            }
        }
    }

    println!("{:?}", top_3);
    println!("{}", top_3.iter().fold(1, |a, b| a * b.0.parse::<usize>().unwrap()));
    Ok(())
}

fn sort_vec(vec: &mut [(&str, i32)]) {
    vec.sort_by(|a, b| a.1.cmp(&b.1).reverse())
}
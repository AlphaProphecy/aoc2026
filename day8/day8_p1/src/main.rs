use std::env;
use std::fs;
use std::io;


fn main() -> io::Result<()> {
    let filename = env::args()
        .nth(1)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "provide an input filename"))?;

    let contents = fs::read_to_string(filename)?;

    let mut lines = contents.lines();

    let password_seed = lines.next().unwrap().split(": ").nth(1).unwrap();
    let password_start = lines.next().unwrap().split(": ").nth(1).unwrap().parse::<usize>().unwrap() + 100000000000000;
    let password_length = lines.next().unwrap().split(": ").nth(1).unwrap().parse::<usize>().unwrap();

    let mut seed_extension = password_seed.chars().collect::<Vec<_>>();

    let mut current_base = 0 as f64;
    let mut i = 0;
    while seed_extension.len() + i < password_start + password_length {
        let mut new_seed_extension = seed_extension.clone();

        for char in seed_extension[..=i].iter().copied().rev() {
            new_seed_extension.push(char);
        }

        // Remove the first i characters from the new seed extension
        seed_extension = new_seed_extension[1..].to_vec();

        i += 1;

        if (i as f64).log10() >= current_base {
            current_base = current_base + 1 as f64;
            println!("Current base: {}", current_base);
        }
    }

    println!("{}", seed_extension[password_start - 1 - i..password_start - 1 + password_length - i].iter().collect::<String>());
    Ok(())
}

use std::{
    io::{self, Write},
    str::FromStr,
};

pub fn get_input<T: FromStr>(prompt: &str) -> Result<T, T::Err> {
    let mut input = String::new();
    print!("{prompt}");
    io::stdout().flush().expect("Failed to flush stdout.");
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input.");
    input.trim().to_string().parse::<T>()
}

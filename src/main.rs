pub mod city_stats;
mod map_reduce;
mod simple;

use std::{env, error::Error};

fn main() -> Result<(), Box<dyn Error>> {
    env_logger::init();
    let args: Vec<String> = env::args().collect();
    let first_arg = args.get(1);
    let file_path = first_arg.ok_or(String::from("Missing file_path argument."))?;
    map_reduce::parse_file(file_path)
}

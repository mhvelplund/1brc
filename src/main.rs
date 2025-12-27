mod simple;

use std::{env, error::Error};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    let first_arg = args.get(1);
    let file_path = first_arg.ok_or(String::from("Missing file_path argument."))?;
    simple::parse_file(file_path)
}

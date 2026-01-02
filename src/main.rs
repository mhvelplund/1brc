use clap::{Parser, ValueEnum};
use onebrc::{parse_map_reduce_file, parse_simple_file};
use std::error::Error;
use std::fmt;

#[derive(ValueEnum, Clone, Debug)]
enum Algorithm {
    Simple,
    MapReduceA,
    MapReduceB,
}

impl fmt::Display for Algorithm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Algorithm::Simple => write!(f, "simple"),
            Algorithm::MapReduceA => write!(f, "map-reduce-a"),
            Algorithm::MapReduceB => write!(f, "map-reduce-b"),
        }
    }
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Config {
    file_path: String,
    #[arg(short, long, default_value_t = Algorithm::MapReduceB)]
    algorithm: Algorithm,
}

fn main() -> Result<(), Box<dyn Error>> {
    env_logger::init();

    let args: Config = Config::parse();

    match args.algorithm {
        Algorithm::Simple => parse_simple_file(&args.file_path, true),
        Algorithm::MapReduceA => {
            parse_map_reduce_file(&args.file_path, onebrc::MapReduceVariant::A, true)
        }
        Algorithm::MapReduceB => {
            parse_map_reduce_file(&args.file_path, onebrc::MapReduceVariant::B, true)
        }
    }
}

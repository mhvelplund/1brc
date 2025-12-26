use std::{
    collections::HashMap,
    env,
    fs::File,
    io::{BufRead, BufReader},
};

struct CityStats {
    sum: f32,
    min: f32,
    max: f32,
    count: u32,
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = args
        .get(1)
        .expect("Please provide a file path as an argument");
    let input_file = File::open(file_path).expect("Failed to open input file");
    let reader = BufReader::new(input_file);
    let mut city_stats = HashMap::<String, CityStats>::new();

    // Build city statistics from the CSV input file
    for line in reader.lines() {
        let line = line.expect("Failed to read line");
        let parts: Vec<&str> = line.split(";").collect();
        if parts.len() != 2 {
            panic!("Skipping malformed line: {}", line);
        }

        let city = parts[0].to_string();
        let value: f32 = parts[1].parse().expect("Failed to parse value as float");

        let stats = city_stats.entry(city).or_insert(CityStats {
            sum: 0.0,
            min: value,
            max: value,
            count: 0,
        });

        stats.sum += value;

        if value < stats.min {
            stats.min = value;
        }

        if value > stats.max {
            stats.max = value;
        }
        stats.count += 1;
    }

    // Calculate the average and print the results

    let mut sorted_cities: Vec<&String> = city_stats.keys().collect();
    sorted_cities.sort();

    for city in sorted_cities {
        let stats = &city_stats[city];

        // for (city, stats) in city_stats.iter() {
        let average = stats.sum / stats.count as f32;
        println!(
            "{};{};{};{};{}",
            city, stats.min, average, stats.sum, stats.max
        );
    }
}

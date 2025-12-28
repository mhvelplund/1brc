#![allow(dead_code)]

use std::{
    collections::HashMap,
    error::Error,
    fs::File,
    io::{BufRead, BufReader},
};

/// Structure to hold statistics for each city in the CSV file
#[derive(Debug)]
struct CityStats {
    /// Sum of all values for the city
    sum: f32,

    /// Minimum value for the city
    min: f32,

    /// Maximum value for the city
    max: f32,

    /// Count of values for the city
    count: u32,
}

/// Parses the input CSV file and computes statistics for each city.
/// The input file is expected to have lines in the format:
/// `CityName;Value`
///
/// The output is printed to stdout in the format:
/// `CityName;Min;Average;Sum;Max`
///
/// # Arguments
/// * `file_path` - A string slice that holds the path to the input CSV file
///
/// # Returns
/// * `Result<(), Box<dyn Error>>` - `Ok(())` if successful, or an error if something went wrong
pub fn parse_file(file_path: &str) -> Result<(), Box<dyn Error>> {
    let input_file = File::open(file_path)?;
    let reader = BufReader::new(input_file);
    let mut city_stats = HashMap::<String, CityStats>::new();

    // Build city statistics from the CSV input file
    for line in reader.lines() {
        let line = line.expect("Failed to read line");
        let parts: Vec<&str> = line.split(";").collect();
        if parts.len() != 2 {
            panic!("Malformed line: {}", line);
        }

        let city = parts[0].to_string();
        let value: f32 = parts[1].parse()?;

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

    Ok(())
}

//#![allow(dead_code, unused)]

use crate::city_stats::CityStats;
use std::cmp::min;
use std::collections::BTreeMap;
use std::error::Error;
use std::fs::File;
use std::io::Read;
use std::sync::Arc;
use std::thread;

/// The minimum number of chunks to split the file into.
const CHUNKS: usize = 8;

/// The byte value for a newline character.
const NEWLINE_BYTE: u8 = b'\n';

type ProcessedChunk = BTreeMap<String, CityStats>;
type ProcessedChunkResult = Result<ProcessedChunk, String>;

/// Load the entire contents of a file into a byte vector.
///
/// # Arguments
/// * `file_path` - A string slice that holds the path to the input file
///
/// # Returns
/// * `Result<Vec<u8>, std::io::Error>` - A vector of bytes containing the file's contents, or an error if something went wrong
fn load_bytes(file_path: &str) -> Result<Vec<u8>, std::io::Error> {
    let mut file = File::open(file_path)?;
    let file_size = file.metadata()?.len() as usize;
    let mut bytes = vec![0u8; file_size];
    file.read_exact(&mut bytes)?;
    Ok(bytes)
}

/// Find the index of the next newline character in data starting from start.
///
/// # Arguments
/// * `data` - A byte slice to search for the newline character
/// * `start` - The starting index to begin the search
///
/// # Returns
/// * `Option<usize>` - The index of the next newline character if found, otherwise `None`
fn find_nl_index(data: &[u8], start: usize) -> Option<usize> {
    data[start..]
        .iter()
        .position(|&c| c == NEWLINE_BYTE)
        .map(|i| i + start + 1)
}

/// Process a chunk of bytes and compute city statistics.
///
/// # Arguments
/// * `index` - The index of the chunk being processed
/// * `bytes` - A byte slice representing the chunk to be processed
///
/// # Returns
/// * `ProcessedChunkResult` - A result containing the processed chunk statistics or an error message
fn process_chunk(_index: usize, bytes: &[u8]) -> ProcessedChunkResult {
    let chunk = str::from_utf8(bytes).map_err(|e| format!("UTF-8 error: {}", e))?;

    // DEBUG
    // println!(
    //     "Processing chunk {} with size {} bytes: {} characters.",
    //     index,
    //     bytes.len(),
    //     chunk.chars().count(),
    // );

    let mut city_stats_map = ProcessedChunk::new();

    for line in chunk.lines() {
        let parts: Vec<&str> = line.split(";").collect();
        if parts.len() != 2 {
            panic!("Malformed line: {}", line);
        }

        let city = parts[0].to_string();
        let value: f32 = parts[1]
            .parse()
            .map_err(|e| format!("Temperature parse error: {}", e))?;

        let stats = city_stats_map.entry(city).or_insert(CityStats {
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

    Ok(city_stats_map)
}

pub fn parse_file(file_path: &str) -> Result<(), Box<dyn Error>> {
    // println!("Loading file: {}", file_path); // DEBUG
    let data = Arc::new(load_bytes(file_path)?);
    // println!("File loaded. Size: {} bytes\n", data.len()); // DEBUG

    let data_length: usize = data.len();
    let approx_chunk_size = data_length / CHUNKS;
    let mut start_index: usize = 0;

    // println!("Splitting data into at most {CHUNKS} chunks..."); // DEBUG

    let mut chunks = Vec::new();

    // Break the data in CHUNKS chunks with an approximate size of chunk_size
    for n in 0..CHUNKS {
        let end_index: usize = min(start_index + approx_chunk_size, data_length);
        let end_index = if end_index != data_length
            && let Some(idx) = find_nl_index(&data, end_index)
        {
            idx
        } else {
            data_length
        };

        if start_index == end_index {
            break;
        }

        let chunk_range = start_index..end_index;

        start_index = end_index;

        let data = Arc::clone(&data);

        chunks.push(thread::spawn(move || -> ProcessedChunkResult {
            process_chunk(n, &data[chunk_range])
        }));
    }

    // Process all chunks and collect results
    let processed_chunks = chunks
        .into_iter()
        .map(|j| {
            let jj = j.join();
            match jj {
                Ok(res) => res,
                Err(e) => Err(format!("Thread panicked: {:?}", e)),
            }
        })
        .collect::<Result<Vec<_>, String>>()?;

    // println!("Processed {} chunks.", processed_chunks.len()); // DEBUG

    // Merge and sort the results
    let result = merge_chunks(processed_chunks);

    // Output the final result
    result.into_iter().for_each(|(name, stats)| {
        println!(
            "{};{};{};{}",
            name,
            stats.min,
            stats.sum / stats.count as f32,
            stats.max
        );
    });

    Ok(())
}

fn merge_chunks(chunks: Vec<ProcessedChunk>) -> ProcessedChunk {
    // println!("Merging {} chunks...", chunks.len()); // DEBUG
    let mut result = ProcessedChunk::new();
    for (_index, stats) in chunks.into_iter().enumerate() {
        // println!("Merging chunk {} with {} entries...", i, j.len()); // DEBUG
        for (city, stats) in stats.into_iter() {
            let entry = result.entry(city).or_insert(CityStats {
                sum: 0.0,
                min: stats.min,
                max: stats.max,
                count: 0,
            });

            entry.sum += stats.sum;
            entry.count += stats.count;

            if stats.min < entry.min {
                entry.min = stats.min;
            }

            if stats.max > entry.max {
                entry.max = stats.max;
            }
        }
        // println!("Chunk {} merged. Result length: {}", i, result.len()); // DEBUG
    }

    result
}

//#![allow(dead_code, unused)]

use log::*;
use std::cmp::min;
use std::collections::BTreeMap;
use std::error::Error;
use std::fs::File;
use std::io::Read;
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use timed::timed;

use crate::CityStats;

/// The maximum number of chunks to split the file into.
const MAX_THREADS: usize = 64;

/// The byte value for a newline character.
const NEWLINE_BYTE: u8 = b'\n';

type ProcessedChunk = BTreeMap<String, CityStats>;
type ProcessedChunkResult = Result<ProcessedChunk, String>;

/// This determines the variant of algorithm used to reduce the processed chunks to a single result.
pub enum Variant {
    A,
    B,
}

/// Load the entire contents of a file into a byte vector.
///
/// # Arguments
/// * `file_path` - A string slice that holds the path to the input file
///
/// # Returns
/// * `Result<Vec<u8>, std::io::Error>` - A vector of bytes containing the file's contents, or an error if something went wrong
#[timed(duration(printer = "debug!"))]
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
#[timed(duration(printer = "debug!"))]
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
#[timed(duration(printer = "debug!"))]
fn process_chunk(_index: usize, bytes: &[u8]) -> ProcessedChunkResult {
    let chunk = str::from_utf8(bytes).map_err(|e| format!("UTF-8 error: {}", e))?;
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

/// Process the results from multiple threads and merge them into a single processed chunk.
///
/// # Arguments
/// * `chunks` - A vector of join handles for the processed chunk results
///
/// # Returns
/// * `ProcessedChunkResult` - A result containing the merged processed chunk or an error message
#[timed(duration(printer = "debug!"))]
fn process_results_a(chunks: Vec<JoinHandle<ProcessedChunkResult>>) -> ProcessedChunkResult {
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

    let merged_chunks = {
        let mut result = ProcessedChunk::new();
        for stats in processed_chunks.into_iter() {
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
        }

        result
    };

    Ok(merged_chunks)
}

/// An alternative implementation of processing results using iterative joining.
///
/// # Arguments
/// * `chunks` - A vector of join handles for the processed chunk results
///
/// # Returns
/// * `ProcessedChunkResult` - A result containing the merged processed chunk or an error message
// #[timed(duration(printer = "debug!"))]
fn process_results_b(chunks: Vec<JoinHandle<ProcessedChunkResult>>) -> ProcessedChunkResult {
    // Slightly slower than the first version. This is probably because each chunk essentially take the same time to process,
    // so waiting for all threads to finish at once is more efficient than checking them one by one.
    let mut chunks = chunks;
    loop {
        let partial_result =
            chunks
                .into_iter()
                .fold((ProcessedChunk::new(), Vec::new()), |mut acc, item| {
                    if item.is_finished() {
                        let mut processed_chunk = item.join().unwrap().unwrap();
                        acc.0.append(&mut processed_chunk);
                    } else {
                        acc.1.push(item);
                    }
                    acc
                });

        if partial_result.1.is_empty() {
            return Ok(partial_result.0);
        }

        chunks = partial_result.1;
    }
}

#[timed(duration(printer = "debug!"))]
pub fn parse_file(file_path: &str, variant: Variant, output: bool) -> Result<(), Box<dyn Error>> {
    let data = Arc::new(load_bytes(file_path)?);

    let data_length: usize = data.len();
    let approx_chunk_size = data_length / MAX_THREADS;
    let mut start_index: usize = 0;

    let mut chunks = Vec::new();

    // Break the data in CHUNKS chunks with an approximate size of chunk_size
    for n in 0..MAX_THREADS {
        let end_index = min(start_index + approx_chunk_size, data_length);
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

    let result = match variant {
        Variant::A => process_results_a(chunks)?,
        Variant::B => process_results_b(chunks)?,
    };

    if output {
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
    }

    Ok(())
}

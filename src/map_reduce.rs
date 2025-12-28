use std::cmp::min;
use std::error::Error;
use std::fs::File;
use std::io::Read;

/// The minimum number of chunks to split the file into.
const CHUNKS: usize = 8;

/// The byte value for a newline character.
const NEWLINE_BYTE: u8 = b'\n';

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

pub fn parse_file(file_path: &str) -> Result<(), Box<dyn Error>> {
    let data = load_bytes(file_path)?;
    let data_length: usize = data.len();
    let approx_chunk_size = data_length / CHUNKS;
    let mut start_index: usize = 0;

    // break the data in CHUNKS chunks with an approximate size of chunk_size
    let _chunks: Vec<&[u8]> = (0..CHUNKS)
        .map(|_| {
            let end_index: usize = min(start_index + approx_chunk_size, data_length);

            let end_index = if end_index != data_length
                && let Some(idx) = find_nl_index(&data, end_index)
            {
                idx
            } else {
                data_length
            };

            let chunk = &data[start_index..end_index];

            start_index = end_index;
            chunk
        })
        .filter(|l| !l.is_empty()) // Remove empty chunks
        .collect();

    // dbg!(_chunks);

    Ok(())
}

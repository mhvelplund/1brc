/// Structure to hold statistics for each city in the CSV file
#[derive(Debug)]
pub struct CityStats {
    /// Sum of all values for the city
    pub sum: f32,

    /// Minimum value for the city
    pub min: f32,

    /// Maximum value for the city
    pub max: f32,

    /// Count of values for the city
    pub count: u32,
}

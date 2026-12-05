//! Coordinate formatting shared by the waypoint and inline waypoint records.
//!
//! The in-memory format is decimal degrees, positive north and east (see
//! [`Waypoint::latitude`](crate::Waypoint::latitude)). The CUP file stores
//! degrees and decimal minutes with 3 decimal places, followed by the
//! hemisphere letter.

/// Formats a latitude in decimal degrees as degrees and decimal minutes,
/// such as `5107.830N` for `51.1305`.
///
/// The degrees take 2 digits and the minutes take 2 digits plus 3 decimal
/// places, both padded with zeros. Values at or above `0.0` get `N`,
/// negative values get `S`.
pub fn format_latitude(lat: f64) -> String {
    let hemisphere = if lat >= 0.0 { 'N' } else { 'S' };
    let abs_lat = lat.abs();
    let degrees = abs_lat.floor() as u32;
    let minutes = (abs_lat - degrees as f64) * 60.0;
    format!("{:02}{:06.3}{}", degrees, minutes, hemisphere)
}

/// Formats a longitude in decimal degrees as degrees and decimal minutes,
/// such as `00030.000W` for `-0.5`.
///
/// The degrees take 3 digits and the minutes take 2 digits plus 3 decimal
/// places, both padded with zeros. Values at or above `0.0` get `E`,
/// negative values get `W`.
pub fn format_longitude(lon: f64) -> String {
    let hemisphere = if lon >= 0.0 { 'E' } else { 'W' };
    let abs_lon = lon.abs();
    let degrees = abs_lon.floor() as u32;
    let minutes = (abs_lon - degrees as f64) * 60.0;
    format!("{:03}{:06.3}{}", degrees, minutes, hemisphere)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_latitude() {
        let cases = [
            (51.1305, "5107.830N"),
            (-51.1305, "5107.830S"),
            (0.0, "0000.000N"),
            (90.0, "9000.000N"),
            (-90.0, "9000.000S"),
            (48.0 + 59.99949 / 60.0, "4859.999N"),
            (48.0 + 59.99999 / 60.0, "4860.000N"),
            (-(48.0 + 59.99999 / 60.0), "4860.000S"),
        ];

        for (input, expected) in cases {
            assert_eq!(format_latitude(input), expected, "input: {input}");
        }
    }

    #[test]
    fn test_longitude() {
        let cases = [
            (-0.5, "00030.000W"),
            (7.25, "00715.000E"),
            (180.0, "18000.000E"),
            (-180.0, "18000.000W"),
            (12.0 + 59.99949 / 60.0, "01259.999E"),
            (12.0 + 59.99999 / 60.0, "01260.000E"),
            (-(179.0 + 59.99999 / 60.0), "17960.000W"),
        ];

        for (input, expected) in cases {
            assert_eq!(format_longitude(input), expected, "input: {input}");
        }
    }
}

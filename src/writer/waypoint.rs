//! Writes one [`Waypoint`] as a record of the waypoint section.

use crate::writer::basics::{format_latitude, format_longitude};
use crate::{Error, Waypoint};
use csv::Writer;

/// Writes `waypoint` as one record to `writer`, with its fields in the same
/// order as the header line.
///
/// The fields are formatted like this:
///
/// - Latitude and longitude as degrees and decimal minutes, through
///   [`format_latitude()`] and [`format_longitude()`].
/// - [Elevation](Waypoint::elevation), [runway length](Waypoint::runway_length)
///   and [runway width](Waypoint::runway_width) through their `Display`
///   implementations, which write the number followed by its unit suffix,
///   such as `500m` or `1200.5m`.
/// - The [waypoint style](Waypoint::style) as its number.
/// - The [runway direction](Waypoint::runway_direction) as 3 digits padded
///   with zeros, such as `090`.
/// - [Pictures](Waypoint::pictures) joined with `;`.
/// - A missing optional value as an empty field.
///
/// Returns [`Error::Csv`] when the `csv` writer fails. That happens when
/// writing to the underlying writer fails, or when `writer` already holds
/// records with a different number of fields.
pub fn write_waypoint<W: std::io::Write>(
    writer: &mut Writer<W>,
    waypoint: &Waypoint,
) -> Result<(), Error> {
    let pics = if waypoint.pictures.is_empty() {
        String::new()
    } else {
        waypoint.pictures.join(";")
    };

    writer.write_record([
        &waypoint.name,
        &waypoint.code,
        &waypoint.country,
        &format_latitude(waypoint.latitude),
        &format_longitude(waypoint.longitude),
        &waypoint
            .elevation
            .as_ref()
            .map(ToString::to_string)
            .unwrap_or_default(),
        &(waypoint.style as u8).to_string(),
        &waypoint
            .runway_direction
            .map(|d| format!("{:03}", d))
            .unwrap_or_default(),
        &waypoint
            .runway_length
            .as_ref()
            .map(ToString::to_string)
            .unwrap_or_default(),
        &waypoint
            .runway_width
            .as_ref()
            .map(ToString::to_string)
            .unwrap_or_default(),
        &waypoint.frequency,
        &waypoint.description,
        &waypoint.userdata,
        &pics,
    ])?;

    Ok(())
}

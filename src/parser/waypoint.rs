//! Parses the waypoint section and single waypoint records.

use crate::error::ParseIssue;
use crate::parser::TASK_SEPARATOR;
use crate::parser::basics::{parse_latitude, parse_longitude};
use crate::parser::column_map::ColumnMap;
use crate::{Error, Warning, Waypoint, WaypointStyle};
use csv::StringRecord;

/// Parses waypoint records until the task separator line or the end of the
/// input.
///
/// Consumes the task separator line, so `csv_iter` continues with the first
/// record of the task section.
///
/// A record that [`parse_waypoint()`] rejects is skipped with a [`Warning`]
/// that starts with `Skipped waypoint:`, so waypoint problems never make this
/// function fail. Returns [`Error::Csv`] only when the `csv` reader fails,
/// which does not happen for decoded text in memory.
pub fn parse_waypoints(
    csv_iter: &mut impl Iterator<Item = Result<StringRecord, csv::Error>>,
    column_map: &ColumnMap,
    warnings: &mut Vec<Warning>,
) -> Result<Vec<Waypoint>, Error> {
    let mut waypoints = Vec::new();
    for result in csv_iter {
        let record = result?;

        // The task separator line also arrives as a CSV record. Its fields
        // joined without commas equal the line text, so trailing empty fields,
        // such as in `-----Related Tasks-----,,`, still match.
        let line = record.as_slice();
        if line == TASK_SEPARATOR {
            break;
        }

        match parse_waypoint(column_map, &record, warnings) {
            Ok(waypoint) => waypoints.push(waypoint),
            Err(error) => {
                let message = format!("Skipped waypoint: {error}");
                warnings.push(ParseIssue::new(message).with_record(&record).into())
            }
        }
    }

    Ok(waypoints)
}

/// Parses one waypoint record into a [`Waypoint`], using `column_map` to find
/// each field.
///
/// A field that the record is too short to contain counts as empty.
///
/// Returns an error message, and pushes no warning, when the name is empty or
/// the latitude or longitude is empty or invalid. The caller decides whether
/// that skips the waypoint or stops parsing.
///
/// Pushes a [`Warning`] that starts with `Ignored field:` and keeps the
/// waypoint for these problems:
///
/// - An unknown [waypoint style](WaypointStyle) becomes
///   [`WaypointStyle::Unknown`], as the CUP specification requires.
/// - An invalid elevation, runway direction, runway length or runway width
///   becomes `None`.
///
/// An elevation or runway field that is empty or contains only whitespace
/// becomes `None` without a warning, because some CUP files pad empty fields
/// with spaces. The code, country, frequency, description and user data are
/// copied without checks.
pub fn parse_waypoint(
    column_map: &ColumnMap,
    record: &StringRecord,
    warnings: &mut Vec<Warning>,
) -> Result<Waypoint, String> {
    let name = record.get(column_map.name).unwrap_or_default();
    if name.is_empty() {
        return Err("Name field cannot be empty".into());
    }

    let name = name.to_string();

    let code = record.get(column_map.code).unwrap_or_default().to_string();
    let country = record
        .get(column_map.country)
        .unwrap_or_default()
        .to_string();

    let lat_str = record.get(column_map.lat).unwrap_or_default();
    let latitude = parse_latitude(lat_str)?;

    let lon_str = record.get(column_map.lon).unwrap_or_default();
    let longitude = parse_longitude(lon_str)?;

    let elevation = record.get(column_map.elev);
    let elevation = elevation.filter(|s| !s.trim().is_empty());
    let elevation = elevation.map(|s| s.parse()).transpose();
    let elevation = elevation
        .inspect_err(|error| {
            let message = format!("Ignored field: {error}");
            warnings.push(ParseIssue::new(message).with_record(record).into())
        })
        .unwrap_or_default();

    let style_str = record.get(column_map.style).unwrap_or_default();
    let style = match parse_waypoint_style(style_str) {
        Some(style) => style,
        None => {
            let message = format!("Ignored field: Unknown waypoint style: '{style_str}'");
            warnings.push(ParseIssue::new(message).with_record(record).into());
            WaypointStyle::Unknown
        }
    };

    let runway_direction = column_map.rwdir.and_then(|idx| record.get(idx));
    let runway_direction = runway_direction.filter(|s| !s.trim().is_empty());
    let runway_direction = runway_direction.map(parse_runway_direction).transpose();
    let runway_direction = runway_direction
        .inspect_err(|error| {
            let message = format!("Ignored field: {error}");
            warnings.push(ParseIssue::new(message).with_record(record).into())
        })
        .unwrap_or_default();

    let runway_length = column_map.rwlen.and_then(|idx| record.get(idx));
    let runway_length = runway_length.filter(|s| !s.trim().is_empty());
    let runway_length = runway_length.map(|s| s.parse()).transpose();
    let runway_length = runway_length
        .inspect_err(|error| {
            let message = format!("Ignored field: {error}");
            warnings.push(ParseIssue::new(message).with_record(record).into())
        })
        .unwrap_or_default();

    let runway_width = column_map.rwwidth.and_then(|idx| record.get(idx));
    let runway_width = runway_width.filter(|s| !s.trim().is_empty());
    let runway_width = runway_width.map(|s| s.parse()).transpose();
    let runway_width = runway_width
        .inspect_err(|error| {
            let message = format!("Ignored field: {error}");
            warnings.push(ParseIssue::new(message).with_record(record).into())
        })
        .unwrap_or_default();

    let frequency = column_map.freq.and_then(|idx| record.get(idx));
    let frequency = frequency.unwrap_or_default().to_string();

    let description = column_map.desc.and_then(|idx| record.get(idx));
    let description = description.unwrap_or_default().to_string();

    let userdata = column_map.userdata.and_then(|idx| record.get(idx));
    let userdata = userdata.unwrap_or_default().to_string();

    let pictures = column_map.pics.and_then(|idx| record.get(idx));
    let pictures = pictures.map(parse_pictures).unwrap_or_default();

    Ok(Waypoint {
        name,
        code,
        country,
        latitude,
        longitude,
        elevation,
        style,
        runway_direction,
        runway_length,
        runway_width,
        frequency,
        description,
        userdata,
        pictures,
    })
}

/// Maps the `style` field to a [`WaypointStyle`].
///
/// Accepts only the exact values `0` to `21`. Returns `None` for anything
/// else, including surrounding whitespace or leading zeros.
fn parse_waypoint_style(s: &str) -> Option<WaypointStyle> {
    Some(match s {
        "0" => WaypointStyle::Unknown,
        "1" => WaypointStyle::Waypoint,
        "2" => WaypointStyle::GrassAirfield,
        "3" => WaypointStyle::Outlanding,
        "4" => WaypointStyle::GlidingAirfield,
        "5" => WaypointStyle::SolidAirfield,
        "6" => WaypointStyle::MountainPass,
        "7" => WaypointStyle::MountainTop,
        "8" => WaypointStyle::TransmitterMast,
        "9" => WaypointStyle::Vor,
        "10" => WaypointStyle::Ndb,
        "11" => WaypointStyle::CoolingTower,
        "12" => WaypointStyle::Dam,
        "13" => WaypointStyle::Tunnel,
        "14" => WaypointStyle::Bridge,
        "15" => WaypointStyle::PowerPlant,
        "16" => WaypointStyle::Castle,
        "17" => WaypointStyle::Intersection,
        "18" => WaypointStyle::Marker,
        "19" => WaypointStyle::ControlPoint,
        "20" => WaypointStyle::PgTakeOff,
        "21" => WaypointStyle::PgLandingZone,
        _ => return None,
    })
}

/// Parses the `rwdir` field as a whole number of degrees.
///
/// Returns an error message when the field is not a number from 0 to 65535.
/// Values above 359 are accepted.
fn parse_runway_direction(s: &str) -> Result<u16, String> {
    s.parse()
        .map_err(|_| format!("Invalid runway direction: '{s}'"))
}

/// Splits the `pics` field into file names at each `;`.
///
/// Trims each name and drops empty names.
fn parse_pictures(s: &str) -> Vec<String> {
    s.split(';')
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty())
        .collect()
}

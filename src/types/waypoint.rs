//! The [`Waypoint`] record and its [`WaypointStyle`].

use crate::{Elevation, RunwayDimension};

/// One waypoint: a named location with coordinates and attributes.
///
/// Each record in the waypoint section of a CUP file is one waypoint. A
/// waypoint can also be an [inline waypoint](crate::Task::points), defined by
/// a `Point=N` record in the task section.
///
/// The parser fills each struct field from the column with the matching
/// [column key](crate::CupFile#column-keys).
///
/// The docs of each struct field say what happens when its field in the
/// record is invalid. [`Warning`](crate::Warning) explains which problems skip
/// a waypoint and which only affect one field, and
/// [`Task::points`](crate::Task::points) explains how inline waypoints differ.
#[derive(Debug, Clone, PartialEq)]
pub struct Waypoint {
    /// Name of the waypoint, from the `name` column.
    ///
    /// Tasks refer to waypoints by this name. The CUP specification requires
    /// it to be unique. The parser does not check this. An empty name skips a
    /// waypoint of the waypoint section with a warning.
    pub name: String,
    /// Short name or code of the waypoint, such as `LJBL`, from the `code`
    /// column.
    ///
    /// It has no length limit. An empty or missing field becomes an empty
    /// string.
    pub code: String,
    /// Country code, from the `country` column.
    ///
    /// The CUP specification uses the IANA country code top level domains,
    /// such as `SI`. The parser does not check the value. An empty or missing
    /// field becomes an empty string.
    pub country: String,
    /// Latitude in decimal degrees on the WGS-1984 ellipsoid, positive north
    /// of the equator.
    ///
    /// The CUP file stores it in the `lat` column as degrees and decimal
    /// minutes, such as `5107.830N` for 51° 07.830' N. The field has 2 digits
    /// for the degrees, 2 digits for the minutes, a `.`, the decimal places of
    /// the minutes and the hemisphere letter `N` or `S`. The specification
    /// uses 3 decimal places. The parser requires at least 3 and accepts more.
    /// The writer rounds to 3.
    ///
    /// The parser skips a waypoint of the waypoint section with a warning when
    /// the field doesn't match this format, when the minutes are 60 or more,
    /// or when the latitude is beyond 90 degrees.
    pub latitude: f64,
    /// Longitude in decimal degrees on the WGS-1984 ellipsoid, positive east
    /// of the prime meridian.
    ///
    /// The CUP file stores it in the `lon` column as degrees and decimal
    /// minutes, such as `01410.467E` for 014° 10.467' E. The field has 3
    /// digits for the degrees, 2 digits for the minutes, a `.`, the decimal
    /// places of the minutes and the hemisphere letter `E` or `W`. The
    /// specification uses 3 decimal places. The parser requires at least 3 and
    /// accepts more. The writer rounds to 3.
    ///
    /// The parser skips a waypoint of the waypoint section with a warning when
    /// the field doesn't match this format, when the minutes are 60 or more,
    /// or when the longitude is beyond 180 degrees.
    pub longitude: f64,
    /// Elevation of the waypoint above mean sea level, from the `elev` column.
    ///
    /// See [`Elevation`] for the accepted unit suffixes. It is `None` when the
    /// field is empty or contains only whitespace. An invalid value becomes
    /// `None` with a warning. The parser never replaces a missing elevation
    /// with 0 m, because a wrong height is dangerous in arrival height
    /// calculations.
    pub elevation: Option<Elevation>,
    /// What kind of place the waypoint is, from the `style` column.
    ///
    /// A value that is not one of the [`WaypointStyle`] digits becomes
    /// [`WaypointStyle::Unknown`] with a warning. The waypoint is kept.
    pub style: WaypointStyle,
    /// Direction of the runway in degrees, from the `rwdir` column.
    ///
    /// For the paragliding styles ([`WaypointStyle::PgTakeOff`] and
    /// [`WaypointStyle::PgLandingZone`]) the CUP specification uses it for the
    /// middle direction of the first takeoff sector. The writer pads the value
    /// to 3 digits, such as `070`.
    ///
    /// It is `None` when the column is missing, or when the field is empty or
    /// contains only whitespace. Any other value that is not a whole number
    /// from 0 to 65535 becomes `None` with a warning. Within that range the
    /// parser accepts any value, including values above 359.
    pub runway_direction: Option<u16>,
    /// Length of the runway, from the `rwlen` column.
    ///
    /// The CUP specification uses it only for the airfield and outlanding
    /// styles (2 to 5). The parser does not check this. It is `None` when the
    /// column is missing, or when the field is empty or contains only
    /// whitespace. Any other invalid value becomes `None` with a warning.
    pub runway_length: Option<RunwayDimension>,
    /// Width of the runway, from the `rwwidth` column.
    ///
    /// The CUP specification uses it only for the airfield and outlanding
    /// styles (2 to 5). The parser does not check this. It is `None` when the
    /// column is missing, or when the field is empty or contains only
    /// whitespace. Any other invalid value becomes `None` with a warning.
    pub runway_width: Option<RunwayDimension>,
    /// Radio frequency of the airport, such as `123.500`, from the `freq`
    /// column.
    ///
    /// The text is kept as written, without any check. It is empty when the
    /// column is missing or the field is empty.
    pub frequency: String,
    /// Free text about the waypoint, from the `desc` column.
    ///
    /// It has no length limit. It is empty when the column is missing or the
    /// field is empty.
    pub description: String,
    /// Free text for the user's own data, from the `userdata` column.
    ///
    /// It has no length limit. It is empty when the column is missing or the
    /// field is empty.
    pub userdata: String,
    /// File names of the waypoint's pictures, from the `pics` column.
    ///
    /// The pictures are JPG images in the `pics/` folder of a separate
    /// `pics.zip` file. The CUP file separates the names with `;`. The parser
    /// splits the field on `;`, trims spaces around each name and drops empty
    /// names. The writer joins the names with `;`.
    pub pictures: Vec<String>,
}

/// What kind of place a waypoint is, from the numeric `style` field.
///
/// Each variant has the digit that the CUP file uses as its discriminant, so
/// `style as u8` gives the digit. When reading, any other field text becomes
/// [`WaypointStyle::Unknown`] with a [`Warning`](crate::Warning), as the CUP
/// specification requires. This includes an empty field and a digit with a
/// leading zero or spaces, such as `05`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaypointStyle {
    /// Unknown (`0`).
    Unknown = 0,
    /// Waypoint (`1`).
    Waypoint = 1,
    /// Airfield with a grass surface runway (`2`).
    GrassAirfield = 2,
    /// Outlanding field (`3`).
    Outlanding = 3,
    /// Gliding airfield (`4`).
    GlidingAirfield = 4,
    /// Airfield with a solid surface runway (`5`).
    SolidAirfield = 5,
    /// Mountain pass (`6`).
    MountainPass = 6,
    /// Mountain top (`7`).
    MountainTop = 7,
    /// Transmitter mast (`8`).
    TransmitterMast = 8,
    /// VOR radio navigation beacon (`9`).
    Vor = 9,
    /// NDB radio navigation beacon (`10`).
    Ndb = 10,
    /// Cooling tower (`11`).
    CoolingTower = 11,
    /// Dam (`12`).
    Dam = 12,
    /// Tunnel (`13`).
    Tunnel = 13,
    /// Bridge (`14`).
    Bridge = 14,
    /// Power plant (`15`).
    PowerPlant = 15,
    /// Castle (`16`).
    Castle = 16,
    /// Intersection (`17`).
    Intersection = 17,
    /// Marker (`18`).
    Marker = 18,
    /// Control or reporting point (`19`).
    ControlPoint = 19,
    /// Paragliding takeoff (`20`).
    PgTakeOff = 20,
    /// Paragliding landing zone (`21`).
    PgLandingZone = 21,
}

//! Lengths with a unit: [`Elevation`], [`RunwayDimension`] and [`Distance`].

use crate::FromStr;
use std::fmt::{Display, Formatter};

/// Returns `s` without `suffix` at its end, or `None` when `s` ends
/// differently. ASCII letters match in any case.
fn strip_suffix_ignore_case<'a>(s: &'a str, suffix: &str) -> Option<&'a str> {
    let suffix_start = s.len().checked_sub(suffix.len())?;
    let (rest, end) = s.split_at_checked(suffix_start)?;
    end.eq_ignore_ascii_case(suffix).then_some(rest)
}

/// Defines a length type with one variant per unit, plus its [`Display`] and
/// [`FromStr`] implementations.
///
/// The arguments are the type's attributes and docs, its name, the name used
/// in parse error messages, and the `Variant = "suffix"` pairs, each with its
/// own docs. The type must have a `Meters` variant, because a value without a
/// unit suffix is in meters. The suffixes are lowercase, because [`Display`]
/// writes them as listed. Parsing matches them in any case and tries them in
/// the listed order, so a suffix that ends another suffix (`m` ends `km` and
/// `nm`) must come after it.
macro_rules! dimension_enum {
    (
        $(#[$meta:meta])*
        $name:ident,
        $display_name:literal,
        [
            $( $(#[$variant_meta:meta])* $variant:ident = $suffix:literal ),* $(,)?
        ]
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, PartialOrd)]
        pub enum $name {
            $( $(#[$variant_meta])* $variant(f64) ),*
        }

        /// Writes the number in its shortest form followed by the lowercase
        /// unit suffix, such as `504m` for 504 meters.
        impl Display for $name {
            fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
                match self {
                    $( $name::$variant(value) => write!(f, "{value}{}", $suffix) ),*
                }
            }
        }

        /// Parses a number with an optional unit suffix, such as `504.0m`.
        ///
        /// The type docs list the accepted suffixes and the error messages.
        impl FromStr for $name {
            type Err = String;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                let s = s.trim();

                $(
                    if let Some(value_str) = strip_suffix_ignore_case(s, $suffix) {
                        let value: f64 = value_str
                            .parse()
                            .map_err(|_| format!("Invalid {}: '{s}'", $display_name))?;
                        return Ok($name::$variant(value));
                    }
                )*

                if let Some(unit_start) = s.find(char::is_alphabetic) {
                    let unit = &s[unit_start..];
                    return Err(format!("Invalid {} unit: '{unit}'", $display_name));
                }

                let value: f64 = s
                    .parse()
                    .map_err(|_| format!("Invalid {}: '{s}'", $display_name))?;
                Ok($name::Meters(value))
            }
        }
    };
}

dimension_enum!(
    /// A height with a unit, such as `504.0m` or `1650ft`.
    ///
    /// [`Waypoint::elevation`](crate::Waypoint::elevation) uses it for the
    /// height of a waypoint above mean sea level.
    /// [`TaskOptions::near_alt`](crate::TaskOptions::near_alt) uses it for the
    /// `NearAlt` altitude tolerance.
    ///
    /// Parsing with [`str::parse()`] accepts these unit suffixes: `m` for
    /// meters and `ft` for feet. A number without a suffix is in meters. The
    /// suffixes match in any case, so `FT` also means feet. No space may come
    /// between the number and the suffix. Spaces around the whole value are
    /// ignored. Before a suffix, the number uses the syntax of [`f64`], so the
    /// decimal separator is `.`. Parsing fails with one of these `String`
    /// messages:
    ///
    /// - `Invalid elevation unit: '<unit>'` when the value doesn't end with an
    ///   accepted suffix but contains a letter. `<unit>` is the text from the
    ///   first letter to the end.
    /// - `Invalid elevation: '<value>'` when the number is not valid, with or
    ///   without a suffix, such as an empty value or `1.2.3`. `<value>` is the
    ///   whole value without the surrounding spaces.
    ///
    /// Without a suffix, any letter causes the unit error, so `1e3` fails while
    /// `1e3m` is valid.
    ///
    /// The CUP specification does not allow suffixes that are not lowercase.
    /// Parsing accepts them for backward compatibility with existing files that
    /// do not follow the specification. Values are always written with the
    /// lowercase suffix.
    ///
    /// The derived `==` and `<` compare the unit first and the number second.
    /// Values in different units therefore don't compare by height, and
    /// `Feet(10000.0)` is less than `Meters(1.0)`. To compare heights, compare
    /// the results of [`to_meters()`](Self::to_meters).
    ///
    /// # Examples
    ///
    /// ```
    /// use seeyou_cup::Elevation;
    ///
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let elevation: Elevation = "1000ft".parse()?;
    /// assert_eq!(elevation, Elevation::Feet(1000.0));
    /// assert_eq!(elevation.to_meters(), 304.8);
    ///
    /// assert_eq!("504".parse::<Elevation>()?, Elevation::Meters(504.0));
    ///
    /// // Suffixes match in any case and are written in lowercase.
    /// let elevation: Elevation = "504M".parse()?;
    /// assert_eq!(elevation, Elevation::Meters(504.0));
    /// assert_eq!(elevation.to_string(), "504m");
    /// # Ok(())
    /// # }
    /// ```
    Elevation,
    "elevation",
    [
        /// A height in feet, written with the suffix `ft`.
        Feet = "ft",
        /// A height in meters, written with the suffix `m` or without a suffix.
        Meters = "m",
    ]
);

impl Elevation {
    /// Returns the value in meters.
    ///
    /// It converts with 0.3048 meters per foot.
    pub fn to_meters(&self) -> f64 {
        match self {
            Elevation::Meters(m) => *m,
            Elevation::Feet(ft) => ft * 0.3048,
        }
    }

    /// Returns the value in feet.
    ///
    /// It converts with 0.3048 meters per foot.
    pub fn to_feet(&self) -> f64 {
        match self {
            Elevation::Meters(m) => m / 0.3048,
            Elevation::Feet(ft) => *ft,
        }
    }
}

dimension_enum!(
    /// A runway length or width with a unit, such as `1130.0m`.
    ///
    /// [`Waypoint::runway_length`](crate::Waypoint::runway_length) and
    /// [`Waypoint::runway_width`](crate::Waypoint::runway_width) use it.
    ///
    /// Parsing with [`str::parse()`] accepts these unit suffixes: `m` for
    /// meters, `ft` for feet, `nm` for nautical miles and `ml` for statute
    /// miles. A number without a suffix is in meters. The suffixes match in any
    /// case, so `NM` also means nautical miles. No space may come between the
    /// number and the suffix. Spaces around the whole value are ignored. Before
    /// a suffix, the number uses the syntax of [`f64`], so the decimal separator
    /// is `.`. Parsing fails with one of these `String` messages:
    ///
    /// - `Invalid runway dimension unit: '<unit>'` when the value doesn't end
    ///   with an accepted suffix but contains a letter. `<unit>` is the text
    ///   from the first letter to the end.
    /// - `Invalid runway dimension: '<value>'` when the number is not valid,
    ///   with or without a suffix, such as an empty value or `1.2.3`. `<value>`
    ///   is the whole value without the surrounding spaces.
    ///
    /// Without a suffix, any letter causes the unit error, so `1e3` fails while
    /// `1e3m` is valid.
    ///
    /// The CUP specification does not allow `ft` for runway sizes, and it does
    /// not allow suffixes that are not lowercase. Parsing accepts both for
    /// backward compatibility with existing files that do not follow the
    /// specification. Values are always written with the lowercase suffix, and
    /// values in feet are written as `ft`, without a conversion to meters.
    ///
    /// The derived `==` and `<` compare the unit first and the number second.
    /// Values in different units therefore don't compare by length. To compare
    /// lengths, compare the results of [`to_meters()`](Self::to_meters).
    ///
    /// # Examples
    ///
    /// ```
    /// use seeyou_cup::RunwayDimension;
    ///
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let length: RunwayDimension = "0.5nm".parse()?;
    /// assert_eq!(length, RunwayDimension::NauticalMiles(0.5));
    /// assert_eq!(length.to_meters(), 926.0);
    /// # Ok(())
    /// # }
    /// ```
    RunwayDimension,
    "runway dimension",
    [
        /// A length in nautical miles, written with the suffix `nm`.
        NauticalMiles = "nm",
        /// A length in statute miles, written with the suffix `ml`.
        StatuteMiles = "ml",
        /// A length in feet, written with the suffix `ft`.
        ///
        /// The CUP specification does not allow `ft` for runway sizes. This
        /// variant exists for backward compatibility with existing files that
        /// do not follow the specification.
        Feet = "ft",
        /// A length in meters, written with the suffix `m` or without a suffix.
        Meters = "m",
    ]
);

impl RunwayDimension {
    /// Returns the value in meters.
    ///
    /// It converts with 0.3048 meters per foot, 1852 meters per nautical mile
    /// and 1609.344 meters per statute mile.
    pub fn to_meters(&self) -> f64 {
        match self {
            RunwayDimension::Meters(m) => *m,
            RunwayDimension::Feet(ft) => ft * 0.3048,
            RunwayDimension::NauticalMiles(nm) => nm * 1852.0,
            RunwayDimension::StatuteMiles(mi) => mi * 1609.344,
        }
    }
}

dimension_enum!(
    /// A distance with a unit, such as `0.7km`.
    ///
    /// [`TaskOptions::near_dis`](crate::TaskOptions::near_dis) uses it for the
    /// `NearDis` distance tolerance.
    /// [`ObservationZone::r1`](crate::ObservationZone::r1) and
    /// [`ObservationZone::r2`](crate::ObservationZone::r2) use it for the radii
    /// `R1` and `R2`.
    ///
    /// Parsing with [`str::parse()`] accepts these unit suffixes: `m` for
    /// meters, `km` for kilometers, `nm` for nautical miles and `ml` for
    /// statute miles. A number without a suffix is in meters. The suffixes match
    /// in any case, so `KM` also means kilometers. No space may come between the
    /// number and the suffix. Spaces around the whole value are ignored. Before
    /// a suffix, the number uses the syntax of [`f64`], so the decimal separator
    /// is `.`. Parsing fails with one of these `String` messages:
    ///
    /// - `Invalid distance unit: '<unit>'` when the value doesn't end with an
    ///   accepted suffix but contains a letter. `<unit>` is the text from the
    ///   first letter to the end.
    /// - `Invalid distance: '<value>'` when the number is not valid, with or
    ///   without a suffix, such as an empty value or `1.2.3`. `<value>` is the
    ///   whole value without the surrounding spaces.
    ///
    /// Without a suffix, any letter causes the unit error, so `1e3` fails while
    /// `1e3m` is valid.
    ///
    /// The CUP specification does not allow suffixes that are not lowercase.
    /// Parsing accepts them for backward compatibility with existing files that
    /// do not follow the specification. Values are always written with the
    /// lowercase suffix.
    ///
    /// The derived `==` and `<` compare the unit first and the number second.
    /// Values in different units therefore don't compare by length, and
    /// `Kilometers(1.0)` is not equal to `Meters(1000.0)`. To compare lengths,
    /// compare the results of [`to_meters()`](Self::to_meters).
    ///
    /// # Examples
    ///
    /// ```
    /// use seeyou_cup::Distance;
    ///
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let radius: Distance = "2.5km".parse()?;
    /// assert_eq!(radius, Distance::Kilometers(2.5));
    ///
    /// // Equal lengths in different units are not equal values.
    /// assert_ne!(radius, Distance::Meters(2500.0));
    /// assert_eq!(radius.to_meters(), Distance::Meters(2500.0).to_meters());
    /// # Ok(())
    /// # }
    /// ```
    Distance,
    "distance",
    [
        /// A distance in kilometers, written with the suffix `km`.
        Kilometers = "km",
        /// A distance in nautical miles, written with the suffix `nm`.
        NauticalMiles = "nm",
        /// A distance in statute miles, written with the suffix `ml`.
        StatuteMiles = "ml",
        /// A distance in meters, written with the suffix `m` or without a
        /// suffix.
        Meters = "m",
    ]
);

impl Distance {
    /// Returns the value in meters.
    ///
    /// It converts with 1000 meters per kilometer, 1852 meters per nautical
    /// mile and 1609.344 meters per statute mile.
    pub fn to_meters(&self) -> f64 {
        match self {
            Distance::Meters(m) => *m,
            Distance::Kilometers(km) => km * 1000.0,
            Distance::NauticalMiles(nm) => nm * 1852.0,
            Distance::StatuteMiles(mi) => mi * 1609.344,
        }
    }
}

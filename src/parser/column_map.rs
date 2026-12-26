//! Maps the column keys of the header line to column positions.

use csv::StringRecord;

/// The position of each known column key in the header line.
///
/// Each struct field holds the 0-based index of a field in a record.
///
/// The header line is the first line of a CUP file. Each of its fields is a
/// column key, such as `name`, `lat` or `rwdir`, and names the meaning of the
/// field at the same position in every waypoint record. Columns may appear in
/// any order.
///
/// - A column key matches when it equals a known key after removing
///   surrounding whitespace and lowercasing, so `NAME` and ` name` both match
///   `name`.
/// - Eight keys also match a long name, such as `title` for `name`.
///   [`CupFile::from_reader()`](crate::CupFile::from_reader) lists the long
///   names and explains where they come from.
/// - The keys `name`, `code`, `country`, `lat`, `lon`, `elev` and `style` are
///   required. The other keys are optional because the CUP specification lets
///   a file leave out the columns after `style`. Their struct fields are
///   `None` when the header line lacks them.
/// - Unknown column keys are ignored.
/// - When a column key appears more than once, the parser uses the last one. A
///   key and its long name count as the same key.
pub struct ColumnMap {
    pub name: usize,
    pub code: usize,
    pub country: usize,
    pub lat: usize,
    pub lon: usize,
    pub elev: usize,
    pub style: usize,
    pub rwdir: Option<usize>,
    pub rwlen: Option<usize>,
    pub rwwidth: Option<usize>,
    pub freq: Option<usize>,
    pub desc: Option<usize>,
    pub userdata: Option<usize>,
    pub pics: Option<usize>,
}

impl TryFrom<&StringRecord> for ColumnMap {
    type Error = String;

    /// Builds the map from the header line `record`.
    ///
    /// Returns an error message naming the first missing required column key,
    /// checked in the order `name`, `code`, `country`, `lat`, `lon`, `elev`,
    /// `style`.
    fn try_from(record: &StringRecord) -> Result<Self, Self::Error> {
        let mut name = None;
        let mut code = None;
        let mut country = None;
        let mut lat = None;
        let mut lon = None;
        let mut elev = None;
        let mut style = None;
        let mut rwdir = None;
        let mut rwlen = None;
        let mut rwwidth = None;
        let mut freq = None;
        let mut desc = None;
        let mut userdata = None;
        let mut pics = None;

        for (idx, header) in record.iter().enumerate() {
            match header.trim().to_lowercase().as_str() {
                "name" | "title" => name = Some(idx),
                "code" => code = Some(idx),
                "country" => country = Some(idx),
                "lat" | "latitude" => lat = Some(idx),
                "lon" | "longitude" => lon = Some(idx),
                "elev" | "elevation" => elev = Some(idx),
                "style" => style = Some(idx),
                "rwdir" | "direction" => rwdir = Some(idx),
                "rwlen" | "length" => rwlen = Some(idx),
                "rwwidth" => rwwidth = Some(idx),
                "freq" | "frequency" => freq = Some(idx),
                "desc" | "description" => desc = Some(idx),
                "userdata" => userdata = Some(idx),
                "pics" => pics = Some(idx),
                _ => {}
            }
        }

        Ok(Self {
            name: name.ok_or("Missing required column: name")?,
            code: code.ok_or("Missing required column: code")?,
            country: country.ok_or("Missing required column: country")?,
            lat: lat.ok_or("Missing required column: lat")?,
            lon: lon.ok_or("Missing required column: lon")?,
            elev: elev.ok_or("Missing required column: elev")?,
            style: style.ok_or("Missing required column: style")?,
            rwdir,
            rwlen,
            rwwidth,
            freq,
            desc,
            userdata,
            pics,
        })
    }
}

#![doc = include_str!("../README.md")]

mod error;
mod parser;
pub mod spec;
mod types;
mod writer;

pub use error::{Error, ParseIssue, Warning};
pub use types::*;

use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use std::str::FromStr;

/// The character encoding of a CUP file.
///
/// The CUP specification allows UTF-8 and Windows-1252. See
/// [`CupFile::from_reader()`] for how the reader chooses an encoding when you
/// don't give one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    /// UTF-8.
    Utf8,
    /// Windows-1252, a single-byte encoding that older CUP files use.
    Windows1252,
}

/// The contents of one CUP file: its waypoints and its tasks.
///
/// A CUP file has a waypoint section and an optional task section with
/// [`Task`]s. See the [crate documentation](crate) for an overview and
/// examples.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CupFile {
    /// The waypoints of the waypoint section, in file order.
    ///
    /// Inline waypoints are not in this list. They belong to their task, in
    /// [`Task::points`].
    pub waypoints: Vec<Waypoint>,
    /// The tasks of the task section, in file order.
    pub tasks: Vec<Task>,
}

impl CupFile {
    /// Reads a CUP file from `reader` and detects its encoding.
    ///
    /// Reads `reader` to the end before it parses anything. Returns the
    /// [`CupFile`] together with the [`Warning`]s for the problems the parser
    /// recovered from. See [`Warning`] for which problems these are.
    ///
    /// # Encoding detection
    ///
    /// If the whole input is valid UTF-8, it is read as UTF-8. Otherwise the
    /// whole input is read as Windows-1252, which maps every byte to a
    /// character, so detection never fails.
    ///
    /// There is one exception. When the input starts with a UTF-8 byte order
    /// mark, the mark is skipped and the input is read as UTF-8 even when it is
    /// not valid UTF-8. Invalid bytes are then replaced with U+FFFD REPLACEMENT
    /// CHARACTER, without an error or a warning.
    ///
    /// To choose the encoding yourself, use
    /// [`CupFile::from_reader_with_encoding()`].
    ///
    /// # Column keys
    ///
    /// The header line names the columns, so they can appear in any order.
    /// Column keys are matched case-insensitively, and whitespace around them is
    /// ignored.
    ///
    /// - Required: `name`, `code`, `country`, `lat`, `lon`, `elev`, `style`.
    /// - Optional: `rwdir`, `rwlen`, `rwwidth`, `freq`, `desc`, `userdata`,
    ///   `pics`.
    ///
    /// Eight column keys also have a long name: `title` for `name`, `latitude`
    /// for `lat`, `longitude` for `lon`, `elevation` for `elev`, `direction` for
    /// `rwdir`, `length` for `rwlen`, `frequency` for `freq` and `description`
    /// for `desc`. These are the names in the original SeeYou header line. The
    /// CUP specification does not list them, but the parser accepts them without
    /// a warning because many existing files use them.
    ///
    /// Unknown column keys are ignored. A record can have fewer fields than
    /// the header line. The missing fields count as empty. Spaces next to a
    /// comma in a record are part of the field. When a column key appears more
    /// than once, the last one is used. A key and its long name count as the same
    /// key.
    ///
    /// # Errors
    ///
    /// - [`Error::Io`] when reading from `reader` fails.
    /// - [`Error::Parse`] when the input is empty or contains only whitespace,
    ///   or when the header line lacks a required column key.
    /// - [`Error::Parse`] when one of these records follows a task line in
    ///   the task section:
    ///   - an `Options` record with an invalid `NearDis` or `NearAlt` value
    ///     (see [`TaskOptions`]),
    ///   - an `ObsZone=N` record without a valid `N` or observation zone
    ///     direction, or with an invalid `R1` or `R2` value (see
    ///     [`ObservationZone`]),
    ///   - a `Point=N` record with an invalid `N` or an
    ///     [inline waypoint](Task::points) that can't be read.
    ///
    /// `Options`, `ObsZone=N`, `Point=N` and `STARTS=` records that come
    /// before the first task line are ignored without an error.
    ///
    /// # Examples
    ///
    /// The input below is not valid UTF-8, so it is read as Windows-1252, where
    /// the byte `0xFC` is `ü`.
    ///
    /// ```
    /// use seeyou_cup::CupFile;
    ///
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let input: &[u8] = b"name,code,country,lat,lon,elev,style\n\
    ///     \"M\xFCnchen\",MUC,DE,4808.217N,01134.500E,519m,1\n";
    ///
    /// let (cup_file, warnings) = CupFile::from_reader(input)?;
    /// assert!(warnings.is_empty());
    /// assert_eq!(cup_file.waypoints[0].name, "München");
    /// # Ok(())
    /// # }
    /// ```
    pub fn from_reader<R: Read>(reader: R) -> Result<(Self, Vec<Warning>), Error> {
        parser::parse(reader, None)
    }

    /// Reads a CUP file from `reader` in the given encoding.
    ///
    /// Use this method when the encoding detection of
    /// [`CupFile::from_reader()`] picks the wrong encoding, for example for a
    /// Windows-1252 file whose bytes also form valid UTF-8.
    ///
    /// Bytes that are not valid in `encoding` are replaced with U+FFFD
    /// REPLACEMENT CHARACTER, without an error or a warning. A UTF-8 byte
    /// order mark at the start of the input overrides `encoding`, and the
    /// input is then read as UTF-8.
    ///
    /// The column keys and warnings are the same as for
    /// [`CupFile::from_reader()`].
    ///
    /// The [crate documentation](crate) has an example with
    /// [`CupFile::from_path_with_encoding()`].
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`CupFile::from_reader()`].
    pub fn from_reader_with_encoding<R: Read>(
        reader: R,
        encoding: Encoding,
    ) -> Result<(Self, Vec<Warning>), Error> {
        parser::parse(reader, Some(encoding))
    }

    /// Reads a CUP file from the file at `path` and detects its encoding.
    ///
    /// Detects the encoding the same way as [`CupFile::from_reader()`].
    ///
    /// See the [crate documentation](crate) for an example.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Io`] when the file can't be opened or read, and
    /// otherwise the same errors as [`CupFile::from_reader()`].
    pub fn from_path<P: AsRef<Path>>(path: P) -> Result<(Self, Vec<Warning>), Error> {
        let file = File::open(path)?;
        Self::from_reader(file)
    }

    /// Reads a CUP file from the file at `path` in the given encoding.
    ///
    /// Decodes the file the same way as
    /// [`CupFile::from_reader_with_encoding()`], including the replacement of
    /// invalid bytes and the byte order mark override.
    ///
    /// See the [crate documentation](crate) for an example.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Io`] when the file can't be opened or read, and
    /// otherwise the same errors as [`CupFile::from_reader()`].
    pub fn from_path_with_encoding<P: AsRef<Path>>(
        path: P,
        encoding: Encoding,
    ) -> Result<(Self, Vec<Warning>), Error> {
        let file = File::open(path)?;
        Self::from_reader_with_encoding(file, encoding)
    }

    /// Reads a CUP file from a string.
    ///
    /// The string is already decoded, so no encoding detection happens. The
    /// column keys and warnings are the same as for
    /// [`CupFile::from_reader()`].
    ///
    /// See the [crate documentation](crate) for an example.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Parse`] in the same cases as
    /// [`CupFile::from_reader()`].
    // `FromStr` has no place for the warnings that this method also returns.
    #[allow(clippy::should_implement_trait)]
    pub fn from_str(s: &str) -> Result<(Self, Vec<Warning>), Error> {
        Self::from_reader(s.as_bytes())
    }

    /// Writes the CUP file to `writer` as UTF-8.
    ///
    /// See [`CupFile::to_writer_with_encoding()`] for the output format.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Io`] when writing to `writer` fails.
    pub fn to_writer<W: Write>(&self, writer: W) -> Result<(), Error> {
        self.to_writer_with_encoding(writer, Encoding::Utf8)
    }

    /// Writes the CUP file to `writer` in the given encoding.
    ///
    /// The output starts with a header line that lists all 14 column keys in
    /// the order of the specification, from `name` to `pics`. One record per
    /// waypoint follows. When [`tasks`](CupFile::tasks) is not empty, the task
    /// separator line and the tasks follow. Without tasks, the output has no
    /// task separator line. Every line ends with `\n`, and the output has no
    /// byte order mark.
    ///
    /// Each task is written as its task line, followed by the `Options`
    /// record, the `ObsZone=N` records, the `Point=N` records and the
    /// `STARTS=` record, each only when the task has them.
    ///
    /// A field is wrapped in double quotes only when it contains a comma, a
    /// double quote or a line break, except in the `Options` and `ObsZone=N`
    /// records, which are never quoted. `STARTS=` and the first name after it
    /// are one field, so quotes for that name also enclose `STARTS=`, such as
    /// `"STARTS=Start, North",Hodos`. A task line without a description
    /// and without waypoint names has a single empty field and is written as
    /// `""`.
    ///
    /// The boolean task options and the `Line` key of an observation zone are
    /// written as `True` or `False`.
    ///
    /// The writer does not check values. For example, an out-of-range latitude
    /// is written as given.
    ///
    /// The whole output is formatted and encoded before anything is written,
    /// so `writer` receives nothing when encoding fails.
    ///
    /// # Errors
    ///
    /// - [`Error::Encoding`] when the output contains a character that
    ///   `encoding` can't represent. Only [`Encoding::Windows1252`] has such
    ///   characters.
    /// - [`Error::Io`] when writing to `writer` fails.
    pub fn to_writer_with_encoding<W: Write>(
        &self,
        writer: W,
        encoding: Encoding,
    ) -> Result<(), Error> {
        writer::write(self, writer, encoding)
    }

    /// Writes the CUP file as UTF-8 to the file at `path`.
    ///
    /// Creates the file, or truncates it when it already exists. See
    /// [`CupFile::to_writer_with_encoding()`] for the output format.
    ///
    /// See the [crate documentation](crate) for an example.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Io`] when the file can't be created or written.
    pub fn to_path<P: AsRef<Path>>(&self, path: P) -> Result<(), Error> {
        self.to_path_with_encoding(path, Encoding::Utf8)
    }

    /// Writes the CUP file in the given encoding to the file at `path`.
    ///
    /// Creates the file, or truncates it when it already exists. See
    /// [`CupFile::to_writer_with_encoding()`] for the output format.
    ///
    /// See the [crate documentation](crate) for an example.
    ///
    /// # Errors
    ///
    /// - [`Error::Encoding`] when the output contains a character that
    ///   `encoding` can't represent. The file is created (and truncated)
    ///   before the content is encoded, so this error leaves an empty file at
    ///   `path`.
    /// - [`Error::Io`] when the file can't be created or written.
    pub fn to_path_with_encoding<P: AsRef<Path>>(
        &self,
        path: P,
        encoding: Encoding,
    ) -> Result<(), Error> {
        let file = File::create(path)?;
        self.to_writer_with_encoding(file, encoding)
    }

    /// Writes the CUP file to a [`String`].
    ///
    /// The output is the same as the UTF-8 output of
    /// [`CupFile::to_writer_with_encoding()`].
    ///
    /// See the [crate documentation](crate) for an example.
    ///
    /// # Errors
    ///
    /// Never returns an error. The [`Result`] comes from the formatting it
    /// shares with [`CupFile::to_writer()`], which here writes UTF-8 into an
    /// in-memory buffer.
    pub fn to_string(&self) -> Result<String, Error> {
        let mut buf = Vec::new();
        self.to_writer(&mut buf)?;
        String::from_utf8(buf).map_err(|e| Error::Encoding(e.to_string()))
    }
}

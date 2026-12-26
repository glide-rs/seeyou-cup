//! The [`enum@Error`] and [`Warning`] types, and the [`ParseIssue`] that they
//! share.

use csv::StringRecord;
use thiserror::Error;

/// An error that stops reading or writing a CUP file.
///
/// When reading, the parser recovers from some problems and reports them as a
/// [`Warning`] instead. See [`Warning`] for which problems these are.
#[derive(Debug, Error)]
pub enum Error {
    /// Reading the input or writing the output failed, or a file couldn't be
    /// opened or created.
    #[error(transparent)]
    Io(#[from] std::io::Error),

    /// The input is not a valid CUP file.
    ///
    /// [`CupFile::from_reader()`](crate::CupFile::from_reader) lists the
    /// causes.
    ///
    /// The [`ParseIssue`] says what is wrong and, when the problem belongs to
    /// one record, on which line. The [`Display`](std::fmt::Display) output
    /// combines both, such as
    /// `Parse error on line 1: Missing required column: country`.
    #[error("Parse error{}: {}", .0.line.map(|l| format!(" on line {l}")).unwrap_or_default(), .0.message)]
    Parse(ParseIssue),

    /// The output contains a character that the requested
    /// [`Encoding`](crate::Encoding) can't represent.
    ///
    /// Only writing returns this error.
    #[error("Encoding error: {0}")]
    Encoding(String),

    /// Wraps an error from the `csv` crate.
    #[error(transparent)]
    Csv(#[from] csv::Error),
}

impl From<ParseIssue> for Error {
    fn from(issue: ParseIssue) -> Self {
        Error::Parse(issue)
    }
}

/// A problem the parser recovered from while it read a CUP file.
///
/// The reading methods, such as
/// [`CupFile::from_reader()`](crate::CupFile::from_reader), return the
/// warnings together with the [`CupFile`](crate::CupFile). Only problems in
/// the waypoints become warnings:
///
/// - A waypoint in the waypoint section that can't be read is left out of
///   [`CupFile::waypoints`](crate::CupFile::waypoints). This happens when its
///   name is empty or its latitude or longitude is invalid. The message starts
///   with `Skipped waypoint:`.
/// - An `elev`, `style`, `rwdir`, `rwlen` or `rwwidth` field with an invalid
///   value is ignored, and the waypoint is kept. An unknown waypoint style
///   becomes [`WaypointStyle::Unknown`](crate::WaypointStyle::Unknown). An
///   invalid elevation, runway direction, runway length or runway width becomes
///   `None`. The message starts with `Ignored field:`.
///
/// An [inline waypoint](crate::Task::points) gets the same `Ignored field:`
/// warnings, but a problem that would skip it stops reading instead.
/// [`Task::points`](crate::Task::points) has the details.
///
/// Other problems don't produce warnings. Some of them stop reading with an
/// [`enum@Error`]. For the others, the parser drops the invalid value or reads
/// it as `false`, without a warning. The fields of
/// [`TaskOptions`](crate::TaskOptions) and
/// [`ObservationZone`](crate::ObservationZone) say which values are treated
/// this way, and [`Task`](crate::Task) says which records are ignored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Warning(ParseIssue);

impl Warning {
    /// Returns the description of the problem.
    ///
    /// The description starts with `Skipped waypoint:` or `Ignored field:`,
    /// as described on [`Warning`], followed by the cause.
    pub fn message(&self) -> &str {
        &self.0.message
    }

    /// Returns the line number in the input where the record with the problem
    /// starts.
    ///
    /// Line numbers count from 1 and include blank lines, so the header line
    /// is line 1 unless blank lines come before it. This holds for every
    /// record, including records in the task section. Returns `None` when the
    /// problem belongs to no record.
    pub fn line(&self) -> Option<u64> {
        self.0.line
    }
}

impl From<ParseIssue> for Warning {
    fn from(issue: ParseIssue) -> Self {
        Warning(issue)
    }
}

/// The description and line number of the problem behind an [`Error::Parse`].
///
/// # Examples
///
/// ```
/// use seeyou_cup::{CupFile, Error};
///
/// let result = CupFile::from_str("name,code\n");
/// let Err(Error::Parse(issue)) = result else {
///     panic!("the header line lacks required column keys");
/// };
/// assert_eq!(issue.message(), "Missing required column: country");
/// assert_eq!(issue.line(), Some(1));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseIssue {
    /// The description of the problem.
    message: String,
    /// The line number, with the meaning of [`Warning::line()`].
    line: Option<u64>,
}

impl ParseIssue {
    /// Returns the description of the problem.
    pub fn message(&self) -> &str {
        &self.message
    }

    /// Returns the line number in the input where the record with the problem
    /// starts.
    ///
    /// Line numbers count as described on [`Warning::line()`]. Returns `None`
    /// when the problem belongs to no record, such as when the input is empty.
    pub fn line(&self) -> Option<u64> {
        self.line
    }

    /// Creates an issue with `message` and no line number.
    ///
    /// Call [`ParseIssue::with_record()`] to add the line number when the
    /// issue belongs to a record.
    pub(crate) fn new(message: impl Into<String>) -> Self {
        let message = message.into();
        let line = None;
        Self { message, line }
    }

    /// Replaces the line number with the line where `record` starts, as
    /// reported by the `csv` reader (counting from 1).
    ///
    /// A record built in code instead of read by the `csv` reader has no
    /// position, so the line number becomes `None`.
    pub(crate) fn with_record(self, record: &StringRecord) -> Self {
        let message = self.message;
        let line = record.position().map(|p| p.line());
        Self { message, line }
    }
}

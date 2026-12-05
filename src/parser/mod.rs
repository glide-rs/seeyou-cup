//! Reads a CUP file into a [`CupFile`].
//!
//! [`parse()`] decodes the bytes and passes the text to the waypoint section
//! parser ([`waypoint`]) and then to the task section parser ([`task`]). Both
//! read from one CSV reader, so the task section parser continues right after
//! the [task separator line](TASK_SEPARATOR). [`column_map`] maps the header
//! line to column positions, and [`basics`] parses coordinates.

mod basics;
mod column_map;
mod task;
mod waypoint;

use crate::CupFile;
use crate::Encoding;
use crate::error::{Error, ParseIssue, Warning};
use crate::parser::column_map::ColumnMap;
use crate::parser::task::parse_tasks;
use crate::parser::waypoint::parse_waypoints;
use csv::StringRecord;
use encoding_rs::{Encoding as EncodingImpl, UTF_8, WINDOWS_1252};
use std::borrow::Cow;
use std::io::Read;

/// The task separator line. It ends the waypoint section and starts the task
/// section.
pub const TASK_SEPARATOR: &str = "-----Related Tasks-----";

/// Reads all bytes from `reader`, decodes them and parses the result.
///
/// With `encoding` set to `None` the encoding is detected as
/// [`CupFile::from_reader()`] describes. Otherwise the bytes are decoded with
/// the given encoding (see [`decode_with_encoding()`]).
///
/// Returns [`Error::Io`] when reading fails, and otherwise the errors of
/// [`parse_content()`]. Decoding never fails.
pub fn parse<R: Read>(
    mut reader: R,
    encoding: Option<Encoding>,
) -> Result<(CupFile, Vec<Warning>), Error> {
    let mut bytes = Vec::new();
    reader.read_to_end(&mut bytes)?;

    let content = match encoding {
        Some(enc) => decode_with_encoding(&bytes, enc)?,
        None => decode_auto(&bytes)?,
    };

    parse_content(&content)
}

/// Decodes `bytes` with the given encoding.
///
/// Invalid bytes become U+FFFD without an error or warning. A UTF-8 byte
/// order mark at the start of `bytes` overrides `encoding`, because
/// `encoding_rs` checks for it before decoding. Never returns an error.
fn decode_with_encoding(bytes: &[u8], encoding: Encoding) -> Result<Cow<'_, str>, Error> {
    let encoding_impl: &'static EncodingImpl = match encoding {
        Encoding::Utf8 => UTF_8,
        Encoding::Windows1252 => WINDOWS_1252,
    };

    let (content, _, _had_errors) = encoding_impl.decode(bytes);
    Ok(content)
}

/// Decodes `bytes` as UTF-8 when they are valid UTF-8, and as Windows-1252
/// otherwise.
///
/// When `bytes` are valid UTF-8 and start with a byte order mark, the mark
/// stays in the returned text as U+FEFF. The `csv` reader in
/// [`parse_content()`] skips it.
///
/// In the Windows-1252 fallback, `WINDOWS_1252.decode()` first checks for a
/// byte order mark. When it finds one, it decodes with the encoding the mark
/// names and replaces invalid bytes with U+FFFD. Never returns an error.
fn decode_auto(bytes: &[u8]) -> Result<Cow<'_, str>, Error> {
    match std::str::from_utf8(bytes) {
        Ok(s) => Ok(s.into()),
        Err(_) => {
            // The CUP specification allows only UTF-8 and Windows-1252, and
            // Windows-1252 maps every byte to a character.
            let (content, _, _) = WINDOWS_1252.decode(bytes);
            Ok(content)
        }
    }
}

/// Parses decoded CUP file text into a [`CupFile`] and its warnings.
///
/// The text is trimmed first, so its first non-blank line is the header line.
/// [`ColumnMap`] turns it into column positions. The records up to the task
/// separator line are waypoints ([`parse_waypoints()`]) and the records after
/// it are tasks ([`parse_tasks()`]). [`locate_record()`] corrects the line
/// number of each record, so that it counts the lines of the untrimmed text.
///
/// Returns [`Error::Parse`] when the text is empty or only whitespace, and
/// when the header line lacks a required column key. The waypoint and task
/// section parsers add their own errors and push [`Warning`]s for problems
/// they recover from. The `csv` reader could also return [`Error::Csv`], but
/// it never fails on decoded text in memory.
fn parse_content(content: &str) -> Result<(CupFile, Vec<Warning>), Error> {
    let trimmed = content.trim();
    if trimmed.is_empty() {
        return Err(ParseIssue::new("Empty file").into());
    }

    let leading = &content[..content.len() - content.trim_start().len()];
    let leading_lines = leading.matches('\n').count() as u64;
    let content = trimmed.as_bytes();

    let mut warnings = Vec::new();

    // Records have different field counts: waypoints, the task separator
    // line, task lines, and the records that follow a task line.
    let mut csv_reader = csv::ReaderBuilder::new()
        .flexible(true)
        .from_reader(content);

    let mut headers = csv_reader.headers()?.clone();
    locate_record(&mut headers, content, leading_lines);
    let column_map = ColumnMap::try_from(&headers)
        .map_err(|error| ParseIssue::new(error).with_record(&headers))?;

    let mut csv_iter = csv_reader.records().map(|result| {
        result.map(|mut record| {
            locate_record(&mut record, content, leading_lines);
            record
        })
    });
    let waypoints = parse_waypoints(&mut csv_iter, &column_map, &mut warnings)?;
    let tasks = parse_tasks(&mut csv_iter, &column_map, &mut warnings)?;

    Ok((CupFile { waypoints, tasks }, warnings))
}

/// Sets the line number of `record` to the line where the record starts.
///
/// The `csv` reader takes the position of a record right after the end of the
/// previous record. That is before the empty lines that the reader skips, and
/// with CRLF line endings before the `\n` of the previous line ending. This
/// counts the line endings between that position and the first byte of the
/// record in `content`, and adds `leading_lines` for the lines that were
/// trimmed off before `content`.
fn locate_record(record: &mut StringRecord, content: &[u8], leading_lines: u64) {
    let Some(mut position) = record.position().cloned() else {
        return;
    };

    let start = position.byte() as usize;
    let line_endings = content[start..]
        .iter()
        .take_while(|&&byte| byte == b'\r' || byte == b'\n');
    let skipped_lines = line_endings.filter(|&&byte| byte == b'\n').count() as u64;

    position.set_line(position.line() + skipped_lines + leading_lines);
    record.set_position(Some(position));
}

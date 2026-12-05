//! Parses the task section into [`Task`]s.
//!
//! See [`Task`] for the structure of the task section.

use crate::error::ParseIssue;
use crate::parser::column_map::ColumnMap;
use crate::parser::waypoint;
use crate::{Error, ObsZoneStyle, ObservationZone, Task, TaskOptions, Warning, Waypoint};
use csv::StringRecord;

/// Parses the records after the task separator line into tasks.
///
/// Each record that does not start with `Options`, `ObsZone=`, `Point=` or
/// `STARTS=` is a task line and starts a new task. See [`Task`] for how the
/// other records attach to it.
///
/// Returns [`Error::Parse`] for the problems that [`parse_task_line()`],
/// [`parse_options_line()`], [`parse_obszone_line()`] and
/// [`parse_inline_waypoint_line_with_index()`] reject. The `csv` reader does
/// not fail on decoded text in memory, so [`Error::Csv`] does not occur.
pub fn parse_tasks(
    csv_iter: &mut impl Iterator<Item = Result<StringRecord, csv::Error>>,
    column_map: &ColumnMap,
    warnings: &mut Vec<Warning>,
) -> Result<Vec<Task>, Error> {
    let mut tasks = Vec::new();

    let mut csv_iter = csv_iter.peekable();
    'outer: while let Some(result) = csv_iter.next() {
        let record = result?;

        // `as_slice()` joins the fields without separators, so the check sees
        // the start of the first non-empty field, which for these records is
        // the keyword field. `Options` has no `=` because real files contain
        // a bare `Options` record without settings.
        let line = record.as_byte_record().as_slice();
        if line.starts_with(b"Options")
            || line.starts_with(b"ObsZone=")
            || line.starts_with(b"Point=")
            || line.starts_with(b"STARTS=")
        {
            continue;
        }

        let mut task = parse_task_line(&record).map_err(|issue| issue.with_record(&record))?;

        // Peeking leaves the next task line in the iterator for the outer
        // loop, which starts a new task with it.
        while let Some(result) = csv_iter.peek() {
            let Ok(record) = result else {
                break 'outer;
            };

            let next_line = record.as_byte_record().as_slice();

            if next_line.starts_with(b"Options") {
                let options =
                    parse_options_line(record).map_err(|issue| issue.with_record(record))?;
                task.options = Some(options);
                csv_iter.next();
            } else if next_line.starts_with(b"ObsZone=") {
                let zone = parse_obszone_line(record).map_err(|issue| issue.with_record(record))?;
                task.observation_zones.push(zone);
                csv_iter.next();
            } else if next_line.starts_with(b"Point=") {
                let (point_index, inline_waypoint) =
                    parse_inline_waypoint_line_with_index(record, column_map, warnings)
                        .map_err(|issue| issue.with_record(record))?;
                task.points.push((point_index as u32, inline_waypoint));
                csv_iter.next();
            } else if next_line.starts_with(b"STARTS=") {
                task.multiple_starts = parse_starts_line(record)?;
                csv_iter.next();
            } else {
                break;
            }
        }

        tasks.push(task);
    }

    Ok(tasks)
}

/// Parses a task line into a [`Task`] without the records that follow it.
///
/// The first field is the description, `None` when empty. Every following
/// field is a waypoint name, kept as written, including empty names. The task
/// options, observation zones, inline waypoints and multiple starts stay
/// empty. Returns an error for a record without fields.
fn parse_task_line(record: &StringRecord) -> Result<Task, ParseIssue> {
    if record.is_empty() {
        return Err(ParseIssue::new("Empty task line"));
    }

    let description = if record.get(0).map(|s| s.is_empty()).unwrap_or(true) {
        None
    } else {
        Some(record.get(0).unwrap().to_string())
    };

    let waypoint_names = record.iter().skip(1).map(|s| s.to_string()).collect();

    Ok(Task {
        description,
        waypoint_names,
        options: None,
        observation_zones: Vec::new(),
        points: Vec::new(),
        multiple_starts: Vec::new(),
    })
}

/// Parses an `Options` record into [`TaskOptions`].
///
/// Example record:
/// `Options,NoStart=12:34:56,TaskTime=01:45:12,WpDis=False,NearDis=0.7km,NearAlt=300.0m`
///
/// Returns an error when `NearDis` is not a valid [`Distance`](crate::Distance)
/// or `NearAlt` is not a valid [`Elevation`](crate::Elevation).
///
/// The parser ignores these problems without an error or a warning:
///
/// - Fields without `=` and unknown keys.
/// - Invalid `MaxPts`, `BeforePts`, `AfterPts` and `Bonus` values, which
///   become `None`.
///
/// See [`TaskOptions`] for how each key is read.
fn parse_options_line(record: &StringRecord) -> Result<TaskOptions, ParseIssue> {
    let mut options = TaskOptions {
        no_start: None,
        task_time: None,
        wp_dis: None,
        near_dis: None,
        near_alt: None,
        min_dis: None,
        random_order: None,
        max_pts: None,
        before_pts: None,
        after_pts: None,
        bonus: None,
    };

    for part in record.iter().skip(1) {
        if let Some((key, value)) = part.split_once('=') {
            match key {
                "NoStart" => options.no_start = Some(value.to_string()),
                "TaskTime" => options.task_time = Some(value.to_string()),
                "WpDis" => options.wp_dis = Some(value.eq_ignore_ascii_case("true")),
                "NearDis" => options.near_dis = Some(value.parse().map_err(ParseIssue::new)?),
                "NearAlt" => options.near_alt = Some(value.parse().map_err(ParseIssue::new)?),
                "MinDis" => options.min_dis = Some(value.eq_ignore_ascii_case("true")),
                "RandomOrder" => options.random_order = Some(value.eq_ignore_ascii_case("true")),
                "MaxPts" => options.max_pts = value.parse().ok(),
                "BeforePts" => options.before_pts = value.parse().ok(),
                "AfterPts" => options.after_pts = value.parse().ok(),
                "Bonus" => options.bonus = value.parse().ok(),
                _ => {}
            }
        }
    }

    Ok(options)
}

/// Parses an `ObsZone=N` record into an [`ObservationZone`].
///
/// Example record: `ObsZone=0,Style=2,R1=400m,A1=180,Line=1`
///
/// Returns an error when:
///
/// - The `ObsZone` index is missing or not a whole number of 0 or more.
/// - The `Style` is missing or not a known
///   [observation zone direction](ObsZoneStyle).
/// - `R1` or `R2` is not a valid [`Distance`](crate::Distance).
///
/// The parser ignores these problems without an error or a warning:
///
/// - Fields without `=` and unknown keys.
/// - Invalid `A1`, `A2` and `A12` values, which become `None`.
///
/// See [`ObservationZone`] for how each key is read.
fn parse_obszone_line(record: &StringRecord) -> Result<ObservationZone, ParseIssue> {
    let mut index = None;
    let mut style = None;
    let mut r1 = None;
    let mut a1 = None;
    let mut r2 = None;
    let mut a2 = None;
    let mut a12 = None;
    let mut line_val = None;

    for part in record.iter() {
        if let Some((key, value)) = part.split_once('=') {
            match key {
                "ObsZone" => index = value.parse().ok(),
                "Style" => {
                    if let Ok(val) = value.parse::<u8>() {
                        style = ObsZoneStyle::from_u8(val);
                    }
                }
                "R1" => r1 = Some(value.parse().map_err(ParseIssue::new)?),
                "A1" => a1 = value.parse().ok(),
                "R2" => r2 = Some(value.parse().map_err(ParseIssue::new)?),
                "A2" => a2 = value.parse().ok(),
                "A12" => a12 = value.parse().ok(),
                "Line" => line_val = Some(value == "1" || value.eq_ignore_ascii_case("true")),
                _ => {}
            }
        }
    }

    let index = index.ok_or_else(|| ParseIssue::new("Missing ObsZone index"))?;
    let style = style.ok_or_else(|| ParseIssue::new("Missing ObsZone style"))?;

    Ok(ObservationZone {
        index,
        style,
        r1,
        a1,
        r2,
        a2,
        a12,
        line: line_val,
    })
}

/// Parses a `STARTS=` record into the list of
/// [multiple starts](Task::multiple_starts).
///
/// Example record: `STARTS=Celovec,Hodos,Ratitovec,Jamnik`
///
/// Never returns an error. See [`Task::multiple_starts`] for how the names
/// are read.
fn parse_starts_line(record: &StringRecord) -> Result<Vec<String>, Error> {
    Ok(record
        .iter()
        .enumerate()
        .map(|(i, start)| {
            if i == 0 {
                start.strip_prefix("STARTS=").unwrap_or(start)
            } else {
                start
            }
        })
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect())
}

/// Parses a `Point=N` record into its index and an
/// [inline waypoint](Task::points).
///
/// Example record: `Point=1,"Point_3",PNT_3,,4627.136N,01412.856E,0.0m,1,,,,,,,`
///
/// Returns an error when the `N` in `Point=N` is missing or not a whole
/// number of 0 or more, or when [`waypoint::parse_waypoint()`] rejects the
/// waypoint fields. Pushes the same [`Warning`]s as
/// [`waypoint::parse_waypoint()`].
fn parse_inline_waypoint_line_with_index(
    record: &StringRecord,
    column_map: &ColumnMap,
    warnings: &mut Vec<Warning>,
) -> Result<(usize, Waypoint), ParseIssue> {
    let point_idx_str = record[0].trim_start_matches("Point=");
    let point_index = point_idx_str
        .parse::<usize>()
        .map_err(|_| ParseIssue::new(format!("Invalid point index: '{point_idx_str}'")))?;

    // After the `Point=N` field the fields follow the header line's column
    // order. Dropping that field lines them up with the positions in
    // `column_map`, so the waypoint parser can read them unchanged.
    // Keeping the position makes the warnings that `parse_waypoint()` pushes
    // point to this record.
    let mut waypoint_record = StringRecord::from(record.iter().skip(1).collect::<Vec<_>>());
    waypoint_record.set_position(record.position().cloned());

    let waypoint = waypoint::parse_waypoint(column_map, &waypoint_record, warnings)
        .map_err(ParseIssue::new)?;

    Ok((point_index, waypoint))
}

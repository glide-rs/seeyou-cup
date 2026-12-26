//! Writes one [`Task`] as the records of the task section.
//!
//! A task produces these records, in this order:
//!
//! 1. The task line: the [description](Task::description) followed by the
//!    [waypoint names](Task::waypoint_names).
//! 2. The `Options` record, when the task has [task options](Task::options).
//! 3. One `ObsZone=N` record per [observation zone](Task::observation_zones).
//! 4. One `Point=N` record per [inline waypoint](Task::points).
//! 5. The `STARTS=` record, when the task has
//!    [multiple starts](Task::multiple_starts).
//!
//! The task line, the `Point=N` records and the `STARTS=` record go through the
//! `csv` writer. The `Options` and `ObsZone=N` records are joined with commas
//! by hand.
//!
//! [`CupFile::to_writer_with_encoding()`](crate::CupFile::to_writer_with_encoding)
//! describes the resulting quoting and value formats.

use crate::writer::basics;
use crate::{Error, ObservationZone, Task, TaskOptions, Waypoint};
use csv::Writer;

/// Formats all records of `task`, separated by `\n`, without a line break
/// after the last record.
///
/// A missing description becomes an empty first field. See the
/// [module docs](self) for the record order.
///
/// This function returns `Result` because the `csv` writer and the UTF-8
/// conversion are fallible, but it never returns an error. The `csv`
/// writers write single records into memory, and their output is valid
/// UTF-8 because all inputs are `&str`.
pub fn format_task(task: &Task) -> Result<String, Error> {
    let mut result = String::new();

    {
        let mut output = Vec::new();
        let mut csv_writer = Writer::from_writer(&mut output);

        let mut record = vec![task.description.as_deref().unwrap_or("").to_string()];

        for name in &task.waypoint_names {
            record.push(name.clone());
        }

        csv_writer.write_record(&record)?;
        csv_writer.flush()?;
        drop(csv_writer);

        let task_line = String::from_utf8(output).map_err(|e| Error::Encoding(e.to_string()))?;
        // Removes the line terminator that the `csv` writer adds.
        result.push_str(task_line.trim_end());
    }

    if let Some(options) = &task.options {
        result.push('\n');
        result.push_str(&format_task_options(options)?);
    }

    for obs_zone in &task.observation_zones {
        result.push('\n');
        result.push_str(&format_observation_zone(obs_zone)?);
    }

    for (idx, waypoint) in &task.points {
        result.push('\n');
        result.push_str(&format_inline_waypoint_line(*idx as usize, waypoint)?);
    }

    if let Some((first, others)) = task.multiple_starts.split_first() {
        result.push('\n');
        result.push_str(&format_multiple_starts(first, others)?);
    }

    Ok(result)
}

/// Formats `options` as an `Options` record, such as
/// `Options,NoStart=12:34:56,WpDis=False,NearDis=0.7km`.
///
/// Only the options that are set are written, in this order: `NoStart`,
/// `TaskTime`, `WpDis`, `NearDis`, `NearAlt`, `MinDis`, `RandomOrder`,
/// `MaxPts`, `BeforePts`, `AfterPts`, `Bonus`. `NoStart` and `TaskTime` are
/// written as stored. Never returns an error.
fn format_task_options(options: &TaskOptions) -> Result<String, Error> {
    let mut parts = vec!["Options".to_string()];

    if let Some(no_start) = &options.no_start {
        parts.push(format!("NoStart={}", no_start));
    }
    if let Some(task_time) = &options.task_time {
        parts.push(format!("TaskTime={}", task_time));
    }
    if let Some(wp_dis) = options.wp_dis {
        parts.push(format!("WpDis={}", if wp_dis { "True" } else { "False" }));
    }
    if let Some(near_dis) = &options.near_dis {
        parts.push(format!("NearDis={near_dis}"));
    }
    if let Some(near_alt) = &options.near_alt {
        parts.push(format!("NearAlt={near_alt}"));
    }
    if let Some(min_dis) = options.min_dis {
        parts.push(format!("MinDis={}", if min_dis { "True" } else { "False" }));
    }
    if let Some(random_order) = options.random_order {
        parts.push(format!(
            "RandomOrder={}",
            if random_order { "True" } else { "False" }
        ));
    }
    if let Some(max_pts) = options.max_pts {
        parts.push(format!("MaxPts={}", max_pts));
    }
    if let Some(before_pts) = options.before_pts {
        parts.push(format!("BeforePts={}", before_pts));
    }
    if let Some(after_pts) = options.after_pts {
        parts.push(format!("AfterPts={}", after_pts));
    }
    if let Some(bonus) = options.bonus {
        parts.push(format!("Bonus={}", bonus));
    }

    Ok(parts.join(","))
}

/// Formats `obs_zone` as an `ObsZone=N` record, such as
/// `ObsZone=0,Style=2,R1=400m,A1=180,Line=True`.
///
/// The [index](ObservationZone::index) and the observation zone direction
/// (`Style`, as its number) are always written. The optional values follow
/// when set, in this order: `R1`, `A1`, `R2`, `A2`, `A12`, `Line`. Never
/// returns an error.
fn format_observation_zone(obs_zone: &ObservationZone) -> Result<String, Error> {
    let mut parts = vec![
        format!("ObsZone={}", obs_zone.index),
        format!("Style={}", obs_zone.style as u8),
    ];

    if let Some(r1) = &obs_zone.r1 {
        parts.push(format!("R1={r1}"));
    }
    if let Some(a1) = obs_zone.a1 {
        parts.push(format!("A1={}", a1));
    }
    if let Some(r2) = &obs_zone.r2 {
        parts.push(format!("R2={r2}"));
    }
    if let Some(a2) = obs_zone.a2 {
        parts.push(format!("A2={}", a2));
    }
    if let Some(a12) = obs_zone.a12 {
        parts.push(format!("A12={}", a12));
    }
    if let Some(line) = obs_zone.line {
        parts.push(format!("Line={}", if line { "True" } else { "False" }));
    }

    Ok(parts.join(","))
}

/// Formats the names of the multiple starts as a `STARTS=` record, such as
/// `STARTS=Celovec,Hodos`.
///
/// `STARTS=` and the `first` name are one field, so quotes for that name
/// enclose both, such as `"STARTS=Start, North",Hodos`. CSV readers only
/// treat a quote as such at the start of a field, so a quote after `STARTS=`
/// would become part of the name.
///
/// Never returns an error, like [`format_record()`].
fn format_multiple_starts(first: &str, others: &[String]) -> Result<String, Error> {
    let mut fields = vec![format!("STARTS={first}")];
    fields.extend_from_slice(others);
    format_record(&fields)
}

/// Formats `fields` as one record without a line terminator.
///
/// A field is wrapped in double quotes only when it contains a comma, a
/// double quote or a line break.
///
/// This function returns `Result` because the `csv` writer and the UTF-8
/// conversion are fallible, but it never returns an error. The `csv` writer
/// writes a single record into memory, and its output is valid UTF-8 because
/// all inputs are strings.
fn format_record(fields: &[String]) -> Result<String, Error> {
    let mut output = Vec::new();
    {
        let mut csv_writer = Writer::from_writer(&mut output);
        csv_writer.write_record(fields)?;
        csv_writer.flush()?;
    }

    let mut record = String::from_utf8(output).map_err(|e| Error::Encoding(e.to_string()))?;
    // Removes only the `\n` that the `csv` writer adds, because whitespace
    // before it can belong to the last field.
    record.pop();
    Ok(record)
}

/// Formats an inline waypoint as a `Point=N` record, such as
/// `Point=1,Point_3,PNT_3,,4627.136N,01412.856E,0m,1,,,,,,,`.
///
/// `index` is written unchanged as the `N` of `Point=N`. The waypoint fields
/// follow in the order of the header line and use the same formatting as
/// [`write_waypoint()`](crate::writer::waypoint::write_waypoint).
///
/// This function returns `Result` because the `csv` writer and the UTF-8
/// conversion are fallible, but it never returns an error. The `csv` writer
/// writes a single record into memory, and its output is valid UTF-8 because
/// all inputs are `&str`.
fn format_inline_waypoint_line(index: usize, waypoint: &Waypoint) -> Result<String, Error> {
    let pics = if waypoint.pictures.is_empty() {
        String::new()
    } else {
        waypoint.pictures.join(";")
    };

    let mut output = Vec::new();
    {
        let mut csv_writer = Writer::from_writer(&mut output);
        csv_writer.write_record([
            &format!("Point={}", index),
            &waypoint.name,
            &waypoint.code,
            &waypoint.country,
            &basics::format_latitude(waypoint.latitude),
            &basics::format_longitude(waypoint.longitude),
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
        csv_writer.flush()?;
    }

    let waypoint_line = String::from_utf8(output).map_err(|e| Error::Encoding(e.to_string()))?;
    // Removes the line terminator that the `csv` writer adds.
    Ok(waypoint_line.trim_end().to_string())
}

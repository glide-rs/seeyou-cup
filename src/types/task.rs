//! The [`Task`] and its [`TaskOptions`], [`ObservationZone`] and
//! [`ObsZoneStyle`].

use crate::types::waypoint::Waypoint;
use crate::{Distance, Elevation};

/// A competition or flight task: a description and an ordered list of
/// waypoint names, plus optional task options, observation zones, inline
/// waypoints and multiple starts.
///
/// Tasks come from the task section of a CUP file. The task section is
/// everything after the task separator line `-----Related Tasks-----`. Each
/// task starts with a task line, which has this layout:
///
/// ```text
/// description, takeoff, start, turnpoints..., finish, landing
/// ```
///
/// The first field is the [description](Task::description). All other fields
/// are the [waypoint names](Task::waypoint_names). The task line can be
/// followed by these records, which belong to the task until the next task
/// line:
///
/// - `Options`: the [task options](Task::options).
/// - `ObsZone=N`: one [observation zone](Task::observation_zones).
/// - `Point=N`: one [inline waypoint](Task::points).
/// - `STARTS=`: the [multiple starts](Task::multiple_starts).
///
/// A record that starts with `Options`, `ObsZone=`, `Point=` or `STARTS=` is
/// one of these records. Any other record starts a new task. The parser
/// accepts these records in any order. A second `Options` or `STARTS=` record
/// replaces the first one. The parser ignores such records when they come
/// before the first task line.
///
/// # Examples
///
/// ```
/// use seeyou_cup::CupFile;
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let input = r#"name,code,country,lat,lon,elev,style
/// -----Related Tasks-----
/// "Local",,"Start","Turn","Finish",
/// Options,WpDis=False,NearDis=0.7km
/// ObsZone=0,Style=2,R1=400m,A1=180,Line=1
/// "#;
/// let (cup_file, _warnings) = CupFile::from_str(input)?;
///
/// let task = &cup_file.tasks[0];
/// assert_eq!(task.description.as_deref(), Some("Local"));
/// // The takeoff and the landing are empty, so the task declares neither.
/// assert_eq!(task.waypoint_names, ["", "Start", "Turn", "Finish", ""]);
/// assert_eq!(task.options.as_ref().and_then(|o| o.wp_dis), Some(false));
/// assert_eq!(task.observation_zones.len(), 1);
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    /// Description of the task, from the first field of the task line.
    ///
    /// It is `None` when the field is empty. In that case SeeYou determines
    /// the task type when it loads the file.
    pub description: Option<String>,
    /// Waypoint names of the task in order: takeoff, start, turnpoints,
    /// finish and landing.
    ///
    /// These are all fields of the task line after the description, so the
    /// first name is the takeoff and the last name is the landing. The CUP
    /// specification requires each name to match the [name](Waypoint::name)
    /// of a waypoint in the waypoint section.
    ///
    /// An empty name is valid only for the takeoff and the landing. It means
    /// that the task declares no waypoint for it. The parser keeps every
    /// field as written, including empty ones, and does not check the names.
    pub waypoint_names: Vec<String>,
    /// Task options from the task's `Options` record, or `None` when the task
    /// has no such record.
    pub options: Option<TaskOptions>,
    /// Observation zones from the task's `ObsZone=N` records, in file order.
    pub observation_zones: Vec<ObservationZone>,
    /// Inline waypoints of the task, each with the `N` of its `Point=N`
    /// record.
    ///
    /// An inline waypoint is a waypoint defined in the task section with a
    /// `Point=N` record instead of in the waypoint section, such as:
    ///
    /// ```text
    /// Point=1,"Point_3",PNT_3,,4627.136N,01412.856E,0.0m,1,,,,,,,
    /// ```
    ///
    /// After the `Point=N` field, the record has the waypoint fields in the
    /// column order of the header line. The parser reads them like a record
    /// in the waypoint section, with one difference: a problem that would
    /// skip a waypoint there makes reading fail with
    /// [`Error::Parse`](crate::Error::Parse) here. A `Point=N` field where
    /// `N` is not a whole number of 0 or more also fails with `Error::Parse`.
    /// Problems that only affect one field add a [`Warning`](crate::Warning),
    /// as in the waypoint section.
    pub points: Vec<(u32, Waypoint)>,
    /// Names of the alternative start waypoints, from the task's `STARTS=`
    /// record, such as `STARTS=Celovec,Hodos,Ratitovec,Jamnik`.
    ///
    /// The CUP specification requires these waypoints to be defined, and all
    /// starts share the same observation zone. The parser trims spaces around
    /// each name, drops empty names and does not check the names. The list is
    /// empty when the task has no `STARTS=` record.
    pub multiple_starts: Vec<String>,
}

/// Task options: the settings from the `Options` record of a task.
///
/// An `Options` record looks like this:
///
/// ```text
/// Options,NoStart=12:34:56,TaskTime=01:45:12,WpDis=False,NearDis=0.7km,NearAlt=300.0m
/// ```
///
/// Each field after `Options` is a `key=value` setting. An option is `None`
/// when the record does not have its key. The CUP specification says that a
/// reading application then uses its default value.
///
/// The parser matches the keys case-sensitively. It ignores unknown keys and
/// fields without `=`. When a key repeats, the parser uses the last value. An
/// invalid `NearDis` or `NearAlt` value makes reading fail, even when a valid
/// value for the same key follows.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TaskOptions {
    /// Opening time of the start line, from the `NoStart` key, such as
    /// `12:34:56`.
    ///
    /// The text is kept as written, without any check.
    pub no_start: Option<String>,
    /// Designated time for the task, from the `TaskTime` key, such as
    /// `01:45:12`.
    ///
    /// The text is kept as written, without any check.
    pub task_time: Option<String>,
    /// How to calculate the task distance, from the `WpDis` key.
    ///
    /// `false` uses the fixes and `true` uses the waypoints. The parser reads
    /// `true` in any letter case as `Some(true)` and every other value,
    /// including `1`, as `Some(false)`.
    pub wp_dis: Option<bool>,
    /// Distance tolerance, from the `NearDis` key.
    ///
    /// An invalid value makes reading fail with
    /// [`Error::Parse`](crate::Error::Parse).
    pub near_dis: Option<Distance>,
    /// Altitude tolerance, from the `NearAlt` key.
    ///
    /// An invalid value makes reading fail with
    /// [`Error::Parse`](crate::Error::Parse).
    pub near_alt: Option<Elevation>,
    /// How to score an uncompleted leg, from the `MinDis` key.
    ///
    /// `false` calculates the maximum distance from the last observation
    /// zone. The parser reads `true` in any letter case as `Some(true)` and
    /// every other value, including `1`, as `Some(false)`.
    pub min_dis: Option<bool>,
    /// Whether the random order of waypoints is checked, from the
    /// `RandomOrder` key.
    ///
    /// The parser reads `true` in any letter case as `Some(true)` and every
    /// other value, including `1`, as `Some(false)`.
    pub random_order: Option<bool>,
    /// Maximum number of points, from the `MaxPts` key.
    ///
    /// A value that is not a whole number becomes `None` without a warning.
    pub max_pts: Option<u32>,
    /// Number of mandatory waypoints at the beginning, from the `BeforePts`
    /// key.
    ///
    /// `1` means the start line only. `2` means the start line plus the first
    /// point in the task sequence. A value that is not a whole number becomes
    /// `None` without a warning.
    pub before_pts: Option<u32>,
    /// Number of mandatory waypoints at the end, from the `AfterPts` key.
    ///
    /// `1` means the finish line only. `2` means the finish line plus one
    /// point before the finish in the task sequence. A value that is not a
    /// whole number becomes `None` without a warning.
    pub after_pts: Option<u32>,
    /// Bonus for crossing the finish line, from the `Bonus` key.
    ///
    /// A value that is not a number becomes `None` without a warning.
    pub bonus: Option<f64>,
}

/// One observation zone from an `ObsZone=N` record: the area that a pilot
/// must reach around a turnpoint, the start or the finish.
///
/// An `ObsZone=N` record looks like this:
///
/// ```text
/// ObsZone=1,Style=0,R1=35000m,A1=30,R2=12000m,A2=12,A12=123.4
/// ```
///
/// The zone is a sector with radius [`r1`](Self::r1) and half angle
/// [`a1`](Self::a1). The disc with radius [`r2`](Self::r2) is cut out of it,
/// and a sector with radius `r2` and half angle [`a2`](Self::a2) is added. A
/// zone without `r2` and `a2` has no such inner part. When
/// [`line`](Self::line) is `Some(true)`, the zone is a line instead of a
/// sector. The parser does not check how these values relate to each other.
///
/// Each field after `ObsZone=N` is a `key=value` setting. The parser
/// matches the keys case-sensitively and ignores unknown keys and fields
/// without `=`. An invalid `R1` or `R2` value makes reading fail, even when
/// a valid value for the same key follows. A missing or invalid `N` or
/// `Style` also makes reading fail, as [`index`](Self::index) and
/// [`style`](Self::style) describe.
#[derive(Debug, Clone, PartialEq)]
pub struct ObservationZone {
    /// Which waypoint name on the task line the zone belongs to, from the `N`
    /// in `ObsZone=N`.
    ///
    /// `0` is the start, which is the name right after the takeoff on the
    /// task line. The zone therefore belongs to
    /// [`waypoint_names[index + 1]`](Task::waypoint_names). The takeoff and
    /// the landing have no observation zone.
    ///
    /// When `N` is missing or not a whole number of 0 or more, reading fails
    /// with [`Error::Parse`](crate::Error::Parse).
    pub index: u32,
    /// Observation zone direction, from the `Style` key.
    ///
    /// When the key is missing or its value is not one of the
    /// [`ObsZoneStyle`] digits, reading fails with
    /// [`Error::Parse`](crate::Error::Parse).
    pub style: ObsZoneStyle,
    /// Radius of the outer sector, from the `R1` key.
    ///
    /// An invalid value makes reading fail with
    /// [`Error::Parse`](crate::Error::Parse).
    pub r1: Option<Distance>,
    /// Half angle of the outer sector in degrees, from the `A1` key.
    ///
    /// For example, `45` makes a 90 degree sector, and `180` makes a full
    /// circle (a cylinder) with radius [`r1`](Self::r1). A value that is not a
    /// number becomes `None` without a warning.
    pub a1: Option<f64>,
    /// Radius of the inner part, from the `R2` key.
    ///
    /// An invalid value makes reading fail with
    /// [`Error::Parse`](crate::Error::Parse).
    pub r2: Option<Distance>,
    /// Half angle of the inner sector in degrees, from the `A2` key.
    ///
    /// A value that is not a number becomes `None` without a warning.
    pub a2: Option<f64>,
    /// Direction of the zone in degrees, from the `A12` key.
    ///
    /// It applies when the observation zone direction is
    /// [`ObsZoneStyle::Fixed`]. A value that is not a number becomes `None`
    /// without a warning.
    pub a12: Option<f64>,
    /// Whether the zone is a line instead of a sector, from the `Line` key.
    ///
    /// The parser reads `1` and `true` in any letter case as `Some(true)` and
    /// every other value as `Some(false)`.
    pub line: Option<bool>,
}

/// Observation zone direction: how the direction of an observation zone is
/// set, from the `Style` key of an `ObsZone=N` record.
///
/// Each variant has its `Style` digit as its discriminant, so `style as u8`
/// gives the digit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObsZoneStyle {
    /// Fixed direction, given by [`ObservationZone::a12`] (`0`).
    Fixed = 0,
    /// Symmetrical (`1`).
    Symmetrical = 1,
    /// To the next point (`2`).
    ToNextPoint = 2,
    /// To the previous point (`3`).
    ToPreviousPoint = 3,
    /// To the start point (`4`).
    ToStartPoint = 4,
}

impl ObsZoneStyle {
    /// Returns the observation zone direction for a `Style` digit, or `None`
    /// for values above `4`.
    ///
    /// # Examples
    ///
    /// ```
    /// use seeyou_cup::ObsZoneStyle;
    ///
    /// assert_eq!(ObsZoneStyle::from_u8(2), Some(ObsZoneStyle::ToNextPoint));
    /// assert_eq!(ObsZoneStyle::from_u8(5), None);
    /// ```
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(ObsZoneStyle::Fixed),
            1 => Some(ObsZoneStyle::Symmetrical),
            2 => Some(ObsZoneStyle::ToNextPoint),
            3 => Some(ObsZoneStyle::ToPreviousPoint),
            4 => Some(ObsZoneStyle::ToStartPoint),
            _ => None,
        }
    }
}

//! Tests for unusual and malformed input.

use claims::{assert_err, assert_ok, assert_some};
use seeyou_cup::{CupFile, Error, ParseIssue};

#[test]
fn test_empty_file() {
    let input = "";
    let err = assert_err!(CupFile::from_str(input));
    insta::assert_snapshot!(err, @"Parse error: Empty file");
}

#[test]
fn test_header_only_no_waypoints() {
    let input = "name,code,country,lat,lon,elev,style\n";
    let (cup, _) = assert_ok!(CupFile::from_str(input));
    assert_eq!(cup.waypoints.len(), 0);
    assert_eq!(cup.tasks.len(), 0);
}

#[test]
fn test_missing_required_field_latitude() {
    let input = r#"name,code,country,lon,elev,style
"Test",T,XX,00405.003W,500m,1
"#;
    let err = assert_err!(CupFile::from_str(input));
    insta::assert_snapshot!(err, @"Parse error on line 1: Missing required column: lat");
}

#[test]
fn test_missing_required_field_longitude() {
    let input = r#"name,code,country,lat,elev,style
"Test",T,XX,5147.809N,500m,1
"#;
    let err = assert_err!(CupFile::from_str(input));
    insta::assert_snapshot!(err, @"Parse error on line 1: Missing required column: lon");
}

#[test]
fn test_missing_required_field_elevation() {
    let input = r#"name,code,country,lat,lon,style
"Test",T,XX,5147.809N,00405.003W,1
"#;
    let err = assert_err!(CupFile::from_str(input));
    insta::assert_snapshot!(err, @"Parse error on line 1: Missing required column: elev");
}

#[test]
fn test_missing_required_field_style() {
    let input = r#"name,code,country,lat,lon,elev
"Test",T,XX,5147.809N,00405.003W,500m
"#;
    let err = assert_err!(CupFile::from_str(input));
    insta::assert_snapshot!(err, @"Parse error on line 1: Missing required column: style");
}

#[test]
fn test_original_seeyou_column_keys() {
    let input = r#"Title,Code,Country,Latitude,Longitude,Elevation,Style,Direction,Length,Frequency,Description
"Test",T,XX,5147.809N,00405.003W,500m,5,090,1200m,123.500,"Some text"
"#;
    let (cup, warnings) = assert_ok!(CupFile::from_str(input));
    assert!(warnings.is_empty());

    let short_keys = r#"name,code,country,lat,lon,elev,style,rwdir,rwlen,freq,desc
"Test",T,XX,5147.809N,00405.003W,500m,5,090,1200m,123.500,"Some text"
"#;
    let (expected, _) = assert_ok!(CupFile::from_str(short_keys));
    assert_eq!(cup, expected);
}

#[test]
fn test_whitespace_around_column_keys() {
    let input = "name, code,country ,\tlat,lon,elev,style, desc \n\
        Test,T,XX,5147.809N,00405.003W,500m,1,Some text\n";
    let (cup, warnings) = assert_ok!(CupFile::from_str(input));
    assert!(warnings.is_empty());
    assert_eq!(cup.waypoints[0].code, "T");
    assert_eq!(cup.waypoints[0].country, "XX");
    assert_eq!(cup.waypoints[0].description, "Some text");
}

#[test]
fn test_duplicate_column_keys() {
    let input = r#"name,code,country,lat,lon,elev,style,name
"First",T,XX,5147.809N,00405.003W,500m,1,"Last"
"#;
    let (cup, warnings) = assert_ok!(CupFile::from_str(input));
    assert!(warnings.is_empty());
    assert_eq!(cup.waypoints[0].name, "Last");
}

#[test]
fn test_name_and_title_column_keys() {
    let input = r#"name,code,country,lat,lon,elev,style,title
"First",T,XX,5147.809N,00405.003W,500m,1,"Last"
"#;
    let (cup, warnings) = assert_ok!(CupFile::from_str(input));
    assert!(warnings.is_empty());
    assert_eq!(cup.waypoints[0].name, "Last");
}

// The unclosed quote runs to the end of the input, so the whole record
// becomes one `name` field and the `lat` field is empty.
#[test]
fn test_malformed_csv_unclosed_quotes() {
    let input = r#"name,code,country,lat,lon,elev,style
"Test,T,XX,5147.809N,00405.003W,500m,1
"#;
    let (cup, warnings) = assert_ok!(CupFile::from_str(input));
    assert_eq!(cup.waypoints.len(), 0);
    assert_eq!(warnings.len(), 1);
    insta::assert_compact_debug_snapshot!(warnings, @r#"[Warning(ParseIssue { message: "Skipped waypoint: Invalid latitude format: '' (expected 9 characters, got 0)", line: Some(2) })]"#);
}

#[test]
fn test_truncated_file_incomplete_row() {
    let input = r#"name,code,country,lat,lon,elev,style
"Test",T,XX,5147.809N,00405.003W
"#;
    let (cup, warnings) = assert_ok!(CupFile::from_str(input));
    assert_eq!(cup.waypoints.len(), 1);
    assert_eq!(cup.waypoints[0].elevation, None);
    assert_eq!(warnings.len(), 1);
    insta::assert_compact_debug_snapshot!(warnings, @r#"[Warning(ParseIssue { message: "Ignored field: Unknown waypoint style: ''", line: Some(2) })]"#);
}

#[test]
fn test_crlf_line_endings() {
    let input =
        "name,code,country,lat,lon,elev,style\r\n\"Test\",T,XX,5147.809N,00405.003W,500m,1\r\n";
    let (cup, _) = assert_ok!(CupFile::from_str(input));
    assert_eq!(cup.waypoints.len(), 1);
    assert_eq!(cup.waypoints[0].name, "Test");
}

#[test]
fn test_leading_trailing_whitespace_in_field_values() {
    let input = r#"name,code,country,lat,lon,elev,style
"  Test  ","  T  ","  XX  ",5147.809N,00405.003W,500m,1
"#;
    let (cup, _) = assert_ok!(CupFile::from_str(input));
    assert_eq!(cup.waypoints[0].name, "  Test  ");
    assert_eq!(cup.waypoints[0].code, "  T  ");
    assert_eq!(cup.waypoints[0].country, "  XX  ");
}

#[test]
fn test_tab_characters_in_csv() {
    let input = "name\tcode\tcountry\tlat\tlon\telev\tstyle\n\"Test\"\t\"T\"\t\"XX\"\t5147.809N\t00405.003W\t500m\t1\n";
    let err = assert_err!(CupFile::from_str(input));
    // Without commas the whole header line is one column key, so every required
    // column key is missing.
    assert!(format!("{}", err).contains("Parse error") || format!("{}", err).contains("Missing"));
}

#[test]
fn test_unicode_characters_beyond_ascii() {
    let input = r#"name,code,country,lat,lon,elev,style,desc
"Zürich ✈️","ZUR","CH",4723.033N,00829.967E,408m,5,"Airport with émojis and ümlaunts"
"#;
    let (cup, _) = assert_ok!(CupFile::from_str(input));
    assert_eq!(cup.waypoints.len(), 1);
    assert_eq!(cup.waypoints[0].name, "Zürich ✈️");
    assert_eq!(
        &cup.waypoints[0].description,
        "Airport with émojis and ümlaunts"
    );
}

#[test]
fn test_file_with_only_task_section_should_fail() {
    let input = r#"-----Related Tasks-----
"Task 1","","Waypoint1","Waypoint2",""
"#;
    let err = assert_err!(CupFile::from_str(input));
    // The first line is always read as the header line, and the task separator
    // line holds none of the required column keys.
    assert!(format!("{}", err).contains("Parse error") || format!("{}", err).contains("Missing"));
}

#[test]
fn test_task_with_inline_waypoint_definition() {
    let input = r#"name,code,country,lat,lon,elev,style
"Start","S","XX",5147.809N,00405.003W,500m,2
-----Related Tasks-----
"Task with inline","","Start","Inline TP",""
Point=1,"Inline TP","T1","XX",5148.000N,00406.000W,600m,1
"#;
    let (cup, _) = assert_ok!(CupFile::from_str(input));
    assert_eq!(cup.waypoints.len(), 1);
    assert_eq!(cup.tasks.len(), 1);

    assert_eq!(cup.tasks[0].points.len(), 1);
    // The parser stores the index from `Point=1` as written and does not
    // match it against the task line names.
    assert_eq!(cup.tasks[0].points[0].0, 1);
    assert_eq!(cup.tasks[0].points[0].1.name, "Inline TP");
}

#[test]
fn test_mixed_inline_and_referenced_waypoints() {
    let input = r#"name,code,country,lat,lon,elev,style
"Start","S","XX",5147.809N,00405.003W,500m,2
"Finish","F","XX",5149.000N,00407.000W,700m,2
-----Related Tasks-----
"Mixed Task","","Start","Inline TP","Finish",""
Point=1,"Inline TP","T1","XX",5148.000N,00406.000W,600m,1
"#;
    let (cup, _) = assert_ok!(CupFile::from_str(input));
    assert_eq!(cup.waypoints.len(), 2);
    assert_eq!(cup.tasks.len(), 1);

    assert_eq!(
        cup.tasks[0].waypoint_names,
        vec!["", "Start", "Inline TP", "Finish", ""]
    );
    assert_eq!(cup.tasks[0].points.len(), 1);
    assert_eq!(cup.tasks[0].points[0].1.name, "Inline TP");
}

#[test]
fn test_preserve_all_task_fields_roundtrip() {
    let input = r#"name,code,country,lat,lon,elev,style
"Start","S","XX",5147.809N,00405.003W,500m,2
"TP1","T1","XX",5148.000N,00406.000W,600m,1
"Finish","F","XX",5149.000N,00407.000W,700m,2
-----Related Tasks-----
"Complete Task","","Start","TP1","Finish",""
Options,NoStart=12:00:00,TaskTime=03:00:00,WpDis=True,NearDis=0.5km,NearAlt=300m,MinDis=True,RandomOrder=False,MaxPts=1000,BeforePts=300,AfterPts=200,Bonus=100
ObsZone=0,Style=0,R1=3000m,A1=180,R2=1000m,A2=90,A12=45,Line=True
ObsZone=1,Style=1,R1=500m,A1=0,R2=0m,A2=0,A12=0,Line=False
STARTS="Start","Start2"
"#;
    let (cup, _) = assert_ok!(CupFile::from_str(input));

    let output = assert_ok!(cup.to_string());

    let (cup2, _) = assert_ok!(CupFile::from_str(&output));

    assert_eq!(cup2.tasks.len(), 1);
    let task = &cup2.tasks[0];

    assert_some!(&task.options);

    assert_eq!(task.observation_zones.len(), 2);

    assert!(!task.multiple_starts.is_empty());
}

#[test]
fn test_line_numbers_with_leading_blank_lines() {
    let input = "\n\nname,code,country,lat,lon,elev,style\nA,A,DE,4800.000N,01100.000E,0m,99\n";
    let (_, warnings) = assert_ok!(CupFile::from_str(input));
    insta::assert_compact_debug_snapshot!(warnings, @r#"[Warning(ParseIssue { message: "Ignored field: Unknown waypoint style: '99'", line: Some(4) })]"#);
}

#[test]
fn test_line_numbers_with_leading_blank_lines_in_header_error() {
    let input = "\n\nname,code,country,lat,lon,elev\n";
    let err = assert_err!(CupFile::from_str(input));
    insta::assert_snapshot!(err, @"Parse error on line 3: Missing required column: style");
}

#[test]
fn test_line_numbers_with_blank_lines_between_records() {
    let input = "name,code,country,lat,lon,elev,style\n\
        A,A,DE,4800.000N,01100.000E,0m,1\n\
        \n\
        B,B,DE,4800.000N,01100.000E,0m,99\n";
    let (_, warnings) = assert_ok!(CupFile::from_str(input));
    insta::assert_compact_debug_snapshot!(warnings, @r#"[Warning(ParseIssue { message: "Ignored field: Unknown waypoint style: '99'", line: Some(4) })]"#);
}

#[test]
fn test_line_numbers_with_crlf_line_endings() {
    let input = "name,code,country,lat,lon,elev,style\r\n\
        A,A,DE,4800.000N,01100.000E,0m,99\r\n";
    let (_, warnings) = assert_ok!(CupFile::from_str(input));
    insta::assert_compact_debug_snapshot!(warnings, @r#"[Warning(ParseIssue { message: "Ignored field: Unknown waypoint style: '99'", line: Some(2) })]"#);
}

#[test]
fn test_line_numbers_with_crlf_blank_lines_between_records() {
    let input = "name,code,country,lat,lon,elev,style\r\n\
        A,A,DE,4800.000N,01100.000E,0m,1\r\n\
        \r\n\
        \r\n\
        B,B,DE,4800.000N,01100.000E,0m,99\r\n";
    let (_, warnings) = assert_ok!(CupFile::from_str(input));
    insta::assert_compact_debug_snapshot!(warnings, @r#"[Warning(ParseIssue { message: "Ignored field: Unknown waypoint style: '99'", line: Some(5) })]"#);
}

#[test]
fn test_line_numbers_in_task_section_errors() {
    let input = "name,code,country,lat,lon,elev,style\n\
        -----Related Tasks-----\n\
        \"Task\",\"A\",\"B\"\n\
        ObsZone=x,Style=1\n";
    let err = assert_err!(CupFile::from_str(input));
    insta::assert_snapshot!(err, @"Parse error on line 4: Missing ObsZone index");
}

#[test]
fn test_line_numbers_in_inline_waypoint_errors() {
    let input = "name,code,country,lat,lon,elev,style\n\
        -----Related Tasks-----\n\
        \"Task\",\"A\",\"B\"\n\
        Point=1,\"A\",A,DE,invalid,01100.000E,0m,1\n";
    let err = assert_err!(CupFile::from_str(input));
    insta::assert_snapshot!(err, @"Parse error on line 4: Invalid latitude format: 'invalid' (expected 9 characters, got 7)");
}

#[test]
fn test_line_numbers_in_inline_waypoint_warnings() {
    let input = "name,code,country,lat,lon,elev,style\n\
        -----Related Tasks-----\n\
        \"Task\",\"A\",\"B\"\n\
        Point=1,\"A\",A,DE,4800.000N,01100.000E,0m,99\n";
    let (_, warnings) = assert_ok!(CupFile::from_str(input));
    insta::assert_compact_debug_snapshot!(warnings, @r#"[Warning(ParseIssue { message: "Ignored field: Unknown waypoint style: '99'", line: Some(4) })]"#);
}

#[test]
fn test_parse_error_message_and_line() {
    fn parse_issue(input: &str) -> ParseIssue {
        match CupFile::from_str(input) {
            Err(Error::Parse(issue)) => issue,
            result => panic!("Expected `Error::Parse`, got {result:?}"),
        }
    }

    let issue = parse_issue("name,code\n");
    assert_eq!(issue.message(), "Missing required column: country");
    assert_eq!(issue.line(), Some(1));

    let issue = parse_issue("");
    assert_eq!(issue.message(), "Empty file");
    assert_eq!(issue.line(), None);
}

//! Tests for encoding detection and for reading with an explicit encoding.

use claims::assert_ok;
use insta::assert_snapshot;
use seeyou_cup::CupFile;
use seeyou_cup::Encoding::{self, Utf8, Windows1252};
use std::path::{Path, PathBuf};

const FIXTURES: [(&str, Encoding); 4] = [
    ("2018_schwarzwald_landefelder.cup", Utf8),
    ("2018_Hotzenwaldwettbewerb_V3.cup", Windows1252),
    ("709-km-Dreieck-DMSt-Aachen-Stolberg-TV.cup", Utf8),
    ("EC25.cup", Utf8),
];

// A Windows-1252 fixture with CRLF line endings.
fn hotzenwald() -> PathBuf {
    PathBuf::from("tests/fixtures/2018_Hotzenwaldwettbewerb_V3.cup")
}

// A UTF-8 fixture whose descriptions contain a literal backslash followed by
// `n`, which the parser keeps as two characters.
fn schwarzwald() -> PathBuf {
    PathBuf::from("tests/fixtures/2018_schwarzwald_landefelder.cup")
}

#[test]
fn test_encoding_auto_detect_utf8() {
    let (cup, _) = assert_ok!(CupFile::from_path(schwarzwald()));
    assert_eq!(cup.waypoints.len(), 64);
    assert_snapshot!(cup.waypoints[2].description, @r"Landerichtung 24 wegen Geländeanstieg vorzuziehen.\nAnfang der Wiese ist sumpfig!");
}

#[test]
fn test_encoding_auto_detect_windows1252() {
    let (cup, _) = assert_ok!(CupFile::from_path(hotzenwald()));
    assert_eq!(cup.waypoints.len(), 252);
    assert_snapshot!(cup.waypoints[121].description, @"Passhöhe");
}

// An explicit encoding is used even when the bytes don't match it. Invalid
// bytes become U+FFFD and the read still succeeds.
#[test]
fn test_explicit_utf8() {
    let (cup, _) = assert_ok!(CupFile::from_path_with_encoding(schwarzwald(), Utf8));
    assert_eq!(cup.waypoints.len(), 64);
    assert_snapshot!(cup.waypoints[2].description, @r"Landerichtung 24 wegen Geländeanstieg vorzuziehen.\nAnfang der Wiese ist sumpfig!");

    let (cup, _) = assert_ok!(CupFile::from_path_with_encoding(hotzenwald(), Utf8));
    assert_eq!(cup.waypoints.len(), 252);
    assert_snapshot!(cup.waypoints[121].description, @"Passh�he");
}

// UTF-8 bytes read as Windows-1252 decode to the wrong characters without an
// error.
#[test]
fn test_explicit_windows1252() {
    let (cup, _) = assert_ok!(CupFile::from_path_with_encoding(schwarzwald(), Windows1252));
    assert_eq!(cup.waypoints.len(), 64);
    assert_snapshot!(cup.waypoints[2].description, @r"Landerichtung 24 wegen GelÃ¤ndeanstieg vorzuziehen.\nAnfang der Wiese ist sumpfig!");

    let (cup, _) = assert_ok!(CupFile::from_path_with_encoding(hotzenwald(), Windows1252));
    assert_eq!(cup.waypoints.len(), 252);
    assert_snapshot!(cup.waypoints[121].description, @"Passhöhe");
}

#[test]
fn test_all_fixtures_parse() {
    let fixtures_path = Path::new("tests/fixtures");
    for (fixture, encoding) in &FIXTURES {
        let path = fixtures_path.join(fixture);
        let (cup, _) = assert_ok!(CupFile::from_path_with_encoding(path, *encoding));
        assert!(!cup.waypoints.is_empty(), "No waypoints in {}", fixture);
    }
}

#[test]
fn test_all_fixtures_parse_auto_detect() {
    let fixtures_path = Path::new("tests/fixtures");
    for (fixture, _) in &FIXTURES {
        let path = fixtures_path.join(fixture);
        let (cup, _) = assert_ok!(CupFile::from_path(path));
        assert!(!cup.waypoints.is_empty(), "No waypoints in {}", fixture);
    }
}

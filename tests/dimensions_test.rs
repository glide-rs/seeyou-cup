//! Tests for parsing elevations, runway dimensions and distances.

use claims::{assert_err, assert_ok};
use proptest::proptest;
use seeyou_cup::{Distance, Elevation, RunwayDimension};

#[test]
fn test_dimension_unicode_unit_errors() {
    for input in ["°x", "€x", "✈x"] {
        assert_eq!(
            assert_err!(input.parse::<Elevation>()),
            "Invalid elevation unit: 'x'"
        );
        assert_eq!(
            assert_err!(input.parse::<RunwayDimension>()),
            "Invalid runway dimension unit: 'x'"
        );
        assert_eq!(
            assert_err!(input.parse::<Distance>()),
            "Invalid distance unit: 'x'"
        );
    }
}

#[test]
fn test_unit_suffixes_in_any_case() {
    assert_eq!("300M".parse(), Ok(Elevation::Meters(300.0)));
    assert_eq!("984FT".parse(), Ok(Elevation::Feet(984.0)));
    assert_eq!("984Ft".parse(), Ok(Elevation::Feet(984.0)));

    assert_eq!("1130M".parse(), Ok(RunwayDimension::Meters(1130.0)));
    assert_eq!("0.5NM".parse(), Ok(RunwayDimension::NauticalMiles(0.5)));
    assert_eq!("0.5Ml".parse(), Ok(RunwayDimension::StatuteMiles(0.5)));

    assert_eq!("500M".parse(), Ok(Distance::Meters(500.0)));
    assert_eq!("2.5Km".parse(), Ok(Distance::Kilometers(2.5)));
    assert_eq!("2.5kM".parse(), Ok(Distance::Kilometers(2.5)));
    assert_eq!("0.5NM".parse(), Ok(Distance::NauticalMiles(0.5)));
    assert_eq!("0.5ML".parse(), Ok(Distance::StatuteMiles(0.5)));
}

#[test]
fn test_unit_suffixes_are_written_in_lowercase() {
    let elevation = assert_ok!("984FT".parse::<Elevation>());
    assert_eq!(elevation.to_string(), "984ft");

    let length = assert_ok!("0.5NM".parse::<RunwayDimension>());
    assert_eq!(length.to_string(), "0.5nm");

    let radius = assert_ok!("2.5Km".parse::<Distance>());
    assert_eq!(radius.to_string(), "2.5km");
}

#[test]
fn test_runway_dimension_in_feet() {
    let length = assert_ok!("3120ft".parse::<RunwayDimension>());
    assert_eq!(length, RunwayDimension::Feet(3120.0));
    assert_eq!(length.to_string(), "3120ft");

    assert_eq!("3120FT".parse(), Ok(RunwayDimension::Feet(3120.0)));
    assert_eq!(RunwayDimension::Feet(1000.0).to_meters(), 304.8);
}

#[test]
fn test_distance_does_not_accept_feet() {
    let error = assert_err!("3120ft".parse::<Distance>());
    assert_eq!(error, "Invalid distance unit: 'ft'");
}

#[test]
fn test_dimension_errors_keep_the_original_case() {
    let error = assert_err!("1.2.3M".parse::<Elevation>());
    assert_eq!(error, "Invalid elevation: '1.2.3M'");

    let error = assert_err!("300Yd".parse::<Elevation>());
    assert_eq!(error, "Invalid elevation unit: 'Yd'");
}

#[test]
fn test_dimension_proptest() {
    proptest!(|(s in "\\PC*")| {
        let _ = s.parse::<Elevation>();
        let _ = s.parse::<RunwayDimension>();
        let _ = s.parse::<Distance>();
    });
}

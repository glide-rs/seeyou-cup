# Changelog

## v0.4.0 (2026-12-26)

### Breaking changes

- `Waypoint::elevation` is now an `Option<Elevation>`, so code that reads or creates waypoints must handle `None`. Waypoints with an empty or invalid elevation are now kept with `None` instead of being skipped. An invalid value adds a warning, an empty one does not. An empty or invalid elevation in a `Point=N` record no longer makes reading the whole file fail. ([#41](https://github.com/glide-rs/seeyou-cup/pull/41))
- `RunwayDimension` has a new `Feet` variant, so exhaustive matches must handle it. Runway sizes such as `3120ft` are now read and written instead of being ignored with a warning. ([#42](https://github.com/glide-rs/seeyou-cup/pull/42))

### Features

- Unit suffixes of elevations, runway sizes and distances are accepted in any case, such as `300M`. They are still written in lowercase. ([#42](https://github.com/glide-rs/seeyou-cup/pull/42))
- The column names of the original SeeYou header line, such as `Title` and `Latitude`, are accepted, and whitespace around column names is ignored. Files with these header lines were rejected before. ([#39](https://github.com/glide-rs/seeyou-cup/pull/39))
- `ParseIssue`, the content of `Error::Parse`, is exported and has `message()` and `line()` methods. ([#43](https://github.com/glide-rs/seeyou-cup/pull/43))

### Fixes

- Coordinates that round up to a full degree are written correctly, such as `4900.000N` instead of `4860.000N`. The parser skipped waypoints with the old output. ([#34](https://github.com/glide-rs/seeyou-cup/pull/34))
- Line numbers in warnings and errors are correct for files with blank lines or CRLF line endings. Warnings and errors from the task section now have a line number too. ([#35](https://github.com/glide-rs/seeyou-cup/pull/35))
- Runway fields that contain only spaces count as empty and no longer cause warnings. ([#40](https://github.com/glide-rs/seeyou-cup/pull/40))
- The first name in a `STARTS=` record is no longer written with quotes that became part of the name when the file was read back. Files written by earlier versions still contain these quotes. ([#44](https://github.com/glide-rs/seeyou-cup/pull/44))
- `NoStart` and `TaskTime` values that contain commas or line breaks are quoted in the `Options` record, so they stay complete when the file is read back. ([#44](https://github.com/glide-rs/seeyou-cup/pull/44))

### Documentation

- The API documentation is rewritten. It now covers units, accepted values, and which problems cause warnings or errors. ([#31](https://github.com/glide-rs/seeyou-cup/pull/31), [#32](https://github.com/glide-rs/seeyou-cup/pull/32))

### Known issues

- A waypoint with `NaN` as its latitude or longitude is written with the valid coordinate `0000.000S` or `00000.000W`. Earlier versions wrote an invalid field that readers reject. Check coordinates that you calculate yourself before writing them.
- A `RunwayDimension` or `Distance` of `NaN` meters is written as `NaNm`, which can no longer be read back.

## v0.3.2 (2026-09-06)

### Fixes

- Malformed longitudes such as `25600.000E` and malformed units such as `°x` no longer cause a panic. ([#6](https://github.com/glide-rs/seeyou-cup/pull/6))

## v0.3.1 (2025-12-03)

### Fixes

- Empty waypoint names on a task line are kept in `Task::waypoint_names`, so that the observation zone indexes match the names. ([#3](https://github.com/glide-rs/seeyou-cup/pull/3))

## v0.3.0 (2025-10-06)

### Breaking changes

- `CupEncoding` is renamed to `Encoding`. ([`62a1b6c`](https://github.com/glide-rs/seeyou-cup/commit/62a1b6c4f4d63baf0dcaeb87f594408e0b3c9dd1))
- The reading methods return warnings as the new public type `Warning`, which has `message()` and `line()` methods. The `ParseIssue` in `Error::Parse` no longer has these methods. ([`38e6863`](https://github.com/glide-rs/seeyou-cup/commit/38e68638f1a2f8b8c9cab2ef457c862043c599ce))

### Features

- `CupFile`, `Waypoint`, `Task`, `TaskOptions` and `ObservationZone` implement `Clone` and `PartialEq`. `TaskOptions` also implements `Default`, `Encoding` implements `PartialEq` and `Eq`, and the dimension types implement `PartialOrd`. ([`50465a0`](https://github.com/glide-rs/seeyou-cup/commit/50465a023a3b66d2bfaf0d2faf783a96f389885b))

## v0.2.0 (2025-10-05)

### Breaking changes

- The reading methods return a list of warnings together with the `CupFile`. A malformed waypoint is now skipped with a warning instead of making reading fail. `CupFile` no longer implements the `FromStr` trait, so use the `CupFile::from_str()` method instead of `str::parse()`. ([`c946df8`](https://github.com/glide-rs/seeyou-cup/commit/c946df8af2060657719e36b2b2b6c242b8ebaad2))
- `CupError` is renamed to `Error`. ([`084ce7b`](https://github.com/glide-rs/seeyou-cup/commit/084ce7b797238ee3fab5136e8c67bb9def47ac1f))
- `Error::Parse` contains a `ParseIssue` instead of a `String`. ([`cce74f9`](https://github.com/glide-rs/seeyou-cup/commit/cce74f97474fe60f2a6852e793e07e6b0b59d4f6), [`1425487`](https://github.com/glide-rs/seeyou-cup/commit/1425487fb61471b7bf1f3de673b72a9e2f17834e))
- The unused `Validation` error variant is removed. ([`934089e`](https://github.com/glide-rs/seeyou-cup/commit/934089e322d0b1619f3268a3ff252213915fd804))
- The abbreviated `Waypoint` fields have full names: `latitude`, `longitude`, `elevation`, `runway_direction`, `runway_length`, `frequency`, `description` and `pictures`. ([`7b33841`](https://github.com/glide-rs/seeyou-cup/commit/7b3384113c631835dea09e2af3e38dc4f46c6e1c))
- `Waypoint::frequency`, `Waypoint::description` and `Waypoint::userdata` are a `String` instead of an `Option<String>`. Missing values are empty strings. ([`ce1ec74`](https://github.com/glide-rs/seeyou-cup/commit/ce1ec743a07ad4be78ea23cbab40007742cdbebc))
- `ObservationZone::r1` and `ObservationZone::r2` are a `Distance` instead of a `RunwayDimension`, so values in kilometers are accepted. ([`1910497`](https://github.com/glide-rs/seeyou-cup/commit/191049752757336f28fe32c2cc04b684d9edbf5a))
- `WaypointStyle::from_u8()` is removed. ([`058144c`](https://github.com/glide-rs/seeyou-cup/commit/058144c3f17f4dec2f29f2272dda3a837d99bfbc))
- Coordinates with 60 or more minutes are rejected. ([`b035650`](https://github.com/glide-rs/seeyou-cup/commit/b03565099752e8028de087a2c0ac180935f8c634))

### Features

- Coordinates with more than 3 decimal places are accepted. ([`17a4c19`](https://github.com/glide-rs/seeyou-cup/commit/17a4c190e1ea3eb8ca061f7458bcf0d1d8da8681))
- Parse errors include the line number if it is available. ([`cce74f9`](https://github.com/glide-rs/seeyou-cup/commit/cce74f97474fe60f2a6852e793e07e6b0b59d4f6))
- `Elevation`, `RunwayDimension` and `Distance` implement `Display` and `FromStr`. ([`c11458a`](https://github.com/glide-rs/seeyou-cup/commit/c11458a6d012f85dd143dcd7441e5b00d89c2044), [`3f4dbf5`](https://github.com/glide-rs/seeyou-cup/commit/3f4dbf5755ca866ab06e08c842b01348f4c3756c), [`3395f64`](https://github.com/glide-rs/seeyou-cup/commit/3395f64c5c9554f2fbcfd3249cb5e1409b7b9f11), [`93644a3`](https://github.com/glide-rs/seeyou-cup/commit/93644a3b338c3fc4953557bf50dd613e7a61e9ee), [`da07cb3`](https://github.com/glide-rs/seeyou-cup/commit/da07cb3bff1ad6c0ec2b0817342c986a4b872bab), [`c6e31a3`](https://github.com/glide-rs/seeyou-cup/commit/c6e31a390138d99d672c162ed675adf9bbe5ca72))

### Fixes

- Coordinates that contain non-ASCII characters no longer cause a panic. ([`85df30b`](https://github.com/glide-rs/seeyou-cup/commit/85df30b0cbcfa0248cc4b14672a37451e497a91a))
- Bytes that are invalid in an explicitly chosen encoding are replaced with `U+FFFD` instead of making reading fail. ([`88e5bbd`](https://github.com/glide-rs/seeyou-cup/commit/88e5bbddc78e93269770da26471997b4224a22a8))

### Documentation

- The documentation includes the CUP file format specification in the `spec` module. ([`af1ef9d`](https://github.com/glide-rs/seeyou-cup/commit/af1ef9ddba5f645f9c80e0598da1d18d238e595e), [`797ba28`](https://github.com/glide-rs/seeyou-cup/commit/797ba28f464c9d74c91bff057ba25ddf3bd8cfa9))

## v0.1.0 (2025-10-01)

- Initial release with support for reading and writing SeeYou CUP files with waypoints and tasks, in UTF-8 and Windows-1252.

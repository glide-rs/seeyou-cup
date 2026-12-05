//! Reads every CUP file in a folder and reports which ones fail to parse.
//!
//! The program checks only the files directly in the folder whose extension is
//! `cup` in any case, such as `.cup` or `.CUP`, in sorted path order. For each
//! file it prints the number of waypoints and tasks, or the error. A file that
//! parses with warnings counts as successful, and the program prints each of
//! its warnings. Folder entries that can't be read are reported on standard
//! error and skipped.
//!
//! The program exits with status 1 when it gets the wrong number of arguments,
//! when the folder can't be read, or when at least one file fails to parse.
//!
//! Run it with the path to a folder:
//!
//! ```sh
//! cargo run --example validate_folder -- tests/fixtures
//! ```

use seeyou_cup::CupFile;
use std::env;
use std::fs;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage: {} <folder>", args[0]);
        process::exit(1);
    }

    let folder_path = &args[1];

    let entries = match fs::read_dir(folder_path) {
        Ok(entries) => entries,
        Err(e) => {
            eprintln!("Error reading folder: {}", e);
            process::exit(1);
        }
    };

    let mut cup_files = Vec::new();
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(e) => {
                eprintln!("Error reading entry: {}", e);
                continue;
            }
        };

        let path = entry.path();
        let extension = path.extension().and_then(|s| s.to_str());
        if extension.is_some_and(|ext| ext.eq_ignore_ascii_case("cup")) {
            cup_files.push(path);
        }
    }

    if cup_files.is_empty() {
        println!("No .cup files found in {}", folder_path);
        return;
    }

    cup_files.sort();

    println!("Found {} .cup file(s)\n", cup_files.len());

    let mut success_count = 0;
    let mut error_count = 0;

    for path in &cup_files {
        let filename = path.file_name().and_then(|s| s.to_str()).unwrap_or("?");
        print!("Parsing {}... ", filename);

        match CupFile::from_path(path) {
            Ok((cup_file, warnings)) if !warnings.is_empty() => {
                println!(
                    "⚠ ({} waypoints, {} tasks, {} warnings)",
                    cup_file.waypoints.len(),
                    cup_file.tasks.len(),
                    warnings.len()
                );
                for warning in &warnings {
                    let line = warning.line().map(|l| format!(" on line {l}"));
                    let line = line.as_deref().unwrap_or_default();
                    println!("  Warning{line}: {}", warning.message());
                }
                success_count += 1;
            }
            Ok((cup_file, _)) => {
                println!(
                    "✓ ({} waypoints, {} tasks)",
                    cup_file.waypoints.len(),
                    cup_file.tasks.len()
                );
                success_count += 1;
            }
            Err(e) => {
                println!("✗");
                println!("  Error: {}", e);
                error_count += 1;
            }
        }
    }

    println!("\n{} successful, {} failed", success_count, error_count);

    if error_count > 0 {
        process::exit(1);
    }
}

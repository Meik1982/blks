//! Checksum verification mode (`blks -c <FILE>`).

use blks_core::{constant_time_eq, hash_file_opts, Digest};
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

/// Verify files against a checksum file (`<HASH>  <FILENAME>` lines).
///
/// Returns `Ok(true)` when every computed checksum matched, `Ok(false)`
/// otherwise; I/O errors while reading the check file propagate as `Err`.
pub fn run_check(check_file: &Path, quiet: bool, use_mmap: bool) -> io::Result<bool> {
    let file = File::open(check_file)?;
    let reader = BufReader::new(file);

    let mut total = 0;
    let mut failures = 0;

    for (line_num, line_res) in reader.lines().enumerate() {
        let line = line_res?;
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        // Expected format: "<HASH>  <FILENAME>" or "<HASH> *<FILENAME>"
        let parts: Vec<&str> = trimmed.splitn(2, |c: char| c.is_whitespace()).collect();
        if parts.len() < 2 {
            eprintln!(
                "blks: {}:{}: invalid check line format",
                check_file.display(),
                line_num + 1
            );
            failures += 1;
            continue;
        }

        let expected_hash = parts[0].trim();
        let filepath = parts[1].trim().trim_start_matches('*').trim();

        total += 1;
        match hash_file_opts(filepath, use_mmap) {
            Ok(computed) => {
                let matches = if expected_hash.len() == 64 {
                    match Digest::from_base64(expected_hash) {
                        Ok(expected_digest) => computed.ct_eq(&expected_digest),
                        Err(e) => {
                            eprintln!("blks: {}: invalid expected hash: {}", filepath, e);
                            false
                        }
                    }
                } else if expected_hash.len() == 96 {
                    constant_time_eq(
                        computed.to_hex().as_bytes(),
                        expected_hash.to_ascii_lowercase().as_bytes(),
                    )
                } else {
                    false
                };

                if matches {
                    if !quiet {
                        println!("{}: OK", filepath);
                    }
                } else {
                    println!("{}: FAILED", filepath);
                    failures += 1;
                }
            }
            Err(e) => {
                println!("{}: FAILED (cannot read: {})", filepath, e);
                failures += 1;
            }
        }
    }

    if failures > 0 {
        eprintln!(
            "blks: WARNING: {} of {} computed checksums did NOT match",
            failures, total
        );
        Ok(false)
    } else {
        Ok(true)
    }
}
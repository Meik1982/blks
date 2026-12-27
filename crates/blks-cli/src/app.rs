//! Application orchestration: mode dispatch and the file-hashing loop.

use blks_core::hash_file_opts;
use clap::{CommandFactory, Parser};
use std::io::{self, IsTerminal};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

use crate::benchmark::run_builtin_benchmark;
use crate::check::run_check;
use crate::cli::{Cli, OutputFormat};
use crate::json::json_escape;
use crate::output::{format_digest, hash_stdin};

/// Parse the CLI, configure the global thread pool when requested, and
/// dispatch to completion generation, benchmark, check, or hashing modes.
pub fn run() -> ExitCode {
    let cli = Cli::parse();

    if let Some(shell) = cli.completion {
        let mut cmd = Cli::command();
        clap_complete::generate(shell, &mut cmd, "blks", &mut io::stdout());
        return ExitCode::SUCCESS;
    }

    if let Some(num_threads) = cli.threads {
        let _ = rayon::ThreadPoolBuilder::new()
            .num_threads(num_threads)
            .build_global();
    }

    let format = cli.resolve_format();

    if cli.benchmark && cli.files.is_empty() {
        run_builtin_benchmark(format, cli.json);
        return ExitCode::SUCCESS;
    }

    if let Some(check_path) = &cli.check {
        match run_check(check_path, cli.quiet, !cli.no_mmap) {
            Ok(true) => return ExitCode::SUCCESS,
            _ => return ExitCode::FAILURE,
        }
    }

    hash_files(&cli, format)
}

/// Hash every requested file (or stdin) and print digests in the selected
/// format. Returns [`ExitCode::FAILURE`] if any file could not be hashed.
fn hash_files(cli: &Cli, format: OutputFormat) -> ExitCode {
    let is_interactive_stdin = cli.files.is_empty() && io::stdin().is_terminal();
    if is_interactive_stdin {
        eprintln!("blks: reading from standard input (press Ctrl+D to finish, or run with --help)");
    }

    let files = if cli.files.is_empty() {
        vec![PathBuf::from("-")]
    } else {
        cli.files.clone()
    };

    let mut had_error = false;

    for path in &files {
        let is_stdin = path.as_os_str() == "-";
        let display_name = if is_stdin {
            "-"
        } else {
            path.to_str().unwrap_or("?")
        };

        let start_time = Instant::now();
        let result = if is_stdin {
            hash_stdin()
        } else {
            hash_file_opts(path, !cli.no_mmap)
        };

        match result {
            Ok(digest) => {
                let elapsed = start_time.elapsed();
                if format == OutputFormat::Raw {
                    let mut stdout = io::stdout().lock();
                    let _ = io::Write::write_all(&mut stdout, digest.as_bytes());
                } else if cli.json {
                    let file_size = if is_stdin {
                        None
                    } else {
                        path.metadata().map(|m| m.len()).ok()
                    };
                    println!(
                        r#"{{"file":"{}","hash":"{}","algo":"blks-384","bits":384,"collision_bits":192,"elapsed_ms":{:.3}{}}}"#,
                        json_escape(display_name),
                        format_digest(&digest, format),
                        elapsed.as_secs_f64() * 1000.0,
                        file_size
                            .map(|s| format!(r#","bytes":{}"#, s))
                            .unwrap_or_default()
                    );
                } else {
                    let formatted = format_digest(&digest, format);
                    if cli.benchmark {
                        let file_size = path.metadata().map(|m| m.len()).unwrap_or(0);
                        let secs = elapsed.as_secs_f64();
                        let throughput_gbs = if secs > 0.0 {
                            (file_size as f64) / (1024.0 * 1024.0 * 1024.0) / secs
                        } else {
                            0.0
                        };
                        println!(
                            "{}  {}  [{:.2} GB/s, {:.3} ms]",
                            formatted,
                            display_name,
                            throughput_gbs,
                            secs * 1000.0
                        );
                    } else {
                        println!("{}  {}", formatted, display_name);
                    }
                }
            }
            Err(e) => {
                eprintln!("blks: {}: {}", display_name, e);
                had_error = true;
            }
        }
    }

    if had_error {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
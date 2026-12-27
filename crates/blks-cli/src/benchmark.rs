//! Built-in benchmark mode (`blks --benchmark` without files).

use blks_core::hash;
use std::time::Instant;

use crate::cli::OutputFormat;
use crate::output::format_digest;

/// Hash a 1 GiB in-RAM buffer (after a warm-up run) and report throughput.
pub fn run_builtin_benchmark(format: OutputFormat, json: bool) {
    eprintln!("blks: running built-in benchmark (1 GiB in RAM)...");
    let size_bytes: usize = 1024 * 1024 * 1024; // 1 GiB
    let data = vec![0x37u8; size_bytes];

    // Warm-up run
    let _ = hash(&data[..16 * 1024 * 1024]);

    let start = Instant::now();
    let digest = hash(&data);
    let elapsed = start.elapsed();
    let secs = elapsed.as_secs_f64();
    let throughput_gbs = (size_bytes as f64) / (1024.0 * 1024.0 * 1024.0) / secs;

    if json {
        println!(
            r#"{{"benchmark":"builtin","bytes":{},"hash":"{}","algo":"blks-384","bits":384,"collision_bits":192,"throughput_gb_per_sec":{:.2},"elapsed_ms":{:.3}}}"#,
            size_bytes,
            format_digest(&digest, format),
            throughput_gbs,
            secs * 1000.0
        );
    } else {
        println!(
            "{}  [1 GiB in RAM: {:.2} GB/s, {:.2} ms]",
            format_digest(&digest, format),
            throughput_gbs,
            secs * 1000.0
        );
    }
}
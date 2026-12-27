//! blks - High-Performance 384-Bit Cryptographic Tree-Hash CLI
//!
//! Thin binary entry point: all logic lives in the submodules
//! ([`app`] orchestration, [`cli`] argument definition, [`output`]/[`json`]
//! rendering, [`check`] verification, [`benchmark`] throughput runs).
//!
//! Produces 384-bit digests that encode to exactly 64 Base64 characters without
//! padding, breaking the 128-bit collision limit of BLAKE3/SHA-256 with 192 bits
//! of collision resistance.

#![forbid(unsafe_code)]

mod app;
mod benchmark;
mod check;
mod cli;
mod json;
mod output;

use std::process::ExitCode;

fn main() -> ExitCode {
    app::run()
}
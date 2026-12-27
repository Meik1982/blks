//! Command-line interface definition and output-format resolution.

use clap::{Parser, ValueEnum};
use clap_complete::Shell;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, ValueEnum, PartialEq, Eq)]
pub enum OutputFormat {
    /// 64-character standard Base64 (matches SHA-256 hex line width, zero padding)
    Base64,
    /// 64-character URL-safe Base64 (using - and _ instead of + and /)
    Base64Url,
    /// 96-character hexadecimal digest
    Hex,
    /// Raw 48-byte binary digest to stdout
    Raw,
}

#[derive(Parser, Debug)]
#[command(
    name = "blks",
    about = "High-Performance 384-Bit Cryptographic Tree-Hash Utility (64-Char Base64, 192-bit Collision Resistance)",
    version
)]
pub struct Cli {
    /// Files to hash (reads from stdin if omitted or '-')
    #[arg(value_name = "FILE")]
    pub files: Vec<PathBuf>,

    /// Read checksums from the specified file and check them
    #[arg(short = 'c', long = "check", value_name = "FILE")]
    pub check: Option<PathBuf>,

    /// Digest output format
    #[arg(long = "format", value_enum, default_value_t = OutputFormat::Base64)]
    pub format: OutputFormat,

    /// Convenience flag for hexadecimal output (equivalent to --format hex)
    #[arg(long = "hex")]
    pub hex: bool,

    /// Convenience flag for raw binary output to stdout
    #[arg(long = "raw")]
    pub raw: bool,

    /// Number of worker threads for parallel tree reduction (default: all logical cores)
    #[arg(short = 'j', long = "threads")]
    pub threads: Option<usize>,

    /// Quiet mode: in check mode, only print failed files
    #[arg(short = 'q', long = "quiet")]
    pub quiet: bool,

    /// Output machine-readable JSON telemetry
    #[arg(long = "json")]
    pub json: bool,

    /// Benchmark mode: print elapsed time and throughput in GB/s
    #[arg(long = "benchmark")]
    pub benchmark: bool,

    /// Disable memory-mapping (forces streaming reads; prevents SIGBUS on network shares or volatile files)
    #[arg(long = "no-mmap")]
    pub no_mmap: bool,

    /// Generate shell auto-completion script (bash, zsh, fish, powershell, elvish)
    #[arg(long = "completion", value_name = "SHELL")]
    pub completion: Option<Shell>,
}

/// Resolve the effective output format: `--raw` and `--hex` are convenience
/// flags that override `--format`; otherwise the explicit format applies.
impl Cli {
    pub fn resolve_format(&self) -> OutputFormat {
        if self.raw {
            OutputFormat::Raw
        } else if self.hex {
            OutputFormat::Hex
        } else {
            self.format
        }
    }
}
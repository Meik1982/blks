//! Digest formatting and stdin hashing helpers.

use blks_core::{hash_reader, Digest};
use std::io;

use crate::cli::OutputFormat;

/// Render a digest in the requested textual format. For [`OutputFormat::Raw`]
/// an empty string is returned because raw bytes bypass this path entirely.
pub fn format_digest(digest: &Digest, format: OutputFormat) -> String {
    match format {
        OutputFormat::Base64 => digest.to_base64(),
        OutputFormat::Base64Url => digest.to_base64_url(),
        OutputFormat::Hex => digest.to_hex(),
        OutputFormat::Raw => String::new(),
    }
}

/// Hash all of stdin and return the digest.
pub fn hash_stdin() -> io::Result<Digest> {
    let stdin = io::stdin();
    let bytes = hash_reader(stdin.lock())?;
    Ok(Digest(bytes))
}
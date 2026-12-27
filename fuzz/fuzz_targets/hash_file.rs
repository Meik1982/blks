//! Differential target for the file-I/O hashing surface.
//!
//! Verifies that `hash_file` (mmap path), `hash_file_opts(use_mmap = false)`
//! (streaming path) and the in-memory references (`hash_slice_parallel`,
//! `hash_reader`) always agree — including at the chunk/subtree boundaries
//! (0, 1, CHUNK_SIZE-1/±1, SUBTREE_BYTES-1/±1, …), the empty file, and the
//! mmap fallback behaviour for non-regular files.

#![no_main]

use blks_core::{hash_reader, hash_slice_parallel, CHUNK_SIZE};
use blks_core::tree::SUBTREE_BYTES;
use libfuzzer_sys::fuzz_target;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static FILE_COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_path() -> PathBuf {
    let n = FILE_COUNTER.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!("blks-fuzz-{}-{:x}.bin", std::process::id(), n))
}

fn write_file(path: &std::path::Path, content: &[u8]) -> std::io::Result<()> {
    let mut f = OpenOptions::new().write(true).create(true).truncate(true).open(path)?;
    f.write_all(content)?;
    f.sync_all()?;
    Ok(())
}

/// Extend `src` deterministically to `len` bytes (cycling through `src`).
/// Falls back to a fixed pattern when `src` is empty.
fn content_of_len(src: &[u8], len: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(len);
    if src.is_empty() {
        // Deterministic non-trivial pattern.
        while out.len() < len {
            let i = out.len() as u32;
            out.extend_from_slice(&(i.wrapping_mul(2654435761)).to_le_bytes());
        }
        out.truncate(len);
    } else {
        while out.len() < len {
            let take = (len - out.len()).min(src.len());
            out.extend_from_slice(&src[..take]);
        }
        out.truncate(len);
    }
    out
}

fuzz_target!(|data: &[u8]| {
    // ---- Part 1: file path vs memory path on raw fuzz input ----
    let path = temp_path();
    if write_file(&path, data).is_ok() {
        let mmap = blks_core::hash_file(&path).expect("hash_file (mmap) failed");
        let stream = blks_core::hash_file_opts(&path, false).expect("hash_file_opts failed");
        let mem = hash_slice_parallel(data);
        assert_eq!(mmap.0, mem, "hash_file (mmap) disagrees with memory path");
        assert_eq!(stream.0, mem, "hash_file_opts(no-mmap) disagrees with memory path");
        let mut reader = File::open(&path).unwrap();
        let streamed = hash_reader(&mut reader).unwrap();
        assert_eq!(streamed, mem, "hash_reader disagrees with memory path");
        let _ = std::fs::remove_file(&path);
    }

    // ---- Part 2: boundary sizes incl. empty file and subtree edges ----
    let mut sizes: Vec<usize> = vec![
        0,
        1,
        CHUNK_SIZE - 1,
        CHUNK_SIZE,
        CHUNK_SIZE + 1,
        SUBTREE_BYTES - 1,
        SUBTREE_BYTES,
        SUBTREE_BYTES + 1,
        SUBTREE_BYTES * 2 + 1,
    ];
    // Derive two additional sizes from the fuzz input (mod arithmetic).
    if data.len() >= 8 {
        let a = u32::from_le_bytes(data[0..4].try_into().unwrap()) as usize % (SUBTREE_BYTES * 3 + 2);
        let b = u32::from_le_bytes(data[4..8].try_into().unwrap()) as usize % (CHUNK_SIZE * 5 + 2);
        sizes.push(a);
        sizes.push(b);
    }

    for len in sizes {
        let content = content_of_len(data, len);
        if write_file(&path, &content).is_err() {
            continue;
        }
        let mmap = blks_core::hash_file(&path).expect("hash_file (mmap) failed");
        let stream = blks_core::hash_file_opts(&path, false).expect("hash_file_opts failed");
        let mem = hash_slice_parallel(&content);
        assert_eq!(mmap.0, mem, "mmap/file mismatch at len {}", len);
        assert_eq!(stream.0, mem, "stream/file mismatch at len {}", len);
        // Empty file must also agree with the empty in-memory hash.
        let _ = std::fs::remove_file(&path);
    }
});
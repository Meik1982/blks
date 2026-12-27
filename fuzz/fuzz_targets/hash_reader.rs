//! Fuzz target: streaming `BlksHasher` vs `hash_slice_parallel` differential.
//!
//! Exercises the incremental reader path with chunk-boundary-crossing
//! `update()` calls, including partial reads and multi-chunk streams.
#![no_main]
use blks_core::{hash_slice_parallel, BlksHasher};
use libfuzzer_sys::fuzz_target;

// Feeds `data` in random-sized slices (deterministic split from the input
// itself, so the fuzz input controls chunking behaviour) and compares the
// final digest against the slice-based reference.
fuzz_target!(|data: &[u8]| {
    let mut hasher = BlksHasher::new();

    // Split lengths derived from data bytes so different fuzz inputs exercise
    // different chunk-boundary alignments (0..=CHUNK_SIZE+3 per slice).
    let mut i = 0;
    if data.is_empty() {
        hasher.update(&[]);
    } else {
        while i < data.len() {
            let split = if i + 1 < data.len() {
                (1 + (data[i] as usize) % (4096 + 3)).min(data.len() - i)
            } else {
                data.len() - i
            };
            hasher.update(&data[i..i + split]);
            i += split;
        }
    }

    let stream = hasher.finalize();
    let direct = hash_slice_parallel(data);
    assert_eq!(stream, direct, "BlksHasher streaming diverges from hash_slice_parallel");
});
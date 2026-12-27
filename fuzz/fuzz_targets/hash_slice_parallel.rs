//! Differential-Fuzzing: `hash_slice_parallel` gegen den Streaming-Hasher.
//!
//! `BlksHasher` und `hash_slice_parallel` muessen fuer dasselbe Eingabebuffet
//! identische Digests liefern — unabhaengig von der Chunk-Aufteilung, mit
//! der die Daten gestreamt werden.

#![no_main]

use blks_core::{hash_slice_parallel, BlksHasher, CHUNK_SIZE};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // Referenzwert: direkter Slice-Hash.
    let expected = hash_slice_parallel(data);

    // Streaming mit unregelmässigen Schritten: 0 (No-op), 1, 2, 3, halber
    // Chunk, kompletter Chunk, Chunk+7 — so stapeln sich die Boundary-Faelle.
    let steps: &[usize] = &[
        0,
        1,
        2,
        3,
        CHUNK_SIZE / 2,
        CHUNK_SIZE,
        CHUNK_SIZE * 2,
        CHUNK_SIZE + 7,
    ];

    let mut hasher = BlksHasher::new();
    let mut offset = 0usize;
    let mut step_idx = 0usize;
    while offset < data.len() {
        let step = steps[step_idx % steps.len()];
        step_idx += 1;
        let end = (offset + step).min(data.len());
        hasher.update(&data[offset..end]);
        offset = end;
    }
    // Fuer leeres Eingabebuffet: ein explizites Empty-Update (No-op),
    // damit auch dieser Pfad abgedeckt ist.
    if data.is_empty() {
        hasher.update(&[]);
    }

    let got = hasher.finalize();
    assert_eq!(got, expected, "Streaming != Slice-Hash (len={})", data.len());

    // Determinismus: gleicher Input, gleicher Digest, kein Zustandsuebergriff.
    assert_eq!(hash_slice_parallel(data), expected);
});
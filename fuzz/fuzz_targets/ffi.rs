//! Fuzzing der C-FFI-Entrypoints gegen die native Rust-Implementierung.
//!
//! Prueft:
//! 1. `blks_hash_buffer` liefert identische 48 Rohbytes wie `hash_slice_parallel`.
//! 2. `blks_hasher_new/update/finalize`: Streaming ueber datenabhaengige
//!    Splits muss denselben Digest ergeben; `finalize` wird exakt einmal
//!    aufgerufen (konsumiert den Box).
//! 3. `blks_digest_to_base64`: korrektes 64-Zeichen-Base64 + NUL; -1 fuer
//!    zu kleinen Puffer und Null-Pointer.
//! 4. Null-Pointer-Haertung aller Entrypoints; `free` ohne `finalize`.

#![no_main]

use blks_core::ffi;
use blks_core::{encode_base64, hash_slice_parallel};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let expected = hash_slice_parallel(data);

    // ---- 1) blks_hash_buffer vs. nativer Slice-Hash ----
    let mut digest = [0u8; 48];
    let rc = unsafe { ffi::blks_hash_buffer(data.as_ptr(), data.len(), digest.as_mut_ptr()) };
    assert_eq!(rc, 0, "blks_hash_buffer rc");
    assert_eq!(digest, expected, "blks_hash_buffer != native (len={})", data.len());

    // Null-Haertung
    let rc = unsafe { ffi::blks_hash_buffer(std::ptr::null(), data.len(), digest.as_mut_ptr()) };
    assert_eq!(rc, -1, "blks_hash_buffer null data");
    let rc = unsafe { ffi::blks_hash_buffer(data.as_ptr(), data.len(), std::ptr::null_mut()) };
    assert_eq!(rc, -1, "blks_hash_buffer null out");

    // ---- 2) Streaming-Hasher ueber FFI ----
    let h = unsafe { ffi::blks_hasher_new() };
    assert!(!h.is_null(), "blks_hasher_new");

    // Empty-Update ist ein No-op, aber gueltig (len == 0).
    let rc = unsafe { ffi::blks_hasher_update(h, data.as_ptr(), 0) };
    assert_eq!(rc, 0, "blks_hasher_update empty");

    // Datenabhaengige, deterministische Splits.
    let mut offset = 0usize;
    let mut pos = 0usize;
    while offset < data.len() {
        let step = (data[pos % data.len()] as usize % 64) + 1;
        pos += 1;
        let end = (offset + step).min(data.len());
        let rc = unsafe { ffi::blks_hasher_update(h, data[offset..].as_ptr(), end - offset) };
        assert_eq!(rc, 0, "blks_hasher_update");
        offset = end;
    }

    // Finalize mit null-Output muss -1 liefern und den Hasher NICHT verbrauchen.
    let rc = unsafe { ffi::blks_hasher_finalize(h, std::ptr::null_mut()) };
    assert_eq!(rc, -1, "blks_hasher_finalize null out");

    // Finalize exakt einmal — konsumiert den Hasher.
    let rc = unsafe { ffi::blks_hasher_finalize(h, digest.as_mut_ptr()) };
    assert_eq!(rc, 0, "blks_hasher_finalize");
    assert_eq!(digest, expected, "FFI-Streaming != native (len={})", data.len());

    // ---- 3) blks_digest_to_base64 ----
    let mut b64 = [0u8; 65];
    let rc = unsafe {
        ffi::blks_digest_to_base64(
            digest.as_ptr(),
            b64.as_mut_ptr().cast::<std::os::raw::c_char>(),
            65,
        )
    };
    assert_eq!(rc, 0, "blks_digest_to_base64");
    assert_eq!(&b64[..64], encode_base64(&digest).as_bytes(), "base64 payload");
    assert_eq!(b64[64], 0, "base64 NUL-Terminator");

    // Zu kleiner Puffer -> -1 (Puffer darf nicht beschrieben werden).
    let mut small = [0xAAu8; 64];
    let rc = unsafe {
        ffi::blks_digest_to_base64(
            digest.as_ptr(),
            small.as_mut_ptr().cast::<std::os::raw::c_char>(),
            64,
        )
    };
    assert_eq!(rc, -1, "blks_digest_to_base64 small buffer");
    assert!(small.iter().all(|&b| b == 0xAA), "zu kleiner Puffer beschrieben");

    // Null-Pointer -> -1
    let rc = unsafe {
        ffi::blks_digest_to_base64(
            std::ptr::null(),
            b64.as_mut_ptr().cast::<std::os::raw::c_char>(),
            65,
        )
    };
    assert_eq!(rc, -1, "blks_digest_to_base64 null in");

    // ---- 4) free ohne finalize; free(null) ----
    let h2 = unsafe { ffi::blks_hasher_new() };
    assert!(!h2.is_null());
    let rc = unsafe { ffi::blks_hasher_update(std::ptr::null_mut(), data.as_ptr(), data.len()) };
    assert_eq!(rc, -1, "blks_hasher_update null hasher");
    unsafe { ffi::blks_hasher_free(h2) };
    unsafe { ffi::blks_hasher_free(std::ptr::null_mut()) };
});
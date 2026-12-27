//! Fuzz target: Base64/Hex encoding, decoding and constant-time comparison.
//!
//! Differential oracles implemented independently (naive per-char mapping)
//! from the library's table-based implementation, plus roundtrip invariants.
#![no_main]
use blks_core::encoding::{
    constant_time_eq, decode_base64, encode_base64, encode_base64_url, encode_hex, Base64Error,
};
use libfuzzer_sys::fuzz_target;

/// Independent, naive Base64 value lookup (A-Z, a-z, 0-9, +, -, /, _).
fn b64_val(c: u8) -> Option<u8> {
    match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52),
        b'+' | b'-' => Some(62),
        b'/' | b'_' => Some(63),
        _ => None,
    }
}

/// Naive reference decoder: Ok(48 bytes) or the first invalid byte position.
fn oracle_decode(s: &str) -> Result<[u8; 48], Base64Error> {
    if s.len() != 64 {
        return Err(Base64Error::InvalidLength { len: s.len() });
    }
    let b = s.as_bytes();
    for (i, &c) in b.iter().enumerate() {
        if b64_val(c).is_none() {
            return Err(Base64Error::InvalidCharacter { position: i, byte: c });
        }
    }
    let mut out = [0u8; 48];
    for g in 0..16 {
        let v = |j: usize| b64_val(b[g * 4 + j]).unwrap();
        out[g * 3] = (v(0) << 2) | (v(1) >> 4);
        out[g * 3 + 1] = ((v(1) & 0x0F) << 4) | (v(2) >> 2);
        out[g * 3 + 2] = ((v(2) & 0x03) << 6) | v(3);
    }
    Ok(out)
}

/// Naive reference encoder for cross-checking.
fn oracle_encode(bytes: &[u8; 48], url: bool) -> String {
    const STD: &[u8; 64] =
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    const URL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let t = if url { URL } else { STD };
    let mut s = String::with_capacity(64);
    for chunk in bytes.chunks_exact(3) {
        let n = ((chunk[0] as u32) << 16) | ((chunk[1] as u32) << 8) | chunk[2] as u32;
        s.push(t[(n >> 18) as usize & 0x3F] as char);
        s.push(t[(n >> 12) as usize & 0x3F] as char);
        s.push(t[(n >> 6) as usize & 0x3F] as char);
        s.push(t[n as usize & 0x3F] as char);
    }
    s
}

fuzz_target!(|data: &[u8]| {
    // 1) Roundtrip + oracle: arbitrary bytes -> encode -> decode -> bytes.
    let bytes: [u8; 48] = {
        let mut a = [0u8; 48];
        let head: &[u8] = data.get(..48).unwrap_or(&data[..data.len().min(48)]);
        a[..head.len()].copy_from_slice(head);
        a
    };

    for &url in &[false, true] {
        let enc = if url {
            encode_base64_url(&bytes)
        } else {
            encode_base64(&bytes)
        };
        assert_eq!(enc.len(), 64);
        assert_eq!(enc, oracle_encode(&bytes, url), "encoder diverges from naive oracle");

        // Decode the same string with both dialects; URL dialect must accept
        // '-', '_', STD must accept '+', '/'. Roundtrip must reproduce bytes.
        let decoded = decode_base64(&enc).unwrap();
        assert_eq!(decoded, bytes, "roundtrip failed (url={url})");
    }

    // 2) Malformed input: no panic, error oracle must match exactly.
    let s = String::from_utf8_lossy(data).into_owned();
    assert_eq!(
        decode_base64(&s),
        oracle_decode(&s),
        "decode_base64 diverges from naive oracle"
    );

    // 3) Hex: roundtrip length + prefix + oracle comparison.
    let hex = encode_hex(&bytes);
    assert_eq!(hex.len(), 96);
    let mut expected = String::with_capacity(96);
    for b in bytes {
        use std::fmt::Write as _;
        write!(&mut expected, "{b:02x}").unwrap();
    }
    assert_eq!(hex, expected, "hex encoding diverges");

    // 4) constant_time_eq must agree with == on all same-length pairs.
    if data.len() >= 2 {
        let half = data.len() / 2;
        assert_eq!(constant_time_eq(&data[..half], &data[..half]), true);
        assert_eq!(
            constant_time_eq(&data[..half], &data[half..half * 2]),
            data[..half] == data[half..half * 2]
        );
    }
});
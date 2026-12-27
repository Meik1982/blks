//! Differential-Fuzztarget für den ARX-Kern (`compress`, `compress_parent`).
//!
//! Eine naive Referenz-Implementierung der BLAKE2b-12-Runden-Permutation
//! (explizite Schleifen, keine Makros/Inlinen) wird gegen die optimierte
//! Library-Version gestellt. `SIGMA` wird als reine Datentabelle aus der
//! Library übernommen; die gesamte Rotations-/Misch-Logik ist unabhängig
//! nachgebaut.
#![no_main]
use blks_core::compress::{
    compress, compress_parent, initial_cv, FLAG_PARENT, FLAG_ROOT, IV, SIGMA,
};
use libfuzzer_sys::fuzz_target;

/// Nahe Nachbildung von `compress.rs::g` — Rotationen 32/24/16/63.
fn oracle_g(v: &mut [u64; 16], a: usize, b: usize, c: usize, d: usize, x: u64, y: u64) {
    v[a] = v[a].wrapping_add(v[b]).wrapping_add(x);
    v[d] = (v[d] ^ v[a]).rotate_right(32);
    v[c] = v[c].wrapping_add(v[d]);
    v[b] = (v[b] ^ v[c]).rotate_right(24);
    v[a] = v[a].wrapping_add(v[b]).wrapping_add(y);
    v[d] = (v[d] ^ v[a]).rotate_right(16);
    v[c] = v[c].wrapping_add(v[d]);
    v[b] = (v[b] ^ v[c]).rotate_right(63);
}

fn word(block: &[u8; 128], i: usize) -> u64 {
    let mut b = [0u8; 8];
    b.copy_from_slice(&block[i * 8..i * 8 + 8]);
    u64::from_le_bytes(b)
}

/// Naive Referenz von `compress`: 12 Runden à 8 g-Aufrufe.
fn oracle_compress(cv: &[u64; 8], block: &[u8; 128], byte_offset: u64, flags: u64) -> [u64; 8] {
    let mut m = [0u64; 16];
    for i in 0..16 {
        m[i] = word(block, i);
    }

    let mut v = [0u64; 16];
    v[0..8].copy_from_slice(cv);
    v[8..16].copy_from_slice(&IV);
    v[12] ^= byte_offset;
    v[13] ^= 0;
    v[14] ^= flags;

    for r in 0..12 {
        let s = SIGMA[r];
        oracle_g(&mut v, 0, 4, 8, 12, m[s[0]], m[s[1]]);
        oracle_g(&mut v, 1, 5, 9, 13, m[s[2]], m[s[3]]);
        oracle_g(&mut v, 2, 6, 10, 14, m[s[4]], m[s[5]]);
        oracle_g(&mut v, 3, 7, 11, 15, m[s[6]], m[s[7]]);

        oracle_g(&mut v, 0, 5, 10, 15, m[s[8]], m[s[9]]);
        oracle_g(&mut v, 1, 6, 11, 12, m[s[10]], m[s[11]]);
        oracle_g(&mut v, 2, 7, 8, 13, m[s[12]], m[s[13]]);
        oracle_g(&mut v, 3, 4, 9, 14, m[s[14]], m[s[15]]);
    }

    let mut out = [0u64; 8];
    for i in 0..8 {
        out[i] = cv[i] ^ v[i] ^ v[i + 8];
    }
    out
}

/// Naive Referenz von `compress_parent`: Blocklayout left|right|0,
/// Offset 96, Flags FLAG_PARENT [| FLAG_ROOT], Ausgabe 6 Wörter LE.
fn oracle_compress_parent(left: &[u8; 48], right: &[u8; 48], is_root: bool) -> [u8; 48] {
    let mut block = [0u8; 128];
    block[0..48].copy_from_slice(left);
    block[48..96].copy_from_slice(right);
    // Bytes 96..128 bleiben Null-Polster.

    let flags = FLAG_PARENT | if is_root { FLAG_ROOT } else { 0 };
    let out_cv = oracle_compress(&initial_cv(), &block, 96, flags);

    let mut out = [0u8; 48];
    for i in 0..6 {
        out[i * 8..(i + 1) * 8].copy_from_slice(&out_cv[i].to_le_bytes());
    }
    out
}

fuzz_target!(|data: &[u8]| {
    // 1. `compress` direkt: zufälliges CV, Block, Offset und Flags.
    if data.len() >= 128 + 8 * 8 + 16 {
        let block: &[u8; 128] = data[..128].try_into().unwrap();
        let mut cv = [0u64; 8];
        for i in 0..8 {
            let mut b = [0u8; 8];
            b.copy_from_slice(&data[128 + i * 8..128 + i * 8 + 8]);
            cv[i] = u64::from_le_bytes(b);
        }
        let byte_offset = u64::from_le_bytes(data[192..200].try_into().unwrap());
        let flags = u64::from_le_bytes(data[200..208].try_into().unwrap());

        let expected = oracle_compress(&cv, block, byte_offset, flags);
        let actual = compress(&cv, block, byte_offset, flags);
        assert_eq!(
            actual, expected,
            "compress mismatch: offset={byte_offset} flags={flags:#x}"
        );
    }

    // 2. `compress_parent`: Blocklayout + Flag-Kombinationen.
    if data.len() >= 96 + 2 {
        let left: &[u8; 48] = data[0..48].try_into().unwrap();
        let right: &[u8; 48] = data[48..96].try_into().unwrap();
        let is_root = data[96] & 1 == 1;

        let expected = oracle_compress_parent(left, right, is_root);
        let actual = compress_parent(left, right, is_root);
        assert_eq!(actual, expected, "compress_parent mismatch (is_root={is_root})");
    }

    // 3. Konsistenz: `initial_cv` muss stabil und von der IV ableitbar sein.
    let cv = initial_cv();
    assert_eq!(cv[1], IV[1]);
    assert_eq!(cv[0] ^ IV[0], 0x30 | (2 << 16) | (255 << 24));
    assert_eq!(cv[7], IV[7]);
});
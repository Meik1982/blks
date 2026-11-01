# Security & OSS Audit Protocol (`blks` v0.2.0)

[![German Audit Docs](https://img.shields.io/badge/Audit_Protokoll-Deutsch-red.svg)](SECURITY_AUDIT.de.md)

This document defines the formal Open-Source Software (OSS) Security, Cryptographic & Soundness Audit Protocol for **`blks`** (`blks-core` & `blks-cli`), aligned with the **Rust Standard Library Safety Contract**, **ANSSI Secure Rust Guidelines**, and **RustSec / OpenSSF** supply-chain standards.

---

## 1. Compiler-Level Safety Enforcement

The workspace enforces zero-tolerance safety lints at compile time:

* **`crates/blks-cli` (CLI Binary):**
  ```rust
  #![forbid(unsafe_code)]
  ```
  100% Safe Rust (`0` `unsafe` blocks).

* **`crates/blks-core` (Cryptographic Engine & C-FFI):**
  ```rust
  #![warn(missing_docs)]
  #![deny(unsafe_op_in_unsafe_fn)]
  #![deny(clippy::undocumented_unsafe_blocks)]
  #![deny(clippy::missing_safety_doc)]
  #![deny(clippy::ptr_as_ptr)]
  #![deny(clippy::cast_ptr_alignment)]
  ```

---

## 2. Complete `unsafe` Inventory (`crates/blks-core` — 12 Blocks Total)

Every `unsafe` block in `crates/blks-core` is documented with an explicit `// SAFETY:` proof:

| Module | `unsafe` Count | Technical Justification & Safety Invariant |
| :--- | :---: | :--- |
| `compress.rs` | **0** | 100% Safe Rust scalar 64-bit ARX compression (`as_chunks::<8>()`). |
| `simd_avx2.rs` | **2** | 4-way AVX2 SIMD lockstep (`#[target_feature(enable = "avx2")]`). Register-only intrinsics (`_mm256_setr_epi8`, `_mm256_extract_epi64`), zero raw pointer casts. |
| `encoding.rs` | **2** | `String::from_utf8_unchecked` over stack buffers populated exclusively from 7-bit ASCII Base64 (64-entry) and Hex (16-entry) lookup tables. |
| `tree.rs` | **1** | Runtime-guarded (`is_x86_feature_detected!("avx2")`) dispatch to `simd_avx2::hash_4_chunks_avx2`. |
| `lib.rs` | **2** | Read-only `memmap2::Mmap::map` (with `SIGBUS`-safe `--no-mmap` fallback) and unit-test AVX2 parity verification. |
| `ffi.rs` | **5** | C-ABI entrypoints (`blks_hash_buffer`, `blks_hasher_update`, `blks_hasher_finalize`, `blks_hasher_free`, `blks_digest_to_base64`), null-checked, length-checked, and wrapped in `std::panic::catch_unwind`. |
| **Total** | **12** | **100% documented with `// SAFETY:` & `# Safety` contracts** |

---

## 3. Cryptographic & Side-Channel Verification

1. **Constant-Time Verification (`ct_eq`):** Checksum verification (`blks -c`) uses bitwise constant-time accumulator comparison (`constant_time_eq`) to prevent timing side-channel leaks.
2. **Strict Avalanche Criterion (SAC):** Verified in `crates/blks-core/tests/test_vectors.rs` (~50.1% bit diffusion on single-bit input flips across 384 bits).
3. **Multi-Core & Streaming Invariance:** Bit-exact equivalence verified across 1, 2, 4, and 8 Rayon threads, AVX2 vs. scalar paths, and odd-sized streaming chunk boundaries (`1 B` to `8192 B`).
4. **C-FFI Sanitizer Gate (`make test-ffi`):** `tests/test_c_ffi.c` is compiled and executed under GCC **AddressSanitizer & UndefinedBehaviorSanitizer (`-fsanitize=address,undefined`)**.

---

## 4. Reproducible Audit Execution (`make audit`)

Run the complete 4-stage audit locally or in CI with:

```bash
make audit
```

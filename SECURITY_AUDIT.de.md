# Sicherheits- & OSS-Audit-Protokoll (`blks` v0.2.0)

[![English Audit Docs](https://img.shields.io/badge/Audit_Protocol-English-blue.svg)](SECURITY_AUDIT.md)

Dieses Dokument definiert das formale Open-Source-Sicherheits-, Krypto- und Soundness-Audit-Protokoll für **`blks`** (`blks-core` & `blks-cli`) nach dem **Rust Standard Library Safety Contract**, den **ANSSI Secure Rust Guidelines** sowie den **RustSec / OpenSSF** Supply-Chain-Standards.

---

## 1. Erzwungene Compiler-Safety-Gates

Der gesamte Workspace erzwingt folgende Null-Toleranz-Regeln direkt im Compiler:

* **`crates/blks-cli` (CLI-Werkzeug):**
  ```rust
  #![forbid(unsafe_code)]
  ```
  100 % Safe Rust (`0` `unsafe`-Blöcke).

* **`crates/blks-core` (Krypto-Engine & C-FFI):**
  ```rust
  #![warn(missing_docs)]
  #![deny(unsafe_op_in_unsafe_fn)]
  #![deny(clippy::undocumented_unsafe_blocks)]
  #![deny(clippy::missing_safety_doc)]
  #![deny(clippy::ptr_as_ptr)]
  #![deny(clippy::cast_ptr_alignment)]
  ```

---

## 2. Vollständiges `unsafe`-Inventar (`crates/blks-core` — 12 Blöcke gesamt)

Jeder `unsafe`-Block in `crates/blks-core` ist mit einem expliziten `// SAFETY:`-Beweis dokumentiert:

| Modul | `unsafe`-Anzahl | Technische Begründung & Sicherheits-Invariante |
| :--- | :---: | :--- |
| `compress.rs` | **0** | 100 % Safe Rust 64-Bit-ARX-Kompression (`as_chunks::<8>()`). |
| `simd_avx2.rs` | **2** | 4-Wege-AVX2-SIMD (`#[target_feature(enable = "avx2")]`). Reine Register-Operationen (`_mm256_setr_epi8`, `_mm256_extract_epi64`), null Rohzeiger-Casts. |
| `encoding.rs` | **2** | `String::from_utf8_unchecked` über Stack-Puffer aus reinen 7-Bit-ASCII Base64- und Hex-Tabellen. |
| `tree.rs` | **1** | Laufzeitgeprüfter (`is_x86_feature_detected!("avx2")`) Aufruf von `simd_avx2::hash_4_chunks_avx2`. |
| `lib.rs` | **2** | Read-only `memmap2::Mmap::map` (mit `SIGBUS`-sicherem `--no-mmap`-Fallback) sowie AVX2-Paritätstest. |
| `ffi.rs` | **5** | C-ABI-Schnittstellen (`blks_hash_buffer`, `blks_hasher_update`, `blks_hasher_finalize`, `blks_hasher_free`, `blks_digest_to_base64`), Null-Pointer- und Längen-geprüft, gekapselt in `std::panic::catch_unwind`. |
| **Gesamt** | **12** | **100 % mit `// SAFETY:` & `# Safety`-Verträgen dokumentiert** |

---

## 3. Kryptografische & Side-Channel-Verifikation

1. **Constant-Time Verification (`ct_eq`):** Die Prüfsummen-Verifikation (`blks -c`) nutzt einen bitweisen Constant-Time-Vergleich (`constant_time_eq`) gegen Timing-Side-Channels.
2. **Strict Avalanche Criterion (SAC):** Verifiziert in `crates/blks-core/tests/test_vectors.rs` (~50,1 % Bit-Diffusion bei 1-Bit-Mutation über alle 384 Bits).
3. **Multi-Core- & Streaming-Invarianz:** Bit-exakte Äquivalenz über 1, 2, 4 und 8 Rayon-Threads, AVX2- vs. Skalar-Pfad und ungerade Streaming-Puffergrenzen (`1 B` bis `8192 B`).
4. **C-FFI Sanitizer-Gate (`make test-ffi`):** `tests/test_c_ffi.c` wird mit GCC **AddressSanitizer & UndefinedBehaviorSanitizer (`-fsanitize=address,undefined`)** kompiliert und geprüft.

---

## 4. Reproduzierbare Ausführung (`make audit`)

Das vollständige 4-stufige Audit lässt sich jederzeit lokal und in der CI ausführen:

```bash
make audit
```

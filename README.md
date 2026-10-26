# blks – High-Performance 384-Bit Post-Quantum Cryptographic Tree-Hash (v0.2.0)

[![CI](https://github.com/Meik1982/blks/actions/workflows/ci.yml/badge.svg)](https://github.com/Meik1982/blks/actions/workflows/ci.yml)
[![License: LGPLv3 / GPLv3](https://img.shields.io/badge/License-LGPLv3_%2F_GPLv3-blue.svg)](LICENSE-LGPL)
[![Language: Rust 2021](https://img.shields.io/badge/Language-Rust_2021-DEA584.svg)](https://www.rust-lang.org)
[![Security Audit: ANSSI & Rust-2024](https://img.shields.io/badge/Security_Audit-ANSSI_%26_Rust_2024-success.svg)](SECURITY_AUDIT.md)
[![German Docs](https://img.shields.io/badge/Docs-Deutsch-red.svg)](README.de.md)

**`blks`** (*Blk-Sum*) is a multi-threaded, SIMD-accelerated 384-bit cryptographic Merkle tree-hash utility and library designed to break the fundamental **128-bit collision ceiling** of SHA-256 and BLAKE3 and deliver **192-bit post-quantum security** — **with zero string inflation** in the terminal (exactly **64 characters** in padding-free Base64, matching the exact column width of a hex SHA-256 digest).

---

## 💡 Genesis & Authorship

`blks` was conceived in October 2026 by **Meik Augenblick** during the cryptographic hardening of **[`blkcp`](https://github.com/Meik1982/blkcp)** (the modern Linux `io_uring` block replication utility) and **[`random-filesplitter` (`rfs`)](https://github.com/Meik1982/random-filesplitter)**:

> *"BLAKE3's internal chaining value is fixed at 256 bits — structurally capping collision resistance at 128 bits regardless of XOF output length. Can we engineer a true Merkle tree-hash with 384-bit chaining values across every node that encodes into exactly 64 Base64 characters without `=` padding — occupying the exact same 64-character terminal width as a hexadecimal SHA-256 digest while delivering $2^{64}\times$ higher collision resistance?"*

1. **Exponential ($n^2$) Security Gain:** Moving from a 256-bit state ($2^{128}$ birthday bound) to a 384-bit chaining state ($2^{192}$ birthday bound) increases collision resistance by a factor of **$2^{64} \approx 18.4\text{ quintillion}$**.
2. **Post-Quantum Resistance (Grover's Algorithm):** Under quantum search, 256-bit hashes drop to 128-bit security. `blks-384` retains **192-bit quantum preimage and collision resistance**.
3. **Zero Padding Waste ($48 \pmod 3 = 0$):** $48\text{ bytes} / 3 \times 4 = \mathbf{64\text{ ASCII characters}}$ with zero trailing `=` characters.

```text
Format         | Digest Example                                                    | Length   | Entropy / Char
---------------+-------------------------------------------------------------------+----------+---------------
SHA-256 (Hex)  | 03a4609994f8fb78719a21a20584713844cf9d0161a64e371e5968f79382a833 | 64 chars | 4 bits / char
blks-384 (B64) | fLm4TI9xjaLm7jjLJioInotHz8FrvDh09LZBoyhM3Ogg22uDK84CJDxgCB9D0cE+ | 64 chars | 6 bits / char (+50%)
SHA-384 (Hex)  | 38b060a751ac96384cd9327eb1b1e36a21fdb71114be07434c0cc7bf63f6e1... | 96 chars | 4 bits (wraps line)
```

---

## ⚡ Core Architecture

1. **64-Bit ARX Compression & 4-Way AVX2 SIMD Engine:**
   * Full 12-round 64-bit BLAKE2b-derived ARX permutation over 128-byte blocks with custom `BLKS_384` domain separation and initialization vectors.
   * **4-Way AVX2 Lockstep (`simd_avx2.rs`):** Processes 4 independent 4 KiB chunks simultaneously across 256-bit YMM registers using register-only intrinsics (`_mm256_setr_epi8`, `_mm256_extract_epi64`).
2. **Page-Aligned 4 KiB Merkle Tree & Coarse-Grained L2 Subtree Slicing:**
   * 4096-byte leaf chunks align natively with OS page tables, NVMe 4K physical sectors, and `O_DIRECT` DMA buffers.
   * Threads process 256 KiB subtrees (64 chunks) inside L2 cache before merging parent nodes, cutting Rayon scheduling and heap traffic by $64\times$.
   * Two 48-byte child chaining values (96 bytes total) fit inside a single 128-byte parent compression block — requiring **exactly 1 compression call per parent node**.
3. **Zero-Copy I/O (`memmap2` + `MADV_SEQUENTIAL`):**
   * Reaches **5.21 GB/s** on 1 GB datasets in RAM cache (**8.5× faster than GNU `sha384sum`**), with a `--no-mmap` fallback for volatile network shares (NFS/CIFS).
4. **Hardened C-FFI (`include/blks.h` & `libblks_core.a`):**
   * Exports `blks_hash_buffer`, `blks_hasher_new`, `blks_hasher_update`, `blks_hasher_finalize`, `blks_hasher_free`, and `blks_digest_to_base64`.
   * Every entrypoint is null-checked, length-checked, and wrapped in `std::panic::catch_unwind` (ANSSI compliant).

---

## 📊 Benchmark (1 GB Dataset in RAM Cache, Linux CachyOS)

| Tool / Algorithm | Collision Resistance | Output Format | Output Length | Time (1 GB) | Throughput |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **`b3sum` (BLAKE3)** | 128-bit ceiling | Hexadecimal | 64 chars | 113 ms | 8.78 GB/s |
| **`blks` (384-Bit Tree)** | **192-bit (Post-Quantum)** | **Base64 (clean)** | **64 chars** | **192 ms** | **5.21 GB/s** |
| **`b2sum` (BLAKE2b)** | 256-bit | Hexadecimal | 128 chars | 1,377 ms | 0.73 GB/s |
| **`sha384sum` (SHA-384)** | 192-bit | Hexadecimal | 96 chars | 1,641 ms | 0.61 GB/s |
| **`sha512sum` (SHA-512)** | 256-bit | Hexadecimal | 128 chars | 1,641 ms | 0.61 GB/s |
| **`sha256sum` (SHA-256)** | 128-bit | Hexadecimal | 64 chars | 2,310 ms | 0.43 GB/s |

---

## 🚀 Installation & Quick Start

### Arch Linux / CachyOS
```bash
git clone https://github.com/Meik1982/blks.git
cd blks/dist/archlinux
makepkg -si
```

### All Linux Distributions / macOS (From Source)
```bash
git clone https://github.com/Meik1982/blks.git
cd blks
make release
sudo make install
```

---

## 🛠️ CLI Usage & Examples

```bash
# 1. Hash a file (default 64-character clean Base64):
blks image.iso

# 2. Hash from standard input pipe:
cat data.bin | blks

# 3. Generate and verify a checksum manifest (constant-time verification):
blks file1.bin file2.bin > checksums.blks
blks -c checksums.blks

# 4. Output as 96-char hexadecimal or URL-safe Base64:
blks --hex image.iso
blks --format base64-url image.iso

# 5. Built-in 1 GiB RAM benchmark or per-file throughput benchmark:
blks --benchmark
blks --benchmark image.iso

# 6. Machine-readable JSON telemetry:
blks --json image.iso
```

---

## 🛡️ Security Audit & Quality Assurance (`make audit`)

`blks` enforces a formal **ANSSI & Rust-2024 Security Audit Protocol** (see [SECURITY_AUDIT.md](SECURITY_AUDIT.md) / [SECURITY_AUDIT.de.md](SECURITY_AUDIT.de.md)):
* `#![forbid(unsafe_code)]` in `blks-cli` (`0` unsafe blocks).
* `#![deny(unsafe_op_in_unsafe_fn)]`, `#![deny(clippy::undocumented_unsafe_blocks)]`, and `#![deny(clippy::missing_safety_doc)]` in `blks-core` (11 documented `unsafe` blocks).
* 20 unit, golden-vector, Strict Avalanche Criterion (SAC), and thread-invariance tests + C-FFI AddressSanitizer/UBSan verification.

```bash
# Run the complete 4-stage OSS Security & Soundness Audit:
make audit
```

---

## 📜 Modular Licensing

Copyright (C) 2026 Meik Augenblick.

* **`crates/blks-core` (Library & C-FFI):** Licensed under **GNU Lesser General Public License v3 or later ([LGPL-3.0-or-later](LICENSE-LGPL))**.
* **`crates/blks-cli` (`blks` CLI Binary):** Licensed under **GNU General Public License v3 or later ([GPL-3.0-or-later](LICENSE-GPL))**.

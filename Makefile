CARGO ?= cargo
CC ?= gcc
PREFIX ?= /usr/local
BINDIR ?= $(PREFIX)/bin
INCLUDEDIR ?= $(PREFIX)/include
LIBDIR ?= $(PREFIX)/lib

all: release

release:
	$(CARGO) build --release --workspace

test:
	$(CARGO) test --workspace --all-targets

test-ffi: release
	$(CC) -O2 -g -Wall -Wextra -Werror -fsanitize=address,undefined -Iinclude tests/test_c_ffi.c target/release/libblks_core.a -lpthread -ldl -lm -o target/test_c_ffi
	./target/test_c_ffi
	rm -f target/test_c_ffi

audit:
	@echo "=== [1/4] Rust Standard Library & ANSSI Safety Gate (Clippy + Unsafe Contract + Docs) ==="
	$(CARGO) clippy --workspace --all-targets -- -D warnings -D unsafe_op_in_unsafe_fn -D clippy::undocumented_unsafe_blocks -D clippy::missing_safety_doc -D clippy::ptr_as_ptr -D clippy::cast_ptr_alignment
	RUSTDOCFLAGS="-D warnings -D missing_docs" $(CARGO) doc --no-deps -p blks-core
	@echo "=== [2/4] Unsafe Block Inventory Verification (blks-cli == 0, blks-core == 11) ==="
	@CLI_UNSAFE=$$(grep -rn "unsafe " crates/blks-cli/src/ | wc -l); \
	CORE_UNSAFE=$$(grep -rn "unsafe {" crates/blks-core/src/ | grep -v "//" | wc -l); \
	echo "Verified unsafe blocks: blks-cli=$$CLI_UNSAFE, blks-core=$$CORE_UNSAFE"; \
	if [ "$$CLI_UNSAFE" -ne 0 ] || [ "$$CORE_UNSAFE" -ne 11 ]; then echo "ERROR: unexpected unsafe block count!"; exit 1; fi
	@echo "=== [3/4] Supply-Chain & Advisory Gate (cargo-audit / cargo-deny if installed) ==="
	@if command -v cargo-audit >/dev/null 2>&1; then cargo audit; else echo "  [info] cargo-audit not installed; skipping online RustSec query"; fi
	@if command -v cargo-deny >/dev/null 2>&1; then cargo deny check; else echo "  [info] cargo-deny not installed; policy defined in deny.toml"; fi
	@echo "=== [4/4] Cryptographic Vectors, SAC & C-FFI ASan/UBSan Verification ==="
	$(MAKE) test
	$(MAKE) test-ffi
	@echo "=== OSS SECURITY & SOUNDNESS AUDIT PASSED SUCCESSFULLY ==="

install: release
	install -Dm755 target/release/blks $(DESTDIR)$(BINDIR)/blks
	install -Dm644 include/blks.h $(DESTDIR)$(INCLUDEDIR)/blks.h
	install -Dm644 target/release/libblks_core.a $(DESTDIR)$(LIBDIR)/libblks_core.a
	install -Dm644 completions/bash/blks $(DESTDIR)/usr/share/bash-completion/completions/blks
	install -Dm644 completions/zsh/_blks $(DESTDIR)/usr/share/zsh/site-functions/_blks
	install -Dm644 completions/fish/blks.fish $(DESTDIR)/usr/share/fish/vendor_completions.d/blks.fish

clean:
	$(CARGO) clean
	rm -f target/test_c_ffi

.NOTPARALLEL:
.PHONY: all release test test-ffi audit install clean

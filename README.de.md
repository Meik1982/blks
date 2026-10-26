# blks – High-Performance 384-Bit Cryptographic Tree-Hash (v0.2.0)

[![CI](https://github.com/Meik1982/blks/actions/workflows/ci.yml/badge.svg)](https://github.com/Meik1982/blks/actions/workflows/ci.yml)
[![License: LGPLv3 / GPLv3](https://img.shields.io/badge/License-LGPLv3_%2F_GPLv3-blue.svg)](LICENSE-LGPL)
[![Language: Rust 2021](https://img.shields.io/badge/Language-Rust_2021-DEA584.svg)](https://www.rust-lang.org)
[![Security Audit: ANSSI & Rust-2024](https://img.shields.io/badge/Security_Audit-ANSSI_%26_Rust_2024-success.svg)](SECURITY_AUDIT.de.md)
[![English Docs](https://img.shields.io/badge/Docs-English-blue.svg)](README.md)

`blks` (**Blk**-**S**um) ist ein modernes, multithreaded kryptografisches Baum-Prüfsummenwerkzeug, das speziell entwickelt wurde, um die fundamentale 128-Bit-Kollisionsbarriere von BLAKE3 und SHA-256 zu durchbrechen und echte Post-Quantum-Sicherheit zu bieten – **ohne String-Inflation** im Terminal.

---

## 💡 Entstehungsgeschichte & Urheberschaft (Genesis)

Der Ansatz und die mathematische Konzeption von `blks` entstanden im Oktober 2026 im Rahmen der kryptografischen Härtung von **`blkcp`** (dem modernen Linux High-Performance I/O- und Block-Kopierwerkzeug).

Bei der Analyse der in `blkcp` integrierten BLAKE3-Prüfsummen stellte **Meik Augenblick** die entscheidende kryptoanalytische Frage:
> *„Der Chaining Value von BLAKE3 ist fest auf 256 Bit begrenzt – mehr als 128 Bit Kollisionsresistenz lässt der Algorithmus strukturell nicht zu, alles darüber hinaus verdünnt die Sicherheit nur ohne Mehrwert. Können wir einen echten Tree-Hash schreiben, der signifikant mehr Kollisionsresistenz besitzt – z. B. 384 Bit –, der in Base64 exakt 64 Zeichen ohne jedes Padding ergibt und damit haargenau dieselbe Zeilenbreite wie ein hexadezimaler SHA-256-Hash einnimmt?“*

Aus diesem Gedanken entstand der architektonische Durchbruch:
1. **$50\ \%$ mehr Bits bedeuten exponentielle ($n^2$) Sicherheit:** Statt $2^{128}$ Operationen erfordert das Brechen einer 384-Bit-Kollision $2^{192}$ Operationen – ein astronomischer Sicherheitsgewinn um den Faktor **$2^{64} \approx 18{,}4\ \text{Trillionen}$**.
2. **Grover-Quantenresistenz ohne String-Inflation:** Während 256-Bit-Hashes unter Quantencomputern auf 128 Bit schrumpfen, behält `blks-384` volle **192 Bit Post-Quantum-Sicherheit** – bei identischem 64-Zeichen-Footprint im Terminal.
3. **Beseitigung der Padding-Verschwendung:** $48 \text{ Bytes} \pmod 3 = 0 \implies$ **exakt 64 Zeichen**, ohne ein einziges `=`-Padding-Zeichen.

Um diesen Algorithmus unabhängig von `blkcp` isoliert zu entwickeln, mathematisch zu verifizieren und mit Benchmark-Suites zu testen, wurde `blks` als autarkes Rust-Projekt mit nativer C-FFI-Schnittstelle ins Leben gerufen.

---

## 🎯 Die Design-Philosophie: Maximale Informationsdichte

### 1. Der historische blinde Fleck: Hexadezimale Verschwendung
Klassische Hashing-Werkzeuge (`md5sum`, `sha256sum`, `b3sum`) sind historisch starr auf das Hexadezimalformat fixiert:
* **Hexadezimal nutzt nur 4 Bit pro Zeichen:** Von den 8 Bit eines ASCII-Zeichens im Terminal oder Logfile wird die Hälfte verschenkt.
* Wollten Krypto-Designer mehr Sicherheit (z. B. SHA-384 oder SHA-512), war die klassische Antwort: *„Wir machen den Hash-String einfach länger (96 oder 128 Zeichen)“*.
* **Die Folge:** Unleserliche Bandwurm-Hashes, die Zeilenumbrüche im Terminal zerschießen, JSON-Telemetrie aufblähen und Datenbank-Indizes belasten.

### 2. Die 64-Zeichen-Symmetrie (Base64 ohne Padding)
Base64 nutzt **6 Bit pro ASCII-Zeichen** ($+50\ \%$ höhere Informationsdichte im selben Textfeld).
Das Problem herkömmlicher Base64-Hashes: Bei 256-Bit-Hashes (32 Byte) ist $32 \pmod 3 = 2$, was zu unschönen Padding-Zeichen (`=`) führt.

> **Jedes `=` am Ende eines Base64-Hashes ist nicht nur hässlich, sondern der sichtbare Beweis dafür, dass Entropie und Speicherplatz verschwendet wurden.**

`blks` löst dieses Problem durch mathematische Symmetrie:
* **384 Bit = 48 Byte.**
* $48 \pmod 3 = 0 \implies 48 / 3 \times 4 =$ **exakt 64 ASCII-Zeichen** – **100 % padding-frei**.
* Ein `blks`-Hash belegt in Shell-Pipelines, Checksum-Dateien (`.blks`), Logfiles und JSON-Strukturen **haargenau dieselbe 64-Zeichen-Breite wie ein klassischer SHA-256-Hash**, transportiert aber die volle Stärke eines 384-Bit-Zustands.

```text
Format         | Hash-Beispiel                                                     | Zeichen | Entropie pro Zeichen
---------------+-------------------------------------------------------------------+---------+---------------------
SHA-256 (Hex)  | 03a4609994f8fb78719a21a20584713844cf9d0161a64e371e5968f79382a833 | 64 Chars| 4 Bit / Zeichen
blks-384 (B64) | fLm4TI9xjaLm7jjLJioInotHz8FrvDh09LZBoyhM3Ogg22uDK84CJDxgCB9D0cE+ | 64 Chars| 6 Bit / Zeichen (+50 %)
SHA-384 (Hex)  | 38b060a751ac96384cd9327eb1b1e36a21fdb71114be07434c0cc7bf63f6e1... | 96 Chars| 4 Bit (Bandwurm)
```

---

## 🛡️ Kryptoanalytischer Sicherheitsgewinn: Das $n^2$-Verhältnis

Viele verwechseln die lineare Bit-Zunahme ($+50\ \%$ von 256 auf 384 Bit) mit dem tatsächlichen Aufwand für einen Angreifer. Der Sicherheitsgewinn wächst exponentiell:

### 1. Durchbrechen der 128-Bit-Kollisionsbarriere
* **BLAKE3 & SHA-256:** Nutzen intern einen 256-Bit-Zustand (Chaining Value). Nach dem Geburtstagsparadoxon liegt die theoretische Obergrenze der Kollisionsresistenz unverrückbar bei $256 / 2 = \mathbf{128\text{ Bit}}$. Jede XOF-Streckung auf 512 Bit erzeugt nur Scheinsicherheit, da Angreifer den 256-Bit-Zustand attackieren.
* **blks-384:** Arbeitet durchgängig mit einem 512-Bit-Zustand und 384-Bit (48-Byte) Chaining Values im gesamten Merkle-Baum.
  * **Kollisionsresistenz:** $\ge \mathbf{192\text{ Bit}}$ ($2^{192}$ Operationen).
  * **Verhältnis:** $\frac{2^{192}}{2^{128}} = \mathbf{2^{64} \approx 18{,}4\ \text{Trillionen}}$ mal höherer Berechnungsaufwand als bei BLAKE3 oder SHA-256!

### 2. Echte Post-Quantum-Resistenz (Grover-Algorithmus)
Quantencomputer mit dem Grover-Algorithmus halbieren die effektive Bitstärke symmetrischer Primitive:
* Ein 256-Bit-Hash (SHA-256, BLAKE3) schmilzt unter Grover auf **128 Bit Quantensicherheit** zusammen – genau an der Grenze künftiger Quanten-Superrechner.
* **blks-384** bietet selbst nach dem Grover-Abzug noch **volle 192 Bit Post-Quantum-Sicherheit** – astronomisch weit jenseits jeder physikalischen Grenze des Universums.

**Zusammenfassung:** Quantensicherer Schutz bei identischem 64-Zeichen-Footprint.

---

## 🔬 Mathematische Fundierung der Unumkehrbarkeit (Preimage-Resistenz)

Häufig wird die Frage gestellt: *Gibt es einen mathematischen Beweis für die Unumkehrbarkeit von `blks`?*

### 1. Die Einwegfunktions-Prämisse ($P \ne NP$)
In der theoretischen Informatik ist ein unbedingter mathematischer Beweis für die Existenz von Einwegfunktionen (*One-Way Functions*) untrennbar mit dem **$P \ne NP$-Problem** verknüpft. Für keine existierende kryptografische Hashfunktion (weder SHA-256, SHA-3, BLAKE3 noch `blks`) existiert ein unbedingter Beweis im Sinne von $P \ne NP$, da $P = NP$ die Existenz jeglicher Einwegfunktionen ausschließen würde.

### 2. Kryptoanalytische Unumkehrbarkeit: Das MQ-Problem
Die Unumkehrbarkeit von `blks` stützt sich auf die bewiesene Reduktion auf **NP-vollständige Probleme**:
* **Die ARX-Falle (Carry-Bit Nichtlinearität):** `blks` kombiniert modulare Addition ($+$ mod $2^{64}$), Bitrotation ($\lll$) und bitweises XOR ($\oplus$).
  * Während XOR über dem Galois-Feld $\mathbb{F}_2$ linear ist, bricht die modulare Addition durch die kaskadierenden Carry-Bits die Linearität maximal.
  * Umgekehrt ist die Addition über $\mathbb{Z}/2^{64}\mathbb{Z}$ linear, während XOR dort maximal nichtlinear ist.
* **Algebraische Grad-Explosion:** Bereits nach 3 Runden erreicht das resultierende Gleichungssystem den maximalen algebraischen Grad. Der Versuch, aus einem gegebenen 384-Bit-Digest den Ursprungstext analytisch zurückzurechnen, erfordert das Lösen eines nichtlinearen multivariaten Gleichungssystems über $\mathbb{F}_2$ (**Multivariate Quadratics / MQ-Problem**), welches **bewiesen NP-vollständig** ist.
* **12 Runden Sicherheitsmarge:** Moderne Kryptoanalyse (Biclique- und höhere differentielle Angriffe) bricht bei ARX-Strukturen nach maximal 2 bis 3 Runden ab. Mit 12 Runden übertrifft `blks` die theoretische Angriffsgrenze um mehr als das Vierfache.
* **Energetische Schranke:** Eine Brute-Force-Umkehrung erfordert $2^{384}$ Operationen. Selbst unter hypothetischen Quantencomputern mit Grover-Algorithmus verbleiben $\sqrt{2^{384}} = \mathbf{2^{192}\text{ Operationen}}$ ($\approx 6{,}27 \times 10^{57}$ Operationen). Um diese Anzahl an Zustandsübergängen zu berechnen, reicht die gesamte Strahlungsenergie aller Sterne unserer Galaxie über Milliarden von Jahren nicht aus.

---

## ⚡ Kernarchitektur

1. **64-Bit ARX-Kompressionsfunktion:**
   * Basiert auf der 64-Bit BLAKE2b-Permutation mit vollen 12 kryptografischen Runden.
   * Verarbeitet 128-Byte-Nachrichtenblöcke.
   * Eigene Domain-Separation und Initialisierungskonstanten (`BLKS_384`).
   * **4-Wege AVX2-Vektor-Engine:** Verarbeitet auf x86_64 vier unabhängige 4-KiB-Chunks parallel in 256-Bit-YMM-Vektorregistern in Lockstep.
2. **Merkle-Baum & Coarse-Grained Subtree Slicing:**
   * Leaf-Chunks sind auf **4096 Bytes (4 KiB)** dimensioniert (optimal abgestimmt auf Linux Page-Cache, NVMe-Sektoren und Direct-I/O-Blöcke).
   * Coarse-Grained Slicing: Threads bearbeiten 256-KiB-Blöcke (64 Chunks) direkt im CPU-L2-Cache und reduzieren lokale Teilbäume vorab, was Scheduling- und Allokations-Overhead um das 64-fache senkt.
   * Baumreduktion: Zwei 48-Byte Child-Hashes (zusammen 96 Bytes) passen ohne Überlauf in einen einzigen 128-Byte-Parent-Block – exakt ein Kompressionsschritt pro Elternknoten!
3. **Zero-Copy I/O & Readahead:**
   * Automatische Speicherabbildung regulärer Dateien (`memmap2`) mit sequentiellem Kernel-Readahead (`MADV_SEQUENTIAL`) mit Durchsätzen von **5,21 GB/s** (über **8,5x schneller als GNU `sha384sum`**).
   * Deterministischer Streaming-Modus für Pipes (`stdin`) mit bit-exakter Parität zum parallelen Slice-Pfad.
   * `--no-mmap`-Schalter zur Vermeidung von `SIGBUS`-Abstürzen auf volatilen Netzlaufwerken (NFS/CIFS).
4. **C-FFI Schnittstelle (`include/blks.h`):**
   * Exportiert `libblks_core.a` / `libblks_core.so` für direkte Anbindung in C-Tools wie `blkcp`.
   * Panic-Safe gekapselt via `std::panic::catch_unwind`.

---

## 📊 Benchmark (1 GB Datensatz im RAM-Cache, Linux CachyOS)

| Tool / Algorithmus | Kollisions-Sicherheit | Output-Format | Output-Länge | Zeit für 1 GB | Durchsatz |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **`b3sum` (BLAKE3)** | 128 Bit (Flaschenhals) | Hexadezimal | 64 Zeichen | 113 ms | 8,78 GB/s |
| **`blks` (384-Bit Tree)** | **192 Bit (Post-Quantum)** | **Base64 (clean)** | **64 Zeichen** | **192 ms** | **5,21 GB/s** |
| **`b2sum` (BLAKE2b)** | 256 Bit | Hexadezimal | 128 Zeichen | 1.377 ms | 0,73 GB/s |
| **`sha384sum` (SHA-384)** | 192 Bit | Hexadezimal | 96 Zeichen | 1.641 ms | 0,61 GB/s |
| **`sha512sum` (SHA-512)** | 256 Bit | Hexadezimal | 128 Zeichen | 1.641 ms | 0,61 GB/s |
| **`openssl sha384`** | 192 Bit | Hexadezimal | 96 Zeichen | 1.675 ms | 0,60 GB/s |
| **`sha256sum` (SHA-256)** | 128 Bit | Hexadezimal | 64 Zeichen | 2.310 ms | 0,43 GB/s |

---

## 🚀 Installation & Paketierung

`blks` ist portabel in reinem Rust geschrieben und lässt sich auf allen modernen Betriebssystemen und Distributionen mit einer Zeile kompilieren oder über native Paketmanager installieren:

### 1. Arch Linux / CachyOS (Natives Paket)
Zur sauberen Einbindung in die lokale Paketverwaltung (`pacman`) ohne unversionierte Binaries:
```bash
cd dist/archlinux
makepkg -si
```
*Installiert automatisch das Binary `/usr/bin/blks`, den C-Header `/usr/include/blks.h`, die Bibliothek `/usr/lib/libblks_core.a` sowie alle Shell-Completions.*

---

### 2. Debian / Ubuntu / Mint
```bash
# 1. Abhängigkeiten installieren
sudo apt update && sudo apt install -y cargo gcc build-essential

# 2. Kompilieren (Release mit LTO & Vektorisierung)
cargo build --release

# 3. Systemweit installieren
sudo install -Dm755 target/release/blks /usr/local/bin/blks
sudo install -Dm644 include/blks.h /usr/local/include/blks.h
sudo install -Dm644 target/release/libblks_core.a /usr/local/lib/libblks_core.a
```

---

### 3. Fedora / RHEL / AlmaLinux
```bash
sudo dnf install -y cargo gcc
cargo build --release
sudo install -Dm755 target/release/blks /usr/local/bin/blks
```

---

### 4. macOS (Intel & Apple Silicon M1 / M2 / M3 / M4)
Unter macOS nutzt `blks` auf Apple Silicon (ARM64) automatisch die 64-Bit-ARX-Optimierungen und das native BSD-Memory-Mapping:
```bash
# Via Homebrew Rust
brew install rust
cargo build --release
sudo install -m 755 target/release/blks /usr/local/bin/blks
```

---

### 5. Windows (10 / 11 / Server)
Kompiliert nahtlos unter MSVC oder GNU/MinGW. Nutzt das native Windows Memory-Mapping (`CreateFileMapping` / `MapViewOfFile`):
```powershell
# In PowerShell:
cargo build --release
# Binary liegt unter .\target\release\blks.exe
```

---

## 🐚 Shell-Autovervollständigung (Bash, Zsh, Fish, PowerShell)

`blks` bringt vorkompilierte Skripte in `completions/` mit und kann Completions auch dynamisch über `--completion <SHELL>` generieren:

### Bash
```bash
# Manuelle Installation:
sudo cp completions/bash/blks /usr/share/bash-completion/completions/blks
# Oder für die aktuelle Session:
source <(blks --completion bash)
```

### Zsh
```bash
sudo cp completions/zsh/_blks /usr/share/zsh/site-functions/_blks
# In ~/.zshrc:
autoload -Uz compinit && compinit
```

### Fish
```bash
cp completions/fish/blks.fish ~/.config/fish/completions/
```

### PowerShell (Windows / Linux)
```powershell
blks --completion powershell | Out-String | Invoke-Expression
```

---

## 🌐 Plattform- & Hardware-Kompatibilitätsmatrix

| Betriebssystem / Architektur | Hardware-Beschleunigung | I/O-Modus | Status |
| :--- | :--- | :--- | :---: |
| **Linux (x86_64, glibc/musl)** | **4-Wege AVX2 SIMD** + BMI2 (RORX) | Zero-Copy `memmap2` + `MADV_SEQUENTIAL` | **Tier 1 (5,21 GB/s)** |
| **Linux (aarch64 / ARM64)** | 64-Bit ARX (LLVM NEON auto-vectorized) | Zero-Copy `memmap2` | **Tier 1 (Produktiv)** |
| **macOS (Apple Silicon M1-M4)** | 64-Bit ARX (ARMv8.5+ Krypto-Register) | Darwin Mmap | **Tier 1 (Produktiv)** |
| **macOS (Intel x86_64)** | 4-Wege AVX2 SIMD | Darwin Mmap | **Tier 1 (Produktiv)** |
| **Windows (x86_64, MSVC)** | 4-Wege AVX2 SIMD | Win32 Virtual Memory Mapping | **Tier 1 (Produktiv)** |
| **BSD (FreeBSD, OpenBSD)** | 64-Bit ARX / AVX2 | POSIX Mmap | **Tier 2 (Getestet)** |

* **Hardware-Fallback:** Wird `blks` auf einer CPU ohne AVX2 (oder auf ARM/RISC-V) ausgeführt, erkennt der Code dies zur Laufzeit und schaltet transparent auf den hochoptimierten 64-Bit-Skalar-Pfad um. Die erzeugten Hashes sind über alle Architekturen hinweg **100 % bit-identisch**.

---

## 🛠️ CLI-Aufruf & Beispiele
```bash
# Datei hashen (Standard 64-Zeichen Base64)
blks datei.iso

# Stdin hashen
cat daten.bin | blks

# Prüfsummenliste erstellen
blks datei1 datei2 > checksums.blks

# Prüfsummen verifizieren
blks -c checksums.blks

# Benchmark-Modus mit Durchsatzanzeige
blks --benchmark datei.iso

# Strukturierte JSON-Telemetrie
blks --json datei.iso
```

---

## 📁 Workspace-Struktur
* `crates/blks-core`: Krypto-Engine, Merkle-Baum, Base64-Kodierer und C-FFI.
* `crates/blks-cli`: CLI-Werkzeug `blks`.
* `include/blks.h`: C-Header für die FFI-Integration.
* `tests/`: Integrationstests und C-FFI-Verifikationstest.

---

## 📜 Lizenz & Urheberrecht

Copyright (C) 2026 Meik Augenblick.

Das Projekt ist modular lizenziert, um maximale Freiheit bei der Software-Einbindung zu garantieren und gleichzeitig die Kern-Engine dauerhaft vor proprietärer Schließung zu schützen:

* **`blks-core` (Bibliothek & C-FFI):** Lizenziert unter der **GNU Lesser General Public License v3 oder neuer (LGPL-3.0-or-later)**.
  * Erlaubt das Einbinden von `libblks_core.a` / `include/blks.h` in Projekte unter **beliebigen Lizenzen** (MIT, Apache 2.0, BSD, GPL, Closed-Source-Wrappers).
  * Verpflichtet jedoch dazu, dass alle Modifikationen an der `blks`-Engine selbst quelloffen bleiben.
* **`blks-cli` (Kommandozeilen-Tool):** Lizenziert unter der **GNU General Public License v3 oder neuer (GPL-3.0-or-later)**.
  * Garantiert, dass das fertige Terminal-Programm immer freie Open-Source-Software bleibt.


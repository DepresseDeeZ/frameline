# Building Frameline

- **Project:** Frameline (`app/`, `edition = "2024"`, `resolver = "3"`, `Apache-2.0`)
- **Last Verified Date:** `2026-12-30`
- **License:** `Apache-2.0` (`SPDX-License-Identifier: Apache-2.0`)

> **Epistemic Standard:** Only verified local build facts are reported as passed. Anything not yet compiled or tested on real hardware is explicitly called out in [§5 Not Yet Compiled or Hardware-Tested](#5-not-yet-compiled-or-hardware-tested).

---

## 1. Verified Build Snapshot

The 8-crate Rust workspace under [`app/`](app/) builds cleanly with the following verified configuration:

- **Rust Edition & MSRV:** `edition = "2024"`, `resolver = "3"`, declared `rust-version = "1.85"` in [`app/Cargo.toml`](app/Cargo.toml)
- **Verified Toolchain (Windows):** Rust `1.96.0` (`x86_64-pc-windows-msvc`) + MSVC BuildTools `14.51.36231`
- **Workspace Lints:** `unsafe_code = "deny"`, `missing_debug_implementations = "warn"`, `clippy::all = "warn"`, `clippy::todo = "deny"`, `clippy::unimplemented = "deny"`
- **Test Status:** **`70/70` tests passing** across 8 crates, **`0` clippy warnings**
- **16 GB RAM Build Tip:** Set **`CARGO_BUILD_JOBS=2`** to keep parallel `rustc` + bundled SQLite compilation from exhausting memory or thrashing swap.

### Workspace Crates (8 Crates)

| Crate | Purpose | Key Native Build Note |
| :--- | :--- | :--- |
| `frameline-core` | Pure domain model, `PlatformAdapter` trait, planner, bottleneck/conflict/PCIe math, IPC v1 structs | Zero OS/IO dependencies |
| `frameline-profiles` | TOML v1 parser/validator, `toml_edit` atomic writes, Steam VDF/ACF reader | Pure Rust (`unsafe_code = "forbid"`) |
| `frameline-revert` | SQLite-WAL `tx_journal`, SHA-256 backups, drift-safe rollback, crash replay | Bundles SQLite via `rusqlite` `features = ["bundled"]` (requires C compiler; no system `libsqlite3-dev`) |
| `frameline-metrics` | Fixed-capacity ring buffers, exact stats math, capture backends | Pure Rust core + adapters |
| `frameline-platform` | Windows/Linux/macOS/Fake `PlatformAdapter` implementations | Platform-conditional compilation |
| `frameline-daemon` | Event-driven zero-write-idle daemon & IPC v1 server | Produces `frameline-daemon` |
| `frameline-cli` | `clap` CLI client (`frameline` binary) | Depends only on `frameline-core` |
| `frameline-ui` | On-demand native GUI (`eframe 0.31`, `glow`, `x11`, `wayland`) | Depends only on `frameline-core`; `#![forbid(unsafe_code)]` |

### Verified Windows Debug Artifacts

| Binary | Path (under `app/target/debug/`) | Verified Size |
| :--- | :--- | ---: |
| `frameline.exe` | `app\target\debug\frameline.exe` | `4.06 MB` |
| `frameline-daemon.exe` | `app\target\debug\frameline-daemon.exe` | `7.03 MB` |
| `frameline-ui.exe` | `app\target\debug\frameline-ui.exe` | `11.16 MB` |

> **Not yet run locally:** `--release` builds, `cargo-deny`, and `cargo-about` have **not** been executed in this environment yet.

---

## 2. Platform Prerequisites & Build Instructions

All commands below assume your working directory is `app/`.

### 2.1 Windows 10/11 (Desktop, Laptop & Handhelds)

**Prerequisites:**
- [Rust](https://rustup.rs/) (`rustup`, stable `>= 1.85`; verified on `1.96.0` `x86_64-pc-windows-msvc`)
- **Visual Studio Build Tools** with the *Desktop development with C++* workload (verified with MSVC BuildTools `14.51.36231`) — required by `rustc` linker and bundled `rusqlite` C compilation.

**Build, Test & Clippy (PowerShell 5.1+):**

```powershell
Set-Location .\app
$env:CARGO_BUILD_JOBS = "2"

cargo build --workspace
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

cargo test --workspace
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

cargo clippy --workspace --all-targets -- -D warnings
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
```

Binaries are emitted to:
- `target\debug\frameline.exe`
- `target\debug\frameline-daemon.exe`
- `target\debug\frameline-ui.exe`

**Optional Release Build (not yet verified locally):**

```powershell
$env:CARGO_BUILD_JOBS = "2"
cargo build --workspace --release
```

**Distribution & Code Signing Note (Windows):**
- Sign all shipped binaries and installers with **Authenticode + RFC 3161 timestamping** (e.g., **Azure Artifact Signing**).
- Note that Microsoft removed **EV Code Signing OIDs** from the Trusted Root Program in **August 2024** — EV certificates no longer bypass SmartScreen reputation immediately. Publish SHA-256 checksums and reproducible build metadata alongside signed releases.
- Frameline ships strictly user-mode binaries (no `.sys` kernel driver and no WHQL driver attestation required).

---

### 2.2 Linux Mutable Desktops (Arch / CachyOS, Fedora / Nobara, Ubuntu)

Because `frameline-ui` uses `eframe 0.31` with `features = ["default_fonts", "glow", "x11", "wayland"]` and `frameline-revert` compiles bundled SQLite, you need a C toolchain, `pkg-config`, OpenGL/Mesa headers, and X11/Wayland development libraries.

**Arch / CachyOS:**

```bash
sudo pacman -S --needed base-devel pkgconf openssl \
  libx11 libxcb libxcursor libxi libxrandr libxkbcommon \
  wayland mesa libglvnd
```

**Fedora / Nobara:**

```bash
sudo dnf install -y gcc gcc-c++ make pkgconf-pkg-config openssl-devel \
  libX11-devel libxcb-devel libXcursor-devel libXi-devel libXrandr-devel \
  libxkbcommon-devel libxkbcommon-x11-devel wayland-devel mesa-libGL-devel
```

**Ubuntu / Debian:**

```bash
sudo apt-get update && sudo apt-get install -y \
  build-essential pkg-config libssl-dev \
  libx11-dev libxcb1-dev libxcursor-dev libxi-dev libxrandr-dev \
  libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libgl1-mesa-dev
```

**Build, Test & Clippy:**

```bash
cd app
export CARGO_BUILD_JOBS=2
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

*(For headless systems that only need `frameline` and `frameline-daemon`, you can skip GUI libraries and build `-p frameline-cli -p frameline-daemon`.)*

---

### 2.3 Immutable Linux / SteamOS / Bazzite / ChimeraOS

**Hard Rules:**
- **Never** run `steamos-readonly disable`.
- **Never** write binaries, Polkit rules, PAM configs, or Vulkan layers under `/usr`.

**Recommended Build & User-Local Install Flow:**
1. Build on a mutable Linux machine, container, or `distrobox` matching your target architecture (`x86_64-unknown-linux-gnu`) using the packages in [§2.2](#22-linux-mutable-desktops-arch--cachyos-fedora--nobara-ubuntu).
2. Install the compiled binaries strictly into `~/.local/bin/` so they survive atomic A/B and `rpm-ostree` OS updates:

```bash
mkdir -p "$HOME/.local/bin"
install -m 0755 target/debug/frameline "$HOME/.local/bin/frameline"
install -m 0755 target/debug/frameline-daemon "$HOME/.local/bin/frameline-daemon"
install -m 0755 target/debug/frameline-ui "$HOME/.local/bin/frameline-ui"
```

*(Substitute `target/release/` once release builds are verified. Ensure `~/.local/bin` is on your `PATH`, or invoke binaries by full path.)*

---

### 2.4 macOS 14–27 (Apple Silicon M1–M5)

> Intel Macs are dropped in macOS 27 (Golden Gate) and are out of scope for active support.

**Prerequisites:**
- Xcode Command Line Tools (`xcode-select --install`)
- Rust via `rustup` (`aarch64-apple-darwin`)

**Build, Test & Clippy:**

```bash
cd app
export CARGO_BUILD_JOBS=2
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

**Distribution, Hardened Runtime & Notarization Checklist:**
- **Non-sandboxed** build (direct download / Homebrew Cask): App Sandbox breaks external game launcher and display-mode companion workflows.
- Sign with **Developer ID Application** and **Hardened Runtime enabled**.
- Keep **Library Validation ON** (do **not** add `com.apple.security.cs.disable-library-validation` or `com.apple.security.cs.allow-dyld-environment-variables`).
- Submit for notarization and staple the ticket before distribution:

```bash
# Example template (requires an Apple Developer ID certificate & notarytool keychain profile)
codesign --force --options runtime --timestamp \
  --sign "Developer ID Application: <Your Name> (<TEAM_ID>)" \
  target/release/frameline target/release/frameline-daemon target/release/frameline-ui

xcrun notarytool submit Frameline.zip --keychain-profile "AC_PASSWORD" --wait
xcrun stapler staple Frameline.app   # when packaged as a .app bundle
codesign --verify --deep --strict --verbose=2 Frameline.app
spctl --assess --type execute --verbose=2 Frameline.app
```

---

## 3. Running License & Notice Audits (Recommended Before Release)

Planned CI hygiene gates (from [`design.md`](design.md) §13 and [`plan.md`](plan.md) §3 M0) keep the `Apache-2.0` dependency graph free of `GPL`/`AGPL`/`CC BY-NC-ND` contamination:

```bash
cargo install cargo-deny cargo-about
cargo deny check licenses advisories bans sources
cargo about generate third-party-notices.hbs -o THIRD_PARTY_NOTICES.md
```

*(Note: `deny.toml` and `third-party-notices.hbs` are part of the M0/M7 packaging checklist and have not yet been executed locally in this environment.)*

---

## 4. Cleanliness & Verification Checklist

Before declaring a local build ready:

1. Verify `cargo test --workspace` passes (`70/70` on current snapshot).
2. Verify `cargo clippy --workspace --all-targets -- -D warnings` reports `0` warnings.
3. Verify offline CLI self-test runs without a daemon:
   - Windows: `.\target\debug\frameline.exe bench self-test`
   - Linux/macOS: `./target/debug/frameline bench self-test`
4. Verify no proprietary DLLs (`lsfg-vk.dll` / `Lossless.dll`, `D3DMetal.framework`, `nvngx_dlss.dll`) or copyleft source files are bundled anywhere in build artifacts.

---

## 5. Not Yet Compiled or Hardware-Tested

To keep status reporting strictly honest, the following items are **NOT yet built, executed, or validated on real hardware** as of `2026-12-30`:

- **Windows `--release` build** — **Verified `2026-12-30`:**
  - `frameline.exe` (CLI): **`1.83 MiB`** (`1,918,464 B`)
  - `frameline-daemon.exe` (Daemon): **`3.79 MiB`** (`3,969,024 B`)
  - `frameline-ui.exe` (Native `eframe`/`egui` `glow` UI): **`5.20 MiB`** (`5,448,192 B`)
  - Live Windows Named Pipe IPC smoke test (`status`, `healthcheck`, `dual-gpu`, `diff`, 3 s idle window): **`PrivateMemorySize64 = 1.05 MiB`**, **`WorkingSet64 = 10.10 MiB`**, **`0.00 ms` idle CPU delta**, **`0 B` idle disk writes**. *(3 s smoke test only; full M7 `30+30 min` soak still pending.)*
- **GitHub Actions cross-platform CI (`.github/workflows/ci.yml`)** — Added for `windows-latest`, `ubuntu-latest`, `macos-latest` (Apple Silicon), and `cargo-deny` license gate.
- **Unix `SO_PEERCRED` (Linux) / `LOCAL_PEERCRED` (macOS) wiring** inside `frameline-daemon/src/server.rs` (sockets currently enforce `0700` dir / `0600` file perms; peer-UID call to `authorize_peer_uid` pending Linux/macOS CI verification)
- **`cargo-deny` and `cargo-about`** license/advisory/notice generation runs
- **Live Linux builds & tests** (Arch/CachyOS, Fedora/Nobara, Ubuntu)
- **Live immutable Linux / SteamOS builds & installs** (SteamOS 3.7/3.8, Bazzite, ChimeraOS)
- **Live macOS 14–27 Apple Silicon builds & tests**
- **Live hardware telemetry capture** (Windows ETW / PresentMon `v2.6.1`, Linux `sysfs` / `gpu_metrics` / DRM `fdinfo` / `D3cold`, macOS Metal / `TASK_VM_INFO`)
- **`N=5` interleaved real-game A/B benchmark runs** and `30+30 min` idle/active self-overhead soak measurements
- **Code-signing certificates & notarization** (Windows Authenticode / Azure Artifact Signing, Apple Developer ID / `notarytool` / `stapler`, Linux GPG / Sigstore)

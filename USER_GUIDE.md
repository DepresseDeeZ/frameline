# Frameline User Guide

Frameline is a non-invasive, fail-closed game performance orchestrator, bottleneck diagnostician, and reversible launcher. It uses no custom kernel drivers, no DLL injection, no RAM cleaners, no hidden background bloat, and makes no "free FPS" promises.

> **Current Build Status (`2026-12-30`):** Frameline's 8-crate Rust workspace compiles on Windows (`70/70` unit/integration tests passing, `0` clippy warnings). Live ETW/sysfs/Metal capture, `--release` packaging, code signing, and `N=5` real-game A/B benchmarks are pending hardware validation. See [`BUILD.md`](BUILD.md).

---

## 1. Quick Start

Frameline splits into three small native binaries:

1. **`frameline-daemon`** — tiny event-driven background process that owns local IPC, profile execution, and the crash-safe WAL revert journal. Idles at **0 B/s** disk writes and **0** polling timers when no session is active.
2. **`frameline-ui`** — on-demand native Rust GUI (`eframe`/`egui`, `1080×720` default window). Closing the window exits the process and releases **100%** of GUI and GPU memory (no hidden tray WebView).
3. **`frameline`** — scriptable CLI for desktops, handhelds, SteamOS Gaming Mode, headless ChimeraOS, and CI self-tests.

### Start the Daemon

```powershell
# Windows (PowerShell)
.\frameline-daemon.exe --foreground
```

```bash
# Linux / SteamOS / macOS
./frameline-daemon --foreground
```

Optional flags supported by `frameline-daemon`:
- `--foreground` — keep attached to the current terminal
- `--state-dir <path>` — override journal/state directory
- `--config-dir <path>` — override profile config directory
- `--socket <endpoint>` — override local IPC socket or Windows named pipe path
- `--help` / `-h` — print usage

You can also launch the sibling daemon binary via the CLI (no `PATH` shell lookup):

```bash
frameline daemon --foreground
```

### Verify Health & Status

```bash
frameline healthcheck
frameline status
```

Then open `frameline-ui` when you want a visual interface, or drive everything directly from `frameline`.

---

## 2. The Big Power Button, `Revert All`, Diffs & Crash Recovery

- **Big Power Button (`Boost / Launch` ↔ `Stop / Revert`):** Starts or stops a session for the selected game profile. Displays the **effective capability tier badge** (for example, *Tier 1 Safe — Protected Anti-Cheat Detected*) and the count of currently applied changes.
- **Persistent `Revert All Changes` Button:** Always visible in `frameline-ui`, and always available via:
  ```bash
  frameline revert --all
  ```
- **Inspect Active & Drifted Settings:**
  ```bash
  frameline diff
  ```
- **How Crash Recovery Works (SQLite-WAL Journal):**
  - Before changing any OS setting or file, Frameline commits a `PENDING` intent row (with exact captured baseline values — never hardcoded guesses like `0` or `4`) to a local SQLite WAL journal (`PRAGMA synchronous = FULL`) in your user state directory:
    - Windows: `%LOCALAPPDATA%\Frameline\journal.db`
    - Linux / SteamOS: `$XDG_STATE_HOME/frameline/journal.db`
    - macOS: `~/Library/Application Support/Frameline/journal.db`
  - Per-process tweaks are keyed by **`(pid, start_time_ns)`** (or `pidfd`), preventing Frameline from reverting onto a recycled PID.
  - **Drift-safe rollback:** On revert, Frameline checks whether the live value still matches what it wrote. If you or the OS changed that setting externally, Frameline marks it **`DRIFT_SKIPPED`** instead of silently overwriting your change.
  - **Crash / `SIGKILL` recovery:** On the next `frameline-daemon` startup, dirty `PENDING`/`APPLIED` journal rows from a dead session are recovered and reverted automatically.

---

## 3. 4-Tier Fail-Closed Anti-Cheat Policy

Frameline defaults to **passive safety** and degrades downward when uncertainty exists:

| Tier | Name | Allowed Mechanisms | Anti-Cheat / Unknown Titles | Verified Offline SP |
| :--- | :--- | :--- | :--- | :--- |
| **Tier 0** | Read-Only & Advisory | Passive telemetry, compatibility DB lookup, ReBAR / single-channel / shader-cache / HAGS / conflict audit | **Allowed** (default) | **Allowed** |
| **Tier 1** | OS, Scheduler & Power | Session-scoped power plan / `platform_profile` / governor (yields to SteamOS/X3D), EcoQoS on user-allowlisted background apps, minimum-mask `PROCESS_SET_INFORMATION` / CPU Sets (skips `ERROR_ACCESS_DENIED`), GPU preference, `gamescope` args, macOS display-mode restore, opt-in bounded VBIOS TDP clamp | **Allowed (OS subset)** — skips protected handles | **Allowed** |
| **Tier 2** | External Overlay & Read-Only APIs | External click-through OS window (no `WDA_EXCLUDEFROMCAPTURE`), `gamescope --mangoapp`, `MTL_HUD_ENABLED=1`, read-only vendor APIs | **Conditional** (external/native HUD only) | **Allowed** |
| **Tier 3** | Opt-In Game-Layer Features | Per-launch explicit Vulkan layer (user-installed MangoHud), backed-up `.ini` presets, SP-only launch presets | **HARD-BLOCKED** | **Allowed** (explicit consent + SHA-256 backup) |

**Passive detection only:** Frameline uses only static signals — bundled MIT `AreWeAntiCheatYet` `games.json`, read-only `stat()` for shipped folders (`EasyAntiCheat/`, `BattlEye/`, `PunkBuster/`), read-only uninstall metadata, and your manual classification. It **never** opens handles to anti-cheat services (`vgk.sys`, `vgc.exe`, `BEService`, `EasyAntiCheat*`, `EAAntiCheat*`), **never** enumerates kernel drivers, **never** installs global implicit Vulkan layers, and **never** uses `WDA_EXCLUDEFROMCAPTURE`.

**Fail-closed rule:** If a game matches a known anti-cheat **or** has status `Unknown`, Frameline clamps the effective tier to **Tier 1** (plus optional Tier 2 external/native HUD) and **hard-blocks Tier 3** even if you toggle `offline_single_player`.

> **Honest Anti-Cheat Disclosure:** No third-party tool can mathematically guarantee **0% ban risk** across closed, evolving vendor anti-cheat heuristics. Use Tier 0/1/2 external controls for online games, and read your game's terms of service before changing launch arguments or overlays.

---

## 4. Per-Game TOML v1 Profiles

Profiles are machine-local (because they may pin `driver_version`, `device_id`, and `exe_path_suffixes`) and stored under:

- **Windows:** `%LOCALAPPDATA%\Frameline\profiles\`
- **Linux / SteamOS:** `$XDG_CONFIG_HOME/frameline/profiles/`
- **macOS:** `~/Library/Application Support/Frameline/profiles/`

Edits use comment-preserving `toml_edit` with atomic temp-file + `fsync` + rename.

### Key Matching & Safety Rules
- **Steam App ID & executable matching:** `[match]` accepts `steam_app_id` plus fallback `exe_names` and `exe_path_suffixes` for non-Steam launches.
- **Runtime-scoped `[launch_env]`:** Variables are grouped under `proton_only`, `linux_native`, `macos`, and `windows` so Proton/DXVK variables (e.g., `DXVK_MAX_FRAME_LATENCY`, `PROTON_USE_NTSYNC`) are **never** applied to native Linux titles.
- **Steam-closed guard on `localconfig.vdf`:** Frameline refuses to edit Steam's `localconfig.vdf` while Steam is running and verifies writes on read-back.
- **Driver-update pin:** `driver_profile_pin` prompts re-verification after major GPU driver updates or GPU swaps.

### Copy-Paste TOML v1 Example

```toml
schema_version = 1
id = "steam:1091500"
display_name = "Cyberpunk 2077"

[match]
steam_app_id = 1091500
# Fallback matchers when launched outside Steam (case-insensitive on Windows):
exe_names = ["Cyberpunk2077.exe"]
exe_path_suffixes = ["bin/x64/Cyberpunk2077.exe"]

[safety]
# "auto" | "protected" | "online_unknown" | "offline_single_player"
classification = "offline_single_player"
# Hard ceiling; passive anti-cheat match still clamps to Tier 1!
max_tier = "tier2_external_overlay"
allow_tier3_ini_edits = false
driver_profile_pin = { vendor = "nvidia", device_id = "0x25a2", driver_version = "581.08" }

[display]
mode = "unchanged"                 # "unchanged" | "gamescope_fsr" | "gamescope_nis" | "gamescope_integer" | "macos_mode"
render_resolution = "1920x1080"
output_resolution = "2560x1440"
sharpness_pct = 65                 # Canonical 0..100 (mapped internally to gamescope 20..0)
prefer_vrr = true
prefer_hdr = false

[frame_cap]
# Priority: "reflex_or_antilag2" | "in_game" | "driver" | "dxvk" | "gamescope_fifo" | "rtss_external" | "off"
strategy = "reflex_or_antilag2"
target_fps = 138                   # Reflex auto-cap @ 144 Hz (Refresh - 3 rule = 141 @ 144 Hz)
warn_on_stacked_limiters = true

[upscaling_and_fg]
recommended_upscaler = "dlss_sr_quality"   # "native" | "dlss_*" | "fsr_*" | "xess_*" | "metalfx_*"
recommended_model_hint = "model_k_for_rtx20_30"
recommended_fg = "none"                    # "none" | "native_fg" | "smooth_motion" | "afmf_2_1" | "user_lsfg"
low_latency_stack = "reflex"               # "none" | "reflex" | "antilag2" | "xell"
rt_preset_advice = "medium_with_rr_if_supported"

[power_and_scheduler]
gpu_preference = "discrete"        # "system" | "discrete" | "igpu" (Win UserGpuPreferences / Linux PRIME)
windows_power_plan = "keep"        # "keep" | "balanced" | "high_performance" (blocked on battery & dual-CCD X3D)
linux_platform_profile = "auto"    # "auto" | "balanced" | "performance" (yields to SteamOS QAM)
linux_io_priority = "unchanged"    # "unchanged" | "best_effort:0..7" (never clamps -2 -> 0)
linux_disable_split_lock = false   # bool -> writes "0" cleanly when true
throttle_background_apps = ["discord.exe", "chrome.exe"] # strictly user-allowlisted non-system apps
gpu_power_limit_mw = 0             # 0 = untouched; non-zero requires elevated broker & VBIOS [min, max] check

[overlay]
mode = "off"                       # "off" | "tier2_external" | "gamescope_mangoapp" | "metal_hud" | "tier3_explicit_mangohud"
refresh_hz = 1
chart_max_hz = 10

[launch_env]
# Scoped strictly by runtime metadata:
proton_only = { DXVK_MAX_FRAME_LATENCY = "1", PROTON_USE_NTSYNC = "1" }
linux_native = {}
macos = { MTL_HUD_ENABLED = "0" }
windows = {}
```

Validate a profile locally (no daemon needed):

```bash
frameline profile validate ./my-game.toml
```

---

## 5. CLI Command Reference (`frameline`)

Matches [`app/crates/frameline-cli/src/args.rs`](app/crates/frameline-cli/src/args.rs) verbatim.

### Global Option
- `--socket <PATH>` — Override the default local IPC socket or Windows named pipe path.

### Commands

| Command | Flags & Arguments | Notes |
| :--- | :--- | :--- |
| `frameline status` | `[--json]` | Show active session, effective capability tier, and Linux 4-axis distro fingerprint. |
| `frameline start <TARGET>` | `[--dry-run] [--apply-and-exit] [--json]` | Start session (or preview plan) for a profile ID, `steam:<APPID>`, or executable path/name. `--apply-and-exit` rejects session-scoped Tier 1 OS changes because no session owner stays alive to revert them. |
| `frameline stop` | `[--json]` | Stop the active session and revert session-scoped settings. |
| `frameline revert --all` | `--all` *(required)* `[--json]` | Revert all active journaled entries (drift-safe rollback). |
| `frameline diff` | `[--json]` | Show currently applied changes and any skipped/drifted entries. |
| `frameline profile list` | `[--json]` | List known profiles returned by `frameline-daemon`. |
| `frameline profile show <ID>` | `[--json]` | Display one profile by ID (e.g., `steam:12345`). |
| `frameline profile validate <PATH>` | `[--json]` | Validate a TOML v1 profile file **locally** without running the daemon. |
| `frameline profile edit <ID>` | `[--json]` | Show export/edit guidance for a profile (read-only; never spawns an arbitrary shell). |
| `frameline profile export <ID>` | `[--out <PATH>] [--json]` | Export a profile from `frameline-daemon` to stdout or a file. |
| `frameline bench run <PROFILE>` | `[--runs 5] [--warmup 1] [--duration 30] [--json]` | Run interleaved A/B pairs via `frameline-daemon` (minimum 3 runs recommended; `5+` for tighter 95% CI). |
| `frameline bench self-test` | `[--json]` | Run **offline** core math, stats, PCIe, and IPC framing self-tests (no daemon needed). |
| `frameline audit` | `[--json]` | Run a read-only conflict and misconfiguration audit. |
| `frameline dual-gpu` | `--gen <3\|4\|5> --width <1\|2\|4\|8\|16> --res <WxH> --bpp <B> --base-fps <F> [--warn-ratio <R>] [--offline] [--json]` | Calculate dual-GPU frame-generation PCIe serialization feasibility. Core accepts PCIe gen `1..=6`; default `--warn-ratio` is `0.4` (configurable heuristic Estimate); `--offline` runs locally without `frameline-daemon`. |
| `frameline healthcheck` | `[--json]` | Run a daemon IPC healthcheck. |
| `frameline daemon` | `[--foreground]` | Launch the sibling `frameline-daemon` binary (zero `PATH` shell lookup). |

### Quick Examples

```bash
# Offline math/stats/PCIe/IPC self-test (no daemon required)
frameline bench self-test

# Offline dual-GPU PCIe bandwidth check (4K FP16 HDR @ 60 base FPS on PCIe 3.0 x4)
frameline dual-gpu --gen 3 --width 4 --res 3840x2160 --bpp 8 --base-fps 60 --offline

# Dry-run plan preview before mutating anything
frameline start steam:1091500 --dry-run

# Inspect active session changes and revert everything safely
frameline diff
frameline revert --all
```

---

## 6. Honest Graphics, Upscaling, Frame Generation & Dual-GPU Trade-Offs

- **No "Free FPS":** By Nyquist-Shannon sampling and causality, no tool can simultaneously deliver lossless image quality, zero extra latency, zero GPU/VRAM cost, and universal FPS gains. Generated frames incur a causal wait floor of at least one base frame period: $\Delta L_{\text{wait}} \ge T_{\text{base}}$.
- **Mandatory 3-Column Frame-Gen Reporting:** Whenever frame generation is active (DLSS FG/MFG, FSR FG, XeSS FG, Smooth Motion, AFMF 2.1, MetalFX FI, or LSFG), Frameline separates:
  1. **Base / Rendered FPS** (real application frames)
  2. **Displayed FPS** (visual smoothness on screen)
  3. **End-to-End Input Latency (ms)** — labeled *software PCL/PresentMon* vs *hardware LDAT/Reflex Analyzer*
  When driver-level FG (Smooth Motion / AFMF 2.1) runs, generated frames unseen by PresentMon are labeled honestly as *Base/Native Present FPS*.
- **Default Overlay is OFF:** Even lightweight GPU-rendered overlays can add contention on a saturated GPU (~0.5 ms observed in CapFrameX's RTX 5090 test). Keep the overlay **OFF** during normal play and A/B benchmarks.
- **Practical Vendor Caveats:**
  - *NVIDIA:* RTX 20/30 lack native FP8 — prefer **DLSS 4 Model K** to avoid the non-FP8 cost of DLSS 4.5. Avoid combining **Reflex 2 + DLSS FG** (launch incompatibility) or **Smooth Motion + native FG** (double-FG conflict). Check NVIDIA App **Game Filters** (idle FPS hit).
  - *AMD:* RX 9000 supports native FP8 FSR 4/4.1; older RDNA/Z1/Z2 should compare FSR 4.1 (INT8) vs FSR 3.1 per game. Avoid stacking **AFMF 2.1** on top of native FG.
  - *Intel:* Prefer XeSS XMX + XeLL on Arc/Core Ultra; enable **ReBAR** (critical for Intel Arc).
- **External-Only Frame Generation Tools (Zero Bundling):** Frameline **never** bundles, forks, or auto-downloads third-party FG tools. It provides read-only detection, PCIe checks, and single-player guidance only for user-installed copies of:
  - **Lossless Scaling** (Windows, Steam App ID `993090`, proprietary)
  - **`lsfg-vk`** (Linux, `v2.1.0`, CC BY-NC-ND 4.0)
  - **`OpenFG`** (Linux, MIT)
  - **`FrameFlux`** (Linux, LGPL-2.1)
  Never use external FG layers on protected online/multiplayer titles.
- **Dual-GPU PCIe Bandwidth Check:** Offloading frame generation to a second GPU transfers every rendered frame over PCIe. Example: **4K FP16 HDR** (`3840×2160`, `8 B/px`) over **PCIe 3.0 x4** takes **`19.15 ms`** per frame — overflowing a `16.67 ms` 60 FPS budget. The default `--warn-ratio 0.4` is a configurable heuristic **Estimate** flagging earlier link saturation.

---

## 7. Platform Limits

### Immutable Linux / SteamOS / Bazzite / ChimeraOS
- Runs in **Coexist / Advisory** posture by default.
- Installs strictly under `~/.local/bin/` — **never** runs `steamos-readonly disable` and **never** edits `/usr`, Polkit, or PAM.
- Yields TDP, GPU clocks, and `gamescope` ownership to **SteamOS QAM** (and `hhd` on non-Deck Bazzite handhelds). Tracks and flags DPM `auto` drift instead of fighting the host.

### macOS 14–27 (Apple Silicon)
- Honest **read-only launch companion & advisory tool — zero fake boosters**.
- **Not supported (hard OS boundaries):** no `.dylib` injection (`SIP` / Hardened Runtime / Library Validation ON), no P-core pinning, no clock/voltage/TDP controls (`pmgr` locked), no `iogpu.wired_limit_mb` edits, and no `sudo` daemons.
- **Supported:** native Game Mode & Low Power Mode awareness, `thermalState` / VM pressure / `phys_footprint` checks, `MTL_HUD_ENABLED=1` toggle (reverts to `0`), `CGDisplaySetDisplayMode` WAL restore, and MetalFX / CrossOver 26 / DXMT / D3DMetal environment hints.
- Intel Macs were dropped in macOS 27 and are out of scope.

---

## 8. Privacy & Zero-Telemetry Guarantees

- **Zero network by default:** No analytics, no crash uploads, no HWID fingerprinting, no background update pings.
- **Local-only authenticated IPC:**
  - Windows: owner-DACL Named Pipe `\\.\pipe\frameline-v1-<user-sid>` (`PIPE_REJECT_REMOTE_CLIENTS`)
  - Linux / SteamOS: `$XDG_RUNTIME_DIR/frameline/v1.sock` (`0600`, `SO_PEERCRED` UID check)
  - macOS: `~/Library/Application Support/Frameline/v1.sock` (`0600`, `LOCAL_PEERCRED` UID check)
- **Zero-write idle:** When no session mutation, profile save, or opt-in benchmark log is active, `frameline-daemon` writes `0 B/s` to disk.

---

## 9. Clean Uninstall

1. **Revert all active changes first:**
   ```bash
   frameline revert --all
   frameline diff
   ```
   Confirm no Frameline-owned entries remain active.
2. **Stop `frameline-daemon`** (close terminal if running `--foreground`, or stop the process normally).
3. **Remove the binaries** (`frameline`, `frameline-daemon`, `frameline-ui`, e.g., from `~/.local/bin/` or your chosen folder).
4. **Optionally remove local profiles & journal state:**
   - Windows: `%LOCALAPPDATA%\Frameline\`
   - Linux / SteamOS: `$XDG_CONFIG_HOME/frameline/` and `$XDG_STATE_HOME/frameline/`
   - macOS: `~/Library/Application Support/Frameline/`

Because Frameline installs no kernel drivers, no global implicit Vulkan layers, no injected DLLs, and no default auto-start services, removing the binaries and optional data folders leaves zero residual hooks.

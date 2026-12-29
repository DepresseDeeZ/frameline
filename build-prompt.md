# Frameline — Final Build Prompt, Negative Prompt & Swarm Plan

- **Project:** Frameline *(formerly GPB — Cross-Platform Game Performance & Frame-Pacing Optimizer)*
- **Document Date:** `2026-12-29`
- **Based On:** [`feasibility.md`](feasibility.md), [`design.md`](design.md), and [`plan.md`](plan.md)

Paste **Section 1 (Final Build Prompt)** and **Section 2 (Final Negative Prompt)** together into your coding AI session (or distribute via **Section 3 (Suggested Coding-AI Swarm Plan)**). Every phase ends with mandatory pass-or-fail tests; do **not** advance until the current phase gate passes.

---

## 1. Final Build Prompt (Copy-Paste Ready)

````markdown
You are building **Frameline**, a tiny, native Rust (`edition = "2024"`, `Apache-2.0`), non-invasive, fail-closed cross-platform game performance orchestrator, bottleneck diagnostician, and WAL-backed reversible launcher for Windows 10/11 (incl. handhelds), Linux desktops (Arch/CachyOS, Fedora/Nobara, Ubuntu), immutable Linux/SteamOS (SteamOS 3.7/3.8, Bazzite, ChimeraOS), and macOS 14–27 (Apple Silicon).

### Epistemic & Safety Grounding
- Never invent benchmarks, FPS claims, hardware limits, or URLs. Tag any unmeasured target as an Estimate.
- Disclose honestly in UI and docs: (1) lossless quality + zero interpolation lag + zero GPU/VRAM cost is physically impossible (Nyquist-Shannon + causal floor ΔL_wait >= T_base), and (2) no third-party tool can mathematically guarantee 0% anti-cheat ban risk. Frameline minimizes risk to the user-mode floor.
- License all Frameline source files `SPDX-License-Identifier: Apache-2.0`. Enforce `cargo-deny` + `cargo-about` in CI.

### Exact Workspace Layout & Acyclic DAG
Build under `app/` with **strict disjoint crate ownership**:

```text
app/
├── Cargo.toml                  # workspace root (edition = "2024", license = "Apache-2.0")
├── deny.toml                   # cargo-deny license/advisory/ban/source gate
├── third-party-notices.hbs     # cargo-about notice generator template
└── crates/
    ├── frameline-core/         # Pure domain types, port traits, planner, bottleneck, conflict, PCIe math, R-8 stats, IPC v1 structs (ZERO OS/IO deps)
    ├── frameline-profiles/     # TOML v1 schema, validator, toml_edit atomic writer, Steam VDF/ACF reader & Proton compatdata detector (deps: core)
    ├── frameline-revert/       # SQLite-WAL tx_journal, SHA-256 backups, drift-safe rollback, crash replay (deps: core)
    ├── frameline-metrics/      # Pre-allocated ring buffers, MetricsBackend trait, PresentMonEtw / LinuxProcSysfs / MacosReadOnly / ReplayFixture, bench & FFT spike detector (deps: core)
    ├── frameline-platform/     # WindowsAdapter / LinuxAdapter / MacosAdapter / FakePlatformAdapter, passive static AC detector, single typed elevated broker client (deps: core)
    ├── frameline-daemon/       # Event-driven zero-write-idle loop, authenticated IPC v1 server, session FSM, watchdog, Apply & Exit handoff (deps: core, profiles, revert, metrics, platform)
    ├── frameline-cli/          # clap CLI leaf client (deps: core ONLY)
    └── frameline-ui/           # On-demand native Rust GUI leaf client (iced/wgpu or egui; NO WebView/Chromium/Electron) (deps: core ONLY)
```

Strict seam rule: `frameline-cli` and `frameline-ui` depend **ONLY** on `frameline-core` and communicate with `frameline-daemon` over local authenticated IPC (no duplicate OS logic, zero privilege leakage).

### Core Contracts (Freeze in M1 Before Parallel Work)
1. `CapabilityTier`: `Tier0ReadOnly = 0`, `Tier1OsSchedulerPower = 1`, `Tier2ExternalOverlay = 2`, `Tier3OptInGameLayer = 3`.
2. `SettingTarget` (typed enum preventing `GameMode` bugs at compile time):
   - `PowerSchemeGuid(String)`, `LinuxPlatformProfile(String)`, `LinuxCpuGovernor(String)`,
   - `LinuxSplitLockMitigate(bool)` (`true` writes `"0"`, never echoes initial value),
   - `LinuxIoPriority(Option<IoPrioLevel>)` (`None` leaves untouched — never clamps `-2` to `0`),
   - `ProcessPriority { pid: u32, start_time_ns: u64, class: PriorityClass }`,
   - `ProcessCpuSets { pid: u32, start_time_ns: u64, set_ids: Vec<u32> }`,
   - `BackgroundEcoQos { pid: u32, start_time_ns: u64, enabled: bool }`,
   - `GpuPowerLimitMw { pci_bdf: String, driver_hash: String, limit_mw: u32 }`,
   - `WindowsGpuPreference { exe_path: PathBuf, pref: GpuPref }`,
   - `MacDisplayMode { display_id: u32, mode_token: String }`,
   - `ManagedFileReplace { path: PathBuf, original_sha256: [u8; 32], new_bytes_ref: PathBuf }`.
3. Pure functions in `frameline-core`:
   - `plan_session(input: &PlanInput) -> OptimizationPlan` (invariant: every action `tier <= plan.effective_tier`).
   - `classify_bottleneck(window: &MetricWindow, ctx: &CaptureContext) -> BottleneckReport` (deterministic, zero LLM; ALWAYS checks active FPS cap/VSync first; flags Windows HAGS `msGPUActive` skew caveat; covers `fps-capped`, `power-limited`/`thermal-throttling`, `gpu-bound`, `cpu-bound` single-thread, `vram-overcommit`, `ram-exhaustion`, `shader-stutter` suspected, `fg-active-label`).
   - `audit_conflicts(snapshot: &ConflictSnapshot) -> Vec<ConflictFinding>` (NVIDIA Game Filters on, `UGCTracker.json` CRC thrash, double-stacked FG, Reflex 2 + DLSS FG incompatibility, stacked frame limiters, competing SMBus pollers, host-daemon overlap, ReBAR off, single-channel RAM, disabled pagefile, shader-cache cap <16 GB, HAGS off when DLSS FG wanted, macOS Low Power Mode on AC, hybrid laptop iGPU misroute).
   - `evaluate_dual_gpu_link(req: &DualGpuLinkRequest) -> DualGpuFeasibility` (decimal GB/s = 10^9 B/s, ~88% DMA payload; hard overflow when serialization ms >= frame budget; configurable `warn_ratio = 0.4` heuristic Estimate warning).
4. External port traits:
   - `ProcessExitWaiter: Send { fn wait(&mut self, timeout: Duration) -> Result<Option<i32>, PlatformError>; }`
   - `PlatformAdapter: Send + Sync` (`probe_capabilities`, `probe_host_daemons`, `read_setting`, `apply_setting`, `watch_process_exit`, `detect_dgpu_runtime_pm`). `ERROR_ACCESS_DENIED`/`EPERM` maps to `ApplyOutcome::SkippedProtected` (never retry in a loop).
   - `MetricsBackend: Send` (`start_capture`, `drain_batch`, `poll_system_snapshot`, `stop_capture` returning `CaptureHealth` incl. lost-event counts).
5. `RevertEngine` in `frameline-revert`:
   - SQLite database at per-user state dir (`%LOCALAPPDATA%\Frameline\journal.db`, `$XDG_STATE_HOME/frameline/journal.db`, `~/Library/Application Support/Frameline/journal.db`) with `PRAGMA journal_mode = WAL; PRAGMA synchronous = FULL;`.
   - `tx_journal(tx_id TEXT PK, session_id TEXT, seq INT, created_at_ns INT, state CHECK IN ('PENDING','APPLIED','REVERT_PENDING','REVERTED','FAILED_SKIPPED','DRIFT_SKIPPED'), setting_key TEXT, owner_pid INT, owner_start_ns INT, driver_hash TEXT, original_json TEXT, target_json TEXT, backup_sha256 TEXT, error_detail TEXT)`.
   - Ordering invariant: `PENDING` commits + fsyncs BEFORE `PlatformAdapter::apply_setting`.
   - Drift-safe rollback: compare current value to `target_json`; restore `original_json` only if unchanged, else mark `DRIFT_SKIPPED` and surface in UI/CLI diff.
   - Replay in reverse `seq`; check `(owner_pid, owner_start_ns)` / `pidfd`; invalidate GPU profiles when `(pci_bdf, device_id, subsystem_id, driver_hash)` shifts.
   - Exposes `open`, `apply_transaction`, `revert_session`, `revert_all`, `pending_dirty_entries`, `diff_active_changes`.

### Product Feature Requirements
1. **Big Power Button (`frameline-ui`):** Single dominant `Boost / Launch` ↔ `Stop / Revert` toggle displaying active effective-tier anti-cheat badge, active diff count, and persistent prominent **`Revert All Changes`** button + full diff drawer.
2. **Tiny Resident Daemon (`frameline-daemon`):** Event-driven OS waits only (`WaitForMultipleObjects` / `SetWinEventHook(EVENT_SYSTEM_FOREGROUND)` / `epoll` / `pidfd` / `kqueue` `EVFILT_PROC` / `DISPATCH_SOURCE_TYPE_MEMORYPRESSURE`); **0 B/s idle disk writes**; single-flight poller (`THREAD_MODE_BACKGROUND_BEGIN` + lowest priority, ≥1000 ms only while active UI/overlay/log requests it, paused when hidden); `D3cold` guard before NVML; `GPU power %` NVAPI polling OFF by default; `amdgpu` `power1_cap` legacy hang guard; async-signal-safe self-pipe shutdown handler; ephemeral bounded crash watchdog; `subscribe_metrics` TTL/cancel so daemon goes dormant immediately when UI closes.
3. **Optional "Apply & Exit" Launcher Mode:** Achieves `0 B` daemon RAM during gameplay strictly for (a) launch-scoped env/args/`gamescope` wrapper via Unix `exec()` handoff, or (b) explicitly opted-in persistent settings that remain WAL-journaled and revertible via `Revert All` / replay. Block session-scoped Tier 1 OS changes (power plan, governor, `platform_profile`, TDP clamp, EcoQoS, CPU Sets, display-mode switch) in this mode.
4. **Separate On-Demand Native UI (`frameline-ui`):** Native Rust GUI releasing 100% of RAM/VRAM on close; zero hidden tray WebView (optional OS-native tray icon opt-in only); full customization drawers matching TOML v1 schema; honest trade-off chips (`+FPS / -detail`, `+smoothness / +latency / +VRAM`); lazy LRU byte-capped Steam cover-art cache.
5. **Authenticated Local IPC v1:** Windows Named Pipe `\\.\pipe\frameline-v1-<user-sid>` (owner DACL + `PIPE_REJECT_REMOTE_CLIENTS`); Linux `$XDG_RUNTIME_DIR/frameline/v1.sock` (`0600` + `SO_PEERCRED`); macOS `~/Library/Application Support/Frameline/v1.sock` (`0600` + `LOCAL_PEERCRED`). Frame `[u32_le payload_len][UTF-8 JSON]`, `MAX_FRAME_BYTES = 1 MiB`, `"v": 1`. Commands: `get_status`, `list_profiles`, `save_profile`, `preview_plan`, `start_session`, `stop_session`, `revert_all`, `get_diff`, `subscribe_metrics`, `run_benchmark`, `audit_conflicts`, `calc_dual_gpu`, `healthcheck`, `shutdown`.
6. **Live Overlay (Default `OFF`):**
   - Windows Tier 2: external click-through BGRA8 DirectComposition (`WS_EX_TOPMOST | WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE`), `Present1` partial dirty rects (text ≤1 Hz, chart ≤10 Hz), MPO probe (`D3DKMTGetMultiPlaneOverlayCaps`), hide via **empty frame** when `Hardware…` MPO active. Never `WDA_EXCLUDEFROMCAPTURE`.
   - Linux/SteamOS Tier 2: `gamescope --mangoapp` or Wayland `layer-shell`.
   - macOS Tier 2: per-launch `MTL_HUD_ENABLED=1` (optional `MTL_HUD_LOG_ENABLED=1` / `MTL_HUD_INSIGHTS_ENABLED=1`, revert to `0`).
   - Linux SP-only Tier 3 (hard-blocked on AC/unknown): explicit per-launch `VK_LOADER_LAYERS_ENABLE` referencing user-installed MangoHud (`Hud::Output` explicit ordering below FG).
7. **Safe 4-Tier Optimizer & Passive Anti-Cheat Gate:** Bundled MIT `AreWeAntiCheatYet` `games.json` (manual opt-in refresh only, SHA-256 verified) + read-only folder `stat()` (`EasyAntiCheat/`, `BattlEye/`, `PunkBuster/`) + read-only uninstall metadata + user toggle. If AC matched OR `Unknown` (not explicitly marked Offline SP), cap `effective_tier = min(requested, Tier 1)` (Tier 2 external/compositor HUD allowed conditionally); **hard-block** Tier 3 even if user manually toggled Offline SP on a known AC match.
8. **Single Minimal Elevated Broker:** Daemon runs unprivileged. Elevated Tier 1/3 actions (e.g., `nvmlDeviceSetPowerManagementLimit`, Linux `power1_cap`/`cpufreq`/`split_lock_mitigate`, ETW without `Performance Log Users`) dispatch one typed allowlisted transaction to a minimal broker (single UAC prompt / single Polkit action, peer-cred checked, zero shell/`PATH` `execvp`).
9. **Per-Game TOML v1 Profiles (`frameline-profiles`):** Support `schema_version = 1`, `id` (`steam:<APPID>` or custom), `[match]` (`steam_app_id`, `exe_names`, `exe_path_suffixes`), `[safety]`, `[display]` (canonical `sharpness_pct 0..100` mapped internally to `gamescope 20..0`), `[frame_cap]` (`reflex_or_antilag2` | `in_game` | `driver` | `dxvk` | `gamescope_fifo` | `rtss_external` | `off`), `[upscaling_and_fg]`, `[power_and_scheduler]`, `[overlay]`, and runtime-scoped `[launch_env]` (`proton_only`, `linux_native`, `macos`, `windows` — never apply `DXVK_*`/`VKD3D_*` to native games). Refuse `localconfig.vdf` edits while Steam is running; read-back verify after atomic write.
10. **Upscaling, FG & Dual-GPU Launcher Adapters:** Advisor & external launch helper only (zero bundling): NVIDIA RTX 40/50 → DLSS 4.5 SR (FP8) vs RTX 20/30 → Model K warning; AMD RX 9000 → FSR 4/4.1 vs RX 6000/7000/Z1/Z2 comparison; Intel Arc/Core Ultra → XeSS XMX + XeLL (DP4a fallback); macOS → MetalFX + CrossOver 26/DXMT/D3DMetal env hints. Read-only detect Smooth Motion / AFMF 2.1 and label PresentMon FPS as *"Base/Native Present FPS"*. Read-only detect user-owned Lossless Scaling (`App ID 993090`, v3.3.0 / LSFG 4) and user-installed `lsfg-vk` (`v2.1.0`, CC BY-NC-ND 4.0) / `OpenFG` (MIT) / `FrameFlux` (LGPL-2.1) with zero bundling/auto-download. Built-in `dual-gpu` PCIe bandwidth calculator.
11. **Exact Statistics & Benchmark Mode (`frameline-metrics`):** Fixed ring buffers (zero `erase(begin())`, zero hot-path alloc); harmonic avg FPS (`n*1000/sum(F)`); **R-8** quantiles; `P1`/`P0.1`, `1%/0.1% Low Avg`, `1%/0.1% Low Integral`; adaptive stutter % (`k=2.5`, window `round(sqrt(mean(F))*10)`, spikes `>3×` clamped in MA sum) + fixed `>16.67 / >33.3 / >50 ms`; inter-frame variance buckets (`<2, 2–4, 4–8, 8–12, ≥12 ms`); implement ALL declared outlier filters (`DeciPercentile`, `IQR`, `ThreeSigma`), showing raw alongside filtered. Benchmark: pre-flight gate (AC power, DRS off, cap/V-Sync, shader cache, stacked caps), 1 discarded warm-up, `N >= 3` min / `N >= 5` recommended interleaved pairs, ≥30–60 s capture, overlay OFF, paired 95% Student-t CI gating (`Tie` `<±2%` or CI crosses 0; `Minor` `+2..+5%`; `Verified` `≥+5%`; `Mixed/Trade-off` on `>5%` 1% low drop or `>2 ms` latency gain), mandatory 3-column FG split (**Base/Rendered FPS**, **Displayed FPS**, **End-to-End Input Latency ms** labeled software vs hardware), and `bench self-test` with FFT periodic-spike check.
12. **CLI (`frameline-cli`):** `status` (incl. 4-axis Linux distro fingerprint), `start <profile|steam:APPID|exe> [--dry-run] [--apply-and-exit]`, `stop`, `revert --all`, `diff`, `profile {list,show,validate,edit,export}`, `bench run <profile> --runs <N> --warmup 1 --duration <s>`, `bench self-test`, `audit`, `dual-gpu --gen <G> --width <W> --res <WxH> --bpp <B> --base-fps <F>`, `healthcheck`, `daemon [--foreground]`.
13. **Honest Platform Scope:**
    - *Windows:* Full Tier 0–2 (+ SP Tier 3), Xbox FSE & handheld UMA awareness, dynamic `NVML`/`ADLX v2.0`/`IGCL` (verify verbatim `LICENSE`/EULA before vendoring any header).
    - *Linux mutable:* Full Tier 0–2 (+ SP Tier 3), `platform_profile` applied *before* governor, `gamemoded`/PPD/`tuned`/`scx_loader` coexistence, `gamescope` preflight (`kernel >= 6.8`, Intel `0x8086` quirk), `/dev/ntsync`, optional `lactd` IPC.
    - *Immutable SteamOS/Bazzite/ChimeraOS:* `~/.local/` only, Coexist/Advisory in Gaming Mode, zero `/usr`/Polkit/PAM edits, DPM `auto` drift detection.
    - *macOS 14–27 Apple Silicon:* Non-sandboxed, Hardened Runtime + Library Validation ON, Developer ID + notarized + stapled; honest read-only + `MTL_HUD_ENABLED=1` + `CGDisplaySetDisplayMode` + env presets. Zero fake boosters.

### Phase-by-Phase Build Order & Mandatory Pass-or-Fail Tests
Execute **one milestone at a time**. Stop and fix failures before advancing.

- **Phase M0 — Scaffolding, License & CI Gates**
  - *Automated PASS:* `cargo check --workspace --all-targets` exits 0; `cargo deny check` exits 0 (zero GPL/AGPL/CC BY-NC-ND dependencies); `cargo-about` emits valid notices; dependency-tree check (`cargo metadata`) confirms `frameline-cli` and `frameline-ui` depend **only** on `frameline-core`; every `.rs` file has `SPDX-License-Identifier: Apache-2.0`.
  - *Manual PASS:* Document GUI toolkit spike choice (`iced`/`wgpu` vs `egui`) confirming 0 B residual process RAM after close and clean Wayland/Win32/macOS window launch.
- **Phase M1 — `frameline-core`, `frameline-profiles`, `frameline-revert`**
  - *Automated PASS:* `cargo test -p frameline-core -p frameline-profiles -p frameline-revert` exits 0 covering: (a) fail-closed AC gate matrix (`Unknown` and known AC hard-block Tier 3 even w/ manual SP toggle); (b) `GameMode` regressions (`LinuxSplitLockMitigate(true)` writes `"0"`, `LinuxIoPriority(None)` untouched, exact baseline restore, recycled `(pid, start_time_ns)` skipped, `DRIFT_SKIPPED` on external modification); (c) `PENDING` fsync-before-apply ordering test + simulated `SIGKILL` dirty-journal replay restoring 100% of rows; (d) `toml_edit` comment/unknown-field round-trip + atomic write; (e) `localconfig.vdf` edit refused while Steam mock-running; (f) `DXVK_*` never emitted for native Linux games; (g) `evaluate_dual_gpu_link` returns `19.15 ms` overflow for 4K 8 B/px on PCIe 3.0 x4 @ 60 Hz; (h) `classify_bottleneck` reports `fps-capped` before `cpu-bound`.
  - *Manual PASS:* Inspect `tx_journal` SQLite file with `sqlite3` verifying WAL mode, `synchronous = FULL`, and human-readable JSON baselines; inspect sample TOML profile for readability and zero dead fields.
- **Phase M2 — `frameline-platform` + Elevated Broker**
  - *Automated PASS:* Trait contract tests pass on `FakePlatformAdapter` + OS-gated smoke tests on Windows, Linux, immutable-root mock, and macOS: `ERROR_ACCESS_DENIED`/`EPERM` → `SkippedProtected` once (no loop); suspended `D3cold` mock skips NVML; immutable `/` skips `/usr` writes; broker rejects arbitrary shell strings/unallowlisted keys/wrong peer UID; passive AC detector passes fixture tests (`EasyAntiCheat/`, `BattlEye/`, `games.json`) with zero `OpenProcess`/driver-enum syscalls.
  - *Manual PASS:* Verify `procmon`/`strace`/`dtruss` shows zero handles opened to anti-cheat services; verify verbatim `LICENSE` files recorded for any optional `NVIDIA/nvapi`, `ADLX v2.0`, or `IGCL` headers before enabling FFI features; verify macOS build has Hardened Runtime + Library Validation ON.
- **Phase M3 — `frameline-metrics` + Benchmark Engine**
  - *Automated PASS:* Counting-allocator test confirms `0` heap allocations inside `drain_batch` hot path; golden fixture replay matches hand-verified Harmonic Avg FPS, R-8 `P1`/`P0.1`, `1%/0.1% Low Avg`, `1%/0.1% Low Integral`, adaptive stutter %, fixed counts, variance buckets, and `DeciPercentile`/`IQR`/`ThreeSigma` (raw + filtered); paired Student-t test reproduces `±3.7%` (`N=3`) and `±1.9%` (`N=5`) for `σ_d = 1.5%`; FFT spike test detects an injected 1000 ms periodic stutter and passes clean fixture; FG fixture verifies 3-column separation (`Base`, `Displayed`, `Latency`).
  - *Manual PASS:* Capture 60 s live sample on Windows (PresentMon v2.6.1 CSV, verify `0` lost ETW events), Linux (headless `/proc`+sysfs+`gpu_metrics`), and macOS (`MTL_HUD_LOG_ENABLED=1` parse); confirm sleeping dGPU on hybrid laptop stays in `D3cold`.
- **Phase M4 — `frameline-daemon` + `frameline-cli`**
  - *Automated PASS:* IPC v1 tests verify wrong-UID/remote client rejection, `>1 MiB` frame rejection, and version mismatch error; idle disk-I/O test asserts **`0 B/s`** written over idle window; `SIGKILL` daemon mid-session + restart triggers dirty-journal recovery and restores 100% of non-drifted rows; `SIGTERM`/`SIGINT` triggers clean self-pipe revert with zero deadlocks; `--apply-and-exit` rejects Tier 1 OS changes and exits to `0 B` RAM on launch handoff; `frameline healthcheck` exits 0 with structured diagnostics.
  - *Manual PASS:* Run `frameline start --dry-run`, `start`, `diff`, `stop`, and `revert --all` on real desktop/handheld/macOS; verify `subscribe_metrics` stops polling immediately when client disconnects.
- **Phase M5 — `frameline-ui` + Tier 2 Overlays**
  - *Automated PASS:* Headless UI state-machine tests verify big power button transitions, AC badge clamping, Tier 3 disabled/hard-blocked on AC/unknown, `Revert All` dispatch, and bounded LRU cover cache eviction (`<=` configured byte cap across 500 mock covers); `frameline-ui` binary dependency scan confirms zero WebView/Chromium/Electron libs; Windows overlay window-flags unit test asserts `WDA_EXCLUDEFROMCAPTURE` is **never** set.
  - *Manual PASS:* Open UI, trigger Boost/Stop/Revert All, close UI, confirm `0 B` UI process RAM & `0 MiB` VRAM remain; test Windows Tier 2 overlay on borderless game with MPO active (hide triggers empty frame, no 1–2 s blackout); test Linux `gamescope --mangoapp` and macOS `MTL_HUD_ENABLED=1` (reverts to `0`).
- **Phase M6 — Upscaling, FG & Dual-GPU Adapters**
  - *Automated PASS:* Unit tests confirm RTX 20/30 triggers DLSS 4 Model K recommendation, Reflex 2 + DLSS FG triggers conflict warning, Smooth Motion/AFMF 2.1 + native FG triggers double-FG warning, `gamescope` `sharpness_pct` maps `0..100` → `20..0`, `dual-gpu` CLI outputs `19.15 ms` overflow on PCIe 3.0 x4 4K 8 B/px @ 60 Hz; artifact scan verifies **zero** bundled `lsfg-vk`, `lsfg-vk.dll`, `Lossless.dll`, `D3DMetal.framework`, `nvngx_dlss.dll`, or GPL binaries.
  - *Manual PASS:* Confirm advisory UI copy shows trade-off chips honestly, never claims "Free FPS" or "Lossless Boost," labels driver-FG FPS as *"Base/Native Present FPS,"* and gates `lsfg-vk`/`OpenFG`/`FrameFlux` as read-only external detections (zero auto-downloads).
- **Phase M7 — Real-Game QA, Code Signing, Packaging & Clean Uninstall**
  - *Automated PASS:* `frameline bench self-test` (30 min idle + 30 min active soak) passes targets: `<0.5%` avg / `<1.0%` peak CPU, `<30 MiB` target / `<50 MiB` hard-cap private RAM (leak slope `≈ 0 B/min`), `0 B/s` idle disk write, `0 MiB` VRAM / `0%` GPU overlay OFF, `<0.1 ms` 1% low delta, `0` FFT tick spikes, `0` lost ETW events; clean-uninstall test executes `frameline revert --all` and verifies `0` orphaned services/drivers/tasks/registry hooks/implicit Vulkan layers.
  - *Manual PASS:* Complete real-game `N=5` interleaved A/B matrix (1 discarded warm-up, 30–60 s runs, overlay OFF) on: (1) Desktop Win11, (2) Hybrid laptop (e.g., i5-12500H + RTX 3050 4 GB + Iris Xe: verify iGPU misroute alert, `D3cold`, 4 GB VRAM warning, Model K hint), (3) Steam Deck/SteamOS (`~/.local/` survives update) + mutable Linux desktop, (4) Apple Silicon macOS. Verify CS2 Trusted Mode launches normally. Verify signatures (`signtool verify` / RFC 3161, `codesign --verify --deep --strict` + `spctl --assess` notarized/stapled, GPG/Sigstore + SHA-256 manifest). Publish exact numbers (or Ties) without hype.
````

---

## 2. Final Negative Prompt (Copy-Paste Ready)

````markdown
### HARD PROHIBITIONS — VIOLATING ANY ITEM FAILS REVIEW IMMEDIATELY

**1. Safety, Kernel & Anti-Cheat Bans**
- DO NOT write, bundle, install, or load any custom kernel driver (`.sys`, `.ko`, kext) — NO `RTCore64.sys`, NO `WinRing0`, NO `PawnIO`.
- DO NOT inject DLLs, `.so`, or `.dylib` files (`CreateRemoteThread`, `NtCreateThreadEx`, `SetWindowsHookEx`, proxy DLLs like `dxgi.dll`/`d3d11.dll`/`version.dll`, `LD_PRELOAD` defaults, `DYLD_INSERT_LIBRARIES`).
- DO NOT detour or hook graphics APIs or game engine functions (learn from the Oct 2023 AMD Anti-Lag+ `23.10.1` CS2 VAC ban wave).
- DO NOT register any global implicit Vulkan layer (Windows Registry or Linux JSON paths). Explicit per-launch SP-only layers only.
- DO NOT read or write any game process's virtual memory (`PROCESS_VM_READ`, `ReadProcessMemory`, `WriteProcessMemory`, `PROCESS_ALL_ACCESS`, `ptrace`, `task_for_pid`).
- DO NOT probe, open handles to, enumerate, bypass, or evade anti-cheat drivers/services (`vgk.sys`, `vgc.exe`, `BEService`, `EasyAntiCheat*`, `EAAntiCheat*`), and DO NOT obfuscate Frameline's process name or window title.
- DO NOT set `SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE)` on any overlay window.
- DO NOT auto-kill unknown, system, launcher, or security processes.
- DO NOT use `REALTIME_PRIORITY_CLASS` or RAM cleaners (`EmptyWorkingSet`, standby list purgers).
- DO NOT automate BIOS/UEFI, ReBAR, UMA carving, GRUB, `amdgpu.ppfeaturemask`, `HAGS`, or `iogpu.wired_limit_mb` edits.
- DO NOT edit Steam `localconfig.vdf` while Steam is running.
- DO NOT apply auto-overclocking, undervolting, or manual fan curves at boot/startup.
- DO NOT enable Tier 3 on any game with detected anti-cheat OR `Unknown` status (even if the user toggles Offline SP on a known AC match).
- DO NOT retry `ERROR_ACCESS_DENIED` / `EPERM` in a loop or escalate via bypasses.

**2. Revertability & Known Competitor-Bug Bans**
- DO NOT mutate any OS setting or user file outside `RevertEngine`'s fsynced SQLite-WAL `tx_journal` (`PENDING` MUST fsync before `apply`).
- DO NOT hold rollback state only in RAM (prevents `GameMode` `a74b8106` `SIGKILL` loss).
- DO NOT echo initial `split_lock_mitigate` instead of `"0"`, clamp `IOPRIO_DONT_SET` (`-2`) to `0`, reset `nice`/`ioprio` blindly to `0`/`4`, key processes by bare PID without `start_time_ns`/`pidfd`, or write an unbounded `auto_expire` loop.
- DO NOT implement partial undo covering only one config file (prevents `Steamtimizer` `81a79ef9` bug).
- DO NOT overwrite externally drifted settings silently on revert (MUST mark `DRIFT_SKIPPED`).
- DO NOT allow session-scoped Tier 1 OS changes (power plan, governor, `platform_profile`, TDP, EcoQoS, CPU Sets, display mode) inside `Apply & Exit` mode.
- DO NOT apply `DXVK_*` / `VKD3D_*` env vars to native Linux games.

**3. License & Third-Party Redistribution Bans**
- DO NOT copy, fork, link, embed, or bundle `lsfg-vk` v2+ (`CC BY-NC-ND 4.0`) or `lsfg-vk.dll` / `Lossless.dll`.
- DO NOT link, embed, or copy code from `GPL-3.0`/`AGPL-3.0` projects (`Steamtimizer`, `Special K` core, `OptiScaler`, `dlssg-to-fsr3`, `CoreCtrl`, `GOverlay`, `Heroic`, `Lutris`) or `GPL-2.0-only` projects (`scx`, verify Decky) into `Apache-2.0` crates — external CLI/IPC only ("mere aggregation").
- DO NOT bundle proprietary binaries (`Lossless Scaling`, `RTSS`, `MSI Afterburner`, `Process Lasso`, `ParkControl`, `D3DMetal.framework`, `nvngx_dlss.dll`).
- DO NOT vendor `NVIDIA/nvapi`, `IGCL`, or other SDK headers without inspecting and recording the verbatim `LICENSE`/EULA first.
- DO NOT download unpinned `main` git branches or unverified binaries (any external reference such as `OpenFG` / `FrameFlux` requires user-installed opt-in or pinned release + SHA-256 verification).
- DO NOT copy `CapFrameX.OSD` private prebuilt binaries or leave stale license notices (run `cargo-deny` + `cargo-about`).

**4. Runtime Footprint, Privacy & Quality Bans**
- DO NOT build the daemon or UI with Electron, CEF, WebView2/WKWebView, Tauri WebView, `.NET`, WPF, JVM, Python, or Node.
- DO NOT bundle an always-running local HTTP/MCP/AI server or call LLMs in the runtime bottleneck/optimizer hot path.
- DO NOT leave `frameline-ui` running in the background or keep a hidden tray WebView alive after close.
- DO NOT use `100–250 ms` idle polling loops, `log_interval=0` sync `flush()` writes, or any idle SSD writes (`0 B/s` steady-state idle).
- DO NOT poll NVML when a dGPU is in `D3cold` (`runtime_status == suspended`), and DO NOT poll `GPU power %` via NVAPI by default.
- DO NOT add telemetry, analytics, usage beacons, crash uploads, HWID fingerprinting, account walls, or phone-home update checks.
- DO NOT add silent auto-start Run keys, scheduled tasks, launchd agents, or systemd units without explicit user opt-in.
- DO NOT weaken macOS Hardened Runtime (`disable-library-validation` or `allow-dyld-environment-variables`) or wrap the app in App Sandbox.
- DO NOT use `std::vector`-style `O(n)` shift removal on frametime buffers or silently skip declared outlier-removal enum variants.
- DO NOT default the live overlay to `ON`.
- DO NOT write "Free FPS," "Lossless Boost," "100% zero-ban guarantee," fabricated benchmarks, fake URLs, stubs, `todo!()`, `unimplemented!()`, or mocked production OS adapters.
````

---

## 3. Suggested Coding-AI Swarm Plan

Use `/swarm` **only** after M0/M1 interface contracts are frozen, giving parallel writers `workspace: "branch"` so zero agents stomp on shared working copies. Every author owns **strictly disjoint directories**; only the integrator (`coordinator` or Wave-0 owner) edits workspace-root files (`app/Cargo.toml`, `app/Cargo.lock`, `app/deny.toml`, `app/third-party-notices.hbs`).

### Execution Waves & Interface Contract Order

```mermaid
flowchart TD
    W0["Wave 0: integrator + core-author (app/* root + frameline-core) — FREEZE CONTRACTS"]
    W1A["Wave 1: profiles-author (frameline-profiles)"]
    W1B["Wave 1: revert-author (frameline-revert)"]
    W1C["Wave 1: metrics-author (frameline-metrics)"]
    W1D["Wave 1: platform-author (frameline-platform)"]
    V1["verifier (read-only audit after Wave 1)"]
    W2A["Wave 2: daemon-author (frameline-daemon)"]
    W2B["Wave 2: cli-author (frameline-cli)"]
    W2C["Wave 2: ui-author (frameline-ui)"]
    W3["Wave 3: tests-qa (integration, soak, real-game QA) + verifier sign-off"]

    W0 --> W1A & W1B & W1C & W1D
    W1A & W1B & W1C & W1D --> V1
    V1 --> W2A & W2B & W2C
    W2A & W2B & W2C --> W3
```

### Agent Ownership Matrix

| Agent Roster Name | Exclusive Owned Paths (Disjoint) | Workspace Mode | Depends On | Primary Responsibilities & Done Gate | Handoff Target |
| :--- | :--- | :---: | :--- | :--- | :--- |
| **`core-author`** | `app/Cargo.toml`, `app/deny.toml`, `app/third-party-notices.hbs`, `app/crates/frameline-core/` | `branch` | None (Wave 0) | Scaffold 8 crates (`edition = "2024"`, `Apache-2.0`), CI license gates, **freeze** all domain types, `SettingTarget`, `PlatformAdapter`, `ProcessExitWaiter`, `MetricsBackend` shared types, `plan_session`, `classify_bottleneck`, `audit_conflicts`, `evaluate_dual_gpu_link`, R-8 stats/outliers, IPC v1 envelope structs. Gate: M0 + `core` unit tests pass. | `@verifier` |
| **`profiles-author`** | `app/crates/frameline-profiles/` | `branch` | `core` frozen | TOML v1 schema/validator, `toml_edit` atomic writes, Steam VDF/ACF reader, Proton/compatdata detector (`proton_only` scoping), Steam-running guard on `localconfig.vdf`. Gate: M1 `profiles` tests pass. | `@verifier` |
| **`revert-author`** | `app/crates/frameline-revert/` | `branch` | `core` frozen | SQLite-WAL `tx_journal`, `PENDING` fsync-before-apply ordering, SHA-256 backups, `(pid, start_time_ns)` & `driver_hash` checks, drift-safe rollback, crash replay. Gate: M1 `revert` + `SIGKILL` tests pass against `FakePlatformAdapter`. | `@verifier` |
| **`metrics-author`** | `app/crates/frameline-metrics/` | `branch` | `core` frozen | Fixed-capacity zero-alloc ring buffers, `PresentMonEtw` (`v2.6.1`), `LinuxProcSysfs`, `MacosReadOnly`, `ReplayFixture`, FG 3-column reporting, paired Student-t benchmark engine, FFT periodic-spike detector. Gate: M3 automated + fixture tests pass. | `@verifier` |
| **`platform-author`** | `app/crates/frameline-platform/` | `branch` | `core` frozen | `WindowsAdapter`, `LinuxAdapter`, `MacosAdapter`, `FakePlatformAdapter`, passive static AC DB/folder detector, single minimal typed elevated broker client, `D3cold` guard, dynamic `NVML`/`ADLX v2.0`/`IGCL` check (post-license review). Gate: M2 OS-gated + broker security tests pass. | `@verifier` |
| **`daemon-author`** | `app/crates/frameline-daemon/` | `branch` | Wave 1 merged | Event-driven zero-write-idle loop, IPC v1 server (DACL/`0600`/peer creds, `1 MiB` cap), session FSM, `ChildProcessJob`/`pidfd`/`EVFILT_PROC`, self-pipe signal handler, crash watchdog, `subscribe_metrics` TTL, `Apply & Exit` handoff. Gate: M4 daemon + `0 B/s` + `SIGKILL` tests pass. | `@verifier` |
| **`cli-author`** | `app/crates/frameline-cli/` | `branch` | `core` IPC v1 frozen | `clap` CLI leaf client (`status`, `start`, `stop`, `revert`, `diff`, `profile`, `bench`, `audit`, `dual-gpu`, `healthcheck`, `daemon`) depending **only** on `frameline-core`. Gate: M4 CLI + IPC contract tests pass. | `@verifier` |
| **`ui-author`** | `app/crates/frameline-ui/` | `branch` | `core` IPC v1 frozen (+ M5 overlay spec) | On-demand native Rust GUI (`iced`/`wgpu` or `egui`), big power button, Revert All + diff drawer, honest trade-off chips, customization drawers, lazy LRU cover cache, Tier 2 overlay UI controls (default OFF). Depends **only** on `frameline-core`. Gate: M5 UI + `0 B` close RAM + zero-WebView scan pass. | `@verifier` |
| **`tests-qa`** | `app/tests/`, `docs/qa/` *(disjoint from `crates/*`)* | `inherit` (or `branch` if adding integration harnesses) | Wave 2 merged | End-to-end M4–M7 suite: IPC security fuzz, clean-uninstall zero-residual test, `cargo metadata` DAG check, artifact license/forbidden-binary scan, `bench self-test` 30+30 min soak, real-game `N=5` interleaved A/B runs (Win11 desktop, hybrid laptop i5-12500H + RTX 3050 4 GB + Iris Xe, Steam Deck/SteamOS + Linux desktop, Apple Silicon macOS), signing verification. Reports failures back to owning crate author (never edits `crates/*` directly). | `@verifier` |
| **`verifier`** | *Read-only across repo* (edits **0** files) | `inherit` | Reviews every wave | Independent gatekeeper: inspects real diffs, `cargo deny`, `cargo test` output, syscall traces (zero anti-cheat probing / `WDA_EXCLUDEFROMCAPTURE` / `LD_PRELOAD`), zero-stub check (`todo!()` / `unimplemented!()`), Negative Prompt compliance, signing & clean-uninstall evidence. Rejects to owning author or posts `[done]` when wave passes. | Owning author (on fail) / `@coordinator` (on wave pass) |

### Swarm Operating Rules
1. **No contract churn mid-wave:** `frameline-core` changes after Wave 0 require stopping affected authors, updating `core` + versioned tests, rebasing Wave 1/2 branches, and re-running `@verifier`.
2. **One author per folder:** `tests-qa` files bugs with repro commands; it never patches `app/crates/*`. `verifier` never commits fixes.
3. **Peer-to-peer handoffs:** Authors wake `@verifier` directly (`@verifier [done] <crate> gate summary`); `@verifier` wakes the owning author on failure and wakes `@coordinator` **only** when a full wave is green or blocked.
4. **Land before kill:** Merge/integrate each `branch` worker cleanly into the integration branch and confirm CI passes before terminating that worker.
5. **Single-session fallback:** For tiny 1-crate fixes after M7, stay in a single session instead of spinning up `/swarm`.

# Frameline — System Architecture & Deep-Module Design

- **Project:** Frameline *(formerly GPB — Cross-Platform Game Performance & Frame-Pacing Optimizer)*
- **Author:** `@architect-designer`
- **Document Date:** `2026-12-29`
- **Targets:** Windows 10/11 (incl. handhelds), Linux desktops (incl. CachyOS, Nobara), Immutable Linux/SteamOS (SteamOS, Bazzite, ChimeraOS), macOS 14–27 (Apple Silicon)
- **Prerequisite:** [`feasibility.md`](feasibility.md) (all hard walls, trade-offs, cross-doc reconciliations)
- **Design Vocabulary (`codebase-design`):** Throughout this spec, **module**, **interface** (signatures + invariants + ordering + error modes + performance characteristics), **implementation**, **depth**, **seam**, **adapter**, **leverage**, and **locality** are used strictly. We avoid overloaded words ("component," "service," "API," "boundary") for Frameline's own modules, reserving them strictly for external OS/vendor names (e.g., `PresentMonService`, `NVAPI`, `D-Bus API`).

> **Epistemic Standard:** Design choices and budgets are labeled **Fact** (verified in the 17 source docs), **Estimate** (design targets / unmeasured until prototyped), or **Opinion** (architectural judgment). Zero invented numbers or URLs.

---

## 1. Design Principles (Deep-Module Discipline)

1. **Depth as leverage:** Each crate exposes a minimal public **interface** hiding heavy platform/recovery/telemetry **implementation** complexity. Callers and tests cross the same **seam**.
2. **Pure planning, isolated effects:** Decision modules (`frameline-core`, `frameline-profiles`) accept immutable snapshots and **return** declarative `OptimizationPlan`, `BottleneckReport`, `ConflictFinding`, and `PcieFeasibility` structs — zero hidden OS writes inside planning logic.
3. **Accept dependencies, don't create them:** Platform reads/writes, clock sources, and metric capture enter through injected traits (`PlatformAdapter`, `MetricsBackend`) so unit tests run deterministically on any OS without elevated privileges.
4. **Two-adapter rule:** Introduce external traits only where **≥2 real adapters** exist (`PlatformAdapter`: Windows, Linux, macOS; `MetricsBackend`: PresentMon ETW, Linux `/proc`+sysfs/DRM, macOS read-only, plus fixture replay). Do *not* invent speculative single-adapter traits.
5. **Fail-closed safety by construction:** Anti-cheat uncertainty, unreadable driver versions (`PresentMon v2.6.1` IGCL pattern), missing privileges (`ERROR_ACCESS_DENIED`), and unknown config fields degrade downward to safer tiers — never silently escalate or no-op.
6. **Zero-write idle & privilege separation:** Separate unprivileged on-demand UI (`frameline-ui`), CLI (`frameline-cli`), tiny resident daemon (`frameline-daemon`), and optional minimal elevated broker — eliminating `.NET`/WPF/Electron/CEF idle bloat and eliminating always-elevated GUI attack surfaces.

---

## 2. "What We Adopt / Reject / Fix" Synthesis (All 12 Studied Tools)

| # | Studied Tool (Commit / Version / License) | What We **Adopt** (Clean-Room Ideas / Interfaces) | What We **Reject** | What We **Fix** in Frameline |
| :-: | :--- | :--- | :--- | :--- |
| 1 | **CapFrameX** (`46f76326`, `v1.9.3.3`, `.NET 11`, MIT; `CX-PresentMon` MIT; private `OSD`) | ETW/PresentMon 32-col schema (`MsGPUBusy`, `MsCPUBusy`, `MsPCLatency`, `FrameType`, `LayerIndex`); 9-rule `CaptureTargetResolver` + `EVENT_SYSTEM_FOREGROUND`; `SingleFlightSensorPoller` + `THREAD_MODE_BACKGROUND_BEGIN`; `ChildProcessJob`; MPO check (`D3DKMTGetMultiPlaneOverlayCaps`); empty-frame hide on MPO planes; R-8 quantile & exact stat formulas; `HookTargetPolicy` Ricochet/EAC/BE/VAC logic; `Measure-CpuLoad` self-test ethos. | Monolithic elevated `.NET 11` + WPF + `EmbedIO` + MCP server (`requireAdministrator`); `PawnIO.sys` kernel driver; private closed-source OSD (`CapFrameX.OSD`); HKLM-wide unconditional Vulkan implicit layer. | Tiny unprivileged Rust daemon; open-source everything; automated `cargo-deny` notice auditing (fixing CapFrameX's stale `WinRing0` `LICENSE` text); pipeline-aware bottleneck finder (fixing load-%-only `BottleneckTools`); implement or remove outlier enum modes (fixing silent IQR/3σ/2.5σ no-ops); default overlay OFF (fixing ~0.5 ms RTX 5090 saturated-GPU contention). |
| 2 | **Feral GameMode** (`a74b8106`, `v1.8.2`, BSD-3-Clause) | Intel RAPL `iGPU_W / CPU_W` power-ratio guard; `platform_profile` applied *before* CPU governor; P/E & AMD dual-CCD X3D L3 detection; unsafe-dir lockout for GPU tuning; explicit drift checks before revert; `< 4` active-core floor; `pidfd` anti-spoof concept; Wine `dosdevices` resolution; sandbox/portal awareness. | 6 sequential `pkexec` spawns; `LD_PRELOAD` `libgamemodeauto.so.0` default; X11-tied `nvidia-settings` subprocess via `PATH`; PAM `nice -10` silent cap mismatch; RAM-only revert state. | Persistent fsynced **WAL revert journal**; typed `SplitLockTarget` enum (fixing `game_mode_disable_splitlock()` writing initial value instead of `0`); `Option<IoPrio>` (fixing `IOPRIO_DONT_SET` `-2` clamped to `0` & `"default"`/`"reset"`); exact original `nice`/`ioprio` capture (not hardcoded `0`/`4`); bounded reaper FSM (fixing `auto_expire` infinite loop w/ `require_supervisor=1`); canonical-path governor dedup; async-signal-safe self-pipe shutdown; single typed broker; coexist w/ `power-profiles-daemon`/`tuned`/SteamOS. |
| 3 | **Valve `gamescope`** (`7b1e43e0`, `2026-12-22`, BSD-2/3 + MIT) | Embedded DRM direct scanout philosophy; external launch-wrapper orchestration (invoke system binary); preflight checks (`kernel >= 6.8` explicit sync, `CAP_SYS_NICE`, Intel `0x8086` compute-queue quirk `drm/xe/kernel#4452`, NVIDIA vs iGPU `--prefer-vk-device`); `VK_EXT_present_timing` awareness; FSR1/NIS/SGSR1 spatial options for legacy titles. | Forking/bundling 12k-line `steamcompmgr.cpp`; synchronous `g_device.wait(seq)` ReShade stalls; SysV `ftok("mangoapp", 65)` IPC; 300-frame `fps=` text pipe; forcing nested `gamescope` when desktop Wayland already supports tearing/VRR/HDR. | Dual-mode limiter recommendation (prefer in-game / DXVK cap over `gamescope_limiter` FIFO latency penalty); warn explicitly when nested mode disables tearing/HDR/hardware cursor; structured socket telemetry instead of SysV IPC. |
| 4 | **MangoHud** (`bfb68085`, `v0.8.5-rc1`, MIT) | Out-of-process collector architecture (`mangohud-next` lesson); persistent open FDs for `gpu_metrics`; AMD `power1_cap` hang hazard guard; `RDNA3` hotspot quirks; explicit vs implicit layer ordering; `blacklist` of launchers/compositors; MIT `api.h` FG frame-index interop concept. | In-process 40 Hz polling threads; `LD_PRELOAD` + `dlsym()` shim defaults; texture/LOD overrides (`picmip`, `af`, `bicubic`); hardcoded `flightlessmango.com` `curl` uploader IDs; unfinished `src/win/` Kiero/MinHook DLL hooks; `ALL_COMMANDS_BIT`/`ALL_GRAPHICS_BIT` barriers. | Fixed-capacity ring buffers (fixing `std::vector::erase(begin())` on 10k floats); buffered async timer/batch log flush (fixing `log_interval=0` sync `flush()`); atomic state reset (fixing non-atomic `run` spin); fix `inject_glx` `limit(true)` lesson; distinct percentile vs low-avg labeling; unified versioned IPC (replacing Unix/SysV/D-Bus split); zero network uploads. |
| 5 | **`lsfg-vk`** (`c75507c6`, `v2.1.0`, `2026-12-21`, **CC BY-NC-ND 4.0**; `api.h` MIT) | `healthcheck` CLI subcommand (detects stale/duplicate installs across distro paths); VRAM budget awareness on UMA handhelds; clean separation of CLI/UI/daemon; `lsfg-vk.dll` (legacy `Lossless.dll`) path-detection awareness (read-only). | **ALL core code copying/forking/bundling** (CC BY-NC-ND 4.0); proprietary `lsfg-vk.dll` extraction & fragile SPIR-V binary patching; global implicit Vulkan layer; VSync-only `PacingMode::Vsync`; runtime `setenv`/`unsetenv` mutation. | Built-in passive anti-cheat gate (fixing zero deny-list in `identifyProcess()`); real A/B telemetry (fixing zero in-layer timing & synthetic-only benchmark); full hot-reload validation (fixing ignored pacing flags); clean Rust string matching (fixing missing `!= npos` `"proton"` bug). |
| 6 | **Steamtimizer** (`81a79ef9`, `2026-12-11`, **GPL-3.0-only**) | Steam VDF/ACF parsing design idea; `toml_edit` comment-preserving atomic writes; position-aware `localconfig.vdf` edit *only* when Steam is closed + read-back verification; Unix `exec()` zero-RAM launcher mode; `Hud::Output` explicit-layer ordering idea; SHA-256 pre-extraction archive checks; honest FG latency copy. | **Any Rust code copying** (GPL-3.0-only); global implicit `OpenFG`/`FrameFlux` registration; unpinned `main` git downloads; 2 s `tasklist.exe` / full `/proc/*/environ` polling loops; unbounded eager cover-art loading. | Unified WAL revert covering OS + `localconfig.vdf` + generated configs (fixing partial `conf.toml`-only Undo); manifest/compatdata Proton detection scoping `DXVK_*`/`VKD3D_*` to Proton games only; automated anti-cheat block (not just text hint); broader display detection (KDE, Hyprland, GNOME/Mutter, Sway, `gamescope`). |
| 7 | **Lossless Scaling** (THS, `v3.3.0 / LSFG 4`, `2026-12-18`, Proprietary `$6.99`) | Concept of `Queue Target` trade-off transparency and Flow Scale guidance; honest base-vs-generated FPS reporting. | Reverse-engineering, bundling, cloning proprietary LSFG shaders/LS1, or claiming "free FPS." | Built-in GPU-headroom guard (`GPUBusy` check before advising external FG) + **PCIe Dual-GPU Bandwidth Calculator** warning on 4K HDR / PCIe 3.0 x4 saturation + anti-cheat warning (Vanguard/strict EAC/BE). |
| 8 | **RTSS** (`v7.3.7` / `v7.3.8 Beta 1`, Proprietary freeware) | `Refresh - 3` VRR cap rule; `Front Edge` vs `Back Edge` latency-vs-pacing explanation; PresentMon `msBetweenDisplayChange` flip-metering awareness; optional read/write interop with user-installed `RTSSSharedMemoryV2` (only if user opted in). | Bundling `RTSS.exe` / `RTSSHooks64.dll`; DLL injection / Microsoft Detours hooking by default; Stealth Mode anti-cheat evasion. | Non-injecting ETW/composited overlay default (safe with CS2 Trusted Mode, Vanguard, Smooth Motion); built-in **stacked frame-limiter conflict detector**; cross-platform design; open maintenance (no single-maintainer bus factor). |
| 9 | **MSI Afterburner** (`v4.6.6` / `v4.6.7 Beta 4`, Proprietary freeware) | "Apply & Exit Polling" benchmark-clean concept; hardware-limit bounds awareness; warning about SMBus multi-poller contention (HWiNFO/RGB suites). | **`RTCore64.sys` / any kernel driver** (`CVE-2019-16098`, `2024-1443/1460/3745`, BYOVD/HVCI risk); unverified MMIO/I2C register poking; automatic OC/voltage/fan curves at startup. | Strictly user-mode signed vendor APIs (HVCI/Memory Integrity clean); default ≥1000 ms (or dormant event-driven) polling + explicit **`GPU power %` NVAPI stutter guard**; official signed release channel preventing phishing clones. |
| 10 | **NVIDIA App** (`v11.0.9.x`, late 2026, Proprietary) | Concept of public `NVAPI`/DRS + `NVML` bounded `[min, max]` control; Reflex 2 Frame Warp awareness & Smooth Motion RTX 40/50 (`581.08` WHQL / `590.26` preview) detection; driver-override status visibility. | Always-resident 300–800 MB CEF/container bloat; always-on gallery indexer (`UGCTracker.json` CRC bug); Game Filters idle hook (15% FPS hit); bundled AI assistant / always-on local MCP server. | Zero-write idle contract; **Conflict Auditor** warning on Game Filters enabled, `UGCTracker.json` CRC log spam, Smooth Motion + DLSS FG double-stacking, and Reflex 2 + DLSS FG launch incompatibility; RTX 20/30 DLSS 4.5 non-FP8 warning (recommend Model K). |
| 11 | **AMD Adrenalin** (`26.12.1`, `2026-12-16`, Proprietary) | MIT-licensed `ADLX v2.0` (`IADLXManualPowerTuning`, event-driven change hooks); `Driver Only` lean-footprint philosophy; Anti-Lag 2 engine-SDK-only lesson; `Radeon Chill` synergy awareness; honest labeling of AFMF 2.1 frames unseen by PresentMon. | `RadeonSoftware.exe` 500–900 MB UI container; idle SSD-write bugs (`26.11.1`/`26.12.1`); **any DLL detouring** (Oct 2023 Anti-Lag+ VAC ban lesson). | Cross-vendor fail-closed `GpuControlAdapter`; explicit "Base/Native Present FPS" label whenever driver-level AFMF 2.1 or Smooth Motion is detected active; driver-upgrade profile re-verification prompt. |
| 12 | **Intel Arc Control → IGS** (`32.0.101.9261`, `2026-12-11`, Proprietary) | Adopting `PresentMon v2.6.1` (MIT) event-driven dormancy, **PCI bus ID → device/subsystem ID → name** matching, **fail-closed IGCL version check**, and `GPU Busy` + Display Latency framing. | `.NET 8+` UI footprint; fragile beta fan-curve persistence across sleep; assuming `ctlOverclock` works on Xe2/Lunar Lake iGPUs. | Native Rust UI (no .NET runtime); persist & re-verify tuning profiles across sleep/driver changes; explicit `ctlPowerSetLimits` vs opt-in `ctlOverclockPowerLimitSet` split; dynamic `xe` vs `i915` detection on Linux. |

*Additional Ecosystem References (`research/06-tools-licenses.md` — External IPC / Reference Only):* **LACT** (MIT, Rust `lactd`, Linux AMD/NVIDIA/Intel reference/optional IPC), **Intel PresentMon** (MIT, direct Windows telemetry adapter), **SKIF** (MIT, anti-cheat UX reference), **Special K** core (GPL-3.0, rejected for embedding), **OptiScaler** / **`dlssg-to-fsr3`** (GPL-3.0, high anti-cheat ban risk — hard-blocked from automation), **Process Lasso / ParkControl** (proprietary, clean-room Win32 reimplementation), **CoreCtrl** (GPL-3.0-or-later, maintenance mode — prefer LACT), **Decky Loader** (GPL-2.0, optional thin external IPC plugin), **`sched-ext`/`scx`** (GPL-2.0, detect/invoke external `scx_loader` only), **Razer Cortex** (proprietary bloat — rejected completely), **GOverlay / Heroic / Lutris** (GPL-3.0/AGPL-3.0, launch-arg interop only), **vkBasalt** (Zlib, dormant since Jul 2023), **Apple Metal Performance HUD** (native OS env var).

---

## 3. High-Level Architecture

```mermaid
flowchart LR
    UI["frameline-ui (on-demand native Rust GUI; 0 B when closed)"]
    CLI["frameline-cli (scripts, handhelds, headless, healthcheck)"]
    IPC["Authenticated Local IPC (Win Named Pipe / Unix Socket, v1 LEN+JSON)"]
    DAEMON["frameline-daemon (tiny resident Rust process; event-driven; 0 B/s idle)"]
    BROKER["Optional Minimal Elevated Broker (single typed tx; on-demand UAC/polkit)"]
    WAL["WAL Revert Journal (fsynced SQLite WAL in per-user state dir)"]
    PROFILES["Per-Game TOML Profiles (atomic write + toml_edit)"]
    ACDB["Static Passive Anti-Cheat DB (AreWeAntiCheatYet MIT + folder stat)"]
    METRICS["frameline-metrics (ETW/PresentMon v2.6.1 | /proc+sysfs+DRM | macOS RO)"]
    PLAT["frameline-platform (Win32/NVML/ADLX/IGCL | Linux sysfs/D-Bus | macOS RO)"]
    OVERLAY["Tier 2 External Overlay (off by default; anti-cheat fail-closed)"]

    UI <--> IPC
    CLI <--> IPC
    IPC <--> DAEMON
    DAEMON --> PROFILES
    DAEMON --> ACDB
    DAEMON --> WAL
    DAEMON --> METRICS
    DAEMON --> PLAT
    DAEMON -. "only for Tier 1/3 elevated tx" .-> BROKER
    BROKER --> PLAT
    BROKER --> WAL
    DAEMON -. "opt-in Tier 2" .-> OVERLAY
    METRICS -. "throttled <=1 Hz snapshot" .-> OVERLAY
```

### Runtime Modes
1. **Dormant / Idle (default after boot if user opted into auto-start, or while UI closed):** `frameline-daemon` blocks on OS wait handles (`WaitForMultipleObjects` / `epoll` / `kqueue`), polling **nothing**, writing **0 B/s** to disk, and keeping **0 GPU/VRAM** handles open.
2. **Active Session ("Big Power Button ON"):** Watches game exit via `pidfd` / Windows process handle / `kqueue` `EVFILT_PROC` (zero polling), executes WAL-backed Tier 1 (and permitted Tier 2/3) plan, optionally streams low-frequency telemetry if UI/overlay/benchmark requests it.
3. **Apply & Exit Launcher Mode (optional, 0 B daemon RAM):** Restricted **strictly** to (a) **launch-scoped changes** (env vars, launch args, `gamescope` wrapper via Unix `exec()` handoff), or (b) **explicitly opted-in persistent settings** that are **still written to `frameline-revert`'s WAL journal**, visible in `frameline diff`, and covered by `Revert All` / next-launch dirty-journal replay. **Session-scoped Tier 1 OS changes** (power plan, CPU governor, `platform_profile`, TDP clamp, EcoQoS, CPU Sets, display-mode switch) are **disallowed** in Apply & Exit because no session owner remains alive to unwind them on game exit (disables live metrics & exit watchdog; clearly labeled in UI).
4. **Coexist / Advisory Mode (auto-selected on SteamOS/Bazzite/ChimeraOS Gaming Mode & macOS):** Reads telemetry & preflight conflicts, offers launch-option/preset guidance, and never fights host TDP/clock/`gamescope`/Game Mode daemons.

---

## 4. Deep-Module Decomposition & Exact Rust Workspace Layout

### Strict Disjoint Folder Boundaries (`app/crates/*`)

```text
app/
├── Cargo.toml                  # workspace root (edition = "2024", Apache-2.0)
├── deny.toml                   # cargo-deny license/advisory gate
├── third-party-notices.hbs     # cargo-about automated notice template
└── crates/
    ├── frameline-core/         # Pure domain model, port traits (PlatformAdapter), planner, bottleneck, conflict, PCIe math, IPC types
    ├── frameline-profiles/     # TOML schema, matcher, toml_edit writer, Steam VDF/ACF reader
    ├── frameline-revert/       # Persistent SQLite-WAL journal, replay engine, drift checks, SHA-256 backup
    ├── frameline-metrics/      # Ring buffers, exact stats math, Collectors (PresentMon/Linux/macOS/Replay)
    ├── frameline-platform/     # Concrete Win/Linux/macOS/Fake adapters implementing frameline-core::PlatformAdapter + vendor FFI wrappers
    ├── frameline-daemon/       # Event loop, IPC server, session manager, broker client, crash watchdog
    ├── frameline-cli/          # clap CLI (`start`, `stop`, `revert`, `bench`, `healthcheck`, `profile`, ...)
    └── frameline-ui/           # On-demand native Rust GUI (no WebView/Chromium/Electron)
```

### Acyclic Dependency DAG

```mermaid
flowchart TD
    CORE["frameline-core (pure, zero OS/IO deps)"]
    PROFILES["frameline-profiles"]
    REVERT["frameline-revert"]
    METRICS["frameline-metrics"]
    PLAT["frameline-platform"]
    DAEMON["frameline-daemon"]
    CLI["frameline-cli"]
    UI["frameline-ui"]

    PROFILES --> CORE
    REVERT --> CORE
    METRICS --> CORE
    PLAT --> CORE
    DAEMON --> CORE
    DAEMON --> PROFILES
    DAEMON --> REVERT
    DAEMON --> METRICS
    DAEMON --> PLAT
    CLI --> CORE
    UI --> CORE
```

*Strict seam invariant:* `frameline-cli` and `frameline-ui` depend **ONLY** on `frameline-core` (for shared IPC structs/types) and talk to `frameline-daemon` over IPC — guaranteeing zero privilege leakage, zero duplicate OS logic, and fast incremental builds. (Exception: `frameline-cli --standalone` / `apply-and-exit` may spawn `frameline-daemon` on demand for a single shot rather than linking `platform` directly.)

### Deletion Test & Depth Justification

| Crate | Single Cohesive Responsibility | Deletion Test Result |
| :--- | :--- | :--- |
| `frameline-core` | Pure domain types, port trait `PlatformAdapter` (+ `ApplyOutcome`, `PlatformError`, `ProcessIdentity`, `ProcessExitWaiter`, `RuntimePmState`, `SettingKey`, `SettingValue`, `HostCapabilities`, `HostDaemonState`), 4-tier anti-cheat capability gate, `plan_session()`, bottleneck classifier, conflict auditor, PCIe calculator, statistical formulas, IPC schema. | Deleting scatters policy, ports, math, and tier gates across daemon/CLI/UI and breaks cross-platform pure testing. |
| `frameline-profiles` | Per-game TOML v1 parsing, validation, `toml_edit` comment-preserving atomic writes, Steam App ID/VDF/ACF scanner, Proton/compatdata detector. | Deleting duplicates VDF/TOML/atomic-write logic and reintroduces `Steamtimizer`'s unconditional `DXVK_*` & partial-undo bugs. |
| `frameline-revert` | SQLite-WAL intent journal, SHA-256 file snapshots, typed drift-safe rollback, dirty-journal crash recovery (depends only on `frameline-core::PlatformAdapter` port — zero OS/vendor deps). | Deleting reintroduces `GameMode`'s RAM-only lost-state crash bug. |
| `frameline-metrics` | Fixed-capacity ring buffers, frame capture adapters (PresentMon ETW / Linux proc+sysfs+DRM / macOS RO / Replay fixture), benchmark orchestrator & self-overhead checks. | Deleting mixes high-frequency telemetry loops into OS tuning code and prevents deterministic fixture replay tests. |
| `frameline-platform` | Concrete OS/vendor adapters (`WindowsAdapter`, `LinuxAdapter`, `MacosAdapter`, `FakePlatformAdapter`) implementing `frameline-core::PlatformAdapter`, passive anti-cheat filesystem `stat()`, single typed elevated-broker client. | Deleting leaks `cfg(windows)`/`cfg(unix)` and `NVAPI`/`ADLX`/`IGCL`/`sysfs` syscalls into core orchestration. |
| `frameline-daemon` | Single-process event loop, IPC server, active-session FSM, `ChildProcessJob`/`pidfd` tracking, zero-write idle enforcement. | Deleting forces every UI/CLI invocation to race on OS state with no crash-safe session owner. |
| `frameline-cli` | Thin scriptable/handheld/SteamOS control plane + `healthcheck` diagnostics. | Thin leaf client earning its keep for headless ChimeraOS, SteamOS Gaming Mode, and CI self-tests. |
| `frameline-ui` | Separate on-demand native GUI (one big power button, honest trade-offs, customization, visible Revert All). | Thin leaf client; keeping it out of `frameline-daemon` guarantees 0 B GUI RAM when closed. |

### Key Public Rust Interfaces (Representative Contracts)

```rust
// ── frameline-core ──────────────────────────────────────────────────────────

/// Fail-closed capability ceiling. Higher tiers strictly require explicit gates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum CapabilityTier {
    Tier0ReadOnly = 0,          // Telemetry, compatibility, advice only
    Tier1OsSchedulerPower = 1,  // Power plan, EcoQoS (non-game), safe priority/CPU Sets, TDP cap
    Tier2ExternalOverlay = 2,   // External OS window / gamescope --mangoapp / Metal HUD
    Tier3OptInGameLayer = 3,    // SP-only: explicit VK layer, backed-up .ini edits
}

/// Typed, unambiguous target values — eliminates GameMode's split_lock & -2->0 bugs at compile time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SettingTarget {
    PowerSchemeGuid(String),
    LinuxPlatformProfile(String),
    LinuxCpuGovernor(String),
    LinuxSplitLockMitigate(bool),         // true => write "0" (disable mitigation); never echoes initial
    LinuxIoPriority(Option<IoPrioLevel>), // None => untouched (cannot clamp -2 to 0!)
    ProcessPriority { pid: u32, start_time_ns: u64, class: PriorityClass },
    ProcessCpuSets { pid: u32, start_time_ns: u64, set_ids: Vec<u32> },
    BackgroundEcoQos { pid: u32, start_time_ns: u64, enabled: bool },
    GpuPowerLimitMw { pci_bdf: String, driver_hash: String, limit_mw: u32 },
    WindowsGpuPreference { exe_path: PathBuf, pref: GpuPref },
    MacDisplayMode { display_id: u32, mode_token: String },
    ManagedFileReplace { path: PathBuf, original_sha256: [u8; 32], new_bytes_ref: PathBuf },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanInput {
    pub profile: GameProfile,
    pub caps: HostCapabilities,
    pub anti_cheat: AntiCheatAssessment, // Passive static only!
    pub host_daemons: HostDaemonState,   // SteamOS QAM, PPD, tuned, scx_loader, etc.
    pub driver_state: DriverState,
}

/// Pure function: returns declarative plan + explanations + auto-downgrades. Zero side effects.
/// Invariant: every Action in `plan.actions` satisfies `action.tier <= plan.effective_tier`.
pub fn plan_session(input: &PlanInput) -> OptimizationPlan;

/// Pure deterministic bottleneck classifier (zero LLM calls).
/// Invariant: checks active FPS cap / VSync & HAGS skew before reporting CPU-bound.
pub fn classify_bottleneck(window: &MetricWindow, ctx: &CaptureContext) -> BottleneckReport;

/// Pure conflict auditor (Game Filters, UGCTracker.json CRC, double-FG, Reflex2+DLSS-FG, stacked caps).
pub fn audit_conflicts(snapshot: &ConflictSnapshot) -> Vec<ConflictFinding>;

/// Pure PCIe dual-GPU serialization calculator (decimal GB/s, ~88% DMA payload efficiency).
pub fn evaluate_dual_gpu_link(req: &DualGpuLinkRequest) -> DualGpuFeasibility;
```

```rust
// ── frameline-core (port trait — zero OS/IO deps; adapters live in frameline-platform) ──

/// Opaque exit-waiter port returned by `PlatformAdapter::watch_process_exit`.
pub trait ProcessExitWaiter: Send {
    fn wait(&mut self, timeout: core::time::Duration) -> Result<Option<i32>, PlatformError>;
}

/// External seam with 4 real adapters in `frameline-platform`: Windows, Linux, macOS, FakePlatformAdapter.
/// Error invariant: ERROR_ACCESS_DENIED / EPERM maps to `ApplyOutcome::SkippedProtected`,
/// never retried in a loop, never escalated via bypasses.
pub trait PlatformAdapter: Send + Sync {
    fn probe_capabilities(&self) -> Result<HostCapabilities, PlatformError>;
    fn probe_host_daemons(&self) -> HostDaemonState;
    fn read_setting(&self, key: &SettingKey) -> Result<Option<SettingValue>, PlatformError>;
    fn apply_setting(&self, target: &SettingTarget) -> Result<ApplyOutcome, PlatformError>;
    fn watch_process_exit(&self, identity: ProcessIdentity) -> Result<Box<dyn ProcessExitWaiter>, PlatformError>;
    fn detect_dgpu_runtime_pm(&self, pci_bdf: &str) -> RuntimePmState; // D3cold guard!
}
```

```rust
// ── frameline-metrics ───────────────────────────────────────────────────────

/// External seam with 4 real adapters: PresentMonEtw, LinuxProcSysfs, MacosReadOnly, ReplayFixture.
/// Performance invariant: fixed pre-allocated ring buffers; zero allocations in frame hot path;
/// idle state blocks on OS event with 0 polling timers.
pub trait MetricsBackend: Send {
    fn start_capture(&mut self, filter: TargetFilter, opts: CaptureOpts) -> Result<(), MetricsError>;
    fn drain_batch(&mut self, out: &mut [FrameSample]) -> usize;
    fn poll_system_snapshot(&mut self) -> Result<SystemSnapshot, MetricsError>;
    fn stop_capture(&mut self) -> Result<CaptureHealth, MetricsError>; // reports lost ETW events!
}
```

```rust
// ── frameline-revert ────────────────────────────────────────────────────────

/// Deep module owning SQLite-WAL persistence, SHA-256 backups, drift detection, and crash replay.
/// Ordering invariant: `record_pending` MUST fsync BEFORE `PlatformAdapter::apply_setting`.
pub struct RevertEngine { /* private SQLite-WAL conn + backup dir */ }

impl RevertEngine {
    pub fn open(state_dir: &Path) -> Result<Self, RevertError>;
    pub fn apply_transaction(
        &mut self,
        session_id: SessionId,
        targets: &[SettingTarget],
        platform: &dyn PlatformAdapter,
    ) -> Result<TransactionReport, RevertError>;
    pub fn revert_session(
        &mut self,
        session_id: SessionId,
        platform: &dyn PlatformAdapter,
    ) -> Result<RevertReport, RevertError>;
    pub fn revert_all(&mut self, platform: &dyn PlatformAdapter) -> Result<RevertReport, RevertError>;
    pub fn pending_dirty_entries(&self) -> Result<Vec<JournalEntry>, RevertError>;
    pub fn diff_active_changes(&self, platform: &dyn PlatformAdapter) -> Result<Vec<SettingDiff>, RevertError>;
}
```

---

## 5. Daemon, IPC, UI & CLI Design

### 5.1 `frameline-daemon` & Zero-Write Idle Contract
- **Event-driven loop:** Blocks indefinitely on OS wakeups (named pipe / Unix socket readiness, `SetWinEventHook(EVENT_SYSTEM_FOREGROUND)` on Windows, `pidfd`/process handle exit, `DISPATCH_SOURCE_TYPE_MEMORYPRESSURE` on macOS). **Zero** 100–250 ms idle timer loops (adopting `PresentMon v2.6.1`).
- **Zero-write idle guarantee (hard CI test):** While no session mutation, profile save, or opt-in benchmark log is occurring, `frameline-daemon` performs **0 bytes/sec** of filesystem writes — explicitly immune to NVIDIA `11.0.9.603` `UGCTracker.json` CRC re-index loops, AMD `26.11.1`/`26.12.1` idle SSD writes, and MangoHud `log_interval=0` sync `flush()`.
- **Sensor hygiene:** Single-flight poller thread (`THREAD_MODE_BACKGROUND_BEGIN` + `ThreadPriority::Lowest` on Windows); default ≥1000 ms during active overlay/logging only (paused when hidden); checks `RuntimePmState != Suspended` (`D3cold`) before invoking NVML (`research/09` §2.4); **disables `GPU power %` NVAPI polling by default** (warns user on opt-in, fixing Afterburner micro-stutter); guards AMD `power1_cap` read on legacy cards where MangoHud noted hang risks (`study-notes/mangohud.md` §5).
- **Single-broker privilege model:** `frameline-daemon` itself runs **unprivileged**. Only when a user explicitly opts into an elevated Tier 1/3 action (e.g., `nvmlDeviceSetPowerManagementLimit`, Linux `power1_cap`/`cpufreq`/`split_lock_mitigate`, ETW without `Performance Log Users`), it invokes a **single, minimal, typed elevated broker** (UAC-prompted on Windows / one Polkit action on Linux, peer-credential verified, allowlisted typed enum, zero shell/`PATH` `execvp`) executing the entire batch atomically in one round-trip — replacing GameMode's 6 `pkexec` forks.

### 5.2 Local IPC Transport & Versioned Message Schema
- **Windows:** ACL-restricted Named Pipe `\\.\pipe\frameline-v1-<user-sid>` (owner-only DACL, `PIPE_REJECT_REMOTE_CLIENTS`).
- **Linux:** Unix domain socket `$XDG_RUNTIME_DIR/frameline/v1.sock` (`0600`, `SO_PEERCRED` UID check).
- **macOS:** Unix domain socket `~/Library/Application Support/Frameline/v1.sock` (`0600`, `LOCAL_PEERCRED` UID check).
- **Framing:** `[u32_le payload_len][UTF-8 JSON payload]`, `MAX_FRAME_BYTES = 1 MiB` (DoS/OOM guard). Protocol versioned explicitly (`"v": 1`); incompatible clients fail cleanly with typed error.

```json
// Request envelope (UI/CLI -> Daemon)
{
  "v": 1,
  "id": 42,
  "cmd": {
    "type": "start_session",
    "profile_id": "steam:1091500",
    "dry_run": false,
    "apply_and_exit": false
  }
}

// Response envelope (Daemon -> UI/CLI)
{
  "v": 1,
  "id": 42,
  "result": {
    "status": "ok",
    "session_id": "01J8XYZ...",
    "effective_tier": "Tier1OsSchedulerPower",
    "applied": [
      { "key": "win.power_scheme", "from": "381b4222-...", "to": "8c5e7fda-..." }
    ],
    "skipped": [
      { "key": "process.priority", "reason": "ProtectedProcessAccessDenied" }
    ],
    "conflicts": [
      { "code": "NVIDIA_GAME_FILTERS_ON", "severity": "warn", "hint": "Disable in NVIDIA App (up to 15% idle FPS hit in v11.0.0)" }
    ]
  }
}
```

Supported `cmd.type` variants: `get_status`, `list_profiles`, `save_profile`, `preview_plan`, `start_session`, `stop_session`, `revert_all`, `get_diff`, `subscribe_metrics` (explicit TTL/cancel so daemon stops polling immediately when UI closes!), `run_benchmark`, `audit_conflicts`, `calc_dual_gpu`, `healthcheck`, `shutdown`.

### 5.3 On-Demand UI (`frameline-ui`)
- **Zero idle WebView/Chromium/Electron:** Native Rust GUI (e.g., `iced`/`wgpu` or `egui`, initialized only when opened and releasing 100% of GUI + GPU memory on close — no hidden tray WebView; optional tiny OS-native tray icon only if user opts in).
- **One Big Power Button:** Dominant primary control (`Boost / Launch` ↔ `Stop / Revert`) showing active effective tier badge (e.g., *"Tier 1 Safe — Protected Anti-Cheat Detected"*), active session diff count, and prominent persistent **`Revert All Changes`** button.
- **Honest Trade-Off Controls:** Every tuning drawer (resolution, cap, upscaling, FG, power) shows measured **trade-off chips** (`+FPS / -detail`, `+smoothness / +latency / +VRAM`), never "Free FPS" or "Lossless Boost."
- **Lazy, bounded artwork:** Steam cover thumbnails resized/cached on demand with an LRU byte cap (fixing `Steamtimizer`'s unbounded eager `app.covers` map).

### 5.4 CLI Control Plane (`frameline-cli`)
Designed for scripting, handhelds, SteamOS Gaming Mode, ChimeraOS, and CI:
- `frameline status` — daemon state, active session, host capabilities, 4-axis Linux distro fingerprint (`immutability`, `session`, `host_daemons`, `sandbox/kernel_caps`).
- `frameline start <profile|steam:APPID|exe> [--dry-run] [--apply-and-exit]`
- `frameline stop` / `frameline revert --all` / `frameline diff`
- `frameline profile {list,show,validate,edit,export}`
- `frameline bench run <profile> --runs 5 --warmup 1 --duration 60`
- `frameline bench self-test` (overhead gate)
- `frameline audit` (conflict + ReBAR + single-channel + shader-cache + HAGS report)
- `frameline dual-gpu --gen 4 --width 4 --res 3840x2160 --bpp 8 --base-fps 60`
- `frameline healthcheck` (checks stale/duplicate installs, journal integrity, driver version drift, `Performance Log Users`, `/dev/ntsync`, `sched_ext`, `gamescope`, `MangoHud`, `lsfg-vk` path & license notice — inspired by `lsfg-vk-cli`).
- `frameline daemon [--foreground]`

---

## 6. Live Overlay Design (Tiered & Anti-Cheat Fail-Closed)

**Default:** **`OFF`** during normal play and benchmarking (learned directly from CapFrameX's RTX 5090 measurement: even a `0.02 ms` chart tick from a second GPU client adds **~0.5 ms** to an active game frame on a 97–100%-busy GPU; `study-notes/capframex.md` §7).

| Mode | Platform | Mechanism | Anti-Cheat Status | Notes / Safeguards |
| :--- | :--- | :--- | :--- | :--- |
| **Off (Default)** | All | No window, no layer | Safe | `0 MiB` VRAM, `0%` GPU overhead. |
| **Tier 2 — External OS Window** | Windows | Click-through topmost BGRA8 DirectComposition window (`WS_EX_TOPMOST \| WS_EX_LAYERED \| WS_EX_TRANSPARENT \| WS_EX_NOACTIVATE`), retained partial-repaint `Present1` dirty rects (text ≤1 Hz, chart ≤10 Hz capped; optional WARP CPU raster tested against hw device). | Safe (zero injection; borderless/windowed only) | **NEVER** sets `WDA_EXCLUDEFROMCAPTURE` (`research/07` §3.1). Probes MPO via `D3DKMTGetMultiPlaneOverlayCaps`; hides via **empty frame** (not cloak/`SW_HIDE`) when `DominantPresentMode` is `Hardware…` to avoid 1–2 s MPO plane-reassignment blackouts. |
| **Tier 2 — Compositor Native** | Linux / SteamOS | `gamescope --mangoapp` (embedded/nested) or Wayland `layer-shell` external surface. | Safe (external compositor) | Avoids game-process Vulkan layer injection. Warns if VRR flicker hack skips repaints. |
| **Tier 2 — OS Native HUD** | macOS | Per-launch env `MTL_HUD_ENABLED=1` (and optional `MTL_HUD_LOG_ENABLED=1` / `MTL_HUD_INSIGHTS_ENABLED=1`). | Safe (Apple built-in) | Zero TCC Screen Recording permission; off during final A/B benchmarks. |
| **Tier 3 — Opt-In Explicit Layer** | Linux SP Only | Per-launch `VK_LOADER_LAYERS_ENABLE=...` referencing user-installed MangoHud (`Hud::Output` explicit ordering below FG when reading generated FPS). | **Hard-blocked** whenever anti-cheat is detected or unknown | **Never** installs a global implicit Vulkan layer; zero `LD_PRELOAD`/`dlsym()` defaults; zero `picmip`/`af`/`bicubic` overrides. |

**Anti-Cheat Passive Fail-Closed Rule (`research/07` §5):**
- Allowed static signals **only**: (1) bundled MIT snapshot of AreWeAntiCheatYet (`games.json`, manual opt-in refresh only); (2) read-only `stat()` for shipped folder markers (`EasyAntiCheat/`, `BattlEye/`, `PunkBuster/`); (3) read-only uninstall registry metadata (e.g., Vanguard/EA Javelin presence); (4) explicit user toggle.
- **Forbidden probing:** Never open handles to `vgk.sys`/`vgc.exe`/`BEService`/`EasyAntiCheat*`/`EAAntiCheat*`, never enumerate loaded kernel drivers, never test `ObRegisterCallbacks` stripping, never obfuscate Frameline's process name/window title.
- **Fail-closed clamp:** If static match = true **OR** game status = `Unknown` (not explicitly marked Offline SP by user), cap `effective_tier = min(requested, Tier 1)` (with optional Tier 2 external/compositor overlay only); **hard-block** Tier 3 completely even if user manually toggled Offline SP on a known anti-cheat title (show plain-English ban-risk warning).

---

## 7. Bottleneck Finder & Statistical Engine (`frameline-metrics` + `frameline-core`)

### Deterministic Pipeline Classifier (No LLM Calls)
Uses normalized per-frame ring-buffer records (`present_ts_ns`, `frame_ms`, `display_ms`, `gpu_busy_ms`, `cpu_busy_ms`, `cpu_wait_ms`, `gpu_wait_ms`, `present_mode`, `frame_type`, `dropped`, `pc_latency_ms`, `layer_index`):

| Regime | Signal Signature | Guard / Caveat Checked First |
| :--- | :--- | :--- |
| **`fps-capped` / `vsync-limited`** | Active limiter/VRR-ceiling detected; `gpu_busy_ms / frame_ms < 0.85` with flat `frame_ms` near cap | **Always evaluated first** so an FPS cap is never misclassified as CPU-bound! |
| **`power-limited` / `thermal-throttling`** | Vendor power-limit flag sustained (e.g., ≥5% samples; high conf ≥25%) or GPU/CPU near TJmax | Cross-checked against board telemetry; skipped if `D3cold` or sensor off. |
| **`gpu-bound`** | `gpu_busy_ms / frame_ms >= 0.85–0.90` *(heuristic Estimate)*, low `gpu_wait_ms` | Flag **HAGS skew caveat** on Windows (`msGPUActive` can skew upward under HAGS). |
| **`cpu-bound` (single-thread / main)** | `gpu_busy_ms / frame_ms < 0.70` (uncapped), `gpu_wait_ms` elevated, 1–2 threads `>= 85–90%` | Aggregate CPU% never used alone; notes dual-CCD X3D KGL / thread affinity state. |
| **`vram-overcommit` / `paging`** | Dedicated usage ≈ `DXGI Budget` / VRAM cap + non-local shared GPU memory spike + `gpu_wait_ms` spikes | Warns on narrow PCIe links (e.g., x8 8 GB cards) & recommends lowering texture preset / FG. |
| **`ram-exhaustion`** | System hard page faults/sec spike + sudden stalls | Recommends closing user-chosen heavy apps — **never** `EmptyWorkingSet`/standby cleaner. |
| **`shader-stutter` (suspected)** | Isolated burst spikes (`10–300+ ms`), CPU worker burst, normal VRAM, subsides on repeat pass | Explicitly tagged *"Suspected shader compile (check post-driver-update cache); traversal stutter repeats at same map boundary."* |
| **`fg-active-label`** | `FrameType != Application` (PresentMon) OR `ADLX`/`NVAPI` AFMF/Smooth Motion detected | Splits **Base/Rendered FPS** vs **Displayed FPS** (explicit warning if driver-FG frames are invisible to PresentMon). |

*Output format:* `{ regime, confidence: Low|Med|High, evidence_summary, top_hints: [..2] }`.

### Exact Statistical Formulas (Fixed-Capacity Ring Buffers)
Fixes MangoHud's `std::vector::erase(begin())` (`O(n)` `memmove`) and ambiguous percentile labeling, and fixes CapFrameX's silently unimplemented outlier enums:
- **Harmonic Average FPS:** $n \cdot 1000 / \sum_{i=1}^{n} f_i$ (never arithmetic mean of $1000 / f_i$).
- **Quantile Convention:** **R-8** ($p_k = (k - 1/3)/(n + 1/3)$, documented explicitly next to every readout).
- **Percentile Cutoffs (`P1` / `P0.1`):** $1000 / Q_{0.99}(f)$ and $1000 / Q_{0.999}(f)$ *(MangoHud-style single-frame boundary)*.
- **Low Averages (`1% Low Avg` / `0.1% Low Avg`):** $1000 / \text{mean}(\{f_i : f_i \ge Q_{1-x}(f)\})$ *(Gamers Nexus / CapFrameX style — always ≤ `P1`/`P0.1`)*.
- **Low Integrals (`1% Low Int` / `0.1% Low Int`):** descending cumulative-time cutoff at $x \cdot \sum f_i$ *(RTSS / time-based style)*.
- **Adaptive Stutter %:** frames exceeding $k \cdot \text{MA}_i$ (`k = 2.5`, sample window `round(sqrt(mean(f)) * 10)`, spikes `>3×` predecessor clamped inside MA sum), plus fixed perceptual counts (`>16.67 ms`, `>33.3 ms`, `>50 ms`).
- **Inter-Frame Variance Buckets:** consecutive $|f_i - f_{i-1}|$ in `[<2, 2–4, 4–8, 8–12, ≥12 ms]`.
- **Outlier Removal:** Implement `DeciPercentile` **and** `IQR` **and** `ThreeSigma` (or omit unimplemented enum values); always display **raw alongside filtered**.

---

## 8. Safe Optimizer, 4-Tier Capability Model & WAL Revert Journal

### 8.1 4-Tier Fail-Closed Capability Table

| Tier | Name | Allowed Mechanisms | Anti-Cheat / Unknown | Verified Offline SP |
| :--- | :--- | :--- | :--- | :--- |
| **Tier 0** | Read-Only & Advisory | Passive telemetry (ETW/PresentMon, `/proc`+`sysfs`+DRM, macOS read-only), compatibility DB lookup, RT tier detection, ReBAR/single-channel/shader-cache/HAGS/conflict audit. | **Allowed** (default) | **Allowed** |
| **Tier 1** | OS, Scheduler & Power | Transactional power plan / `platform_profile` / governor (not fighting SteamOS/X3D Balanced), EcoQoS / `BELOW_NORMAL` on *user-allowlisted* non-game apps, minimum-mask `PROCESS_SET_INFORMATION` / CPU Sets (skip `ERROR_ACCESS_DENIED`), `UserGpuPreferences=2` / `PRIME`, `gamescope` wrapper args, `scx_loader` detection/opt-in switch, macOS display-mode restore, bounded VBIOS `[min, max]` TDP clamp (elevated broker opt-in). | **Allowed (OS subset)** — skip protected `OpenProcess` handles | **Allowed** |
| **Tier 2** | External Overlay & Signed Read-Only APIs | External click-through OS window (no `WDA_EXCLUDEFROMCAPTURE`), `gamescope --mangoapp`, `MTL_HUD_ENABLED=1`, read-only `NVAPI`/`NVML`/`ADLX`/`IGCL`. | **Conditional** (external/native HUD only) | **Allowed** |
| **Tier 3** | Opt-In Game-Layer Features | Explicit per-launch Vulkan layer (e.g., user-installed MangoHud), backed-up user-config `.ini` presets, explicit SP-only launch presets. | **HARD-BLOCKED** | **Allowed** (per-game consent + SHA-256 backup + revert) |

**Forbidden at ALL Tiers:** Custom kernel drivers (`.sys`/`.ko`/kext, no `RTCore64.sys`/`WinRing0`); DLL/`.so`/`.dylib` injection (`CreateRemoteThread`, proxy DLLs, `LD_PRELOAD` defaults, `DYLD_INSERT_LIBRARIES`); graphics API detouring; global implicit Vulkan layers; reading/writing game virtual memory; anti-cheat probing/bypassing; auto-killing unknown/system processes; `REALTIME_PRIORITY_CLASS`; RAM cleaners (`EmptyWorkingSet`, standby purgers); automatic BIOS/UEFI/UMA/GRUB/`amdgpu.ppfeaturemask`/`HAGS`/`iogpu.wired_limit_mb` edits; silent auto-start/telemetry/network uploads; auto-OC/undervolting/manual fan curves at boot.

### 8.2 Persistent WAL Transactional Revert Journal (`frameline-revert`)
Stored in per-user state dir (`%LOCALAPPDATA%\Frameline\journal.db`, `$XDG_STATE_HOME/frameline/journal.db`, `~/Library/Application Support/Frameline/journal.db`) with `PRAGMA journal_mode = WAL; PRAGMA synchronous = FULL;`.

```sql
CREATE TABLE IF NOT EXISTS tx_journal (
    tx_id            TEXT PRIMARY KEY,     -- UUIDv7
    session_id       TEXT NOT NULL,
    seq              INTEGER NOT NULL,     -- reverse-order replay key
    created_at_ns    INTEGER NOT NULL,
    state            TEXT NOT NULL CHECK (state IN (
                         'PENDING','APPLIED','REVERT_PENDING',
                         'REVERTED','FAILED_SKIPPED','DRIFT_SKIPPED')),
    setting_key      TEXT NOT NULL,
    owner_pid        INTEGER,              -- paired with owner_start_ns (never bare PID!)
    owner_start_ns   INTEGER,
    driver_hash      TEXT,                 -- invalidates GPU profile on driver update
    original_json    TEXT NOT NULL,        -- exact captured baseline (never assumed 0/4!)
    target_json      TEXT NOT NULL,        -- typed SettingTarget serialized
    backup_sha256    TEXT,                 -- for ManagedFileReplace
    error_detail     TEXT
);
```

**Explicit Bug-Prevention Invariants (Closing Verified `GameMode` `a74b8106` & `Steamtimizer` Gaps):**
1. **Write-Ahead Intent:** Insert `PENDING` + fsync commit **before** mutating any OS/file state. Transition to `APPLIED` immediately after confirmation.
2. **Typed Targets:** `LinuxSplitLockMitigate(true)` maps to writing `"0"` (never passes `initial_split_lock_mitigate`); `LinuxIoPriority(None)` skips cleanly (never clamps `IOPRIO_DONT_SET` `-2` to `0`).
3. **Exact Original Capture:** Captures real prior `nice`/`PriorityClass`, `ioprio`, `CPU Set`, power-plan GUID, `platform_profile`, and `localconfig.vdf` / `.ini` SHA-256 — never resets blindly to `0` / `4` / all cores.
4. **Process Identity Safety:** Keys per-process tweaks by `(pid, start_time_ns)` / `pidfd` — prevents reverting onto a recycled PID.
5. **Drift-Safe Rollback:** On revert, reads current value; if it still matches `target_json`, restores `original_json` → `REVERTED`. If user/OS modified it externally, marks `DRIFT_SKIPPED` and surfaces in UI diff (never clobbers external changes silently).
6. **Bounded Crash-Recovery Watchdog:** Ephemeral session-scoped exit helper (terminates immediately once session reverts; zero hidden background daemon). Signal handler uses **async-signal-safe self-pipe wakeup** only (never runs locks/IO/alloc inside `SIGINT`/`SIGTERM` handler). Next launch detects any `PENDING`/`APPLIED` rows with dead `owner_pid`/`owner_start_ns` and reverts or prompts before applying new changes.
7. **Driver-Version Invalidation:** Matches GPU profiles by `(pci_bdf, device_id, subsystem_id, driver_hash)` (`PresentMon v2.6.1` style); flags profiles for re-check after driver updates (e.g., `581.xx` / `26.12.x` / `32.0.101.9261`).
8. **Clean Uninstall Contract:** Installer runs `frameline revert --all`, removes binaries/opt-in auto-start, verifies zero orphaned drivers/services/layers/tasks remain.

### 8.3 Built-In Conflict Auditor
Single-pane read-only detector alerting on (never auto-killing):
- NVIDIA App **Game Filters / Photo Mode** enabled (idle up to 15% FPS hit in `11.0.0`).
- NVIDIA Overlay **`UGCTracker.json` CRC thrash** in `CxNative_NVIDIA Overlay.log`.
- **Double-stacked Frame Gen** (Smooth Motion / AFMF 2.1 + native DLSS FG / XeSS-FG / Lossless Scaling).
- **Reflex 2 + DLSS FG** launch incompatibility.
- **Stacked frame limiters** (in-game + driver + RTSS + MangoHud + `gamescope`).
- **Competing SMBus/I2C pollers** (Afterburner + HWiNFO + motherboard RGB suites).
- **Host-managed daemon overlap** (SteamOS QAM, `hhd`, `gamemoded`, `power-profiles-daemon`, `tuned`, `scx_loader`).
- **System misconfigs:** ReBAR off (critical on Intel Arc!), single-channel RAM, disabled pagefile, low shader-cache cap (<16 GB on NVIDIA), HAGS off when DLSS FG wanted, Low Power Mode on AC (macOS), hybrid laptop running game on iGPU.

---

## 9. Upscaling, Frame Generation & Second-GPU Orchestration

Adapter/preset **launcher and advisor only** — zero unlicensed code copying, zero proprietary binary bundling (`lsfg-vk.dll` / `Lossless.dll`, `lsfg-vk`, `D3DMetal.framework`, `nvngx_dlss.dll`).

- **In-Engine Priority Advisor:**
  - *NVIDIA:* RTX 40/50 → DLSS 4.5 SR (native FP8, ~2–3% cost) + RR override note; **RTX 20/30 → recommend DLSS 4 Model K** (avoids ~12% non-FP8 tax!). Pair FG/MFG (RTX 50 up to 6× Dynamic) with Reflex; warn <60 real base FPS.
  - *AMD:* RX 9000 (RDNA 4) → FSR 4/4.1 (FP8, ~3% vs 3.1); RX 6000/7000/Z1/Z2 → compare FSR 4.1 (INT8) vs FSR 3.1 per game. Pair FG with Anti-Lag 2.
  - *Intel:* Arc/Core Ultra → XeSS XMX + XeLL; non-Intel DX12 fallback → XeSS 2.1 DP4a + XeLL.
  - *macOS:* Advisory-only for native MetalFX (`Spatial`/`Temporal`/`TemporalDenoised`/`FrameInterpolator`) & user-owned CrossOver 26 / GPTK DXMT vs D3DMetal selection (`D3DM_SUPPORT_DXR=0/1`, `ROSETTA_ADVERTISE_AVX=1`).
- **Driver-Level FG Detection:** Reads public `NVAPI`/DRS (`Smooth Motion`, RTX 40 via `581.08` WHQL / `590.26` preview; RTX 50) & `ADLX` (`AFMF 2.1`) flags where exposed; tags PresentMon readout honestly as *"Base/Native Present FPS"* when active.
- **Linux Spatial Wrapper:** Invokes user's system `gamescope` (`FSR 1.0`, `NIS v1.0.3`, `SGSR 1`, `Integer`), warning that spatial upscalers also scale HUD/text and disable direct scanout.
- **Optional User-Owned External FG (Zero Bundling):**
  - *Windows:* Detects user-installed *Lossless Scaling* (`App ID 993090`, v3.3.0 / LSFG 4) for guidance & PCIe check — notes +60% first-frame GPU cost vs 3.1, Borderless required, WGC + Queue Target 0, anti-cheat caution.
  - *Linux:* Detects user-installed `lsfg-vk` (`git.lsfg-vk.dev`, v2.1.0, CC BY-NC-ND 4.0) & `lsfg-vk.dll` (legacy `Lossless.dll`) — single-player advisory/env hint only; **never** bundles, forks, or automates downloads. Likewise, nascent Linux Vulkan FG layers **`OpenFG`** ([`sky-is-green/openfg`](https://github.com/sky-is-green/openfg), **MIT**, created `2026-10-30`, 5 stars) and **`FrameFlux`** ([`Project-BIG-official/FrameFlux`](https://github.com/Project-BIG-official/FrameFlux), **LGPL-2.1**, created `2026-09-06`, 3 stars; `study-notes/steamtimizer.md` §1) are strictly optional, **user-installed, external-only** references with zero bundling, zero unpinned `main` downloads (require pinned release + SHA-256 verification if ever referenced), and hard anti-cheat refusal (dual-GPU offload support unverified).
- **Built-In Dual-GPU PCIe Calculator:** Pure function `evaluate_dual_gpu_link()` flags hard frame-budget overflow (`1-frame serialization ms >= frame_budget_ms`, e.g., `4K FP16 HDR` on `PCIe 3.0 x4` = `19.15 ms > 16.67 ms` @ 60 Hz) and emits an earlier saturation warning when `1-frame serialization ms > warn_ratio * frame_budget_ms` (default `warn_ratio = 0.4` — **configurable heuristic design Estimate, NOT taken from a verified primary source**; distinct from `research/05` §9's community rule of thumb against >~40% sustained DMI-shared link saturation).

---

## 10. Per-Game TOML Profile Schema (`frameline-profiles`)

Stored under `%LOCALAPPDATA%\Frameline\profiles\`, `$XDG_CONFIG_HOME/frameline/profiles/`, `~/Library/Application Support/Frameline/profiles/` (machine-local because profiles may pin `driver_version`, `device_id`, and `exe_path_suffixes`). Edits use `toml_edit` (preserving comments/unknown fields) + schema validation + atomic temp-file + `fsync` + rename.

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
# Hard ceiling; passive anti-cheat match still clamps to Tier1!
max_tier = "tier2_external_overlay"
allow_tier3_ini_edits = false
driver_profile_pin = { vendor = "nvidia", device_id = "0x25a2", driver_version = "581.08" }

[display]
mode = "unchanged"                 # "unchanged" | "gamescope_fsr" | "gamescope_nis" | "gamescope_integer" | "macos_mode"
render_resolution = "1920x1080"
output_resolution = "2560x1440"
sharpness_pct = 65                 # Frameline canonical 0..100 (mapped internally to gamescope 20..0)
prefer_vrr = true
prefer_hdr = false

[frame_cap]
# Priority: "reflex_or_antilag2" | "in_game" | "driver" | "dxvk" | "gamescope_fifo" | "rtss_external" | "off"
strategy = "reflex_or_antilag2"
target_fps = 138                   # Reflex auto-cap @ 144 Hz (138.24 exact; Blur Busters Refresh - 3 rule = 141 @ 144 Hz)
warn_on_stacked_limiters = true

[upscaling_and_fg]
# Advisory presets + safe official/launcher hints (never injects or swaps game DLLs)
recommended_upscaler = "dlss_sr_quality"   # "native" | "dlss_*" | "fsr_*" | "xess_*" | "metalfx_*"
recommended_model_hint = "model_k_for_rtx20_30"
recommended_fg = "none"                    # "none" | "native_fg" | "smooth_motion" | "afmf_2_1" | "user_lsfg"
low_latency_stack = "reflex"               # "none" | "reflex" | "antilag2" | "xell"
rt_preset_advice = "medium_with_rr_if_supported"

[power_and_scheduler]
gpu_preference = "discrete"        # "system" | "discrete" | "igpu" (Win UserGpuPreferences / Linux PRIME)
windows_power_plan = "keep"        # "keep" | "balanced" | "high_performance" (blocked on battery & dual-CCD X3D)
linux_platform_profile = "auto"    # "auto" | "balanced" | "performance" (yields to SteamOS QAM)
linux_io_priority = "unchanged"    # "unchanged" | "best_effort:0..7" (Option enum; never clamps -2 -> 0!)
linux_disable_split_lock = false   # bool -> writes "0" cleanly when true (GameMode bug fixed)
throttle_background_apps = ["discord.exe", "chrome.exe"] # strictly user-allowlisted non-system apps
gpu_power_limit_mw = 0             # 0 = untouched; non-zero requires elevated broker & VBIOS [min, max] check

[overlay]
mode = "off"                       # "off" | "tier2_external" | "gamescope_mangoapp" | "metal_hud" | "tier3_explicit_mangohud"
refresh_hz = 1
chart_max_hz = 10

[launch_env]
# Scoped strictly by runtime metadata (fixes Steamtimizer setting DXVK_* on native games!):
proton_only = { DXVK_MAX_FRAME_LATENCY = "1", PROTON_USE_NTSYNC = "1" }
linux_native = {}
macos = { MTL_HUD_ENABLED = "0" }
windows = {}
```

*Validation Rules:* Rejects unknown `schema_version > 1`; validates `target_fps` range, `sharpness_pct ∈ [0, 100]`, non-system allowlist checks on `throttle_background_apps`, and `linux_io_priority` typed parsing; refuses `localconfig.vdf` edits while Steam is running.

---

## 11. Benchmark Mode & Self-Overhead Self-Test

Follows `research/09-measurement.md` §3–§4 strictly:

1. **Pre-Flight Gate:** Checks AC power (warns on battery), DRS off, V-Sync/cap state (notes cap clips avg FPS), shader-cache warm state, HAGS/Game Mode/driver pinned hash, background CPU load, and zero stacked frame limiters.
2. **Protocol (`frameline bench run`):**
   - **1 discarded warm-up pass** (shader/PSO compilation + thermal/boost steady state).
   - **`N >= 3` minimum / `N >= 5` recommended interleaved pairs** (`A1, B1, A2, B2, ...`) canceling thermal/boost drift.
   - Capture duration ≥30–60 s (so 0.1% tail has usable samples; e.g., ≥3,600 frames @ 60 FPS).
   - Headless capture by default (overlay `OFF`; PresentMon CSV on Windows, MangoHud CSV hidden/external where supported on Linux, `MTL_HUD_LOG_ENABLED=1` post-session parse on macOS).
   - **Outlier Transparency:** Never deletes bad runs silently; logs cause (e.g., lost ETW events, Defender spike); displays **both** raw and `DeciPercentile`/filtered stats.
   - **Statistical Claim Gating (paired two-sided 95% Student-t CI):**
     - At `N=3` ($t_{0.975,2}=4.303$, illustrative $\sigma_d = 1.5\%$) → CI half-width `±3.7%` (cannot prove a +3% gain!).
     - At `N=5` ($t_{0.975,4}=2.776$, $\sigma_d = 1.5\%$) → CI half-width `±1.9%`.
     - Labels: `<±2%` or CI crosses 0 → **Tie**; `+2%..+5%` (CI > 0, `N ≥ 5`) → **Minor gain**; `≥+5%` (CI > 0, `N ≥ 5`, no 1% low drop) → **Verified improvement**; avg up + `>5%` 1% low drop or `>2 ms` added latency → **Mixed / Trade-off**.
3. **FG-vs-Native Separation (Mandatory):** Reports three distinct columns side-by-side whenever FG is active: **Base / Rendered FPS**, **Displayed FPS**, and **End-to-End Input Latency (ms)** (explicitly labeled: software PCL/PresentMon vs hardware LDAT/Reflex Analyzer).
4. **Frameline Self-Overhead Self-Test (`frameline bench self-test`):**
   - *Windows:* 30 min idle + 30 min active soak tracking `Private Bytes` (leak slope ≈ `0 B/min`), `Working Set - Private`, `% Processor Time`, `IO Data Bytes/sec` (`0 B/s` idle check), and optional 30–60 s WPR trace (`0 lost events`).
   - *Linux/SteamOS:* Dedicated systemd slice (`CPUAccounting=true`, `MemoryAccounting=true`), `cpu.stat`, `memory.current`, `/proc/<pid>/smaps_rollup` `PSS` (never raw `VmRSS`), plus `D3cold ↔ D0` wakeup check (`runtime_status`).
   - *macOS:* Mach `TASK_VM_INFO` `phys_footprint` (not POSIX RSS).
   - *Periodic spike detector:* FFT / autocorrelation on captured frametimes flagging any spike aligned to Frameline's internal tick cadence.
   - *Target Budgets **(Estimates — Unmeasured until prototyped)***: `<0.5%` avg / `<1.0%` peak CPU, `<30 MiB` target / `<50 MiB` hard-cap RAM, `0 B/s` idle disk I/O, `0 MiB` VRAM / `0%` GPU (overlay off), `<0.1 ms` 1% low delta.

---

## 12. Security, Privacy, Signing & Distribution

- **Zero network by default:** No analytics, telemetry, crash uploads, HWID fingerprinting, or phone-home update checks. Manual opt-in HTTPS refresh for AreWeAntiCheatYet `games.json` / updates verified via SHA-256 + signatures.
- **No hidden persistence:** Auto-start disabled by default. SteamOS/Bazzite/ChimeraOS builds install strictly under `~/.local/` (AppImage / static tarball) — survive atomic OS updates without `steamos-readonly disable`.
- **Code signing (Facts from `research/07` §7.2):**
  - *Windows:* Authenticode + RFC 3161 timestamping (e.g., Azure Artifact Signing). Note: Microsoft removed EV Code Signing OIDs from Trusted Root Program in **Aug 2024** — EV certs no longer skip SmartScreen reputation, so publish SHA-256 hashes + reproducible builds alongside signing.
  - *macOS:* Developer ID Application, **Hardened Runtime + Library Validation ON** (zero `disable-library-validation` or `allow-dyld-environment-variables`), `xcrun notarytool`, `xcrun stapler`. Non-sandboxed (direct download / Homebrew Cask) because App Sandbox breaks launcher/display-mode workflows.
  - *Linux:* GPG/Sigstore-signed AppImage/tarball/packages + SHA-256 manifest.

---

## 13. License Choice Recommendation for Frameline

### Recommendation (**Opinion**, grounded in `research/06-tools-licenses.md` §3)
**License Frameline under `Apache-2.0`** (with `MIT` as a simpler, legally viable second choice). Add `SPDX-License-Identifier: Apache-2.0` to every source file and run `cargo-deny` + `cargo-about` in CI so third-party notices stay exact automatically (preventing `CapFrameX`'s stale `WinRing0` `LICENSE` notice bug).

**Why `Apache-2.0` over `MIT` or `GPL-3.0`:**
- **Explicit patent grant & contributor clarity** vs `MIT`, plus standardized `NOTICE` attribution hygiene across an 8-crate Rust workspace.
- **Full direct compatibility** with all permissive, vendor-backed core dependencies we actually want to integrate or port formulas from.
- **Preserves optional commercial/dual/enterprise distribution** without being forced into `GPL-3.0` copyleft or locking out permissive downstream integrators.
- **One key caveat to guard with `cargo-deny`:** `Apache-2.0` is **incompatible for linking/embedding with `GPL-2.0-only`** (`scx`, potentially Decky Loader) and **`GPL-3.0`** (without upgrading Frameline to GPL-3.0). We solve both cleanly by invoking them **only out-of-process over arm's-length OS IPC/CLI ("mere aggregation")**.

### Compatibility Matrix Against Studied Tools

| Tool / SDK | Upstream License | Direct Link / Embed in `Apache-2.0`? | Frameline Integration Mode |
| :--- | :--- | :---: | :--- |
| Intel `PresentMon` (`v2.6.1`) | **MIT** | **Yes** (keep notice) | Direct dep / bundled signed helper on Windows |
| `MangoHud` (`v0.8.5-rc1`) | **MIT** | **Yes** | External CLI/env (Linux distro binary preferred) |
| `LACT` (`v0.9.0`) | **MIT** | **Yes** | External IPC (`lactd`) or reference |
| `CapFrameX` stat formulas | **MIT** | **Yes** (excl. private `OSD`) | Clean-room math + notice |
| `SKIF` (UX patterns) | **MIT** | **Yes** | Reference only |
| `AreWeAntiCheatYet` (`games.json`) | **MIT** | **Yes** | Bundled static data snapshot + notice |
| `ADLX v2.0` / `AGS v6.3.1` | **MIT** | **Yes** | Optional Windows vendor adapter |
| `gamescope` | **BSD-2-Clause** (+ **BSD-3-Clause**) | **Yes** | External CLI wrapper (distro/SteamOS binary) |
| Feral `GameMode` | **BSD-3-Clause** | **Yes** (keep no-endorsement) | External D-Bus or clean-room design |
| `vkBasalt` | **Zlib** | **Yes** | Not used by default (dormant) |
| `NVIDIA/nvapi` | Check repo (`NOASSERTION` / EULA vs MIT note) | **Verify verbatim `LICENSE` first** | Dynamic load against installed driver |
| `Intel IGCL` / `AMF` / `XeSS` | Custom / `NOASSERTION` | **Verify EULA before bundling headers** | Dynamic load against installed driver |
| `Steamtimizer`, `Special K` core, `OptiScaler`, `dlssg-to-fsr3`, `CoreCtrl`, `GOverlay`, `Heroic`, `Lutris` | **GPL-3.0** (Lutris web `AGPL-3.0`) | **No** | Zero code copy; launch/env interop only where appropriate |
| `sched-ext` / `scx`, `Decky Loader` | **GPL-2.0** *(verify `-only` vs `-or-later`)* | **No** (Apache-2.0 ↔ GPL-2.0-only conflict) | External CLI / thin IPC plugin only |
| **`OpenFG`** (`sky-is-green/openfg`, nascent) | **MIT** | **Yes** (if ever desired) | Optional user-installed, external-only, SP-only (no bundling; no unpinned `main` builds) |
| **`FrameFlux`** (`Project-BIG-official/FrameFlux`, nascent) | **LGPL-2.1** | Static: **No**; dynamic/external only | Optional user-installed, external-only, SP-only (no bundling; pin + SHA-256 verify) |
| **`lsfg-vk` v2.1.0** (`git.lsfg-vk.dev`) | **CC BY-NC-ND 4.0** (`api.h` is **MIT**) | **No** (core); `api.h` ABI only | **Zero bundling/forking**; read-only detect/docs only |
| `Lossless Scaling`, `RTSS`, `Afterburner`, `Process Lasso`, `ParkControl`, `D3DMetal.framework`, `Metal HUD` | **Proprietary / EULA** | **No** | Zero bundling; optional interop w/ user-installed copy or OS env vars only |

*(Disclaimer: Technical licensing analysis, not formal legal advice. Review verbatim EULAs and `NVIDIA/nvapi` / `IGCL` license texts with legal counsel prior to commercial distribution.)*

- *Note on `tx_journal.driver_hash`:* Matches `PresentMon v2.6.1` PCI bus/device/subsystem ID matching so GPU profiles never silently apply across swapped GPUs or major driver upgrades.

---

## 14. Summary Matrix: Facts vs. Estimates vs. Opinions

| Category | Claims in This Document |
| :--- | :--- |
| **Facts** | All 12 studied tool commits, versions, licenses, bugs (`GameMode` `a74b8106`, `Steamtimizer` `81a79ef9`, `MangoHud` `bfb68085`, `lsfg-vk` `c75507c6`, `gamescope` `7b1e43e0`, `CapFrameX` `46f76326`); `PresentMon v2.6.1` event-driven dormancy & PCI matching; NVIDIA `UGCTracker.json`, AMD `26.11.1`/`26.12.1`, Game Filters 15%, Anti-Lag+ Oct 2023 bans, `RTCore64.sys` CVEs; Windows EV signing Aug 2024 OID change; macOS Hardened Runtime/notarization/TCC; Student-t values (`t_{0.975,2}=4.303`, `t_{0.975,4}=2.776`); exact stat & PCIe math; Apache-2.0 vs GPL-2.0-only/GPL-3.0/CC BY-NC-ND compatibility rules. |
| **Estimates** | Frameline daemon runtime budgets (`<0.5%`/`<1.0%` CPU, `<30`/`<50 MiB` RAM, `0 B/s` idle disk, `0 MiB` VRAM, `<0.1 ms` delta); `0.85–0.90` / `<0.70` bottleneck heuristic thresholds; `evaluate_dual_gpu_link()` configurable `warn_ratio = 0.4` per-frame serialization warning threshold (design heuristic, not from a verified source); `σ_d = 1.5%` illustrative CI spread; `~0.1–0.5 ms` typical external OS compositor overlay range. |
| **Opinions** | 8-crate Rust workspace layout, `Apache-2.0` license choice, separate on-demand GUI (no WebView/Electron), single typed elevated broker, overlay default-OFF, zero-LLM deterministic bottleneck finder, tiered fail-closed anti-cheat architecture, `cargo-deny` CI gate, and clean-room interop-only posture for copyleft/proprietary tools. |

---

## 15. Verified Sources

All primary URLs, commits, and access dates (`2026-12-29`) match [`feasibility.md`](feasibility.md) §7, `research/01-windows.md` through `09-measurement.md`, and `study-notes/*.md`:
- FSF GPL FAQ & ASF GPL Compatibility Matrix (referenced in `research/06-tools-licenses.md` §3): https://www.gnu.org/licenses/gpl-faq.html | https://www.apache.org/licenses/GPL-compatibility.html
- Intel PresentMon `v2.6.1` (`2026-12-04`): https://github.com/GameTechDev/PresentMon/releases/tag/v2.6.1
- CapFrameX `v1.9.3.3` (`46f76326`, `2026-12-23`): https://github.com/CXWorld/CapFrameX
- Feral GameMode (`a74b8106`, `2026-06-15`): https://github.com/FeralInteractive/gamemode/commit/a74b8106a2236d1f2696aa44c93bc4c8ef13b42e
- Valve `gamescope` (`7b1e43e0`, `2026-12-22`): https://github.com/ValveSoftware/gamescope/tree/7b1e43e0d713808195b561b1544a9c37ad6ad2a0
- MangoHud (`bfb68085`, `2026-12-28`): https://github.com/flightlessmango/MangoHud
- `lsfg-vk` canonical site (`git.lsfg-vk.dev/lsfg-vk.git`, `v2.1.0`, `2026-12-21`): https://lsfg-vk.dev/blog/important-changes-to-lsfg-vk/
- `Steamtimizer` (`81a79ef9`, `2026-12-11`): https://github.com/CyrixJD115/Steamtimizer
- `LACT` (`v0.9.0`, MIT): https://github.com/ilya-zlobintsev/LACT
- `AreWeAntiCheatYet` (MIT): https://github.com/AreWeAntiCheatYet/AreWeAntiCheatYet
- Microsoft Trusted Root Program & Azure Artifact Signing: https://learn.microsoft.com/en-us/security/trusted-root/program-requirements | https://learn.microsoft.com/en-us/azure/artifact-signing/
- Apple Notarization & Hardened Runtime: https://developer.apple.com/documentation/security/notarizing_macos_software_before_distribution | https://developer.apple.com/documentation/security/hardened_runtime
- Linux `cgroup v2`, `/proc`, `zram`: https://docs.kernel.org/admin-guide/cgroup-v2.html | https://docs.kernel.org/filesystems/proc.html | https://www.kernel.org/doc/html/latest/block/zram.html

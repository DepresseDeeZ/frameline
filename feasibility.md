# Frameline — Feasibility Report

- **Project:** Frameline *(formerly GPB — Cross-Platform Game Performance & Frame-Pacing Optimizer)*
- **Author:** `@architect-designer`
- **Document Date:** `2026-12-29`
- **Evidence Basis:** All 9 verified research dossiers (`research/01-windows.md` through `09-measurement.md`) and all 8 verified primary-source / outside-study notes (`study-notes/*.md`), cross-checked against board verification notes `#55` and `#60` (all external URLs accessed `2026-12-29`).

> **Epistemic Standard:** Every claim in this report is explicitly tagged or grouped as **Fact** (verified directly from official docs, primary source code, CVEs, or cited published measurements), **Estimate** (bounded engineering targets, community-reported ranges, or derived physical bounds where no controlled multi-game lab table exists), or **Opinion** (product scope and engineering judgment). Unverified items are explicitly flagged *"Could not find verified source"* or *"Unmeasured."* No numbers, benchmarks, or URLs are invented.

---

## 1. Executive Summary

- **Fact:** Modern operating systems (Windows 10/11, Linux/SteamOS, macOS 14–27) and GPU stacks already perform substantial scheduling, power management, and game-mode prioritization natively. No user-space software can bypass physics (Nyquist-Shannon sampling, causal interpolation lag, finite GPU/VRAM/PCIe budgets), vendor silicon lockouts (Apple Silicon `pmgr`), or closed anti-cheat detection policies.
- **Opinion:** Frameline **is feasible and genuinely valuable** as a **tiny, native Rust, non-invasive, fail-closed performance orchestrator, bottleneck diagnostician, and reversible launch/profile manager** — provided it explicitly rejects "free FPS" marketing claims, DLL injection, custom kernel drivers, and RAM cleaners.

---

## 2. Master Feasibility Verdict Table

Verdict scale:
- **Possible** — Achievable today using sanctioned, public, non-invasive interfaces with no fundamental technical or legal wall.
- **Partly Possible** — Achievable in meaningful scope, but bounded by hard OS, hardware, anti-cheat, physics, or legal walls that prevent universal delivery.
- **Not Possible** — Impossible as stated due to information theory, causality, OS/firmware security lockouts, proprietary vendor control, or licensing restrictions.

| # | User Goal (or Sub-Goal) | Verdict | Primary Technical / Legal Wall | Closest Realistic Alternative | Evidence |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 1 | **Cross-platform coverage** (Windows, Linux, SteamOS, gaming distros, macOS, other gaming OSes) | **Partly Possible** | OSes expose sharply asymmetric control surfaces: Windows (richest ETW + vendor SDKs), Linux mutable distros (sysfs + `sched_ext`), SteamOS/Bazzite/ChimeraOS (immutable root + host-managed `gamescope`), macOS Apple Silicon (SIP, Hardened Runtime, closed `pmgr`, zero P-core pinning). Intel Macs are dropped in macOS 27; closed consoles/mobile OSes are outside scope. | Tiered native adapters with honest per-OS capability flags: full telemetry + safe OS/vendor orchestration on Windows & Linux desktop; user-space coexist/advisory mode on immutable handhelds; launch-companion + read-only monitor on macOS. | `research/01`, `02`, `03`, `08` |
| 2 | **Higher FPS + smooth frame pacing across any game** | **Partly Possible** | OS "booster" toggles alone yield ~0–3% avg FPS on clean modern systems. Engine-level DX12/UE5 PSO shader compilation and world-traversal stutters, single-thread CPU limits, VRAM spillover, and GPU saturation cannot be fixed universally from outside a game. | Diagnose exact limiter (`GPUBusy` vs `FrameTime`, VRAM/paging, thread saturation, shader bursts); fix misconfigurations (iGPU misrouting ~9% avg / higher in esports, ReBAR on Arc, single-channel RAM alert, background EcoQoS, FPS cap below saturation to drop 10–30+ ms queue lag); guide native upscaling/FG. | `research/01`, `02`, `04`, `08`, `09` |
| 3 | **Lossless quality + zero latency + big FPS gains simultaneously** | **Not Possible** | Violates Nyquist-Shannon sampling (upscaling discards pixels), causality (interpolation waits ≥1 real base frame: $\Delta L_{\text{wait}} \ge T_{\text{base}}$), and finite compute/VRAM/bandwidth bounds (ML/flow passes consume GPU & memory). | Present explicit trade-off presets: (a) Native + Reflex/Anti-Lag 2/XeLL for lowest latency + true pixels; (b) in-engine ML upscaling (DLSS/FSR 4/XeSS/MetalFX) for high FPS + near-native quality; (c) FG/MFG on ≥60 real base FPS for visual smoothness (+latency, +VRAM). | `research/05` §10, `study-notes/closed-thirdparty.md`, `lsfg-vk.md` |
| 4 | **One big power button to launch & stop cleanly** | **Possible** | Minor OS-specific caveat: Windows `HAGS` changes require a reboot (excluded from one-click toggle); protected anti-cheat processes may return `ERROR_ACCESS_DENIED` to priority calls; Steam `localconfig.vdf` edits require Steam closed. | Single button (`Start / Boost` → `Stop / Revert`) that snapshots baselines to a persistent WAL journal, applies Tier 1 (and permitted Tier 2/3) session-scoped changes, launches/attaches non-invasively, skips denied handles gracefully, and restores exact originals on stop, game exit, or crash recovery. | `research/01`, `02`, `07`, `study-notes/gamemode.md`, `steamtimizer.md` |
| 5a | **Tiny background footprint (<10% system capacity; zero-write idle)** | **Possible** | Unbounded polling, Electron/CEF/WebView runtimes, or continuous disk indexing breach budgets (e.g., NVIDIA `11.0.9.603` `UGCTracker.json` CRC loop, AMD `26.11.1`/`26.12.1` idle SSD writes, MangoHud `log_interval=0` per-frame `flush()`). | Native Rust daemon sleeping on OS events (`frameline-daemon`, separate from on-demand `frameline-ui`), fixed ring buffers, zero disk writes while idle, `D3cold` runtime-PM guard before NVML queries. Tighter internal targets *(Estimates)*: `<0.5%` avg / `<1.0%` peak CPU, `<30 MiB` target / `<50 MiB` cap RAM, `0 B/s` idle disk I/O, `0 MiB` VRAM when overlay off. | `research/09` §1, `study-notes/capframex.md`, `closed-gpu-suites.md`, `mangohud.md` |
| 5b | **Literal "zero extra RAM" while actively running** | **Not Possible** | Any resident OS process requires virtual/physical memory pages for code, stack, IPC buffers, and telemetry rings. Only a process that has exited (`exec()` handoff) uses 0 B resident RAM while a game runs. | Offer an **"Apply & Exit" launcher mode** restricted strictly to (a) launch-scoped env/args/wrapper handoff (like `steamtimizer-launch`'s Unix `exec()`), or (b) explicitly opted-in persistent settings that remain **WAL-journaled**, visible in `frameline diff`, and covered by `Revert All` / next-launch replay (no session-scoped Tier 1 OS changes like power plan, governor, TDP clamp, EcoQoS, or CPU Sets without a daemon/exit hook). | `research/09`, `study-notes/steamtimizer.md` |
| 6 | **Full customization** (graphics, resolution, FPS cap, upscaling, FG, ray tracing, power, per-game profiles) | **Partly Possible** | Closed games lack external APIs for internal RT BVH/ray-count/SBT/denoiser knobs or injecting temporal upscalers/FG; locked shipping `.ini` builds ignore overrides; macOS locks clocks/voltage/TDP (`pmgr`); consumer NVIDIA NVAPI restricts public OC ordinals; BIOS/UMA/GRUB changes persist unsafely across reboots. | Full TOML per-game profiles covering **what is safely exposed**: launch args/env vars, resolution/display mode (`gamescope`/DisplayMode), FPS caps (`Refresh - 3` / driver / DXVK / in-game advice), native upscaler/FG preset guidance & official driver-override awareness, read-only DXR/Vulkan/Metal RT tier detection, bounded TDP clamping (`[min, max]` opt-in), single-player `.ini` edits (Tier 3 backed up). | `research/01`, `02`, `03`, `04`, `05`, `08` |
| 7 | **Second GPU offload for frame generation** | **Partly Possible** | Windows-only enthusiast workflow via proprietary Lossless Scaling (`DXGI`/`WGC` capture → GPU 1 → system RAM bounce → PCIe → GPU 2). Bandwidth walls break high-res HDR (e.g., 4K FP16 HDR over PCIe 3.0 x4 takes `19.15 ms` just to serialize 1 frame — exceeding a `16.67 ms` 60 Hz budget). Could not find a verified, mature, permissively licensed cross-platform dual-GPU FG engine (`lsfg-vk` v2.1.0 is CC BY-NC-ND 4.0 + requires proprietary `lsfg-vk.dll`; Linux `OpenFG` [MIT] and `FrameFlux` [LGPL-2.1] exist, but both are nascent and dual-GPU offload support is unverified). | Ship a **built-in PCIe Bandwidth & Feasibility Calculator** + safe setup advisor for user-owned Lossless Scaling (Windows) or user-installed `lsfg-vk` / `OpenFG` / `FrameFlux` (Linux single-player only, zero bundling). Do **not** implement or bundle proprietary multi-GPU FG capture/shaders. | `research/05` §8–§9, `06`, `study-notes/closed-thirdparty.md`, `lsfg-vk.md`, `steamtimizer.md` |
| 8a | **Safe anti-cheat coexistence** (avoiding triggers/bans by design) | **Possible** | Requires strict abstinence from injection, detouring, memory R/W, kernel drivers, global implicit Vulkan layers, and game-folder DLL swaps. | 4-tier fail-closed architecture: passive static detection (AreWeAntiCheatYet MIT DB + folder `stat()` + user toggle), Tier 0/1/2 non-invasive defaults (ETW/PresentMon, external window, `gamescope --mangoapp`, `MTL_HUD_ENABLED=1`), graceful `ERROR_ACCESS_DENIED` handling, hard-blocking Tier 3 on protected/unknown games. | `research/07`, `study-notes/capframex.md`, `closed-gpu-suites.md`, `closed-thirdparty.md` |
| 8b | **Absolute 100% "zero-ban guarantee"** | **Not Possible** | Anti-cheat vendors (Vanguard, Ricochet, EA Javelin, ACE, EAC, BattlEye) publish no exhaustive machine-readable overlay/tool allowlists, use closed-source heuristics, and can change policy unilaterally (even AMD's signed `23.10.1` Anti-Lag+ driver triggered *CS2* VAC bans in Oct 2023). | Disclose honestly that zero-ban risk cannot be *mathematically guaranteed* by any third-party tool; minimize risk to the theoretical user-mode floor by doing zero hooks, zero detours, zero memory access, zero game-file edits, and code-signing all binaries. | `research/07` §2–§3, `study-notes/closed-gpu-suites.md`, `closed-thirdparty.md` |
| 9 | **Revertability / crash recovery / zero silent persistence** | **Possible** | Settings that require reboot (e.g., HAGS), firmware/BIOS changes (ReBAR, UMA carving), or driver-reset bugs across sleep (Intel IGS notes, SteamOS DPM `auto` drift) cannot be instantaneously rolled back mid-frame; RAM-only journals lose state on daemon `SIGKILL` (GameMode `a74b8106`). | Atomic fsynced persistent **WAL transactional revert journal** covering every Frameline mutation, typed target enums, exact original baselines, next-launch dirty-journal replay, optional session-scoped crash watchdog, prominent **Revert All** button/CLI, zero silent auto-start, and clean-uninstall auto-revert. Refuse to automate BIOS/GRUB/HAGS edits. | `research/07` §6, `08` §5, `study-notes/gamemode.md`, `steamtimizer.md` |

---

## 3. Formal Proof: Why "Lossless Quality + Zero Latency + Big FPS Gain" Is **Not Possible**

This claim fails simultaneously under **information theory**, **real-time causality**, and **hardware resource physics** (`research/05-upscaling-fg.md` §10).

### Facts
1. **Axis 1 — Spatial/Temporal Upscaling vs. "Lossless Quality":**
   - By the **Nyquist-Shannon sampling theorem**, rendering at Performance preset ($s = 2.0\times$, 50% per axis) produces **25% of native pixels** — discarding **75% of raw spatial samples** (`research/05` §2). Frequencies above the reduced Nyquist limit alias irreparably.
   - Temporal/ML upscalers (DLSS 4/4.5, FSR 4/4.1, XeSS, MetalFX Temporal) statistically *infer* detail from history and neural priors; newly disoccluded surfaces, particles, thin geometry, and non-rigid motion lack history and must be approximated rather than recovered deterministically.
2. **Axis 2 — Frame Generation vs. "Zero Added Latency":**
   - **Causal Interpolation Floor:** Generating synthetic frame $F_{t+0.5}$ between real frames $F_t$ and $F_{t+1}$ requires waiting until $F_{t+1}$ completes:
     $$\Delta L_{\text{wait}} \ge T_{\text{base}} = \frac{1000}{F_{\text{base}}}\text{ ms}$$
     At `30` real FPS, holding $F_t$ imposes **≥33.3 ms** before optical flow, inference, flip metering, or scanout even execute. At `60` real FPS, the floor is **≥16.7 ms** (`research/05` §10; corroborated structurally in `study-notes/lsfg-vk.md` §7).
   - **Frame Extrapolation** avoids the wait for $F_{t+1}$ but still pays finite inference latency while unable to depict unseen events (e.g., muzzle flashes or enemies appearing mid-interval).
   - **NVIDIA Reflex 2 (Frame Warp, Dec 10, 2026)** reprojects rendered pixels to latest mouse pose just before scanout — NVIDIA reports up to **74%** camera-rotation PC latency reduction in *THE FINALS* (~50 ms → ~26 ms Reflex 1 → ~13 ms Reflex 2 in vendor GPU-bound curves; early independent tests roughly 35–54% on RTX 40/50 1080p, ~21% CPU-bound; `research/05` §3, `study-notes/closed-gpu-suites.md` §1.5). It **cannot** advance physics, AI, animations, or click-to-action simulation state, and was incompatible with simultaneous DLSS FG at launch.
3. **Axis 3 — Big FPS Gain vs. "Zero Compute / VRAM / Bandwidth Overhead":**
   - Every ML/flow pass consumes finite ALU/Tensor cycles, memory bandwidth, and VRAM:
     - **DLSS 4.5 SR (2nd-gen linear transformer, Jan 2026):** ~2–3% overhead on RTX 40/50 (native FP8) vs **~12% lower FPS** on RTX 3090 Ti / RTX 2080 Ti (no native FP8; ComputerBase Jan 2026 test, `research/05` §3).
     - **LSFG 4.0 (Lossless Scaling v3.3.0, Dec 18, 2026):** First generated frame costs **+60% more GPU load** on average than LSFG 3.1 (evening out around 3×–4× or Adaptive mode; Steam News, `study-notes/closed-thirdparty.md` §1.4).
     - **CapFrameX RTX 5090 measurement (`2026-11-09`):** Even a `0.02 ms` GPU chart tick from a second client presenting on a 97–100%-busy GPU added **~0.5 ms** to the game frame in flight (`study-notes/capframex.md` §7).
     - **8 GB VRAM rigs:** Adding FG + RT buffers at 1440p/4K triggers PCIe paging over narrow links (e.g., PCIe 3.0 x8 ≈ `7.88 GB/s`), collapsing 1%/0.1% lows (`research/04` §6, `research/05` §10).

### Conclusion (**Fact + Opinion**)
Users may choose **any two corners** of the trade-off triangle, never all three:
- **True native pixels + lowest latency** → accept lower FPS (or lower resolution/RT settings).
- **High FPS + near-native perceptual quality** → use in-engine ML upscaling (accept non-lossless edge reconstruction + model compute cost).
- **2×–6× visual smoothness** → use in-engine FG/MFG on a healthy ≥60 real base FPS + Reflex/Anti-Lag 2/XeLL (accept ≥1 base-frame wait, VRAM cost, and minor warping).

---

## 4. Detailed Wall & Alternative Analysis for Every **Partly Possible** / **Not Possible** Goal

### 4.1 Cross-Platform Coverage Matrix (**Partly Possible**)

| Platform / OS Target | Status | Control Surface (Facts) | Hard Wall | Frameline Realistic Scope |
| :--- | :--- | :--- | :--- | :--- |
| **Windows 10 (v1809+/2004+) & Windows 11 (24H2/25H2/26H2)** | Full Tier 0–2 (+ opt-in Tier 3 SP) | ETW + PresentMon v2.6.1 (MIT), DXGI VRAM budget, Power Schemes, EcoQoS, CPU Sets, `UserGpuPreferences`, NVAPI/NVML, ADLX v2.0 (MIT), IGCL, Xbox FSE awareness (saves ~1–1.5 GB RAM, 0–2 FPS avg). | Admin needed for ETW (unless `Performance Log Users`), GPU power writes, and vendor OC locks; EAC/BattlEye strip `OpenProcess`; HAGS toggle needs reboot. | Primary full-feature target. |
| **Windows Handhelds** (ROG Ally / Ally X, Legion Go, Z1/Z2) | Full Tier 0–2 (coexist w/ OEM) | UMA pool tracking, battery/AC detection, ASD awareness (Aug 2025 debut; GDC Mar 2026 Agility SDK v1.619; AMD preview May 2026). | Standard AMD mobile Adrenalin hides low-level APU TDP/clock locks; BIOS UMA carving requires reboot & risks starving 16 GB RAM. | Coexist with Xbox FSE / OEM shells; warn against High/Ultimate Performance on battery and ≥6–8 GB UMA pinning on 16 GB devices. |
| **Linux Enthusiast Desktops — Mutable** (Arch/**CachyOS**, Fedora/**Nobara**, Ubuntu) | Full Tier 0–2 (+ opt-in Tier 3 SP) | `/proc`, `/sys`, DRM `fdinfo`, `amdgpu` `gpu_metrics`/`power1_cap`, `xe`/`i915` `hwmon`, NVML, `cpufreq`/`amd-pstate`, `platform_profile`, `sched_ext` (`scx_lavd`, Linux 6.12+), `/dev/ntsync` (Linux 6.14+), Wayland tearing (`1.30` Nov 2022), syncobj (`1.34` Mar 2024), color-mgmt/HDR (`1.41` Feb 2025), `gamemoded`, `gamescope`, MangoHud, LACT (MIT). | X11 lacks HDR structurally; `gamescope` nested disables tearing/HDR/hw cursor; `amdgpu` OverDrive needs `ppfeaturemask` kernel boot arg; Intel `0x8086` disables `gamescope` async compute (`drm/xe/kernel#4452`). | Primary Linux target with single typed privilege broker (replacing GameMode's 6 `pkexec` spawns) and `scx_loader`/daemon conflict detection. |
| **Immutable Linux Handheld / Console OSes** (**SteamOS 3.7/3.8**, **Bazzite**, **ChimeraOS**) | Coexist / User-Space Tier 0–2 | `/home` survives atomic A/B or `rpm-ostree` updates; Steam Deck LCD/OLED specs: 4–15 W TDP, 1600 MHz GPU, 16 GB LPDDR5 (`5500`/`6400 MT/s`), 1 GB default dynamic UMA; embedded `gamescope` Gaming Mode; `hhd` on non-Deck Bazzite handhelds. | `/` and `/usr` are read-only (`steamos-readonly` / `rpm-ostree`); updates wipe Polkit/PAM edits; SteamOS QAM already owns TDP/clock/`gamescope` limits (with known `power_dpm_force_performance_level` revert-to-`auto` quirk). | User-space binary/AppImage under `~/.local/` (zero root edits); **Coexist/Advisory** in Gaming Mode; CLI + thin optional Decky IPC plugin for ChimeraOS/Deck. |
| **macOS 14–27 (Apple Silicon M1–M5)** | Advisory + Launch Companion (Tier 0–2 subset) | Native Game Mode (Sonoma 14+), Apple Games app / Game Overlay / Low Power Mode (macOS 26 Tahoe, Sep 2025), macOS 27 Golden Gate (Sep 14, 2026, Apple Silicon only; final full Rosetta 2), Metal 4 & MetalFX (`MTLFXFrameInterpolator`, `MTLFXTemporalDenoisedScaler`), `MTL_HUD_ENABLED=1` / `MTL_HUD_LOG_ENABLED=1`, `NSProcessInfo.thermalState`, `kern.memorystatus_vm_pressure_level`, `recommendedMaxWorkingSetSize`, `CGDisplaySetDisplayMode`, CrossOver 26 / DXMT / D3DMetal env presets. | **Hard OS lockouts:** SIP, Hardened Runtime, Library Validation block `.dylib` injection; zero P-core pinning (`THREAD_AFFINITY_POLICY` hint-only); `pmgr` locks clocks/voltage/TDP even with SIP off; `iogpu.wired_limit_mb` risky; App Sandbox breaks launcher workflows; `D3DMetal.framework` cannot be redistributed. | Developer ID–signed, notarized, non-sandboxed menu-bar/launcher companion; honest "No fake boosters" UI; zero `sudo` daemons, zero TCC capture requests unless user opts in. |
| **Other OSes** (Intel Macs, Android/iOS, closed consoles PS/Xbox/Switch) | **Out of Scope / Not Possible** | macOS 27 dropped Intel Mac support (`research/03` §4); mobile/console OSes lock process/driver access behind signed sandboxes. | Hardware/OS closed ecosystems; no verified desktop research scope performed. | Explicitly declare unsupported in v1 docs (keep macOS 14–26 Intel Macs read-only/advisory only if built for universal binary, untested target). |

### 4.2 Higher FPS + Smooth Frame Pacing Across "Any Game" (**Partly Possible**)
- **Facts:**
  - On clean Windows 11 systems, toggling Game Mode or HAGS individually shifts avg FPS roughly **−1% to +3%** (`research/01` §3). By contrast, an OS branch-prediction patch (**KB5041587**, Aug 2024) shifted Ryzen 7 7700X/9700X 1080p gaming by **~10–11% avg** (up to ~35% in *Gears 5*; `research/01` §2).
  - Real external wins come from fixing **actual misconfigurations**:
    - **Hybrid laptop iGPU misrouting → dGPU/MUX:** ~**9% avg** at max settings (~15% at lower settings; 20–40%+ in CPU-bound esports titles per Jarrod's Tech Sep 5, 2021; `research/08` §4.1).
    - **ReBAR / SAM disabled:** ~**3% avg** across 36 games (+20% max, minor regressions) on AMD/NVIDIA; **up to 26%+ loss** and severe stutter on Intel Arc (TechSpot; `research/04` §5).
    - **Single-channel RAM:** ~**−12% avg FPS** and **−16% 1% lows** at 1080p on Ryzen 7 9700X DDR5-6000 (TechSpot/HUB Dec 12, 2025; worse on APUs; `research/04` §6).
    - **Uncapped GPU saturation:** Capping slightly below max sustainable FPS collapses render-queue backpressure, cutting **10–30+ ms** end-to-end latency (`research/04` §7).
    - **NVIDIA App `Game Filters` left on (v11.0.0):** Caused **up to 15% FPS drop** even with zero filters active (fixed to default-off in `11.0.1`, Dec 2024; `study-notes/closed-gpu-suites.md` §1.4).
  - **Hard Wall:** Uncompiled DX12/Vulkan PSOs stall **10 ms to >300 ms** (`research/04` §3). UE5 World Partition asset-streaming traversal stutters repeat even with warm PSO caches. External tools **cannot** recompile missing engine shaders or fix single-thread CPU loops.
- **Closest Realistic Alternative:** Combine deterministic bottleneck diagnosis with targeted misconfiguration alerts, shader-cache preservation warnings (never clearing caches; noting post-driver-update first-run stutter), ASD / Steam Fossilize checks, safe caps, and background contention relief (EcoQoS / `BELOW_NORMAL` on *user-allowlisted* apps, never RAM cleaners like `EmptyWorkingSet`).

### 4.3 Tiny Background Footprint vs. "Zero Extra RAM" (**Possible** / **Not Possible** literally)
- **Facts:**
  - Verified lesson from `CX-PresentMon-2.6.1`: Upstream PresentMon 2.6.0 leaked to **~260 MB RAM and 1 full CPU core** on *Bodycam* (`GameTechDev/PresentMon#695`). After CapFrameX's stale-entry pruning fix, an **86-minute live session** held **7.7–7.9 MB RAM and 0.1% CPU** at 40 and 60 min (`study-notes/capframex.md` §6). PresentMon `v2.6.1` (Dec 4, 2026) switched idle threads from 100–250 ms polling to OS-event waits.
  - Verified zero-write-idle bugs in shipping vendor suites: NVIDIA App `11.0.9.603` `UGCTracker.json` (~5.3 MB file CRC mismatch → **30–40 min CPU + tens of GB SSD writes per launch**); AMD Adrenalin `26.11.1` / `26.12.1` idle SSD-write fixes; MangoHud `log_interval=0` calling synchronous `flush()` every frame (`study-notes/closed-gpu-suites.md`, `mangohud.md`).
  - Community **Estimates** *(unmeasured in controlled lab)* for resident suites: NVIDIA App ~300–800 MB RAM, Adrenalin `RadeonSoftware.exe` ~500–900 MB RAM, CapFrameX WPF/.NET ~150–300+ MB RAM, RTSS ~20–40 MB RAM (`study-notes/closed-gpu-suites.md`, `capframex.md`, `closed-thirdparty.md`).
- **Hard Wall:** An active process **cannot** occupy 0 bytes of RAM. On Windows, PresentMon ETW sessions also consume kernel non-paged pool (Intel `main` Dec 2026 #746 lowered initial pool from 16 MB to 2 MB, scaling up to 64 MB under load; `study-notes/capframex.md` §6).
- **Proposed Tight Budgets *(Estimates / Design Targets — Unmeasured until built)*:**
  - `frameline-daemon` steady state: **<0.5% avg / <1.0% peak CPU**, **<30 MiB private RAM target / <50 MiB hard cap**, **0 B/s idle disk I/O**, **0 MiB VRAM / 0% GPU** (when overlay off).
  - `frameline-ui`: **0 B idling** (separate on-demand process, closed when not configuring).
  - Optional **"Apply & Exit" launcher mode**: **0 B daemon RAM** during gameplay, permitted **only** for launch-scoped changes (env vars / args / `gamescope` wrapper via Unix `exec()`) or explicitly opted-in persistent settings that remain **WAL-journaled**, visible in `frameline diff`, and reversible via `Revert All` / next-launch replay (session-scoped Tier 1 OS changes such as power plan, governor, TDP clamp, EcoQoS, and CPU Sets require an active session owner and are blocked in this mode).

### 4.4 Full Customization (**Partly Possible**)
- **Hard Walls:**
  - **Ray Tracing / Path Tracing:** External tools **cannot** alter BVH build/refit frequency, PTLAS/LOD, ray count/bounces, Shader Binding Tables (SBT), inline `RayQuery`, or swap internal denoisers (SVGF/ReBLUR/NRD) — except NVIDIA's official signed **DLSS Ray Reconstruction** override on games that already implement RR (`research/08` §1.1).
  - **Upscaling & Frame Gen:** Temporal upscalers (DLSS, FSR 2/3/4, XeSS, MetalFX) and in-engine FG/MFG require engine motion vectors, depth buffers, jitter, and HUDless masks. External injection (`OptiScaler`, `dlssg-to-fsr3`, `nvngx_dlss.dll` swap) triggers anti-cheat integrity risks (`research/05`, `07`).
  - **Graphics / INI files:** UE5 shipping builds often lock `Engine.ini` overrides or apply Device Profiles afterward; stripping fog/shadows/foliage in multiplayer games can violate ToS (`research/08` §1.1).
  - **Hardware / Power / Fan / BIOS:** Consumer NVIDIA `NVAPI` hides OC/fan ordinals (`NvAPI_GPU_ClientPowerPolicies*` private); Intel Xe2/Lunar Lake iGPUs reject `ctlOverclock`; Apple Silicon `pmgr` has **zero** clock/voltage/TDP knobs; `amdgpu` OverDrive requires `amdgpu.ppfeaturemask` kernel boot edit; BIOS ReBAR / UMA carving cannot be safely automated.
- **Closest Realistic Alternative:** Full TOML per-game customization covering every **safe, public, reversible** lever: display resolution/mode, FPS cap (prioritizing Reflex/Anti-Lag 2 → in-game → driver/`gamescope -r` → opt-in RTSS), `gamescope` spatial scaling (FSR1/NIS/SGSR1/Integer), `UserGpuPreferences`/`PRIME`, Proton/Wine env vars, bounded VBIOS `[min, max]` TDP clamp (opt-in elevated), read-only RT tier detection, and Tier 3 single-player `.ini` edits with SHA-256 backup.

### 4.5 Second GPU Offload for Frame Generation (**Partly Possible**)
- **Facts (derived exact decimal GB/s = $10^9$ B/s, assuming ~88% effective DMA payload; `research/05` §9):**

| Secondary Slot Link | ~Effective Payload | 1440p 4 B/px (14.75 MB) | 1440p 8 B/px HDR (29.49 MB) | 4K 4 B/px (33.18 MB) | 4K 8 B/px HDR (66.36 MB) |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **PCIe 3.0 x4** (3.94 GB/s raw) | ~3.47 GB/s | `4.26 ms` | `8.51 ms` | `9.57 ms` | **`19.15 ms`** *(>16.67 ms @ 60 Hz!)* |
| **PCIe 4.0 x4 / 3.0 x8** (7.88 GB/s raw) | ~6.93 GB/s | `2.13 ms` | `4.25 ms` | `4.79 ms` | `9.57 ms` |
| **PCIe 4.0 x8 / 5.0 x4** (15.75 GB/s raw) | ~13.86 GB/s | `1.06 ms` | `2.13 ms` | `2.39 ms` | `4.79 ms` |

- **Facts:** Gamers Nexus (`2025-12-07`, `research/05` §9) confirmed dual-GPU LSFG relieves primary GPU contention on 99–100%-loaded cards, *but* PCIe/system-RAM bounce still adds transport latency and cannot eliminate the base-frame interpolation floor; native + Reflex/Anti-Lag always wins on latency. Legal/maturity wall: `lsfg-vk` v2.1.0 is **CC BY-NC-ND 4.0** (source-available, non-commercial, no derivatives; canonical repo `git.lsfg-vk.dev/lsfg-vk.git`) and requires proprietary `lsfg-vk.dll` (mapping legacy `Lossless.dll`) from THS's *Lossless Scaling* (`$6.99` USD, Steam App ID `993090`). Could not find a verified, mature, permissively licensed cross-platform dual-GPU FG engine; Linux projects `OpenFG` ([`sky-is-green/openfg`](https://github.com/sky-is-green/openfg), MIT, created `2026-10-30`, 5 stars) and `FrameFlux` ([`Project-BIG-official/FrameFlux`](https://github.com/Project-BIG-official/FrameFlux), LGPL-2.1, created `2026-09-06`, 3 stars) exist (`study-notes/steamtimizer.md` §1), but both are nascent and dual-GPU offload support is unverified.
- **Closest Realistic Alternative:** Build a pure **PCIe Bandwidth & Saturation Calculator** into Frameline that inspects link gen/width and warns users before saturating a slot (see configurable design estimate in `design.md` §9; community rule of thumb avoids >~40% sustained link saturation on DMI-shared lanes), plus read-only detection/launch guidance for user-owned *Lossless Scaling* or user-installed `lsfg-vk` / `OpenFG` / `FrameFlux` (zero bundling, zero copying, clear anti-cheat warning).

### 4.6 Safe Anti-Cheat Coexistence vs. Zero-Ban Guarantee (**Possible** / **Not Possible**)
- **Facts:**
  - **Oct 2023 AMD Anti-Lag+ Incident:** Adrenalin `23.10.1` detoured engine DLLs inside *Counter-Strike 2* → triggered automated **VAC bans** → pulled in `23.10.2` → replaced permanently by game-integrated **Anti-Lag 2** (preview May 23, 2024; prod `24.6.1`). Even signed first-party GPU drivers cannot safely detour game code (`research/07` §3.4, `study-notes/closed-gpu-suites.md` §2.3).
  - **Kernel Driver Liability (`RTCore64.sys`):** MSI Afterburner's driver carries 4 notable CVEs (`CVE-2019-16098` CVSS 7.8 High BYOVD, `CVE-2024-1443`, `CVE-2024-1460`, `CVE-2024-3745`) and older builds sit on Microsoft's Vulnerable Driver Blocklist / HVCI enforcement (`study-notes/closed-thirdparty.md` §3.3).
  - **CS2 Trusted Mode (VAC):** Blocks third-party DLL injection unless `-allow_third_party_software` is set (may hurt Trust Factor).
  - **Kernel Anti-Cheats:** Riot Vanguard (`vgk.sys`), EAC/EOS, BattlEye (`App 1161040` on Proton), Call of Duty Ricochet (HWID bans), EA Javelin Anticheat (renamed Apr 2025; *Apex Legends* migrated Sep 29, 2026; *BF6* Secure Boot Aug 4, 2025), Tencent ACE (HWID bans) publish **no exhaustive public overlay/tool allowlist** (*Could not find verified source*, `research/07` §2).
  - **WESP Context:** Microsoft's Windows Endpoint Security Platform (GA Ignite Nov 16–17, 2026) targets AV/EDR, **not** game anti-cheat drivers (`research/07` §3.8).
- **Hard Wall:** No third-party app can *guarantee* 0% ban risk against closed, evolving vendor heuristics.
- **Closest Realistic Alternative:** Never ship a kernel driver, never inject DLLs, never register global implicit Vulkan layers, never read/write game memory, never probe anti-cheat handles, never set `WDA_EXCLUDEFROMCAPTURE`, and enforce **fail-closed Tier 0–2 defaults** with explicit user-visible disclaimers.

### 4.7 Revertability / Crash Recovery / Zero Silent Persistence (**Possible**)
- **Facts:** `FeralInteractive/gamemode` HEAD `a74b8106` holds revert state **only in daemon RAM** (lost on `SIGKILL`), writes `initial_split_lock_mitigate` instead of `0` in `game_mode_disable_splitlock()`, clamps `IOPRIO_DONT_SET` (`-2`) to `0` in `config_get_ioprio_value()`, resets `nice`/`ioprio` blindly to `0`/`4`, and can infinite-loop in `auto_expire` when `require_supervisor=1` (`study-notes/gamemode.md` §8). `Steamtimizer`'s `Undo` only restores `lsfg-vk`'s `conf.toml`, not `localconfig.vdf` or `mangohud/*.conf` (`study-notes/steamtimizer.md` §8).
- **Hard Wall:** Changes requiring reboot (HAGS), firmware/BIOS edits (ReBAR, UMA), or sleep-triggered driver resets cannot be atomically rolled back mid-session.
- **Realistic Solution:** Persist every mutation through a **fsynced WAL transactional journal** (see `design.md` §8), refuse reboot/BIOS edits, invalidate cached GPU profiles on driver-version change, and run `frameline revert --all` automatically on uninstall.

---

## 5. Cross-Doc Reconciliations & Explicitly Unverified Gaps

### Reconciled Notes (from Verification `#55` & `#60`)
1. **`lsfg-vk`:** Canonical repo is `https://git.lsfg-vk.dev/lsfg-vk.git` (migrated off `github.com/PancakeTAS/lsfg-vk` ~Aug 2026), **v2.1.0** (`c75507c6`, Dec 21, 2026). Parses **`lsfg-vk.dll`** (mapping legacy `Lossless.dll` / `LosslessScaling.dll` via `fixDllPath()`). License is **CC BY-NC-ND 4.0** (v1 was MIT; briefly GPLv3) with an **MIT exception** in `lsfg-vk-layer/include/lsfg-vk-layer/api.h`. Cannot embed or redistribute.
2. **NVIDIA Smooth Motion RTX 40 rollout:** Preview branch **`590.26`** (July 2025) preceded public **Game Ready Driver `581.08` WHQL** (**Aug 19, 2025**, alongside NVIDIA App `11.0.5`).
3. **`CapFrameX` v1.9.3.3** (`46f76326`, Dec 23, 2026, `.NET 11`, bundles `CX-PresentMon-2.6.1-x64.exe` MIT): `LICENSE` still mentions `WinRing0`, though zero `WinRing0` occurrences remain in `source/LibreHardwareMonitorLib/**/*.cs` (migrated to **PawnIO 2.x**, MPL-2.0). `CapFrameX.OSD` is private prebuilt Certum-signed binaries (~17.1 MB combined; license terms not in public repo).
4. **Reflex auto-cap formula (`research/04` §7):** `Hz - (Hz² / 3600)` evaluates exactly to **`138.24` / `224` / `324` FPS** at 144/240/360 Hz; empirically observed driver caps of ~`138` / ~`225` / ~`327` FPS reflect panel exact refresh rates and driver rounding.
5. **Wayland tearing protocol (`research/02` §7):** `wp_tearing_control_manager_v1` shipped in **`wayland-protocols` 1.30** (Nov 21, 2022), not 1.31 (`fractional-scale-v1`).
6. **Vendor SDK metadata discrepancies flagged for build-time verification:**
   - `NVIDIA/nvapi`: `research/01` notes MIT on public repo libs; `study-notes/closed-gpu-suites.md` records GitHub SPDX `NOASSERTION` (NVIDIA SDK EULA). Check the verbatim `LICENSE` file before vendoring any header.
   - `ADLX v2.0`: `research/01` cites `Sep 16, 2026`; `study-notes/closed-gpu-suites.md` cites GitHub release publish `2026-12-09`. Confirm exact tag/commit when pinning.
   - `GameMode v1.8.2`: release tag dated `Aug 19, 2024` (`06-tools-licenses.md`); cloned HEAD `a74b8106` dated `2026-06-15` still declares `1.8.2` (`study-notes/gamemode.md`).

### Explicit Verification Gaps ("Could Not Find Verified Source" / Unmeasured)
- Controlled cross-game OSLTT/LDAT millisecond tables for **DLSS 4.5 6X Dynamic MFG**, **FSR Redstone ML FG + Anti-Lag 2**, **XeSS 3 4× MFG**, **AFMF 2.1**, **Smooth Motion**, **`lsfg-vk` v2.1.0**, and **Apple `MTLFXFrameInterpolator`**.
- Controlled per-resolution isolated VRAM MB tables for DLSS 4.5 6X MFG, FSR 4/4.1 ML FG, XeSS 3 MFG, and MetalFX Frame Interpolation.
- Standardized cross-vendor RAM/CPU/VRAM lab benchmark comparing **NVIDIA App `11.0.9`** vs **Adrenalin `26.12.1`** vs **IGS `32.0.101.9261`** vs **CapFrameX `1.9.3.3`**, **MangoHud**, **gamescope**, and **GameMode** on identical hardware.
- Raw extracted ms CSV rows from `CptTombstone/back-porch` `dataset-v1.0.0` (LSFG 4, Dec 18, 2026) and Gamers Nexus dual-GPU LSFG video (Dec 7, 2025).
- Controlled cross-distro FPS benchmark (SteamOS vs Bazzite vs ChimeraOS vs CachyOS `scx_lavd` vs Nobara) and Valve Proton `11.0-3` default-on `ntsync` status without env var.
- Official Apple standalone branding page for "Metal 4.1", canonical Rosetta 2 deprecation URL, and `powermetrics` CPU% curve vs `-i` interval.
- Exact Frameline runtime footprint numbers (all budgets in §4.3 are **Estimates / targets** until prototyped and measured).
- Verbatim EULAs for RTSS/Afterburner, Bitsum Process Lasso, THS Lossless Scaling, and Intel IGCL; legal review recommended prior to any commercial distribution.

---

## 6. Summary Matrix: Facts vs. Estimates vs. Opinions

| Category | Claims in This Document |
| :--- | :--- |
| **Facts** | Nyquist-Shannon sampling reduction (`25%` pixels at `s=2.0×`); causal interpolation floor ($\Delta L_{\text{wait}} \ge T_{\text{base}}$); PCIe 3.0 x4–4.0 x8 raw framebuffer serialization math (`19.15 ms` @ 4K FP16 HDR); DLSS 4.5 ~12% non-FP8 RTX 20/30 tax; LSFG 4 +60% first-frame cost; Reflex 2 launch Dec 10, 2026 & Smooth Motion `581.08`/`590.26`; Anti-Lag+ Oct 2023 CS2 VAC bans; `RTCore64.sys` CVEs (`CVE-2019-16098`, `CVE-2024-1443/1460/3745`); GameMode `a74b8106` bugs; `lsfg-vk` v2.1.0 CC BY-NC-ND 4.0 + `lsfg-vk.dll`; CapFrameX v1.9.3.3 `.NET 11` / `PawnIO` / `CX-PresentMon` 86-min `7.7–7.9 MB` & `0.1%` CPU / RTX 5090 `~0.5 ms` contention; NVIDIA `UGCTracker.json` & AMD `26.11.1`/`26.12.1` idle SSD-write bugs & `Game Filters` up to 15% hit; KB5041587, Jarrod's Tech ~9% MUX, ReBAR ~3% avg / Arc >26% drop, TechSpot single-channel −12%/−16%; Steam Deck specs; macOS SIP/Hardened Runtime/`pmgr`/macOS 27; `wayland-protocols` 1.30/1.34/1.41; `ntsync` 6.14, `sched_ext` 6.12, `gamescope` kernel >= 6.8 explicit sync; Reflex `138.24/224/324` vs ~`138/~225/~327`; WESP GA Nov 2026. |
| **Estimates** | Frameline daemon budgets (`<0.5%`/`<1.0%` CPU, `<30`/`<50 MiB` RAM, `0 B/s` idle disk, `0 MiB` VRAM); community RAM estimates for NVIDIA App (~300–800 MB), Adrenalin (~500–900 MB), CapFrameX (~150–300+ MB), RTSS (~20–40 MB); ~0–3% OS toggle FPS deltas; `gamescope` nested ~1-frame lag; Rosetta 2 ~5–15% CPU translation range; ~40% DMI-shared PCIe link saturation rule of thumb. |
| **Opinions** | All verdict scopes for Frameline v1, trade-off framing, SteamOS Coexist/Advisory posture, macOS non-sandboxed companion scope, rejection of DLL injection/RAM cleaners/custom kernel drivers/automated BIOS edits, and Apache-2.0 legal boundary. |

---

## 7. Key Verified References (All Accessed `2026-12-29`)

- **Internal Verified Dossiers:** `research/01-windows.md`, `02-linux-steamos.md`, `03-macos.md`, `04-frame-pacing.md`, `05-upscaling-fg.md`, `06-tools-licenses.md`, `07-safety-anticheat.md`, `08-rt-hardware.md`, `09-measurement.md`; `study-notes/capframex.md`, `gamemode.md`, `gamescope.md`, `mangohud.md`, `lsfg-vk.md`, `steamtimizer.md`, `closed-thirdparty.md`, `closed-gpu-suites.md`.
- **Selected Primary URLs:**
  - Intel PresentMon (`v2.6.1`, MIT, `2026-12-04`): https://github.com/GameTechDev/PresentMon/releases/tag/v2.6.1
  - CapFrameX (`v1.9.3.3`, `46f76326`, MIT, `2026-12-23`): https://github.com/CXWorld/CapFrameX
  - Feral GameMode (`a74b8106`, `v1.8.2`, BSD-3-Clause): https://github.com/FeralInteractive/gamemode/commit/a74b8106a2236d1f2696aa44c93bc4c8ef13b42e
  - Valve `gamescope` (`7b1e43e0`, BSD-2/BSD-3/MIT, `2026-12-22`): https://github.com/ValveSoftware/gamescope/tree/7b1e43e0d713808195b561b1544a9c37ad6ad2a0
  - MangoHud (`bfb68085`, `v0.8.5-rc1`, MIT, `2026-12-28`): https://github.com/flightlessmango/MangoHud
  - `lsfg-vk` canonical site & CC BY-NC-ND 4.0 post: https://lsfg-vk.dev/blog/important-changes-to-lsfg-vk/ (`git.lsfg-vk.dev/lsfg-vk.git`, `v2.1.0`, `2026-12-21`)
  - Lossless Scaling LSFG 4 (`2026-12-18`): https://store.steampowered.com/news/app/993090/view/364392227660628556 and https://steamdb.info/patchnotes/19655272/
  - Steamtimizer (`81a79ef9`, GPL-3.0-only, `2026-12-11`): https://github.com/CyrixJD115/Steamtimizer
  - NVIDIA DLSS 4.5 / Dynamic MFG / Reflex 2 / RTX 40 Smooth Motion (`581.08`, Aug 19, 2025): https://www.nvidia.com/en-us/geforce/news/nvidia-app-global-dlss-overrides-rtx-40-series-smooth-motion/ | https://www.nvidia.com/en-us/geforce/news/reflex-2-frame-warp-available-now-in-the-finals/ | https://www.computerbase.de/artikel/grafikkarten/nvidia-dlss-4-5-super-resolution-test.95687/seite-3
  - AMD Adrenalin `26.12.1` (`2026-12-16`) & Anti-Lag+ `23.10.2` (Oct 2023): https://www.amd.com/en/resources/support-articles/release-notes/RN-RAD-WIN-26-12-1.html | https://www.amd.com/en/resources/support-articles/release-notes/RN-RAD-WIN-23-10-2.html | https://github.com/GPUOpen-LibrariesAndSDKs/ADLX
  - Intel XeSS `v3.0.2` & IGCL: https://github.com/intel/xess/releases/tag/v3.0.2 | https://intel.github.io/drivers.gpu.control-library/
  - Valve CS2 Trusted Mode & BattlEye FAQ: https://help.steampowered.com/en/faqs/view/09A0-4879-4353-EF95 | https://www.battleye.com/support/faq/
  - `RTCore64.sys` CVEs: https://nvd.nist.gov/vuln/detail/CVE-2019-16098 | https://nvd.nist.gov/vuln/detail/CVE-2024-1443 | https://nvd.nist.gov/vuln/detail/CVE-2024-1460 | https://nvd.nist.gov/vuln/detail/CVE-2024-3745
  - Gamers Nexus Dual-GPU LSFG (`2025-12-07`): https://www.youtube.com/watch?v=GDvfIbRIb3U
  - Jarrod's Tech MUX Switch (`2021-09-05`): https://jarrods.tech/what-is-a-mux-switch-for-gaming-laptops/
  - Steam Deck Tech Specs: https://www.steamdeck.com/en/tech
  - Apple Game Mode / SIP / Metal 4 / Power Modes: https://support.apple.com/en-us/105118 | https://support.apple.com/en-us/HT204899 | https://support.apple.com/en-us/HT212852 | https://developer.apple.com/documentation/Metal/understanding-the-metal-4-core-api

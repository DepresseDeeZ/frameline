# Closed GPU Vendor Suites Study: NVIDIA App, AMD Software: Adrenalin Edition, and Intel Arc Control / Intel Graphics Software

> **Research Date / Access Date:** 2026-12-29
> **Scope:** Outside-study research (no source code available for the vendor companion suites) from primary sources — official NVIDIA, AMD, and Intel pages/release notes, official vendor SDK GitHub repositories (`NVIDIA/nvapi`, `GPUOpen-LibrariesAndSDKs/ADLX`, `AGS_SDK`, `AMF`, `intel/drivers.gpu.control-library`, `intel/xess`, `GameTechDev/PresentMon`), plus reputable hardware press testing (`Tom's Hardware`, `TechPowerUp`, `TechSpot`, `NotebookCheck`, `VideoCardz`, `Overclock3D`) for third-party overhead and latency benchmarks.
> **Note on Epistemic Hygiene:** Every section explicitly separates **Facts**, **Estimates**, and **Opinions**, and every architectural detail is marked **KNOWN** (publicly documented/cited) vs **UNKNOWN** (proprietary/undocumented). Unverified metrics, driver details, or missing standardized lab benchmarks are explicitly marked `"Could not find verified source"` or `"Unmeasured"`. No closed binaries are reverse-engineered or copied, and no anti-cheat bypasses are recommended.
> **Note on Automated Access Limits & URLs:** Direct HTTP verification on 2026-12-29 returned `200` for key vendor docs (`nvidia.com`, `docs.nvidia.com`, `amd.com` release notes, `gpuopen.com/adlx/`, `intel.github.io/drivers.gpu.control-library/`) and GitHub REST APIs (`api.github.com`). Several sites (`intel.com` download portal returned `403`; `techpowerup.com` returned `405`; `gpuopen.com/ags/` returned `404`) blocked automated non-browser checks or moved paths. Where a press claim was retrieved via `search_web` indexing (which exposes HTTP redirect wrappers rather than direct slugs), the source outlet, article topic, and date are cited without fabricating unverified article URL slugs.

---

## Executive Comparison Matrix

| Attribute | NVIDIA App | AMD Software: Adrenalin Edition | Intel Arc Control → Intel Graphics Software |
| :--- | :--- | :--- | :--- |
| **Vendor / License** | NVIDIA; proprietary closed-source freeware bundled with Game Ready / Studio drivers | AMD; proprietary closed-source freeware bundled with Radeon drivers (`Driver Only` option exists) | Intel; proprietary closed-source freeware bundled inside Intel Graphics Driver packages |
| **Latest Version (late 2026)** | **v11.0.9** branch (e.g., `11.0.9.251` Sep 3, 2026; `11.0.9.565` / `.585` / `.603` late 2026) | **Adrenalin 26.12.1** (2026-12-16); prior `26.11.1`/`26.11.2` (Nov 2026), `26.10.1` (2026-10-20) | **Intel Graphics Software** bundled with **Driver 32.0.101.9261 WHQL** (2026-12-11; Arc Installer `1.0.1386.3`). **Intel Arc Control is EOL** (replaced Dec 2024 with `32.0.101.6325`) |
| **OS Support** | **Windows 10** (64-bit, v1809+) & **Windows 11**; driver `551.52+` *(no native Linux/macOS equivalent)* | **Windows 10** (64-bit) & **Windows 11** *(Linux uses open Mesa/RADV + separate ROCm/AMDGPU tooling, not Adrenalin UI)* | **Windows 10** (64-bit, v2004+) & **Windows 11** (v21H2+); requires **.NET Runtime 8+** *(Linux uses Mesa/ANV + kernel `xe`/`i915`)* |
| **Public Control SDK** | [`NVAPI`](https://github.com/NVIDIA/nvapi) (`R620-Developer SDK`, 2026-11-10) + DRS; license `NOASSERTION` (NVIDIA SDK EULA) | [`ADLX v2.0`](https://github.com/GPUOpen-LibrariesAndSDKs/ADLX) (MIT, 2026-12-09) & [`AGS v6.3.1`](https://github.com/GPUOpen-LibrariesAndSDKs/AGS_SDK) (MIT, 2026-05-27) | [`IGCL`](https://intel.github.io/drivers.gpu.control-library/) (pushed 2026-10-28; repo license `NOASSERTION`) |
| **Public Media / Capture SDK** | Capture SDK / NVFBC (deprecated on consumer Windows; Linux supported) + NVENC | [`AMF v1.5.3`](https://github.com/GPUOpen-LibrariesAndSDKs/AMF) (2026-09-29; `AMFDisplayCapture` + VCN) | Intel oneVPL (`21.0.2.17` in Dec 2026 pkg) / QuickSync Video; Media SDK `21.0.1.35` |
| **Performance Telemetry Engine** | Built-in `Alt+R` overlay + FrameView SDK (ETW/PresentMon-derived; PC Latency / Render Latency / 1% Low / CPU stats in `11.0.9`) | Built-in `Ctrl+Shift+O` driver overlay (only built-in tool seeing AFMF interpolated frames accurately) | [`PresentMon v2.6.1`](https://github.com/GameTechDev/PresentMon/releases/tag/v2.6.1) (MIT, 2026-12-04) — ETW + GPU Busy + Display Latency |
| **Low-Latency Tech** | **Reflex** + **Reflex 2 (Frame Warp)** (launched 2026-12-10 in *THE FINALS*, RTX 20+) | **Anti-Lag** (driver) + **Anti-Lag 2** (engine-integrated SDK; replaced Anti-Lag+ after Oct 2023 VAC bans) | **XeLL** (*Xe Low Latency*; `1.3.2.10` in [`XeSS SDK v3.0.2`](https://github.com/intel/xess/releases/tag/v3.0.2), 2026-07-24) |
| **Driver-Level Frame Gen** | **Smooth Motion** (RTX 50 launch; RTX 40 via App `11.0.5` + driver `581.08` WHQL, DX11/12/Vulkan) | **AFMF 2** (2024) → **AFMF 2.1** (`25.3.1`, Mar 2025; DX11/12, Vulkan, OpenGL) | None documented at driver level (game-integrated **XeSS-FG** via XeSS 2 / 2.1 / 3 SDK) |
| **Headline Upscaler Override** | **Global & per-app DLSS Override** (Super Resolution, Ray Reconstruction incl. DLSS 4.5 in `11.0.9`, Multi Frame Gen) | **FSR 4 / 4.1** controls (RDNA 4 launch → expanded to RDNA 3 / Ryzen AI in `26.6.2` & `26.10.1`) | Game-integrated **XeSS 2 / 2.1 / 3** (`v3.0.2`); no universal driver-wide DLL override verified |
| **Notable Measured Overhead / Risks** | **Game Filters** caused **up to 15% FPS drop** (Dec 2024; defaulted off in `11.0.1`); `UGCTracker.json` CRC re-index SSD-write/high-CPU bug (`11.0.9.603`) | Historical **Anti-Lag+** DLL detouring caused **VAC bans** in *CS2* (Oct 2023); `26.11.1`/`26.12.1` fixed idle SSD-write bugs & kernel mem leak | `.NET 8` UI footprint; multi-profile UI crashes & Shared GPU memory readout bugs tracked in driver notes; sparse third-party RAM/CPU labs |

---

## 1. NVIDIA App

### 1.1 Overview, OS Support, and Version Status (Late 2026)

**Facts:**
- **What it does:** NVIDIA's unified Windows GPU control center that merges and replaces **GeForce Experience** and progressively migrates legacy **NVIDIA Control Panel** settings (3D settings, Display/G-SYNC, Advanced Optimus, Surround, Video, Driver Updates, Game Optimization, ShadowPlay capture/recording, Overlay, DLSS Overrides, Smooth Motion, per-app Resizable BAR, and Project G-Assist) ([NVIDIA App official page](https://www.nvidia.com/en-us/software/nvidia-app/), HTTP `200` on 2026-12-29; `search_web` 2026-12-29).
- **OS & System Requirements** (verified via `search_web` 2026-12-29; Overclockers UK / NVIDIA App specs):
  - **OS:** Windows 11 (all editions) or Windows 10 (64-bit, version 1809 or higher).
  - **GPU:** GeForce RTX (20, 30, 40, 50 series), GTX series, or Quadro/RTX desktop & laptop GPUs (feature-gated; e.g., Smooth Motion requires RTX 40/50; Multi Frame Generation requires RTX 50; Project G-Assist requires RTX with 6 GB+ VRAM).
  - **Driver:** GeForce Driver `551.52` or later.
  - **Minimum CPU / RAM / Disk:** Intel Pentium G / Core i3+ or AMD FX / Ryzen 3+; **2 GB RAM**; **~600 MB disk space**.
- **Version Timeline (2024–2026, Facts):**
  - **v11.0.1 (Dec 2024):** Changed **Game Filters** default to **off** after independent testing exposed up to a 15% FPS hit (`search_web` 2026-12-29, Tom's Hardware & TechPowerUp).
  - **v11.0.2 (Early 2025):** Added DLSS Multi Frame Generation controls (RTX 50), Transformer model overrides for DLSS Super Resolution / Ray Reconstruction, Display/G-SYNC & Advanced Optimus migration (`search_web` 2026-12-29).
  - **v11.0.5 (Mid 2025):** Added **Global DLSS Override**, expanded **NVIDIA Smooth Motion** to **GeForce RTX 40 Series** (note cross-doc release-branch nuance: Game Ready `581.08` WHQL, Aug 2025, vs earlier `590.26` preview branch — see board verification note #55), expanded Project G-Assist (30% lighter memory model), and migrated legacy 3D settings (AF, AA, MFAA, PhysX, Max Frame Rate) & Surround (`search_web` 2026-12-29).
  - **v11.0.9 branch (Sep–late 2026):** Released starting around **Sep 3, 2026** (`11.0.9.251`), with later builds **`11.0.9.565`**, **`11.0.9.585`**, and **`11.0.9.603`** across Oct–late 2026. Added **DLSS 4.5 Ray Reconstruction** model preset overrides, **per-app Resizable BAR** controls, expanded `Alt+R` overlay CPU metrics (CPU temp, clock, power), RTX Video HDR slider fix, and local **MCP (Model Context Protocol)** server integration ("Connect Agents & Apps") (`search_web` 2026-12-29: NVIDIA release pages, VideoCardz, Overclock3D, TweakTown, TechPowerUp).
  - **Legacy Control Panel status:** Classic NVIDIA Control Panel retirement from Game Ready / Studio driver bundles progressed into the `11.0` cycle (`search_web` 2026-12-29, WindowsForum).
  - **NVIDIA Reflex 2 (Frame Warp):** Launched **December 10, 2026** (debuting in *THE FINALS*), supported on **all GeForce RTX 20+ GPUs** (and RTX Spark systems); incompatible with simultaneous DLSS Frame Generation at launch (`search_web` 2026-12-29: NotebookCheck, Tom's Hardware, PC Gamer, Back2Gaming).

### 1.2 Architecture & Modules (**KNOWN** vs **UNKNOWN**)

| Module / Feature | Status | Details (Publicly Documented vs Proprietary) |
| :--- | :--- | :--- |
| **Driver Settings (DRS) & App Profiles** | **KNOWN (API)** / **UNKNOWN (internals)** | Exposed publicly via [`NVAPI`](https://docs.nvidia.com/nvapi/) (HTTP `200`, 2026-12-29; [`NVIDIA/nvapi`](https://github.com/NVIDIA/nvapi) commit `R620-Developer SDK`, `2026-11-10`). DRS stores global and per-executable 3D profile flags (including Max Frame Rate, Low Latency, ReBAR overrides). Full undocumented setting IDs and internal driver-profile DB format/matching heuristics remain **UNKNOWN / Proprietary**. |
| **Overlay & ShadowPlay UI/Services** | **KNOWN (partial)** / **UNKNOWN (internals)** | Runs background helper/container processes and an in-game overlay (`Alt+Z` / `Alt+R`) plus gallery indexing (`%LOCALAPPDATA%\NVIDIA Corporation\NVIDIA Overlay\UGCTracker.json`, log `CxNative_NVIDIA Overlay.log`). Exact process IPC protocol, CEF/browser rendering stack internals, and compositor injection design are **UNKNOWN / Proprietary**. |
| **FrameView / Telemetry Backend** | **KNOWN (partial)** | NVIDIA FrameView and the Overlay report FPS, 1% lows, Render Latency, PC Latency (via Reflex markers), GPU/CPU temp/clock/power, and DLSS/Smooth Motion status. FrameView uses ETW/PresentMon-derived presentation tracking plus NVAPI power/clock polling. Exact closed-source `FrameViewSDK` internals for current late-2026 `11.0.9` builds are **UNKNOWN** (GitHub `NVIDIA/FrameViewSDK` query returned empty on 2026-12-29). |
| **DLSS Override System** | **KNOWN (behavior)** / **UNKNOWN (mechanism)** | Allows global or per-app replacement of compatible games' DLSS Super Resolution / Ray Reconstruction / Frame Generation models & presets (e.g., Preset J/K, DLSS 4.5 Ray Reconstruction). Exact runtime interception/DLL swap/verification allowlist mechanism used by the driver is **UNKNOWN / Proprietary**. |
| **Smooth Motion (Driver FG)** | **KNOWN (behavior)** / **UNKNOWN (model)** | Driver-level AI frame interpolation for DX11, DX12, and Vulkan titles without native FG on RTX 40/50 series; automatically engages a low-latency mode to curb queue bloat. Neural network architecture, optical-flow vs tensor-core kernel schedule, and exact presentation sync timing are **UNKNOWN / Proprietary**. |
| **Reflex & Reflex 2 (Frame Warp)** | **KNOWN (concept)** / **UNKNOWN (internals)** | Reflex 1 synchronizes CPU/GPU render queues via in-game SDK markers. Reflex 2 adds **Frame Warp**, resampling latest mouse/controller pose just before scanout, reprojecting the rendered frame, and running predictive inpainting for newly exposed disocclusion gaps (`search_web` 2026-12-29). Exact inpainting network and driver-to-display scanout scheduling code are **UNKNOWN / Proprietary**. |
| **Game Filters / Photo Mode (Ansel/Freestyle)** | **KNOWN (surface)** / **UNKNOWN (hook)** | Toggleable post-processing filter & photo-mode pipeline inside the Overlay. Exact render-stage intercept and why enabling the toggle degraded FPS even with zero active filters are **UNKNOWN / Proprietary**. |
| **MCP Integration (`11.0.9`)** | **KNOWN (surface)** | Local Model Context Protocol server menu ("Connect Agents & Apps") enabling local AI tools to interface with app settings (`search_web` 2026-12-29). Exact exposed tool schema was **Could not find verified source**. |
| **Project G-Assist** | **KNOWN (surface)** | Local on-device RTX AI assistant (6 GB+ VRAM; 30% lighter model in `11.0.5`) for tuning and notebook power controls (`Battery Boost`, `Whisper Mode`). Exact model weights and quantization format are **UNKNOWN / Proprietary**. |

### 1.3 How It Hooks into Games, Captures/Presents Frames, and Measures Performance

**Facts:**
- **Frame Capture (ShadowPlay / NVFBC):**
  - Historically, **NVFBC** (NVIDIA Framebuffer Capture, part of NVIDIA Capture SDK) read directly from the GPU front buffer / display head asynchronously without graphics API injection, feeding **NVENC** in VRAM (`search_web` 2026-12-29).
  - **Windows restriction:** NVIDIA formally deprecated NVFBC on consumer GeForce Windows 10/11 (restricting official driver support to workstation/server Quadro/Tesla/GRID, while keeping Linux Capture SDK active with PipeWire/Vulkan support). Exact modern consumer Windows capture fallback path (DWM/DXGI Desktop Duplication vs WGC vs private driver surface grab) is **UNKNOWN / Proprietary** *(Could not find verified official public NVIDIA documentation detailing consumer ShadowPlay's exact Windows 11 capture API path)*.
- **Overlay & Filter Hooking:** Injects/composites an overlay layer (`Alt+Z` / `Alt+R`) and optional Freestyle/Ansel shader hooks into supported games. Exact DXGI/Vulkan/OpenGL hook mechanism vs OS-level compositor overlay plane usage is **UNKNOWN / Proprietary**.
- **Performance Measurement:**
  - Measures **average FPS**, **1% Low FPS**, **Render Latency**, **PC Latency** (system latency when game/driver exposes Reflex markers), **GPU utilization/temp/clock/power**, and (added quietly in `11.0.9`) **CPU temp, clock, and power**.
  - Also displays active **DLSS override** and **Smooth Motion** state indicators (`search_web` 2026-12-29).
  - Underlying Windows frame-timing relies on presentation timestamps (ETW/PresentMon-style) plus Reflex SDK latency markers and NVAPI hardware counters; exact closed driver telemetry pipeline is **UNKNOWN**.

### 1.4 Resource Cost (CPU, GPU, VRAM, RAM)

- **Game Filters / Photo Mode FPS Impact — Facts (independent benchmarks, Dec 2024):**
  - *Tom's Hardware* and *Hardware Unboxed* (Dec 2024; `search_web` 2026-12-29) benchmarked the NVIDIA App across titles including *Baldur's Gate 3*, *Black Myth: Wukong*, *Microsoft Flight Simulator 2024*, and *S.T.A.L.K.E.R. 2*.
  - Average frame rate drops reached **up to 15%** with **Game Filters and Photo Mode** enabled — **even when no filters were actively applied**.
  - NVIDIA confirmed the behavior and shipped **v11.0.1 (Dec 2024)** defaulting Game Filters to **off** (`Settings > Features > Overlay > Game Filters and Photo Mode`).
  - *Limit:* Specific per-game FPS tables from the original Tom's Hardware / Hardware Unboxed runs were not retrieved directly (automated `404`/`405` access limits on 2026-12-29); exact per-game delta percentages beyond the confirmed `"up to 15%"` headline are **Could not find verified source**.
- **Gallery Re-Indexing CPU & SSD-Write Bug (`11.0.9.603`) — Facts (community/press diagnostics, late 2026):**
  - TechPowerUp, Tom's Hardware, TechSpot, NotebookCheck (`search_web` 2026-12-29) reported a CRC checksum mismatch bug in `UGCTracker.json` (~5.3 MB index file in `%LOCALAPPDATA%\NVIDIA Corporation\NVIDIA Overlay\`), caused by computing folder CRC twice ~0.4 s apart after taking a screenshot.
  - On restart, the Overlay re-indexes the entire screenshot gallery from scratch: users with tens of thousands of screenshots observed **30–40 minutes of elevated CPU usage** and **tens of GB of repeated SSD writes per launch** (rewriting the index tens of thousands of times).
- **Idle RAM Footprint — Estimates (community-reported; no standardized multi-outlet lab benchmark found):**
  - Typically **~300 MB to 800 MB RAM** depending on active Overlay/Instant Replay/telemetry features, with occasional isolated community reports of overlay memory leaks during long sessions (`search_web` 2026-12-29). *Status: Unmeasured in controlled lab testing.*
- **Idle CPU Footprint — Estimates:**
  - Normally **<1%** when healthy and idle, rising to sustained multi-minute spikes during the `UGCTracker.json` bug above or active capture. *Status: Unmeasured in controlled lab testing.*
- **Overlay VRAM Cost (excluding filters/Project G-Assist) — Unmeasured:**
  - *Could not find verified source* for standardized VRAM overhead measurements of the `11.0.9` Overlay alone or Smooth Motion's VRAM buffer cost across resolutions.
- **Smooth Motion GPU Core Cost — Unmeasured:**
  - *Could not find verified source* for standardized controlled single-GPU frame-time/ms cost tables isolating Smooth Motion compute overhead on RTX 40 vs RTX 50. (By physics/architecture, generating interpolated frames consumes GPU shader/tensor time and reduces base native FPS when GPU-bound.)

### 1.5 Latency Cost

- **NVIDIA Reflex 2 (Frame Warp) — Facts (Dec 10, 2026 launch + early tests):**
  - NVIDIA's official launch figure for *THE FINALS* claims **up to 74% reduction in PC latency** (specifically camera-rotation / mouse-look latency, not click-to-shot projectile latency) under GPU-bound RTX testing (`search_web` 2026-12-29: PC Gamer, NotebookCheck, Back2Gaming).
  - Independent early analyses cited via `search_web` (2026-12-29) measured end-to-end reductions roughly in the **35%–54%** range across tested RTX 40/50 1080p configurations, and **~21%** even in CPU-bound scenarios where queue-only Reflex 1 loses leverage. *Limit: Standardized multi-game millisecond tables were not yet widely published as of 2026-12-29; exact raw ms values per GPU tier marked `"Could not find verified source"`.*
- **NVIDIA Smooth Motion — Facts (qualitative) / Unmeasured (ms table):**
  - Automatically forces a driver low-latency mode when enabled, but player input still samples only on **real (native) frames**. If GPU contention lowers native FPS (e.g., 100 → 80 FPS), real input responsiveness degrades to the slower base frame rate plus interpolation delay (`search_web` 2026-12-29).
  - *Could not find verified source* for standardized absolute-ms OSLTT/LDAT latency tables comparing native vs Smooth Motion across RTX 40/50 GPUs.
- **NVIDIA App Overlay / Game Filters Latency — Unmeasured:**
  - Basic Overlay (`Alt+R` without Game Filters) is commonly estimated at negligible-to-small impact (**1–3% FPS**, occasional frame-pacing sensitivity on sensitive APIs), whereas Game Filters inflicted up to 15% FPS loss. *Status: Controlled LDAT/OSLTT millisecond delta isolating Overlay-on vs Overlay-off alone — Could not find verified source.*

### 1.6 Strengths & Weaknesses

- **Strengths:**
  - *Fact:* Broadest first-party stack on Windows: DRS profiles, DLSS 4.5 model overrides, Smooth Motion (RTX 40/50), Reflex 2 Frame Warp (RTX 20+), NVENC capture, per-app ReBAR, and native telemetry in one driver-aligned UI.
  - *Fact:* Mature, publicly documented control API (`NVAPI` / DRS) kept current (`R620-Developer SDK`, Nov 2026).
  - *Opinion:* Global DLSS preset overrides and Reflex 2 give NVIDIA the strongest image-quality and latency differentiation among closed vendor suites when running supported RTX hardware.
- **Weaknesses:**
  - *Fact:* Windows-only and NVIDIA-only; closed proprietary internals limit transparency and auditability.
  - *Fact:* Track record of non-trivial background regressions (Game Filters up to 15% FPS hit even while unused; `UGCTracker.json` CRC SSD-write/CPU bug in `11.0.9.603`; occasional memory-leak reports).
  - *Fact:* Feature fragmentation by GPU generation (Smooth Motion RTX 40+, MFG RTX 50+) and Reflex 2 launch incompatibility with DLSS FG.
  - *Opinion:* Growing feature creep (AI assistant G-Assist, local MCP server, gallery indexer) moves it further away from a lean, zero-bloat performance utility.

---

## 2. AMD Software: Adrenalin Edition

### 2.1 Overview, OS Support, and Version Status (Late 2026)

**Facts:**
- **What it does:** AMD's unified Windows control suite bundling display/color/FreeSync management, per-game graphics profiles (`HYPR-RX`), **AFMF 2/2.1** driver frame generation, **FSR 4/4.1** controls, **Radeon Anti-Lag / Anti-Lag 2**, **Radeon Chill** (power-saving/low-latency FPS cap), WattMan/Performance Tuning (OC/undervolt/fan curves), ReLive recording/streaming, and the `Ctrl+Shift+O` performance overlay ([AMD AFMF page](https://www.amd.com/en/products/software/adrenalin/afmf.html), HTTP `200`, 2026-12-29). Supports a **"Driver Only"** install mode omitting `RadeonSoftware.exe` UI/services.
- **OS Support:** **Windows 10** (64-bit) and **Windows 11** (`search_web` 2026-12-29; note Linux Radeon users use open Mesa/RADV/amdgpu stack, not Adrenalin Edition).
- **Key Version Timeline (2023–2026, Facts):**
  - **Adrenalin 23.10.2 (Oct 2023):** Emergency update disabling **Anti-Lag+** driver DLL detouring after it triggered **VAC bans** in *Counter-Strike 2* ([RN-RAD-WIN-23-10-2](https://www.amd.com/en/resources/support-articles/release-notes/RN-RAD-WIN-23-10-2.html), HTTP `200`, 2026-12-29; `search_web` 2026-12-29: Engadget, Igor's LAB, Valve warning).
  - **Adrenalin 24.9.1 (Sep 2024):** Promoted **AFMF 2** into mainstream driver branch ([RN-RAD-WIN-24-9-1](https://www.amd.com/en/resources/support-articles/release-notes/RN-RAD-WIN-24-9-1.html), HTTP `200`, 2026-12-29).
  - **Adrenalin 25.3.1 (Mar 2025):** Introduced **AFMF 2.1** (improved temporal tracking, reduced ghosting/stutter, DX11/12/Vulkan/OpenGL, borderless fullscreen on RDNA 3+) ([RN-RAD-WIN-25-3-1](https://www.amd.com/en/resources/support-articles/release-notes/RN-RAD-WIN-25-3-1.html), HTTP `200`, 2026-12-29; `search_web` 2026-12-29).
  - **Adrenalin 26.6.2 (Mid 2026) → 26.10.1 (2026-10-20):** Expanded ML-driven **FSR 4 / FSR Upscaling 4.1** beyond RDNA 4 (RX 9000 series) to **Radeon RX 7000 (RDNA 3)** and select Ryzen AI platforms; `26.10.1` packaged driver `26.20.15.07` (Windows Driver Store `32.0.32015.7029`) (`search_web` 2026-12-29, AMD release notes & TechPowerUp).
  - **Adrenalin 26.11.1 / 26.11.2 (Nov 2026):** `26.11.1` fixed excessive idle SSD writes (RX 7000+ and during window move/resize) (`search_web` 2026-12-29).
  - **Adrenalin 26.12.1 (2026-12-16):** Latest verified release ([RN-RAD-WIN-26-12-1](https://www.amd.com/en/resources/support-articles/release-notes/RN-RAD-WIN-26-12-1.html), HTTP `200`, 2026-12-29). Added **Microsoft DirectX Compute Graph Compiler (DXCGC)** support on RX 9070/9060, Radeon AI PRO, and Ryzen AI MAX/MAX+; fixed blank UI tabs, a kernel memory leak on repeated app open/close (RX 5000+), OBS/Delta Force driver timeouts, *Overwatch 2* launch stutter (RX 5000/6000), and Polaris/Vega variant idle SSD writes (`search_web` 2026-12-29).

### 2.2 Architecture & Modules (**KNOWN** vs **UNKNOWN**)

| Module / Feature | Status | Details (Publicly Documented vs Proprietary) |
| :--- | :--- | :--- |
| **ADLX (Control & Telemetry SDK)** | **KNOWN (OSS interface)** | Modern replacement for legacy ADL. [`GPUOpen-LibrariesAndSDKs/ADLX`](https://github.com/GPUOpen-LibrariesAndSDKs/ADLX) (**MIT license**, **`v2.0`**, published **`2026-12-09`**; [portal](https://gpuopen.com/adlx/), HTTP `200`). Exposes 3D settings, displays, performance monitoring, GPU tuning, and feature toggles. Underlying driver-side implementation remains **UNKNOWN / Proprietary**. |
| **AGS (GPU Services)** | **KNOWN (OSS interface)** | [`GPUOpen-LibrariesAndSDKs/AGS_SDK`](https://github.com/GPUOpen-LibrariesAndSDKs/AGS_SDK) (**MIT license**, **`v6.3.1`**, published **`2026-05-27`**). Provides GPU state extensions, CrossFire/display info, and shader intrinsics/compiler hooks to game engines. |
| **AMF (Capture & Encode)** | **KNOWN (OSS interface)** | [`GPUOpen-LibrariesAndSDKs/AMF`](https://github.com/GPUOpen-LibrariesAndSDKs/AMF) (**`v1.5.3`**, published **`2026-09-29`**, pushed `2026-10-16`; repo license `NOASSERTION`). Exposes `AMFDisplayCapture` (interfacing with Windows Desktop Duplication / display pipeline) feeding `AMFSurface` in GPU memory directly to VCE/VCN hardware encoders (H.264/HEVC/AV1). Exact internal ReLive app scheduling & overlay composition are **UNKNOWN**. |
| **Driver-Level AFMF 2 / 2.1** | **KNOWN (features)** / **UNKNOWN (internals)** | Driver-injected frame generation for DX11, DX12, Vulkan, and OpenGL; offers *Performance* / *Quality* / *Auto* and Search Modes, plus *Fast Motion Response* and `Radeon Chill` interop. Works inside borderless fullscreen on RDNA 3+ (exclusive fullscreen required primarily on RDNA 2). Exact optical-flow / shader implementation and post-render swapchain injection code are **UNKNOWN / Proprietary**. |
| **Anti-Lag vs Anti-Lag 2** | **KNOWN (architecture)** / **UNKNOWN (driver internals)** | Original **Anti-Lag** paces CPU work from inside the driver. Discontinued **Anti-Lag+** injected **DLL detours** inside game engine code (triggering Oct 2023 CS2 VAC bans). **Anti-Lag 2** moved cleanly to **in-game SDK integration** synchronizing CPU/GPU queues safely inside the engine (`search_web` 2026-12-29). |
| **FSR 4 / 4.1 Driver Controls** | **KNOWN (surface)** / **UNKNOWN (weights)** | ML-based upscaling initially exclusive to RX 9000 (RDNA 4) and expanded to RDNA 3 / Ryzen AI via `26.6.2`–`26.10.1`. Exact model weights and driver-side override substitution paths are **UNKNOWN / Proprietary**. |
| **`RadeonSoftware.exe` UI & Overlay** | **KNOWN (process)** / **UNKNOWN (internals)** | Qt/Web-style UI host + `Ctrl+Shift+O` overlay + background metrics logging. Exact internal threading/cache design (which caused recent idle SSD-write bugs fixed in `26.11.1`/`26.12.1`) is **UNKNOWN / Proprietary**. |

### 2.3 How It Hooks into Games, Captures/Presents Frames, and Measures Performance

**Facts:**
- **Frame Capture (ReLive / AMF):** Uses `AMFDisplayCapture` / Windows Desktop Duplication or OS display capture surfaces (kept in VRAM via `AMFSurface`) piped to VCN hardware encoders, with region/borderless tracking for game-window capture (`search_web` 2026-12-29).
- **AFMF 2/2.1 Injection:** Operates **inside the graphics driver post-render** rather than via an in-engine SDK or external window capture. Consequence verified by multiple reports: **standard third-party tools (RTSS, standalone PresentMon, OCAT) generally fail to observe AFMF-generated frames**, making the built-in `Ctrl+Shift+O` Adrenalin overlay necessary to see interpolated FPS and frame-gen lag (`search_web` 2026-12-29).
- **Anti-Lag+ Cautionary Lesson:** Adrenalin `23.10.1` demonstrated that driver-level **DLL detouring** of game binaries triggers kernel/user-mode anti-cheat (Valve Anti-Cheat in *CS2*). AMD retreated via `23.10.2` and pivoted permanently to engine-integrated **Anti-Lag 2**.
- **Performance Measurement:** `Ctrl+Shift+O` overlay reports native + generated FPS, frame times, frame-generation lag (ms), 99th-percentile FPS, GPU/CPU utilization, VRAM, clocks, temps, power, and CSV logging. Exact internal sampling cadence and smoothing formula are **UNKNOWN**.

### 2.4 Resource Cost (CPU, GPU, VRAM, RAM)

- **Idle RAM Footprint (`RadeonSoftware.exe`) — Estimates (community-reported; no standardized lab benchmark found):**
  - Community reports typically cite **~500 MB to 900 MB RAM** for the full Adrenalin UI/overlay container (`search_web` 2026-12-29), prompting competitive/minimalist users to pick the `"Driver Only"` installer option (sacrificing HYPR-RX, Chill, per-game profiles, and overlay). *Status: Unmeasured in controlled multi-GPU lab testing.*
- **AFMF 2/2.1 GPU Core Cost — Facts (qualitative) / Unmeasured (exact % table):**
  - Runs compute/optical-flow analysis on the GPU itself; AMD provides **Performance Mode** to cut overhead on handhelds/iGPUs (e.g., ROG Ally / Z1 Extreme / Ryzen AI) at the cost of lower flow precision. Exact standardized `% GPU utilization` overhead table comparing Auto vs Performance vs Quality across RX 6000/7000/9000 — *Could not find verified source*.
- **AFMF 2/2.1 CPU & System RAM Cost — Facts (qualitative) / Unmeasured (exact MB/%):**
  - Executes on the driver/GPU path without duplicating game-engine CPU draw calls; CPU and extra system RAM overhead are minimal beyond standard driver framebuffers (`search_web` 2026-12-29). *Exact measured MB/% delta: Could not find verified source.*
- **Overlay VRAM Cost & Idle Write Bugs — Facts:**
  - Exact overlay-only VRAM consumption: *Could not find verified source*.
  - Real background overhead bugs confirmed by AMD itself in **2026 release notes**: excessive idle SSD writes (`26.11.1` for RX 7000+, `26.12.1` for Polaris/Vega variant) and a **kernel memory leak** on repeated app open/close on RX 5000+ (fixed in `26.12.1`).

### 2.5 Latency Cost

- **Radeon Anti-Lag 2 — Facts (official + press benchmarks):**
  - In *Counter-Strike 2* (in-game integration with Valve, mid-2024 onward), AMD reports **up to 37% average click-to-response latency reduction** on supported RDNA GPUs/APUs (`search_web` 2026-12-29: AMD official page).
  - *Tom's Hardware* and launch benchmarks reported *CS2* end-to-end latency dipping into **sub-15 ms (as low as ~11 ms)** on capable Radeon configurations, roughly matching NVIDIA Reflex in the same title (`search_web` 2026-12-29).
- **AFMF 2 / 2.1 — Facts (vendor + OSRTT testing):**
  - AMD reported **~28% lower latency** for **AFMF 2** compared to original AFMF 1 (`search_web` 2026-12-29: TechTeamGB / AMD materials).
  - Specialized hardware testing / internal driver metrics cited by *TechTeamGB* (OSRTT) observed added frame-generation latency overhead dropping as low as **~2.6 ms to ~7 ms** over baseline in optimized scenes, though total click-to-photon lag still rises compared to native rendering — especially when base FPS falls below 60 FPS (`search_web` 2026-12-29). *Limit: Standardized multi-game OSRTT table for **AFMF 2.1** specifically (vs AFMF 2) — Could not find verified source.*
- **Adrenalin Overlay Only (`Ctrl+Shift+O`) Latency — Unmeasured:**
  - *Could not find verified source* for controlled millisecond latency deltas isolating the Adrenalin overlay alone.

### 2.6 Strengths & Weaknesses

- **Strengths:**
  - *Fact:* Best open SDK posture among GPU vendors: **MIT-licensed** [`ADLX v2.0`](https://github.com/GPUOpen-LibrariesAndSDKs/ADLX) and [`AGS v6.3.1`](https://github.com/GPUOpen-LibrariesAndSDKs/AGS_SDK), plus publicly documented [`AMF v1.5.3`](https://github.com/GPUOpen-LibrariesAndSDKs/AMF).
  - *Fact:* Offers an official **"Driver Only"** installation option so low-overhead users can skip the companion UI.
  - *Fact:* Broadest driver-level FG API support (`AFMF 2.1` covers DX11/12, Vulkan, and OpenGL, including RDNA 2/3/4 and handheld APUs) and `Radeon Chill` synergy.
  - *Opinion:* Strongest all-in-one tuning workflow (undervolting/fan curves/FPS cap built directly into the driver UI without needing Afterburner + `RTCore64.sys`).
- **Weaknesses:**
  - *Fact:* Third-party telemetry tools (RTSS, standalone PresentMon, OCAT) generally miss AFMF-generated frames, forcing reliance on AMD's closed overlay for accurate FG readings.
  - *Fact:* Historical anti-cheat catastrophe with Anti-Lag+ (Oct 2023 CS2 VAC bans) plus intermittent software regressions (excessive idle SSD writes, blank tabs, kernel mem leak fixed in `26.11.1`/`26.12.1`).
  - *Fact:* Windows-only; Linux users rely on completely separate Mesa/open tooling.
  - *Opinion:* Anti-Lag 2 game adoption lags NVIDIA Reflex's installed base, and RDNA 2 loses borderless-fullscreen AFMF support enjoyed by RDNA 3+.

---

## 3. Intel Arc Control → Intel Graphics Software

### 3.1 Transition History (2024–2026), OS Support, and Version Status

**Facts:**
- **The 2024–2026 Replacement (verified accurately):**
  - **Intel Arc Control** (and the older *Intel Graphics Command Center*) was officially **deprecated / End of Life (EOL)** and replaced by **Intel Graphics Software (IGS)** in **December 2024**, launching alongside Intel Arc B-Series (*Battlemage*) and **Intel Graphics Driver `32.0.101.6325`** (`search_web` 2026-12-29: Intel docs, Windows Central, Free-Codecs, driver notes).
  - Arc Control no longer receives standalone updates or new features. IGS is bundled directly inside standard Intel Graphics Driver installers (`32.0.101.xxxx` branch onward) and installs automatically with driver updates.
- **What it does:** Unified control panel for display settings, per-game application profiles, low-latency toggles, frame-rate/driver overrides, live performance monitoring, and **Performance Tuning (BETA)** (voltage/clock/power/fan & thermal curves) on Intel Arc A-Series (*Alchemist*), B-Series (*Battlemage*), and Core Ultra / 11th-Gen+ integrated graphics (`search_web` 2026-12-29).
- **OS & Software Requirements (`search_web` 2026-12-29: Intel / Microsoft Store / DriversCloud):**
  - **OS:** **Windows 11** (v21H2 or later) or **Windows 10** (64-bit, v2004 or later).
  - **Runtime Dependency:** Requires **.NET Runtime 8** or newer.
  - **Hardware:** Intel 11th-Gen Core+ (Iris Xe / UHD), Intel Core Ultra (with built-in Arc graphics), or discrete Intel Arc A-Series / B-Series GPUs. *(Linux uses Mesa ANV + `xe`/`i915` kernel drivers, not IGS.)*
- **Current Version Status (Late 2026):**
  - **Driver `32.0.101.9175` WHQL** — released **November 4, 2026** (stability fixes, e.g., *Planet Zoo 2* DX12).
  - **Driver `32.0.101.9261` WHQL** — released **December 11, 2026** (release notes dated **Dec 10, 2026**), packaging **Intel Arc Software & Drivers Installer `1.0.1386.3`**, **oneVPL GPU Runtime `21.0.2.17`**, and **Media SDK Runtime `21.0.1.35`**.
  - Notable Dec 2026 IGS entries (`search_web` 2026-12-29: `intel.com` release-notes indexing, Softpedia, Wagnardsoft, VideoCardz, WindowsForum, Deskmodder; direct PDF mirror returned HTTP `403`):
    - **Fixed Issues** (note: Intel writes *Fixed Issues* bullets using present-tense `"may..."` symptom phrasing): *"Target Speed in Fan and Thermal Tuning of Intel Graphics Software Performance Tuning page may not modify the fan speed as expected"*; *"Intel Graphics Software may show the incorrect value for certain metrics in the Performance page"*; plus custom fan-curve persistence across sleep cycles (reported via community/press summaries).
    - **Known Issues:** *Shared GPU memory override* readout may not reflect actual allocated shared memory; *Cloned Displays* mode may show an incorrect active-display count in Windows Settings; *Path of Exile 2* DX12 object highlight corruption; *Hogwarts Legacy* DX12 crash with XeFG + High RT on Core Ultra Series 3.

### 3.2 Architecture & Modules (**KNOWN** vs **UNKNOWN**)

| Module / Feature | Status | Details (Publicly Documented vs Proprietary) |
| :--- | :--- | :--- |
| **IGCL (Intel Graphics Control Library)** | **KNOWN (OSS spec/headers)** | [`intel/drivers.gpu.control-library`](https://github.com/intel/drivers.gpu.control-library) ([spec](https://intel.github.io/drivers.gpu.control-library/), HTTP `200`, 2026-12-29; pushed `2026-10-28`; SPDX license field `NOASSERTION`). High-level C API for display, media, 3D/gaming profiles, telemetry, and tuning, bridging hardware wrappers and oneAPI Level Zero. Internal driver implementation is **UNKNOWN / Proprietary**. |
| **Intel PresentMon (Telemetry & Overlay Engine)** | **KNOWN (OSS)** | [`GameTechDev/PresentMon`](https://github.com/GameTechDev/PresentMon/releases/tag/v2.6.1) (**MIT license**, **`v2.6.1`**, published **`2026-12-04`**). Open-source ETW + PresentMon SDK powering real-time FPS, Displayed FPS, Display Latency, `GPU Busy`, and multi-vendor telemetry. Exact closed coupling inside IGS itself (which subset of PresentMon service APIs it calls by default) is **partially UNKNOWN**. |
| **XeSS 2 / 2.1 / 3 & XeLL** | **KNOWN (SDK)** / **UNKNOWN (weights)** | [`intel/xess v3.0.2`](https://github.com/intel/xess/releases/tag/v3.0.2) (published **`2026-07-24`**, license `NOASSERTION`) updates **XeLL** (*Xe Low Latency*) to **`1.3.2.10`** (`xellGetSleepMode` µs fix, non-Intel memory-leak fix, Streamline proxy unwrap). **XeSS-FG** uses XMX matrix engines on Intel Arc and **Shader Model 6.4 / DP4a** fallbacks on AMD/NVIDIA (non-Intel requires XeSS-FG active for full XeLL pipeline benefit). ML network weights are **UNKNOWN / Proprietary**. |
| **QuickSync Video / oneVPL** | **KNOWN (runtime)** | Fixed-function media encode/decode exposed via **oneVPL `21.0.2.17`** / Media SDK `21.0.1.35` (Dec 2026 pkg). |
| **IGS Desktop App & Performance Tuning (BETA)** | **KNOWN (surface)** / **UNKNOWN (internals)** | `.NET 8`-based modern UI replacing Arc Control's overlay-first shell; exact telemetry-service lifecycle, driver tuning voltage/PL enforcement checks, and internal profile-DB schema are **UNKNOWN / Proprietary**. |
| **Driver-Level Frame Gen** | **KNOWN (absent)** | No driver-wide post-render AFMF/Smooth Motion equivalent verified in IGS as of Dec 2026; frame generation is game-integrated via XeSS-FG SDK. |

### 3.3 How It Hooks into Games, Captures/Presents Frames, and Measures Performance

**Facts:**
- **Telemetry (PresentMon):** Does **not** rely on invasive game-code detours to count frames. PresentMon reads **Windows ETW** (Event Tracing for Windows) presentation events for DX9/11/12, Vulkan, and OpenGL (`Present()` / `vkQueuePresentKHR`) plus driver/API GPU-busy & display-latency metrics (`search_web` 2026-12-29; [PresentMon v2.6.1](https://github.com/GameTechDev/PresentMon/releases/tag/v2.6.1)).
  - **Notable engineering change in `PresentMon v2.6.1` (2026-12-04):** Telemetry device matching now orders by **PCI bus ID → device/subsystem ID → name** (never merging ambiguous devices), the **IGCL compatibility check now fails closed** when driver file versions cannot be read, and **service threads now wait on OS events instead of polling on a 100–250 ms timer** so the shared service stays dormant while nothing is tracked.
- **Overlay Injection:** PresentMon/Intel overlay composites metrics onto the game swapchain or overlay layer across Windows 10/11 (DX9/11/12, Vulkan, OpenGL). Exact swapchain vs MPO compositor-plane path used inside **IGS** itself (as distinct from standalone PresentMon overlay) is **UNKNOWN / Proprietary**.
- **Capture / Encoding:** Relies on QuickSync / oneVPL for hardware encoding. Note: legacy Arc Control shipped built-in Studio/Capture tabs, whereas IGS streamlined the control center around driver/display/tuning controls — *Could not find verified source* confirming full Stream/Instant-Replay parity inside late-2026 IGS builds.
- **Performance Measurement:** PresentMon-grade metrics: FPS, Displayed FPS, frame times, **`GPU Busy`**, **Display Latency** / **Application Latency**, plus hardware metrics (clocks, temps, power, fan RPM, VRAM/shared memory) via IGCL.

### 3.4 Resource Cost (CPU, GPU, VRAM, RAM)

- **IGS Idle RAM & CPU Footprint — Unmeasured (sparse primary labs):**
  - *Could not find verified source* for controlled lab benchmarks measuring **Intel Graphics Software (`32.0.101.9261`)** idle/in-game RAM, CPU, and VRAM overhead directly against NVIDIA App `11.0.9` and Adrenalin `26.12.1`.
  - *Estimate (qualitative community consensus):* Lighter than monolithic NVIDIA/AMD suites when idle, though **.NET 8** runtime imposes a baseline managed-heap memory footprint, and `PresentMonService` polling overhead specifically was reduced in `v2.6.1` (Dec 2026) by switching from 100–250 ms timer polling to event-driven dormancy.
- **XeSS 2 / XeSS-FG GPU Compute Cost — Facts (qualitative) / Unmeasured (exact % across GPUs):**
  - Uses dedicated **XMX matrix engines** on Intel Arc (lower contention on vector shaders) and **DP4a compute fallbacks** on AMD/NVIDIA (slightly higher shader overhead). *Exact standardized ms/frame compute-pass tables across B580 / A770 / RTX / RX: Could not find verified source.*
- **Overlay VRAM Cost — Unmeasured:**
  - *Could not find verified source* for controlled VRAM cost measurements of IGS or PresentMon overlay alone.

### 3.5 Latency Cost

- **Intel XeLL + XeSS-FG — Facts (press benchmarks, 2025–2026):**
  - *TechSpot* testing of XeSS 2 / XeLL on constrained/handheld-class scenarios (30 FPS base scaled via interpolation) measured **end-to-end input latency dropping into ~20 ms to ~40 ms** with XeLL active, describing responsiveness as comparable to or occasionally tighter than uncapped native rendering *without* low-latency queuing fixes (`search_web` 2026-12-29).
  - *Limit:* Exact per-game native vs `XeSS-FG` vs `XeSS-FG + XeLL` controlled millisecond tables (across Arc B580/A770 and DP4a fallback GPUs) were not extracted directly from `TechSpot`/`Tom's Hardware` pages — *marked unextracted / verify before quoting exact game bars*.
- **IGS / PresentMon Overlay Latency — Unmeasured:**
  - ETW collection adds minimal observer effect relative to DLL-detouring hooks, though no controlled OSLTT/LDAT millisecond delta isolating the IGS overlay alone was found (*Could not find verified source*).

### 3.6 Strengths & Weaknesses

- **Strengths:**
  - *Fact:* **Best-in-class open telemetry engine** ([`PresentMon v2.6.1`](https://github.com/GameTechDev/PresentMon/releases/tag/v2.6.1), MIT) that works **cross-vendor** (NVIDIA/AMD/Intel), relies on OS ETW rather than game-code detouring, and actively optimizes idle power/CPU (event-driven sleep in `v2.6.1`).
  - *Fact:* **Cross-vendor upscaling/FG/low-latency SDK** (`XeSS v3.0.2` / `XeLL 1.3.2.10`) supports AMD/NVIDIA via SM 6.4/DP4a as well as Arc XMX.
  - *Fact:* Clean consolidation replacing the fragmented Arc Control + Graphics Command Center duo since Dec 2024, with ongoing fixes in late 2026 (`32.0.101.9261`).
  - *Opinion:* PresentMon's `GPU Busy` + Display Latency framing is the clearest diagnostic model in the industry for telling players *why* a game feels bad instead of just printing one FPS number.
- **Weaknesses:**
  - *Fact:* Requires **.NET Runtime 8+**; Beta tuning stability/persistence bugs (fan curves resetting on sleep, wrong metrics, multi-profile UI crashes, Shared GPU memory readout bug) continued appearing in 2025–Dec 2026 release notes.
  - *Fact:* No driver-level universal FG (AFMF / Smooth Motion equivalent) verified as of late 2026.
  - *Fact:* Sparse independent overhead benchmarks for IGS itself compared to NVIDIA App and Adrenalin; smaller game-adoption footprint for XeLL vs Reflex.
  - *Opinion:* Late-2026 IGS still feels less feature-complete and less battle-tested for day-to-day tuning than Adrenalin or NVIDIA App.

---

## 4. Concrete Opportunities for Frameline (Safe, Non-Invasive, Cross-Vendor)

> **Guardrails:** Every recommendation below uses **documented public SDKs or OS telemetry only** — zero anti-cheat bypass/hiding, zero DLL detouring of game code, zero reverse-engineering of closed driver binaries, zero always-running bloat, and visible one-click revert for every setting change.

### 4.1 Cross-Vendor Control Without Lock-In (Facts → Design Opinions)
- **Adapter pattern over official SDKs:** Wrap [`NVAPI`](https://github.com/NVIDIA/nvapi) (DRS), [`ADLX v2.0`](https://github.com/GPUOpen-LibrariesAndSDKs/ADLX) (MIT), and [`IGCL`](https://intel.github.io/drivers.gpu.control-library/) behind a single thin capability interface. Detect supported features dynamically (e.g., per-app ReBAR on NVIDIA, Chill cap on AMD, PCI-bus-matched telemetry on Intel) and **fail closed** when a driver/SDK version check cannot be verified (directly adopting `PresentMon v2.6.1`'s fail-closed IGCL pattern!).
- **Single-pane conflict auditor (unique value none of the 3 suites offer):** Because players mix overlays, drivers, and Steam/Xbox Game Bar, Frameline can detect and *warn* (without auto-killing processes!) about known traps:
  - NVIDIA App **Game Filters / Photo Mode** enabled (up to 15% FPS hit when idle in `v11.0.0`, defaulted off since `v11.0.1`).
  - NVIDIA Overlay `UGCTracker.json` CRC mismatch in `CxNative_NVIDIA Overlay.log` (warning users with giant screenshot libraries before SSD wear/CPU thrash hits).
  - Double-stacking frame gen (e.g., driver Smooth Motion / AFMF 2.1 + native DLSS FG / XeSS-FG / Lossless Scaling) or Reflex 2 + DLSS FG incompatibility.
  - Advising **AMD Driver Only** or disabling idle vendor overlays when a user explicitly selects a minimal competitive preset.

### 4.2 Leaner, Smarter Telemetry Than Vendor Overlays
- **Embed or interface with `PresentMon v2.6.1` (MIT) semantics:** Use ETW event-driven capture (sleep on OS events when idle, **not** 100–250 ms polling loops!) to keep background CPU near zero. Show **`GPU Busy` vs Frame Time**, **1% Low**, **Display Latency**, and a plain-language bottleneck diagnosis (`GPU-bound`, `CPU-bound`, `VRAM/paging-bound`, `FG-overhead`).
- **Be honest about driver-injected FG:** Detect when AFMF 2/2.1 or Smooth Motion is enabled (via `ADLX` / `NVAPI` DRS readout where publicly exposed) and **label PresentMon FPS clearly as "Base/Native Present FPS"** instead of silently misleading users with mismatched numbers.
- **Zero-write idle guarantee:** Never write index/log JSON files on a loop at startup or idle — avoid both the NVIDIA `UGCTracker.json` CRC loop and AMD's `26.11.1`/`26.12.1` idle SSD-write bugs by design. Keep logging strictly opt-in and session-scoped, with atomic temp-file renames only on explicit user action.

### 4.3 Safety & Anti-Cheat Lessons Directly From Closed Suites
- **Zero game-binary detouring:** AMD's Oct 2023 **Anti-Lag+ VAC ban incident** is the decisive proof that even first-party GPU drivers cannot safely inject DLL detours into protected games. Frameline must **never** hook or patch game binaries for latency or FPS tricks; defer queue-reduction strictly to native in-game APIs (Reflex / Reflex 2, Anti-Lag 2, XeLL) and safe external caps.
- **No heavy UI runtime always resident:** Unlike `.NET 8` IGS or CEF-heavy `300–900 MB` vendor suites, Frameline's active booster/daemon should stay native, dormant, and memory-minimal (releasing UI memory on close while keeping only optional event-driven watchers).
- **Mandatory one-click revert & driver-change invalidation:** Snapshot every DRS / ADLX / IGCL value before applying a profile, bind profiles by PCI Bus/Device/Subsystem ID (`PresentMon v2.6.1` style), and prompt verification after GPU driver upgrades (`581.xx` / `26.12.x` / `32.0.101.9261` changes frequently break tuning assumptions or reset fan curves after sleep).

---

## 5. Summary of Epistemic Separation (Facts vs Estimates vs Opinions)

| Category | Examples in This Document |
| :--- | :--- |
| **Facts (verified primary/press)** | Release versions & dates (`NVIDIA App 11.0.9`, `Reflex 2` Dec 10 2026, `Adrenalin 26.12.1` Dec 16 2026, `AFMF 2.1` Mar 2025, `Intel Driver 32.0.101.9261` Dec 11 2026, Arc Control EOL Dec 2024); GitHub SDK tags/licenses (`ADLX v2.0` MIT, `AGS v6.3.1` MIT, `AMF v1.5.3`, `PresentMon v2.6.1` MIT, `XeSS v3.0.2` / `XeLL 1.3.2.10`, `NVAPI R620-Developer SDK`); Game Filters up to 15% FPS hit (`11.0.1` default-off); Anti-Lag+ Oct 2023 CS2 VAC bans; `UGCTracker.json` CRC bug; AMD `26.11.1`/`26.12.1` idle SSD-write & kernel-leak fixes; Anti-Lag 2 CS2 up to 37% avg; Reflex 2 up to 74% camera-latency claim; AFMF 2 ~28% vs AFMF 1; XeLL+XeSS-FG ~20–40 ms constrained-base test. |
| **Estimates (community / non-lab)** | Idle RAM ranges (~300–800 MB NVIDIA App, ~500–900 MB Adrenalin `RadeonSoftware.exe`); `<1%` healthy idle CPU; `1–3%` typical basic overlay FPS shift; qualitative lighter idle footprint of IGS vs monolithic suites (before `.NET 8` UI overhead). |
| **Opinions (engineering judgments)** | Ranking of vendor SDK openness (`AMD ADLX/AGS` + `Intel PresentMon` ahead of closed NVIDIA layers); UX trade-off of NVIDIA App feature bloat; Frameline architectural proposals in §4 (conflict auditor, fail-closed adapter, event-driven dormancy, native minimal runtime). |
| **Explicitly Unverified / Unknown** | Exact per-game FPS delta tables from Dec 2024 Game Filters article; standardized OSLTT/LDAT ms tables for Smooth Motion, AFMF 2.1 specifically, and overlay-only overhead across all 3 suites; controlled cross-vendor RAM/CPU/VRAM lab benchmark of `NVIDIA App 11.0.9` vs `Adrenalin 26.12.1` vs `IGS 32.0.101.9261`; all proprietary driver internals (consumer Windows ShadowPlay capture API path, DLSS override allowlist/hook, Smooth Motion & Reflex 2 neural weights, AFMF optical-flow kernels, IGS capture/replay parity, MCP tool schema in `11.0.9`). |

---

## 6. Sources & Verification Status (All Accessed 2026-12-29)

### Direct Verified URLs (HTTP `200` or GitHub API `200` on 2026-12-29)
- NVIDIA App official page: [nvidia.com/en-us/software/nvidia-app](https://www.nvidia.com/en-us/software/nvidia-app/) (HTTP `200`).
- NVIDIA NVAPI documentation: [docs.nvidia.com/nvapi](https://docs.nvidia.com/nvapi/) (HTTP `200`).
- NVIDIA NVAPI GitHub repo: [github.com/NVIDIA/nvapi](https://github.com/NVIDIA/nvapi) (`R620-Developer SDK`, commit `2026-11-10`; license `NOASSERTION`).
- AMD Software: Adrenalin Edition `26.12.1` Release Notes (2026-12-16): [RN-RAD-WIN-26-12-1.html](https://www.amd.com/en/resources/support-articles/release-notes/RN-RAD-WIN-26-12-1.html) (HTTP `200`).
- AMD Software: Adrenalin Edition `25.3.1` Release Notes (Mar 2025, AFMF 2.1): [RN-RAD-WIN-25-3-1.html](https://www.amd.com/en/resources/support-articles/release-notes/RN-RAD-WIN-25-3-1.html) (HTTP `200`).
- AMD Software: Adrenalin Edition `24.9.1` Release Notes (Sep 2024, AFMF 2): [RN-RAD-WIN-24-9-1.html](https://www.amd.com/en/resources/support-articles/release-notes/RN-RAD-WIN-24-9-1.html) (HTTP `200`).
- AMD Software: Adrenalin Edition `23.10.2` Release Notes (Oct 2023, Anti-Lag+ disabled): [RN-RAD-WIN-23-10-2.html](https://www.amd.com/en/resources/support-articles/release-notes/RN-RAD-WIN-23-10-2.html) (HTTP `200`).
- AMD Fluid Motion Frames overview: [amd.com/en/products/software/adrenalin/afmf.html](https://www.amd.com/en/products/software/adrenalin/afmf.html) (HTTP `200`).
- AMD ADLX portal & GitHub: [gpuopen.com/adlx](https://gpuopen.com/adlx/) (HTTP `200`); [github.com/GPUOpen-LibrariesAndSDKs/ADLX](https://github.com/GPUOpen-LibrariesAndSDKs/ADLX) (**MIT**, **`v2.0`**, `2026-12-09`).
- AMD AGS SDK GitHub: [github.com/GPUOpen-LibrariesAndSDKs/AGS_SDK](https://github.com/GPUOpen-LibrariesAndSDKs/AGS_SDK) (**MIT**, **`v6.3.1`**, `2026-05-27`). *(Note: legacy `gpuopen.com/ags/` returned HTTP `404` on 2026-12-29.)*
- AMD AMF SDK GitHub: [github.com/GPUOpen-LibrariesAndSDKs/AMF](https://github.com/GPUOpen-LibrariesAndSDKs/AMF) (**`v1.5.3`**, `2026-09-29`, pushed `2026-10-16`; license `NOASSERTION`).
- Intel Graphics Control Library (IGCL) spec & GitHub: [intel.github.io/drivers.gpu.control-library](https://intel.github.io/drivers.gpu.control-library/) (HTTP `200`); [github.com/intel/drivers.gpu.control-library](https://github.com/intel/drivers.gpu.control-library) (pushed `2026-10-28`; license `NOASSERTION`).
- Intel XeSS SDK release `v3.0.2` (2026-07-24, XeLL `1.3.2.10`): [github.com/intel/xess/releases/tag/v3.0.2](https://github.com/intel/xess/releases/tag/v3.0.2) (GitHub API `200`).
- Intel PresentMon release `v2.6.1` (2026-12-04): [github.com/GameTechDev/PresentMon/releases/tag/v2.6.1](https://github.com/GameTechDev/PresentMon/releases/tag/v2.6.1) (**MIT**, GitHub API `200`).

### Sources Verified via `search_web` Indexing (2026-12-29; direct slugs omitted where blocked or behind redirect wrappers)
- **NVIDIA App `11.0.x` & Reflex 2:** NVIDIA release highlights (`11.0.1` Dec 2024, `11.0.2` early 2025, `11.0.5` mid 2025, `11.0.9.251` Sep 3 2026 through `11.0.9.565`/`.585`/`.603` late 2026); `Tom's Hardware` & `Hardware Unboxed` Dec 2024 Game Filters 15% benchmark; `TechPowerUp` / `Tom's Hardware` / `TechSpot` / `NotebookCheck` late-2026 `UGCTracker.json` CRC SSD-write bug coverage; `PC Gamer` / `NotebookCheck` / `Tom's Hardware` / `Back2Gaming` Dec 10, 2026 Reflex 2 (*THE FINALS*) launch coverage; `VideoCardz` / `Overclock3D` / `TweakTown` `11.0.9` MCP & overlay CPU stats coverage; `Overclockers UK` system requirements.
- **AMD Adrenalin:** AMD `26.10.1` (2026-10-20), `26.11.1`/`26.11.2` (Nov 2026), and `26.6.2` FSR 4 notes; AMD Anti-Lag 2 *CS2* announcement (up to 37% avg); `Tom's Hardware` Anti-Lag 2 ~11 ms / sub-15 ms *CS2* reporting; `TechTeamGB` AFMF 2 OSRTT latency analysis (~28% lower vs AFMF 1; ~2.6–7 ms added overhead); `Engadget` / `Igor's LAB` / Valve Oct 2023 Anti-Lag+ VAC ban reporting; community RAM estimates for `RadeonSoftware.exe`.
- **Intel Arc Control → IGS:** Intel driver `32.0.101.6325` (Dec 2024 transition), `32.0.101.9175` WHQL (2026-11-04), and `32.0.101.9261` WHQL (2026-12-11; release notes dated 2026-12-10; `intel.com` download page returned HTTP `403` to automated checks); `Windows Central` / `Free-Codecs` Arc Control EOL coverage; `Microsoft Store` / `DriversCloud` Windows 10/11 + `.NET Runtime 8+` requirements; `WindowsForum` / `Deskmodder` Dec 2026 driver notes; `TechSpot` / `Tom's Hardware` XeSS 2 / XeLL latency coverage (~20–40 ms constrained 30 FPS base).

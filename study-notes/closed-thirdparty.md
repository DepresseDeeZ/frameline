# Closed Third-Party Gaming Tools Study: Lossless Scaling, RTSS, and MSI Afterburner

> **Research Date / Access Date:** 2026-12-29
> **Scope:** Outside-study research (no source code available) from primary sources — official Steam Store / Steam News API announcements by THS, Guru3D/TechSpot/TechPowerUp/Tom's Hardware release coverage of Unwinder's builds, NVD/CVE advisories, BattleEye/Valve official anti-cheat docs, GitHub primary repos (`CptTombstone/back-porch`, `GameTechDev/PresentMon`, `PancakeTAS/lsfg-vk`), and Blur Busters technical guides.
> **Note on Epistemic Hygiene:** Every claim is tagged or separated into **Facts**, **Estimates**, and **Opinions**, and every architectural detail is marked **KNOWN** (publicly documented/cited) vs **UNKNOWN** (proprietary/undocumented). Unmeasured metrics are explicitly marked rather than extrapolated. No closed binaries are reverse-engineered or copied, and no anti-cheat bypasses are recommended.
> **Note on Automated Access Limits:** Several sites (`guru3d.com`, `msi.com`, `blurbusters.com`, `tweaktown.com`, `techspot.com`) returned HTTP `403` to automated non-browser requests on 2026-12-29; claims referencing those outlets are sourced from web-search indexing (`search_web`) accessed 2026-12-29 and cross-checked against HTTP `200` primary sources (`api.steampowered.com`, `store.steampowered.com`, `api.github.com`, `techpowerup.com`, `tomshardware.com`, `nvd.nist.gov`, `battleye.com`, `help.steampowered.com`).

---

## Executive Comparison Matrix

| Attribute | Lossless Scaling | RivaTuner Statistics Server (RTSS) | MSI Afterburner |
| :--- | :--- | :--- | :--- |
| **Developer / Vendor** | THS (solo/indie developer) | Alexey Nicolaychuk ("Unwinder") | Alexey Nicolaychuk ("Unwinder") + MSI |
| **Latest Version (late 2026)** | **App v3.3.0 / LSFG 4** (2026-12-18) | **v7.3.7 Final** (Build 28314, 2025-09-30); **v7.3.8 Beta 1** (Build 28315, ~Aug 2026) | **v4.6.6 Final** (2025-09-30 / 2025-10-01); **v4.6.7 Beta 2** (2026-02-11) & **Beta 4** (~Aug 2026) |
| **Price / License** | **$6.99 USD** (observed at $5.94, 15% off on 2026-12-29); proprietary commercial Steam EULA | **Freeware** (closed-source, personal/end-user use; distributed via Guru3D & bundled with Afterburner) | **Freeware** (closed-source, MSI/Guru3D official distribution only) |
| **OS Support** | **Windows-only** — Min: Windows 10 v2004 (64-bit, DX11); Rec: Windows 11 v24H2 | **Windows-only** (Windows XP dropped since v7.3.5 / VC++ 2022 runtime) | **Windows-only** (Windows XP dropped in v4.6.6 via VC++ 2022 migration) |
| **Core Mechanism** | External window capture (`DXGI` / `WGC`) + compute-shader scaling & optical-flow/ML FG | In-process DLL injection (`RTSSHooks64.dll` / Detours) for OSD, frame cap, Scanline Sync, video capture | Kernel I/O driver (`RTCore64.sys`) + NVAPI/ADL/plugin polling + GPU OC/V-F curve + shared memory IPC |
| **Injection into Game** | **No** (user-mode window capture & overlay composition) | **Yes** (`RTSSHooks64.dll` injected into target render API) | **No direct injection** (uses RTSS via `MAHMSharedMemory` for OSD) |
| **Kernel Driver** | None | None | **`RTCore64.sys` / `RTCore32.sys`** (historical CVEs & BYOVD risk) |
| **Primary Risk Area** | Latency & compute cost on saturated single GPU; anti-cheat capture heuristics | Anti-cheat blocks (Vanguard, CS2 Trusted Mode), hook conflicts | `RTCore64.sys` CVEs/HVCI blocklist; `GPU power %` NVAPI polling stutter; phishing clones |

---

## 1. Lossless Scaling

### 1.1 Overview, Pricing, License, OS Support, and Version Status (late 2026)

**Facts:**
- **What it does:** A game-agnostic Windows utility that captures a windowed/borderless game window and applies spatial upscaling and/or screen-space frame generation (**LSFG**) in real time ([Steam Store App 993090](https://store.steampowered.com/app/993090/Lossless_Scaling/), accessed 2026-12-29; [Lossless Scaling official site](https://losslessscaling.com/), accessed 2026-12-29).
- **Developer / Publisher:** `THS` (Steam `appdetails` API for App ID `993090`, queried 2026-12-29).
- **Initial Release Date:** December 28, 2018 (Steam `appdetails` API).
- **Price & License:** **$6.99 USD** standard price (`$5.94` at 15% discount on 2026-12-29). Proprietary closed-source software distributed via Steam (no public source code or FOSS license).
- **OS & Platform Support:** Windows only (`win=True, mac=False, linux=False` per Steam `appdetails` API).
  - *Minimum:* 64-bit OS, Windows 10 version 2004, modern integrated graphics, DirectX 11.
  - *Recommended:* Windows 11 version 24H2, GeForce RTX 30 series / Radeon RX 6000 series / Intel Arc series, DirectX 11.
- **Linux Community Bridge:** THS explicitly acknowledged and linked the community project [`PancakeTAS/lsfg-vk`](https://github.com/PancakeTAS/lsfg-vk) (GitHub repo pushed `2026-09-05`; SPDX license field empty / non-standard license — check repo directly before any use) in the official July 14, 2025 Steam announcement. It requires owning a legitimate Steam copy of Lossless Scaling.
- **Release Timeline (verified via Steam News API `ISteamNews/GetNewsForApp/v2/?appid=993090`, queried 2026-12-29):**
  - **2025-01-10 — LSFG 3:** New architecture; 40% lower GPU load at X2, >45% lower above X2 (vs LSFG 2 non-performance mode); ~24% better end-to-end latency (OSLTT at 40 base FPS, X2); unlocked multipliers up to X20. Also covered by [Tom's Hardware (2025-01-12)](https://www.tomshardware.com/video-games/pc-gaming/lossless-scaling-3-update-touts-greatly-improved-latency-and-performance-universal-frame-gen-tool-boasts-24-percent-reduced-latency).
  - **2025-03-08 — Adaptive Frame Generation (AFG) & Queue Target:** Fractional dynamic multipliers to match a target framerate independent of base FPS; introduced `Queue Target` (`0` = unbuffered last-captured frame for lowest latency; higher values add buffering for smoothness).
  - **2025-06-11 — LSFG 3.1:** Architectural quality improvements (reduced ghosting/flicker, better borders/UI detection, lower flow-scale quality) + **Performance Mode** ("up to 2× GPU load reduction, depending on hardware and settings, with a slight reduction in image quality"). Covered by [TechPowerUp (2025-06-17)](https://www.techpowerup.com/338085/lossless-scaling-3-1-update-brings-2x-performance-increase-and-more-visual-fidelity).
  - **2025-07-14 — Performance Mode Hotfix:** Fixed critical quality bug in LSFG 3.1 Performance Mode and hotkey repeat bug.
  - **2026-12-18 — App v3.3.0 / LSFG 4:** Major new frame-generation model ([Steam News, 2026-12-18](https://store.steampowered.com/news/app/993090/view/364392227660628556); dataset tag `dataset-v1.0.0` titled *"Lossless Scaling v3.3.0 Release Latency Tests"* on [`CptTombstone/back-porch`](https://github.com/CptTombstone/back-porch/releases/tag/dataset-v1.0.0), published `2026-12-18`). Improved large camera motion, occlusion/disocclusion reconstruction, geometric/pattern stability, and UI detection; WGC + Queue Target `0` became defaults on Windows 11 24H2+.

### 1.2 Architecture & Modules (**KNOWN** vs **UNKNOWN**)

| Component | Status | Publicly Documented Details |
| :--- | :--- | :--- |
| **Capture APIs** | **KNOWN** | Supports **DXGI** (Desktop Duplication) and **WGC** (Windows Graphics Capture). As of 2026-12-18 (LSFG 4), WGC + `Queue Target = 0` are defaults on Windows 11 24H2+. |
| **Capture Synchronization / Queueing** | **KNOWN (partial)** | Exposes user-tunable `Queue Target` (`0` = unbuffered last-captured frame; higher integers add buffer frames for smoother pacing) and capture-stability updates across models. Exact internal ring-buffer and presentation-timing state machine is **UNKNOWN**. |
| **Frame Generation Pipeline (LSFG)** | **UNKNOWN / Proprietary** | Developer states LSFG uses a model family (`LSFG 2`, `3`, `3.1`, `4`) operating purely on captured 2D frames (screen-space optical flow / ML motion estimation without engine motion vectors or depth buffers), plus UI/HUD detection and occlusion/disocclusion handling. Exact network/shader architecture, weights, optical-flow formulation, precision layout, and training data are **UNKNOWN**. |
| **Scaling Algorithms** | **KNOWN** | Offers **LS1** (THS's proprietary lightweight upscaler; exact shader internals **UNKNOWN**), plus documented open/standard spatial filters: AMD **FSR**, **NIS**, **SGSR**, **Bicubic CAS**, **Anime4K**, **xBR**, **Sharp Bilinear**, **Integer**, and **Nearest**. |
| **Dual-GPU Offload** | **KNOWN (mechanism)** | Primary GPU renders the game; frame is captured via DXGI/WGC and transferred over PCIe to a secondary GPU that executes LSFG/scaling and drives the connected display (routed via Windows Graphics Settings / preferred GPU selection). Exact inter-GPU copy/staging API path (CPU staging vs shared handle/DMA) is **UNKNOWN**. |
| **Anti-Tearing / Output Presentation** | **KNOWN (surface)** | Outputs to a fullscreen borderless overlay/presentation window via DirectX 11+ (requires game in Windowed/Borderless, not exclusive fullscreen). Exact swapchain flags / flip-model / MPO interaction details are **UNKNOWN**. |

### 1.3 How It Hooks, Captures, Presents, and Measures Performance

**Facts:**
- **Hooking:** Does **not** inject DLLs into game processes or patch game files. Operates externally as a user-mode (`Ring 3`) capture and composition app ([Steam Store](https://store.steampowered.com/app/993090/Lossless_Scaling/), [Steam Community discussions](https://steamcommunity.com/app/993090/announcements/)).
- **Capture & Presentation:** Captures the target window surface via DXGI Desktop Duplication or WGC, optionally downscales input via *Resolution Scale* or *Flow Scale*, runs LSFG frame synthesis and/or spatial scaling on the selected GPU, and presents the synthesized + real frames to its own output window over the game.
- **Performance Measurement:** Does **not** ship a full benchmarking/ETW telemetry suite like CapFrameX or PresentMon (it focuses on displaying a simple `Draw FPS` / base vs generated FPS counter). Developer's own latency measurements referenced in official Steam announcements use external hardware/software tools: **OSLTT** (Open Source Latency Testing Tool) and **PresentMon** (published via [`CptTombstone/back-porch`](https://github.com/CptTombstone/back-porch/releases/tag/dataset-v1.0.0), 2026-12-18).

### 1.4 Resource Cost (CPU, GPU, VRAM, RAM)

- **GPU Core Load — Facts (primary developer claims):**
  - **LSFG 3 vs LSFG 2 (non-perf mode):** 40% reduction in GPU load at X2; >45% reduction above X2 (Steam News, 2025-01-10).
  - **LSFG 3.1 Performance Mode:** Up to **2× GPU load reduction** depending on hardware/settings, with slight image quality trade-off (Steam News, 2025-06-11).
  - **LSFG 4 vs LSFG 3.1:** GPU load for generating the **first** frame between two real frames increased by **~60% on average** depending on GPU. Subsequent generated frames cost significantly less; total GPU load roughly **evens out between X3 and X4 modes** (or earlier in Adaptive mode), and beyond that LSFG 4 uses **less** total GPU load than LSFG 3.1 (Steam News, 2026-12-18).
- **GPU Core Load — Estimates (community-reported, non-lab):**
  - Typical single-GPU overhead reported by users sits around **+15% to +30%** GPU utilization depending on resolution, flow scale, and model, requiring users to cap base FPS to leave headroom so GPU does not peg at 99–100%. *(Unverified across standardized GPU testbed.)*
- **VRAM — Estimates (community-reported; no official vendor spec or peer-reviewed benchmark found):**
  - Roughly **+150 MB to +500 MB** (typically ~200–400 MB at 1080p–1440p, higher near 4K). *Status: Unmeasured in controlled primary-source lab benchmarks.*
- **RAM — Estimates (community-reported; no official vendor benchmark found):**
  - Negligible to **~500 MB** on discrete GPU; reported **~500–800 MB** when offloaded to an iGPU sharing system RAM. *Status: Unmeasured in controlled primary-source lab benchmarks.*
- **CPU — Estimates (community-reported; no official vendor benchmark found):**
  - Roughly **+2% to +7%** depending on capture API and core count. *Status: Unmeasured in controlled primary-source lab benchmarks.*
- **Dual-GPU PCIe Bandwidth — Facts (theoretical bus ceilings) vs Estimates (community scaling reports):**
  - Bus limits: PCIe 3.0 x4 ≈ **3.94 GB/s**; PCIe 4.0 x4 / 3.0 x8 ≈ **7.88 GB/s**; PCIe 4.0 x8 ≈ **15.75 GB/s**.
  - Community reports indicate PCIe 3.0 x4 begins saturating around **1440p @ ~120 FPS** (causing packet queuing, micro-stutter, and latency spikes), making PCIe 4.0 x4 / 3.0 x8 preferable for 1440p high-refresh and PCIe 4.0 x8+ preferable for 4K high-multiplier setups. *(Community-reported via Steam/Reddit; no controlled lab benchmark found.)*

### 1.5 Latency Cost

**Facts (primary & verified sources):**
- **LSFG 3 vs LSFG 2:** ~**24% lower end-to-end latency** at 40 base FPS, X2, tested with OSLTT (Steam News, 2025-01-10; [Tom's Hardware, 2025-01-12](https://www.tomshardware.com/video-games/pc-gaming/lossless-scaling-3-update-touts-greatly-improved-latency-and-performance-universal-frame-gen-tool-boasts-24-percent-reduced-latency)).
- **LSFG 4 vs LSFG 3.1:** Developer reports overall latency **decreased** due to faster generation of subsequent frames, referencing Cpt. Tombstone's OSLTT + PresentMon dataset released 2026-12-18 (`latency-lab-dataset-v1.0.0.zip`, 8.25 MB, [`CptTombstone/back-porch`](https://github.com/CptTombstone/back-porch/releases/tag/dataset-v1.0.0)). Exact per-case millisecond values live inside the downloadable SQLite/CSV dataset (not extracted here — *raw ms breakdown marked unextracted*).
- **Base FPS Dominance & Multiplier Scaling (general physics + secondary reporting):**
  - Input latency is anchored to **base (real) framerate** — synthesized frames cannot respond to new player input.
  - Because LSFG waits on consecutive real frames (Frame A and Frame B) to interpolate, moving from 2x → 3x → 4x does *not* linearly multiply latency on the same base FPS cap (as long as the GPU is not saturated). One community benchmark at 60 FPS locked base reported ~28–30 ms native vs ~47–50 ms (2x), ~43–46 ms (3x), ~48–49 ms (4x) — **Estimate / single-source community test**, not a controlled multi-game lab average.
- **AFG / Queue Target:** Lowering `Queue Target` to `0` eliminates capture-queue buffering for lowest latency at the risk of pacing hiccups under heavy load (Steam News, 2025-03-08 & 2026-12-18).

### 1.6 Strengths, Weaknesses & Anti-Cheat Interaction

- **Strengths (Facts/Opinions):**
  - *Fact:* Works across any GPU vendor (NVIDIA, AMD, Intel, handheld iGPUs) and virtually any windowed/borderless DX/Vulkan/OpenGL game or emulator without engine integration.
  - *Fact:* Non-invasive user-mode capture — modifies zero game files and injects no DLLs.
  - *Fact:* Supports dual-GPU offload to eliminate primary GPU compute contention.
  - *Fact:* Low price ($6.99) and active development through late 2026 (LSFG 4).
- **Weaknesses (Facts/Opinions):**
  - *Fact:* Screen-space only — no engine motion vectors, depth buffer, or per-pixel HUD layer masks, so fast pans, disocclusions, and fine UI edges still exhibit artifacts compared to native DLSS-FG/FSR 3 (even after LSFG 4 improvements).
  - *Fact:* Adds latency on top of base frame time; unsuitable for competitive twitch games where responsiveness dominates (*Opinion*).
  - *Fact:* Windows-only natively (Linux requires third-party `lsfg-vk` + Steam ownership).
  - *Fact:* LSFG 4's +60% first-frame GPU cost hurts 2× mode efficiency on constrained GPUs/handhelds compared to LSFG 3.1.
- **Anti-Cheat Interaction (Facts):**
  - Because it uses DXGI/WGC capture rather than memory modification or DLL injection, it is *not* flagged the same way as injectors/trainers, and many users run it in single-player/co-op titles.
  - However, anti-cheat vendors (**Riot Vanguard**, **EAC**, **BattlEye**) do not publicly whitelist third-party capture utilities. Vanguard restricts unauthorized capture/hooks aggressively and can block capture or games; heuristic kicks remain possible in competitive multiplayer.

---

## 2. RivaTuner Statistics Server (RTSS)

### 2.1 Overview, Pricing, License, OS Support, and Version Status (late 2026)

**Facts:**
- **What it does:** Frame-rate/frametime monitoring, hardware-accelerated video capture (incl. NVENC), precision external frame-rate limiting, Scanline Sync, and customizable On-Screen Display (OSD) rendering for DirectX, OpenGL, and Vulkan applications (distributed on Guru3D and bundled with MSI Afterburner).
- **Developer:** Alexey Nicolaychuk ("Unwinder"), officially distributed via **Guru3D** (note: `guru3d.com` returned HTTP `403` to automated probes on 2026-12-29; versions verified via search indexing of TechSpot/Guru3D/changelog mirrors).
- **Price & License:** **Freeware**, closed-source (free for personal/end-user use; proprietary license forbids unauthorized redistribution/modification).
- **OS Support:** Windows-only. Windows XP support was dropped in v7.3.5 following migration to the Visual C++ 2022 runtime (search index: Overclockers.co.uk / Guru3D notes).
- **Latest Versions (late 2026):**
  - **RTSS v7.3.7 Final (Build 28314)** — Released **September 30, 2025** (bundled with MSI Afterburner 4.6.6 Final; >150 changes/fixes per release summaries; [TechSpot listing](https://www.techspot.com/downloads/6183-rivatuner-statistics-server.html), indexed 2026-12-29). Key highlights:
    - Removed legacy PresentMon V1 service API telemetry from `PresentMonDataProvider`.
    - Bundled custom console **`PresentMon-2.3.1-x64-DLSS4.exe`** (NVIDIA-modified PresentMon v2.3.1 adding flip-metering support for `msBetweenDisplayChange`). *(Note: upstream open-source [`GameTechDev/PresentMon`](https://github.com/GameTechDev/PresentMon/releases/tag/v2.6.1) reached **v2.6.1** MIT on `2026-12-04`.)*
    - Render submission stage detection moved back to `ID3D11DeviceContext::ClearRenderTargetView` hook (from `RSSetState`).
    - Added OSD centering option, new `FNT` tag, NVIDIA Reflex/Smooth Motion compatibility fixes, and EA App *Battlefield* monitoring workaround.
  - **RTSS v7.3.8 Beta 1 (Build 28315)** — Released **~August 2026** (bundled with MSI Afterburner 4.6.7 Beta 4; search index: DNS-Shop digest & changelog mirrors, 2026-12-29). Key highlights:
    - Recompiled **NVENC** encoding plugin against newer SDK headers to fix breakage introduced by **NVIDIA driver 570+**.
    - Changed default injection option **"Use Microsoft Detours API hooking"** to **enabled by default** (required for compatibility with NVIDIA Smooth Motion frame generation in some titles).
    - Stricter `OverlayEditor` validation and profile adjustments.

### 2.2 Architecture & Modules (**KNOWN** vs **UNKNOWN**)

| Component | Status | Publicly Documented Details |
| :--- | :--- | :--- |
| **Core Daemon & UI** | **KNOWN (names/roles)** | `RTSS.exe` (server/UI/profile manager), per-executable INI profiles, application detection levels (`None`, `Low`, `Medium`, `High`), Stealth mode. Exact internal scheduler/IPC locking is **UNKNOWN**. |
| **Injection / Hook DLLs** | **KNOWN (partial)** | `RTSSHooks.dll` / `RTSSHooks64.dll` injected into target processes; intercepts D3D8/9/10/11/12, OpenGL, and Vulkan `Present`/swapchain calls. Supports legacy hooking or **Microsoft Detours API hooking** (default ON in v7.3.8 Beta 1). Exact hook detour tables and signature/bypass internals are **UNKNOWN**. |
| **Frame Rate Limiter** | **KNOWN (modes)** | Four modes exposed: **`Async`** (default), **`Front Edge Sync`** (delays right before `Present()`), **`Back Edge Sync`** (delays at end of frame / return to render thread), and **injected `NVIDIA Reflex`**. Exact sub-millisecond busy-wait vs sleep spin-loop thresholds are **UNKNOWN** (closed-source; Unwinder has described high-level principles on Guru3D). |
| **Scanline Sync** | **KNOWN (concept)** | Syncs frame presentation to a target display scanline (V-Sync off + pushing tearline off-screen / into VBlank); supports "Hybrid Scanline Sync" combined with Front/Back Edge limiter. Exact scanline polling heuristics are **UNKNOWN**. |
| **OverlayEditor Plugin** | **KNOWN** | `OverlayEditor.dll` — programmable multi-layer HUD builder consuming internal/shared/external data providers (MAHM, HWiNFO, AIDA64, PerfCounter, PresentMon). |
| **PresentMon Integration** | **KNOWN** | `PresentMonDataProvider` consumes Intel PresentMon service or console (`PresentMon-2.3.1-x64-DLSS4.exe` bundled in v7.3.7; service takes priority when both present) to expose `GPU Busy`, `msBetweenDisplayChange`, and pipeline metrics in OSD. |
| **Shared Memory IPC** | **KNOWN (public SDK headers)** | `RTSSSharedMemoryV2` (`RTSSSharedMemory.h`) allows external tools (Afterburner, CapFrameX, custom apps) to push OSD text/graphs or read framerate/frametime stats. |
| **Video Capture** | **KNOWN (plugin)** | Built-in capture engine supporting RTV1/MJPG/NVENC plugins (NVENC updated in v7.3.8 Beta 1 for NVIDIA 570+ drivers). |

### 2.3 How It Hooks, Captures, Presents, and Measures Performance

**Facts:**
- **Hooking:** Uses global or profile-scoped Windows DLL injection (`RTSSHooks64.dll` / `RTSSHooks.dll`) targeting graphics API presentation functions (e.g., `ClearRenderTargetView` for D3D11 render submission detection, `Present` hooks across DX/GL/VK). In v7.3.8 Beta 1, Microsoft Detours API hooking is the default to avoid crashes/black screens alongside NVIDIA Smooth Motion.
- **Frame Capture (Video) vs Frame Presentation:** For video recording, captures frames inside the hooked render API pipeline and hands off to encoders (e.g., NVENC). For **frame generation**, **N/A** — RTSS does not generate frames. For OSD, draws raster/vector text and graphs directly inside the game's swapchain pass before presentation.
- **Performance Measurement:** Measures hooked `Present`-to-`Present` frametimes and FPS natively; augments them via `PresentMonDataProvider` (ETW-based PresentMon v2.3.1 metrics including display-change / flip-metering `msBetweenDisplayChange` and `GPU Busy`). Note: hooking shows *app Present* intervals unless PresentMon ETW is enabled to distinguish display flips from dropped/queued frames (especially under frame generation).

### 2.4 Resource Cost (CPU, GPU, VRAM, RAM)

- **RAM:** *Estimate (commonly observed, no controlled primary-source benchmark found):* ~**20–40 MB** for RTSS alone (vs ~40–80 MB reported for Intel PresentMon background service).
- **CPU:** *Estimate (no standardized lab benchmark found):* Negligible (<1% on modern multi-core CPUs) for basic OSD and frame limiting; higher only with aggressive video capture, high OSD refresh rates, or busy-wait limiter spin loops (exact spin-loop CPU % depends on target FPS and timer precision — **Unmeasured** in official docs).
- **GPU / VRAM:** *Unmeasured* in primary-source benchmarks. Negligible shader/texture overhead for basic text OSD; higher if complex bitmap/vector layouts in `OverlayEditor` or GPU-accelerated video encoding are active.

### 2.5 Latency Cost (RTSS Limiter vs In-Game vs Driver Cap)

**Facts & Verified Guidance:**
- **Hierarchy (Blur Busters *G-SYNC 101* & Battle(non)sense findings, indexed 2026-12-29; [Blur Busters Forum t=10480](https://forums.blurbusters.com/viewtopic.php?t=10480)):**
  1. **Native In-Game Limiter / Native NVIDIA Reflex:** Generally lowest input latency because it throttles inside the engine loop *before* input sampling / frame submission.
  2. **Driver-Level Cap (NVCP / NVIDIA App / AMD):** Universal fallback; typically adds a small penalty (~0.5–1 frame or a few ms depending on framerate/CPU-bound state) over the best in-game limiters.
  3. **RTSS (`Async` / default):** Trades roughly **~1 frame** (varies by mode and engine queue; *exact ms depends on FPS, e.g., ~16.7 ms at 60 FPS, ~6.9 ms at 144 FPS worst-case upper bound — Estimate from frame period math*) for exceptionally flat, consistent frametimes.
  4. **RTSS `Front Edge Sync` vs `Back Edge Sync`:** `Front Edge Sync` produces the flattest frametime line and most stable Scanline Sync tearline at a slight latency cost; `Back Edge Sync` prioritizes lower latency by synchronizing at end-of-frame/render-thread return.
  5. **RTSS Injected `NVIDIA Reflex`:** Dynamically manages CPU submission queue even in titles lacking native Reflex, substantially cutting GPU-bound latency compared to traditional limiters (native in-game Reflex remains preferred when available).
- **VRR Ceiling Rule (G-SYNC 101):** Cap **3 FPS below max refresh rate** (e.g., `141 FPS` at `144 Hz`, `237 FPS` at `240 Hz`) with G-SYNC + driver V-Sync ON to avoid hitting the V-Sync ceiling latency spike. Never stack conflicting frame limiters simultaneously.
- **Exact Lab Numbers:** Exact per-game millisecond tables from `blurbusters.com/gsync/gsync101-input-lag-tests-and-settings/` could not be fetched directly (`403` to automated client on 2026-12-29) — **exact quoted ms chart values marked unverified directly**.

### 2.6 Strengths, Weaknesses & Anti-Cheat Interaction

- **Strengths:**
  - *Fact:* Industry gold-standard external frame-pacing consistency (flat frametime graphs) and mature `Scanline Sync` for non-VRR monitors.
  - *Fact:* Tiny footprint compared to .NET/Electron overlays; rich `OverlayEditor` + PresentMon v2.3.1 integration; freeware.
  - *Fact:* Public shared-memory SDK (`RTSSSharedMemoryV2`) acts as an ecosystem standard (consumed by CapFrameX, Afterburner, HWiNFO).
- **Weaknesses:**
  - *Fact:* Windows-only, closed-source, single-maintainer bus factor (Unwinder).
  - *Fact:* Relies on **DLL injection** (`RTSSHooks64.dll`), making it inherently fragile against anti-cheat updates and third-party hooks/frame-gen layers (e.g., required switching default hooking to Microsoft Detours in 2026 for NVIDIA Smooth Motion).
  - *Fact:* Manual setup UX is dated and requires MSI Afterburner or external providers for full hardware telemetry.
- **Anti-Cheat Interaction (Facts):**
  - **Counter-Strike 2 (VAC Trusted Mode):** CS2 blocks unverified third-party DLL injections by default ([Valve Steam Support FAQ](https://help.steampowered.com/en/faqs/view/09A0-4879-4353-EF95), HTTP `200`, accessed 2026-12-29). Injecting third-party overlays requires `-allow_third_party_software`, which Valve warns may negatively affect Trust Factor.
  - **Riot Vanguard:** Actively blocks/flags `RTSSHooks64.dll` and unverified hooks; users report freezes, failures to inject, or errors requiring RTSS exit.
  - **BattlEye / EAC:** Historically blocks older or unsigned builds; BattlEye FAQ addresses general driver/overlay blocking and Windows signing enforcement ([BattlEye Support FAQ](https://www.battleye.com/support/faq/), HTTP `200`, accessed 2026-12-29). Keeping RTSS updated, enabling Stealth Mode, or setting Application Detection Level to `None` per game are standard workarounds.

---

## 3. MSI Afterburner

### 3.1 Overview, Pricing, License, OS Support, and Version Status (late 2026)

**Facts:**
- **What it does:** GPU overclocking/undervolting (clocks, power/temp limits, voltage, custom V/F curves), multi-fan curve control, hardware monitoring/logging, and OSD frontend (delegates OSD/capture/limiting to bundled **RTSS**).
- **Developer / Vendor:** Developed by Alexey Nicolaychuk ("Unwinder") in collaboration with **MSI**. Official distribution **only** via `msi.com` and `guru3d.com` (MSI explicitly warns against phishing/malware clones).
- **Price & License:** **Freeware**, closed-source.
- **OS Support:** Windows-only. **Windows XP support was dropped in v4.6.6** after porting to the **Visual C++ 2022 compiler** (using a lightweight web installer for VC++ runtimes, with offline batch option).
- **Latest Versions (late 2026):**
  - **v4.6.6 Final** — Released **September 30 / October 1, 2025** ([TechPowerUp, 2025-10-01](https://www.techpowerup.com/341521/msi-pushes-afterburner-4-6-6-stable-update-after-years-of-beta), HTTP `200`). First major stable release in >2 years. Highlights: NVIDIA **RTX 50-series (Blackwell)** support, **quad-fan control** (4 independent fans), VC++ 2022 migration, preliminary Intel Arrow Lake / AMD Zen 5 / RDNA 4 support, updated Win11 Dark skin default, bundled **RTSS 7.3.7**.
  - **v4.6.7 Beta 2** — Released **February 11, 2026** ([TechPowerUp, 2026-02-11](https://www.techpowerup.com/346244/msi-afterburner-4-6-7-beta-2-adds-16-pin-gpu-protection-and-rtx-5090-lightning-support), HTTP `200`). Highlights: RTX 5090 Lightning support, new **`PSU.dll` plugin** (GPU Safeguard+ / MSI MEG & MPG Ai-series PSU telemetry tracking **per-pin 12VHPWR / 12V-2×6 current** with alert + emergency power-limit drop), V/F Curve Editor mouse-wheel zoom (100%–500%) and right-click panning.
  - **v4.6.7 Beta 4** — Released **~August 2026** (bundled with **RTSS 7.3.8 Beta 1**; search index: DNS-Shop digest & ComputerBase, 2026-12-29). Highlights: **V/F Curve Editor Heatmap** (tracks last 256 GPU operating points, toggleable via `M`), re-introduced **`GPUProbe`** MMIO/I2C plugin for RTX 50-series hotspot/sensor access, auto-disable low-level monitoring on unsupported GPU architectures.

### 3.2 Architecture & Modules (**KNOWN** vs **UNKNOWN**)

| Component | Status | Publicly Documented Details |
| :--- | :--- | :--- |
| **Core GUI & Control Engine** | **KNOWN (high level)** | `MSIAfterburner.exe`, profile slots, startup apply, hardware control via NVAPI / ADL / ADLX + I2C/MMIO for supported custom PCBs. Exact undocumented register tables per partner GPU are **UNKNOWN**. |
| **Kernel Driver (`RTCore64.sys` / `RTCore32.sys`)** | **KNOWN (role + CVEs)** | Low-level kernel I/O driver for MSR, I/O port, MMIO, and hardware sensor/OC access. Can be disabled via *"Enable low-level IO driver"* setting if only vendor-API monitoring is needed. **Full internal IOCTL hardening status in 4.6.6/4.6.7 closed binary is UNKNOWN** (no public source audit). |
| **Monitoring Plugins** | **KNOWN (SDK)** | Native Win32 DLL plugins under `Plugins\Monitoring\` (`CPU.dll`, `PerfCounter.dll`, `HwInfo.dll`, `AIDA64.dll`, `PSU.dll` in 4.6.7 Beta 2, `GPUProbe` in 4.6.7 Beta 4). |
| **Shared Memory IPC** | **KNOWN (public SDK headers)** | `MAHMSharedMemory.h` (Hardware Monitor telemetry read by external apps like Rainmeter/HWiNFO) and `MACMSharedMemory.h` (Control Monitor). |
| **OSD & Limiter** | **KNOWN** | Delegates all in-game OSD rendering, video capture, and frame limiting to **RTSS** via shared memory IPC. |
| **V/F Curve Editor** | **KNOWN (features)** | Per-voltage/frequency offset editor; zoom/pan in 4.6.7 Beta 2; 256-point operating-point heatmap in 4.6.7 Beta 4. Exact vendor driver commit sequence is **UNKNOWN**. |

### 3.3 Security & Driver Vulnerability History (**RTCore64.sys**)

**Facts (verified HTTP `200` on NVD on 2026-12-29 + Cyberbit/LOLDrivers):**
- [**CVE-2019-16098**](https://nvd.nist.gov/vuln/detail/CVE-2019-16098) (CVSS 7.8 High): Arbitrary kernel memory, I/O port, and MSR read/write via `RTCore64.sys` / `RTCore32.sys` (MSI Afterburner ≤ 4.6.2.15658). Widely abused in **BYOVD** attacks (e.g., BlackByte ransomware; see [Cyberbit](https://www.cyberbit.com/campaign/msi-afterburner-rtcore-driver-exploitation/) and [LOLDrivers](https://www.loldrivers.io/drivers/e32bc3da-4db1-4858-a62c-6fbe4db6afbd/)).
- [**CVE-2024-1443**](https://nvd.nist.gov/vuln/detail/CVE-2024-1443): Local DoS / BSOD via IOCTL `0x80002000` (v4.6.5.16370).
- [**CVE-2024-1460**](https://nvd.nist.gov/vuln/detail/CVE-2024-1460): Kernel memory leak via IOCTL `0x80002040` (v4.6.5.16370).
- [**CVE-2024-3745**](https://nvd.nist.gov/vuln/detail/CVE-2024-3745): ACL / authorization bypass in `RTCore64.sys` (v4.6.6.16381 Beta 3).
- Older `RTCore64.sys` builds appear on Microsoft's **Vulnerable Driver Blocklist** (HVCI / Memory Integrity). *Note:* While v4.6.6 included driver-level security updates, **no independent public audit confirming zero remaining IOCTL primitives in `RTCore64.sys` v4.6.6/4.6.7 was found** (**UNKNOWN**).

### 3.4 How It Hooks, Captures, Presents, and Measures Performance

- **Hooking / Capture / Present:** Afterburner itself does **not** hook graphics APIs or capture/generate frames. It pushes formatted sensor strings into **RTSS shared memory**, and RTSS handles OSD injection and presentation.
- **Performance Measurement:** Polls hardware sensors on a configurable **Hardware polling period** (default **1000 ms**). Sources include NVAPI (NVIDIA), ADL/ADLX (AMD), Windows Performance Counters, optional low-level MSR/MMIO/I2C (`RTCore64.sys` / `GPUProbe`), and plugin feeds (`HwInfo.dll`, `PSU.dll`, etc.). Does *not* natively compute ETW/PresentMon frame-queue metrics like `GPU Busy` unless paired with RTSS's `PresentMonDataProvider` or external tools.

### 3.5 Resource Cost & Polling Stutter / Latency Impact

- **RAM & CPU Overhead:** *Unmeasured* in primary-source controlled benchmarks. In typical default 1000 ms polling with minimal sensors, CPU overhead is low; lowering polling below 500 ms or enabling per-core CPU + RAM/pagefile + SMBus polling raises CPU interrupts and DPC latency.
- **Known Polling Stutter Caveat (`GPU Power %` via NVAPI) — Facts (widely corroborated community + developer acknowledgment):**
  - Polling **`GPU power` (specifically Power `%`)** continuously through NVIDIA's driver API (`NVAPI`) triggers periodic micro-stutters, frametime spikes, and measurable **1% / 0.1% low** drops on modern NVIDIA GPUs (widely reported on RTX 40-series and RTX 50-series).
  - Unwinder and community troubleshooting confirm disabling `GPU power %` monitoring (wattage polling generally does not exhibit the same driver hitch) or raising the hardware polling period eliminates the spikes. *(Exact % drop in 1% lows varies strongly by game/driver; **no single standardized peer-reviewed benchmark table found** — marked unmeasured.)*
- **Multi-Poller Contention (Fact/Common Failure Mode):** Running Afterburner alongside HWiNFO, HWMonitor, AIDA64, or motherboard RGB suites polling the same SMBus/I2C registers concurrently causes sensor contention, lockups, and DPC latency spikes.
- **Benchmark-Clean Pattern (Fact):** Overclocks, power limits, and GPU-hardware fan curves persist in the driver/firmware once applied — closing Afterburner entirely eliminates polling stutter during benchmarking.

### 3.6 Strengths, Weaknesses & Anti-Cheat Interaction

- **Strengths:**
  - *Fact:* De facto Windows standard for GPU OC/undervolting, V/F curve tuning (now with 256-point heatmap in 4.6.7 Beta 4), quad-fan control, and 12V-2×6 `PSU.dll` per-pin safety monitoring.
  - *Fact:* Lightweight Win32 native UI, freeware, extensible plugin SDK (`MAHMSharedMemory.h`).
- **Weaknesses:**
  - *Fact:* Windows-only, closed-source, single-developer bottleneck (Unwinder).
  - *Fact:* Relies on **`RTCore64.sys`** for low-level access — major BYOVD/HVCI/security liability (4 notable CVEs).
  - *Fact:* Widespread malware/phishing impersonation sites targeting gamers downloading Afterburner.
  - *Fact:* Polling stutter pitfall (`GPU power %`) and SMBus contention with competing monitoring tools.
- **Anti-Cheat Interaction (Facts):**
  - Kernel anti-cheats (notably **Riot Vanguard**, and HVCI/Memory Integrity enforcement alongside **EAC**/**BattlEye**) can block `RTCore64.sys` from loading because of its known vulnerable signed-driver history.
  - Standard user mitigation: disable *"Enable low-level IO driver"* in settings (loses low-level MSR/I2C features, keeps standard vendor-API GPU telemetry/OC) or exit Afterburner + RTSS before launching Vanguard titles.

---

## 4. Consolidated **KNOWN** vs **UNKNOWN** Summary

- **KNOWN (Publicly Documented & Verified):**
  - Official versions, release dates, pricing, licensing, OS requirements, and Steam/TechPowerUp changelogs up to late December 2026.
  - Lossless Scaling capture APIs (`DXGI`, `WGC`), `Queue Target`, scaling filter list (`FSR`, `NIS`, `SGSR`, `Bicubic CAS`, `Anime4K`, etc.), dual-GPU offload topology, and developer-stated LSFG 3/3.1/4 relative GPU-load & latency deltas.
  - RTSS hook DLL model (`RTSSHooks64.dll` + Detours default in 7.3.8 Beta 1), limiter modes (`Async`, `Front Edge`, `Back Edge`, `Reflex`), `Scanline Sync`, `PresentMon-2.3.1-x64-DLSS4.exe` bundling, `RTSSSharedMemoryV2`, and NVENC update for NVIDIA 570+.
  - Afterburner compiler modernization (VC++ 2022), `PSU.dll` / `GPUProbe` / 256-point V/F heatmap, `MAHMSharedMemory.h` / `MACMSharedMemory.h`, `RTCore64.sys` CVEs (`CVE-2019-16098`, `CVE-2024-1443`, `CVE-2024-1460`, `CVE-2024-3745`), and `GPU power %` NVAPI polling stutter mitigation.
- **UNKNOWN (Proprietary / Undocumented / Unmeasured):**
  - Exact LSFG 3/3.1/4 neural/optical-flow architecture, weights, shader code, HUD masking internals, LS1 shader math, and exact dual-GPU staging API calls.
  - Exact RTSS internal spin-wait/sleep algorithms, hook detour internals, and `OverlayEditor` rendering code.
  - Whether closed-source `RTCore64.sys` in Afterburner 4.6.6/4.6.7 retains *any* unpatched kernel read/write/ACL primitives (no public source audit exists).
  - Standardized controlled-lab RAM/VRAM/CPU overhead numbers for all three tools across a modern test suite (only community ranges and relative developer claims exist).

---

## 5. Concrete Ways GPB Can Improve on Each (Safe, Clean-Room Design)

> Constraints honored: **zero anti-cheat bypass**, **zero copying of closed binaries/code**, **zero vulnerable kernel drivers**, **zero heavy always-running runtimes**, **visible one-click revert**.

1. **Compared to Lossless Scaling:**
   - **Transparency & Guardrails on Single-GPU Saturation:** GPB should *measure* GPU headroom via ETW/PresentMon (`GPU Busy` vs frame interval) and **warn or auto-throttle presets** before a user enables heavy post-processing/FG overlays that peg GPU load at 99–100% and spike latency.
   - **Zero-Hype Latency Budget Display:** Never claim "free FPS" — show measured base FPS, effective input-latency delta (e.g., via PresentMon queue/simulation metrics), and VRAM headroom cost side by side.
   - **Cross-Platform Framing:** Natively support Windows + Linux/SteamOS (e.g., coordinating with `gamescope` scaling/FSR or user-owned legal `lsfg-vk` only as optional user-configured integration without bundling proprietary assets) rather than being Windows-only.
   - **Do NOT try to clone LSFG's proprietary model:** Keep GPB focused on performance orchestration, telemetry, safe revertable tuning, and bottleneck diagnosis unless building a genuinely original open-source shader/tool.

2. **Compared to RTSS:**
   - **Non-Injecting Telemetry & Overlay First:** Use **ETW + Intel PresentMon (v2.6.1+, MIT)** for frame capture and **`GPU Busy` / `msBetweenDisplayChange`**, paired with a **DirectComposition / independent-flip click-through overlay** (no `RTSSHooks64.dll` injection!). This avoids CS2 Trusted Mode penalties, Vanguard hook blocks, and NVIDIA Smooth Motion hook crashes.
   - **Per-Game Anti-Cheat Awareness (No Bypass):** Maintain a declarative compatibility database noting games where DLL injection is unsafe or blocked; default GPB to non-injecting capture + **in-game / official driver cap recommendations** (e.g., G-SYNC 101 `Refresh - 3` rule) instead of injecting hooks.
   - **Modern Open Ecosystem & Single-Binary Footprint:** Ship as a tiny native (e.g., Rust) open-source daemon with documented JSON/shared-memory IPC and automated updates — eliminating single-maintainer bus factor and clunky legacy INI UX.
   - **Built-in Limiter Conflict Detector:** Automatically detect if multiple frame limiters (in-game, driver, RTSS) are stacked and alert the user.

3. **Compared to MSI Afterburner:**
   - **Zero Vulnerable Kernel Drivers (`NO RTCore64.sys`):** Use **only sanctioned user-mode vendor APIs** (NVAPI, AMD ADLX, Intel IGCL, OS power/perf APIs) and strictly opt-in helper privileges with minimal surface area — guaranteeing **HVCI / Memory Integrity compatibility** and zero BYOVD exposure.
   - **Stutter-Free Adaptive Polling:** Default to low-frequency polling (≥1000 ms), **explicitly disable/warn on known driver-stutter sensors** (such as NVIDIA `GPU power %` NVAPI polling), and detect competing pollers (HWiNFO, RGB suites) to warn about SMBus contention.
   - **One-Click Transactional Revert Journal & "Benchmark-Clean" Mode:** Snapshot original settings before applying any tuning profile, revert cleanly on exit/crash, and offer a one-click **"Apply & Exit Polling"** mode so hardware/OS profiles stay clean during gameplay or benchmarking.
   - **Verified Cryptographic Signing & Official Channel:** Distribute signed builds from an official verified repo/URL to prevent the phishing-clone epidemic that plagues MSI Afterburner users.

---

## 6. Sources & Verification Log

| Source | Date / Published | Access Status (2026-12-29) | Key Claims Verified |
| :--- | :--- | :--- | :--- |
| [Steam News — Lossless Scaling: LSFG 4](https://store.steampowered.com/news/app/993090/view/364392227660628556) | 2026-12-18 | HTTP `200` (API + page) | LSFG 4 quality, +60% first-frame GPU load vs 3.1, even-out at X3–X4, latency decrease, WGC + Queue Target 0 default on Win11 24H2+ |
| Steam News API (`ISteamNews/GetNewsForApp/v2/?appid=993090`) | 2025-01-10 to 2026-12-18 | HTTP `200` | Official notes for LSFG 3 (24% latency, 40%/>45% GPU load), AFG (2025-03-08), LSFG 3.1 (2025-06-11), Hotfix + `lsfg-vk` link (2025-07-14) |
| [Steam Store — Lossless Scaling (App 993090)](https://store.steampowered.com/app/993090/Lossless_Scaling/) | Released 2018-12-28 | HTTP `200` (API + page) | Developer THS, $6.99 USD ($5.94 sale), Windows-only (Min Win10 2004 / Rec Win11 24H2, DX11) |
| [Lossless Scaling Official Site](https://losslessscaling.com/) | Copyright/site active | HTTP `200` | Product overview & scaling algorithms |
| [`CptTombstone/back-porch` — `dataset-v1.0.0`](https://github.com/CptTombstone/back-porch/releases/tag/dataset-v1.0.0) | 2026-12-18 | HTTP `200` (GitHub API) | Confirms v3.3.0 = LSFG 4 release; OSLTT + PresentMon dataset linked directly by THS |
| [`PancakeTAS/lsfg-vk`](https://github.com/PancakeTAS/lsfg-vk) | Last pushed 2026-09-05 | HTTP `200` (GitHub API) | Linux Vulkan bridge for LSFG; no standard SPDX license field |
| [Tom's Hardware — Lossless Scaling 3 Update](https://www.tomshardware.com/video-games/pc-gaming/lossless-scaling-3-update-touts-greatly-improved-latency-and-performance-universal-frame-gen-tool-boasts-24-percent-reduced-latency) | 2025-01-12 | HTTP `200` | Corroborates LSFG 3 24% latency reduction & GPU efficiency claims |
| [TechPowerUp — Lossless Scaling 3.1 Update](https://www.techpowerup.com/338085/lossless-scaling-3-1-update-brings-2x-performance-increase-and-more-visual-fidelity) | 2025-06-17 | HTTP `200` | Corroborates LSFG 3.1 Performance Mode 2× reduction & fidelity upgrades |
| [`GameTechDev/PresentMon` v2.6.1](https://github.com/GameTechDev/PresentMon/releases/tag/v2.6.1) | 2026-12-04 | HTTP `200` (GitHub API) | Latest upstream MIT-licensed PresentMon release |
| [TechSpot — RTSS Listing](https://www.techspot.com/downloads/6183-rivatuner-statistics-server.html) | 2025-09-30 (7.3.7) | `search_web` (403 to automated HEAD) | RTSS 7.3.7 Build 28314, `PresentMon-2.3.1-x64-DLSS4.exe`, flip metering `msBetweenDisplayChange` |
| [TechPowerUp — MSI Afterburner 4.6.6 Stable](https://www.techpowerup.com/341521/msi-pushes-afterburner-4-6-6-stable-update-after-years-of-beta) | 2025-10-01 | HTTP `200` | Afterburner 4.6.6 Final, RTX 50-series, quad-fan, VC++ 2022 / WinXP drop |
| [TechPowerUp — MSI Afterburner 4.6.7 Beta 2](https://www.techpowerup.com/346244/msi-afterburner-4-6-7-beta-2-adds-16-pin-gpu-protection-and-rtx-5090-lightning-support) | 2026-02-11 | HTTP `200` | Afterburner 4.6.7 Beta 2, `PSU.dll` 12V-2×6 GPU Safeguard+, V/F editor zoom/pan |
| [DNS-Shop Digest — AB 4.6.7 Beta 4 / RTSS 7.3.8 Beta 1](https://club.dns-shop.ru/digest/t-99-videokartyi/180532-novaya-msi-afterburner-ukazyivaet-kakie-nastroiki-videokartyi-pol/) | ~2026-08 | `search_web` | 256-point V/F heatmap, `GPUProbe`, RTSS 7.3.8 Beta 1 Build 28315 (NVENC 570+ & Detours default) |
| [Blur Busters Forum — G-SYNC 101 / RTSS discussion](https://forums.blurbusters.com/viewtopic.php?t=10480) | Ongoing | `search_web` | Frame limiter trade-offs, `Refresh - 3` cap guidance, Scanline Sync context |
| [Valve Support — CS2 Trusted Mode FAQ](https://help.steampowered.com/en/faqs/view/09A0-4879-4353-EF95) | Official FAQ | HTTP `200` | Third-party DLL injection blocked by default; `-allow_third_party_software` caveat |
| [BattlEye Support FAQ](https://www.battleye.com/support/faq/) | Official FAQ | HTTP `200` | Driver/overlay blocking & signing enforcement |
| [NVD — CVE-2019-16098](https://nvd.nist.gov/vuln/detail/CVE-2019-16098) | 2019 | HTTP `200` | `RTCore64.sys` arbitrary kernel R/W (CVSS 7.8 High) |
| [NVD — CVE-2024-1443](https://nvd.nist.gov/vuln/detail/CVE-2024-1443) | 2024 | HTTP `200` | `RTCore64.sys` local DoS / BSOD (`0x80002000`, v4.6.5.16370) |
| [NVD — CVE-2024-1460](https://nvd.nist.gov/vuln/detail/CVE-2024-1460) | 2024 | HTTP `200` | `RTCore64.sys` kernel memory leak (`0x80002040`, v4.6.5.16370) |
| [NVD — CVE-2024-3745](https://nvd.nist.gov/vuln/detail/CVE-2024-3745) | 2024 | HTTP `200` | `RTCore64.sys` ACL bypass (v4.6.6.16381 Beta 3) |
| [Cyberbit — RTCore Exploitation](https://www.cyberbit.com/campaign/msi-afterburner-rtcore-driver-exploitation/) | Security research | `search_web` | BYOVD threat context for `RTCore64.sys` |
| [LOLDrivers — RTCore64.sys](https://www.loldrivers.io/drivers/e32bc3da-4db1-4858-a62c-6fbe4db6afbd/) | Security index | `search_web` | Vulnerable driver tracking / blocklist context |

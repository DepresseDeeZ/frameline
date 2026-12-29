# Frame Pacing & Bottlenecks Research (`04-frame-pacing.md`)

**Project:** GPB (Cross-Platform Game Performance Booster)  
**Author:** `pacing-researcher`  
**Date / Access Date for Web Sources:** 2026-12-29  
**Epistemic Labeling:** Every section explicitly separates **Facts** (verified docs, APIs, published benchmarks), **Estimates** (reasonable engineering approximations/ranges derived from published data), and **Opinions** (GPB design recommendations and judgments).  
**Source Note:** Where search results returned Google redirect URLs rather than canonical links, publisher, exact title, date, and direct canonical URLs are provided only where verified verbatim from search outputs; otherwise the source is cited by exact publisher/title/date with a note. No benchmarks, versions, or links are fabricated.

---

## Executive Summary

Most game performance complaints are **frame pacing and tail-latency failures** (stutters, long frames, 1%/0.1% low collapses), not low average FPS. Non-invasive diagnostics can separate CPU-bound, GPU-bound, VRAM/RAM-bound, and storage/shader-stutter regimes without hooking games or risking anti-cheat flags, though exact attribution still has blind spots (e.g., HAGS skewing GPU Busy, engine-internal streaming vs. shader hitches). GPB can realistically deliver value through **diagnostics, safe frame capping guidance, cache hygiene warnings, background-load reduction, ReBAR/channel-mode status checks, and avoiding harmful gimmicks like RAM cleaners**. It **cannot** eliminate engine-level DX12/UE5 shader compilation or world-traversal stutter on its own.

---

## 1. Bottleneck Detection (Non-Invasive Telemetry)

### Facts
- **Intel PresentMon `GPU Busy` vs. `Frame Time`:** Intel introduced `GPU Busy` in the August 18, 2023 public beta of Intel PresentMon (TechPowerUp/Intel announcement) and shipped **PresentMon 2.0.0** on April 4, 2024 (VideoCardz), which shifted metrics to align from CPU frame start. Per the official repository [GameTechDev/PresentMon](https://github.com/GameTechDev/PresentMon) (accessed 2026-12-29):
  - `FrameTime` (ms): Time between frames on the CPU (inverse of presented FPS).
  - `CPUBusy` / `CPUWait` (ms): Active CPU frame-preparation time vs. idle/wait time (`FrameTime ≈ CPUBusy + CPUWait`).
  - `GPUBusy` / `GPUWait` / `GPUTime` (ms): Active GPU rendering duration vs. GPU stall/wait time (`GPUTime = GPUBusy + GPUWait`).
  - **Caveat (official GitHub documentation):** Enabling Windows Hardware-Accelerated GPU Scheduling (HAGS/HWS) can skew `msGPUActive` / `GPU Busy` upward, especially in GPU-bound scenes.
- **Bottleneck Signatures:**
  - **GPU-bound:** `GPUBusy` tracks close to `FrameTime`; `CPUBusy < GPUBusy`; GPU sits near saturation. Lowering resolution/shading/RT improves FPS.
  - **CPU-bound (or FPS-capped):** `GPUBusy` is significantly lower than `FrameTime` and `GPUWait` rises while `FrameTime` stays elevated. Note: an active FPS cap produces the same `GPUBusy < FrameTime` gap, so telemetry **must** check whether a cap or VSync is engaged before calling a CPU bottleneck.
  - **Single-thread CPU limit:** Modern games often bottleneck 1–2 main/render threads while total CPU utilization looks low (e.g., 25–45% across 8–16 cores). Per-thread utilization and core parking/frequency are required; aggregate CPU% misleads.
  - **VRAM / System RAM bound:** Look for dedicated VRAM usage approaching physical capacity alongside rising shared/non-local GPU memory allocation, PCIe traffic spikes, and **hard page faults/sec** (disk-backed faults, per Microsoft Learn working-set docs, accessed 2026-12-29).
  - **Storage / Shader Stutter:** Isolated large `FrameTime` spikes (10–300+ ms) uncorrelated with steady GPU load. Distinguishing UE5 shader compilation vs. asset-streaming/traversal stutter from external telemetry alone is difficult; shader stutter typically correlates with brief CPU worker-thread spikes and subsides on repeat passes over the same scene, whereas traversal stutter repeats at the same world boundary.
- **Render Queue Depth:** Uncapped GPU-bound rendering fills the CPU→GPU command/present queue, inflating input latency while keeping GPU busy near 100%. PresentMon tracks CPU wait / click-to-photon metrics (platform- and game-dependent; e.g., Reflex/PCL markers where integrated).
- **Non-Invasive OS Mechanisms:**
  - Windows: ETW (Event Tracing for Windows) via PresentMon (no DLL injection into game processes), PDH/performance counters for per-thread CPU, VRAM segments, and hard page faults.
  - Linux: `/proc`, DRM/sysfs GPU busy & VRAM counters, MangoHud/gamescope telemetry (note: MangoHud injects a Vulkan/OpenGL layer, unlike PresentMon's ETW tracing).
  - macOS: Could not find verified source for a non-invasive per-frame `GPUBusy`-equivalent public API comparable to Windows ETW PresentMon without Xcode Instruments/Metal HUD.

### Bottleneck Diagnostic Matrix

| Regime | `GPUBusy` vs `FrameTime` | CPU Per-Thread | VRAM / Faults | Typical Signature |
| :--- | :--- | :--- | :--- | :--- |
| **GPU-bound** | `GPUBusy ≈ FrameTime` | No thread pegged | VRAM < cap, low hard faults | Steady high frame times; high queue latency if uncapped |
| **CPU-bound** | `GPUBusy << FrameTime` | 1–2 threads near max | Normal | GPU stalls (`GPUWait` rises); FPS cap must be ruled out |
| **VRAM over-commit** | Spiky; `GPUWait` rises | Variable | Dedicated ≈ max, shared/PCIe spikes | Severe 1%/0.1% low drops when assets page over PCIe |
| **RAM exhaustion / trimming** | Sudden stalls | Disk I/O wait | Hard page faults/sec spike | Micro-freezes during texture/code re-fetch from SSD |
| **Shader compilation** | Single/burst `FrameTime` spikes | Worker threads burst | Normal | 10–300+ ms hitches on first sight; improves on replay |
| **Asset / traversal streaming** | Repeatable spikes at cell lines | I/O + main thread burst | Streaming disk reads spike | Repeats at same map location even with warm shader cache |

### Estimates
- A simple rolling rule (e.g., `GPUBusy / FrameTime >= 0.85–0.90` = likely GPU-bound; `< 0.70` with uncapped FPS and one thread `>= 85–90%` = likely CPU-bound) is a practical heuristic for a lightweight UI badge, **not** an exact hardware truth.
- On HAGS-enabled Windows systems, treat `GPUBusy` ratios as approximate unless cross-checked with hardware power/clock telemetry.

### Opinions
- GPB should frame bottleneck detection as **"probable limiter + confidence level + check for active FPS cap"**, never as a single authoritative label.
- Prefer ETW / sysfs read-only telemetry over DLL injection on Windows to stay strictly anti-cheat safe.

---

## 2. Frame Time, Average FPS, Variance, 1% Lows & 0.1% Lows

### Facts
- **Fundamental Relation:** Games and capture tools measure **frametimes** ($t_i$ in ms), not instantaneous FPS. Conversion: $\text{FPS}_i = 1000 / t_i$ (CapFrameX docs; accessed 2026-12-29).
- **Average FPS** (total frames $\div$ total capture duration, equivalent to $1000 / \overline{t}$) measures throughput and **hides stutters**. Example: 119 frames at 8.33 ms (120 FPS) plus 1 frame at 100 ms totals 1.091 s → average FPS ≈ 110 FPS, masking a glaring 100 ms freeze.
- **Why Tools Disagree on 1% Low / 0.1% Low:** There are **two distinct mathematical definitions** in common use (CapFrameX docs, PresentMon GitHub issues/docs, Gamers Nexus methodology; accessed 2026-12-29):
  1. **Percentile (Threshold / Order Statistic):** Sort frametimes ascending (or FPS descending). The **99th percentile frametime ($P_{99}$)**—converted via $1000 / P_{99}$—is the **1% percentile FPS ($P_1$)**. 99% of frames were faster than or equal to this boundary; 1% were slower. For 0.1% ($P_{99.9}$ / $P_{0.1}$), it isolates the boundary of the worst 0.1%.
  2. **1% Low Average (Mean of Worst 1%):** Isolate the slowest 1% of frames (highest 1% of frametimes), compute their average frametime (or average of converted FPS — which differs slightly due to harmonic vs. arithmetic mean: Jensen's inequality), and report as FPS. **This value is always lower than or equal to $P_1$** because a single severe hitch pulls down the mean of the worst tail.
- **Other Sources of Discrepancy Across Tools:**
  - **Minimum FPS:** Single worst frame; deprecated by reviewers (e.g., Gamers Nexus) because one OS hiccup destroys comparability.
  - **Run length sensitivity:** In a 10 s run at 60 FPS (600 frames), 0.1% is `< 1` frame! Short captures make 0.1% lows statistically noisy.
  - **Rolling buffer vs. whole-session & outlier trimming:** RTSS/MSI Afterburner OSD updates on a live rolling/session bucket; CapFrameX exposes both pure percentiles (`P1`, `P0.2`) and averaged lows (`1%L Avg`, `1%L Int`) plus optional trimming/moving-average filters.
  - **Generated frames (FG):** Fake interpolated frames break naive FPS/frametime comparisons; real vs. displayed FPS and input latency must be reported separately.
- **Frame Pacing Variance:** Even identical average FPS feels different depending on frame-to-frame delta jitter (e.g., alternating 12 ms / 21 ms frames vs. steady 16.67 ms frames). Measures include frametime standard deviation, consecutive-frame delta, and stutter counts (frames > 2×/3× median or > 16.67 / 33.3 / 50 ms).

### Estimates
- Across identical gameplay runs, percentile ($P_1$) vs. averaged 1% low definitions commonly diverge by several FPS in smooth games and by **tens of percent** when 1–3 severe shader/loading hitches occur inside a short capture.
- A capture window of at least **30–60+ seconds** (thousands of frames) is generally needed before 0.1% lows carry usable signal.

### Opinions
- GPB must **always label the exact formula** next to every low metric (e.g., `1% Low (P99 FT → FPS)` vs. `1% Low (Worst 1% Mean)`), report raw frametime graphs/stutter counts, and prohibit users from comparing numbers captured with different tools or formulas.

---

## 3. Shader Compilation Stutter

### Facts
- **Root Cause (DX12 & Vulkan):** Low-level APIs shift shader compilation and pipeline state bundling from driver heuristics to the engine. Creating a **Pipeline State Object (PSO)** combines shaders, blend/depth/rasterizer/vertex states, and render target formats. Compiling an unseen PSO on the draw thread can stall for **10 ms to >300 ms** (game/driver-dependent).
- **DirectX 12 Solutions (Microsoft):**
  - **`ID3D12PipelineLibrary`:** Microsoft Learn docs (accessed 2026-12-29) allow engines to deduplicate, serialize, and reload PSOs from disk, keyed to GPU/driver version (`D3D12_ERROR_DRIVER_VERSION_MISMATCH` invalidates cache after driver updates). Driver cache support flags include `D3D12_SHADER_CACHE_SUPPORT_LIBRARY`, `AUTOMATIC_DISK_CACHE`, and `INPROC_CACHE`.
  - **Microsoft Advanced Shader Delivery (ASD) (2025–2026):** Per DirectX Developer Blog entries:
    - Announced **August 2025 (Gamescom)** for handhelds via Xbox PC app (Microsoft claimed up to **85%** launch-time reduction on *Avowed*, vendor-reported figure).
    - Integrated into **Agility SDK v1.618** (September/October 2025) and expanded in **Agility SDK v1.619** (March 2026, GDC) with App Identity and Stats APIs.
    - Works via **State Object Databases (SODB)** compiled offline into **Precompiled Shader Databases (PSDB)** and registered via the D3D Shader Cache Registration (D3DSCR) API.
    - Expanded **October 2026** across Windows devices (AMD, Intel, NVIDIA, Qualcomm) with upcoming expansion beyond Microsoft Store/Xbox app to Steam and Epic Games Store planned.
- **Unreal Engine PSO Precaching:** Official [Epic Games PSO Precaching docs](https://dev.epicgames.com/documentation/en-us/unreal-engine/pso-precaching-for-unreal-engine) (accessed 2026-12-29) describe automatic collection and async compilation (`r.PSOPrecaching`, `r.PSOPrecache.Components`, `r.PSOPrecache.Resources`, `r.PSOPrecache.ProxyCreationWhenPSOReady`, `r.PSOPrecaching.WaitForHighPriorityRequestsOnly`). **Important distinction:** even perfect PSO precaching does **not** fix UE5 World Partition / asset-streaming traversal stutter.
- **Vulkan `VK_EXT_graphics_pipeline_library` (GPL):**
  - Extension proposed August 2021; detailed in [Khronos Blog: Reducing Draw Time Hitching with VK_EXT_graphics_pipeline_library](https://www.khronos.org/blog/reducing-draw-time-hitching-with-vk-ext-graphics-pipeline-library) by Valve's Dan Ginsburg (March 29, 2022).
  - Splits monolithic Vulkan pipeline creation into four independently compiled parts (vertex input, pre-rasterization shaders, fragment shader, fragment output) so drivers can compile pieces off the render thread and link rapidly at draw time.
- **DXVK & VKD3D-Proton:**
  - **DXVK 2.0** (released November 10, 2022; requires Vulkan 1.3 + GPL-capable driver) adopted `VK_EXT_graphics_pipeline_library` to drastically reduce D3D9/10/11-to-Vulkan draw-time shader stutter.
  - **VKD3D-Proton** (D3D12-to-Vulkan, [HansKristian-Work/vkd3d-proton](https://github.com/HansKristian-Work/vkd3d-proton)) primarily manages D3D12 pipeline libraries/caches via its own SPIR-V and binary disk-cache mechanisms rather than relying on GPL for core pipeline creation, though its profile config (`VP_D3D12_VKD3D_PROTON_profile.json`) added GPL references around May 22, 2023.
- **Steam Shader Pre-Caching & Fossilize:** Valve's [ValveSoftware/Fossilize](https://github.com/ValveSoftware/Fossilize) (accessed 2026-12-29) serializes Vulkan persistent objects (`VkShaderModule`, `VkDescriptorSetLayout`, `VkPipelineLayout`, `VkRenderPass`, `VkSampler`, `VkPipeline`) into hardware-agnostic `.foz` archives. Steam crowdsources/aggregates `.foz` buckets and replays them before launch to populate the local `VkPipelineCache`.
- **Driver Disk Caches:**
  - NVIDIA Control Panel / NVIDIA App **Shader Cache Size** setting historically defaulted to **4 GB** (Driver Release 495+ era) and increased to **16 GB** in modern driver defaults, with selectable caps up to **100 GB** or **Unlimited** (note: older guides recommending "10 GB" now *shrink* the cache relative to a 16 GB default!). Setting too small causes eviction and recompilation stutter; driver updates invalidate compiled binaries.
  - AMD/Intel/Mesa also maintain driver-managed disk caches invalidated on driver updates.

### Estimates
- Exact hit rate and hitch reduction from driver cache size increases depend entirely on how many unique DX12/Vulkan games the user rotates through; players playing 1–2 games rarely hit a 16 GB limit, while players juggling 5–10+ heavy AAA titles may benefit from higher caps if SSD space allows.

### Opinions
- **What GPB CAN realistically help with:**
  1. Warn users **not** to clear shader caches routinely and warn after a GPU driver update that first-run stutter is expected.
  2. Flag low free disk space or overly restrictive driver cache limits (e.g., user-overridden 128 MB–10 GB on NVIDIA).
  3. On Linux/Steam, recommend keeping Steam Shader Pre-Caching enabled and running modern Proton/Mesa/NVIDIA drivers with GPL support.
  4. Visually tag suspected first-run shader spikes in logs so users don't mistakenly tweak unrelated settings or run "optimizers."
- **What GPB CANNOT fix:** Missing engine-side PSO precaching/precompilation, incomplete SODB/PSDB coverage, driver compiler bugs, or UE5 asset-streaming traversal stutters. **Only game developers, engines, storefronts (Steam/Microsoft ASD), and GPU drivers can truly fix these.**

---

## 4. CPU/GPU Caches & Background-App Cache Thrashing

### Facts
- **CPU Cache Hierarchy:** Modern gaming CPUs use small ultra-fast L1/L2 caches per core and a shared L3 cache (typically 32 MB on standard desktop CCDs).
  - **AMD 3D V-Cache (X3D):** Stacks extra SRAM onto the L3 die. Single-CCD X3D chips (e.g., Ryzen 7 7800X3D, 9800X3D) carry **96 MB L3** (vs. 32 MB standard). Dual-CCD asymmetric X3D chips (e.g., Ryzen 9 7950X3D, 9950X3D) pair one 96 MB V-Cache CCD with one higher-clocked 32 MB CCD; Windows Xbox Game Bar / AMD PPM Provisioning Driver parks games onto the X3D CCD so background work can execute on the non-X3D CCD.
- **GPU Cache Hierarchy (AMD Infinity Cache example, official AMD specs):**
  - RX 6900 XT (RDNA 2, Gen 1): **128 MB** Infinity Cache.
  - RX 7900 XTX (RDNA 3, Gen 2): **96 MB** (6 MCDs).
  - RX 7800 XT (RDNA 3, Gen 2): **64 MB** (4 MCDs).
  - Hardware L2/L3 caches reduce VRAM bandwidth pressure; they are distinct from disk-based shader caches.
- **Cache Thrashing Mechanism:** Active background apps (browsers with heavy JS tabs, video playback, RGB/telemetry suites, encoding, antivirus scans, updaters) scheduled onto the same cores/CCD as a game compete for shared L3 cache lines and memory bandwidth, evicting game data to system RAM and causing latency spikes / 1% low degradation.

### Estimates
- Idle chat/launcher apps consume negligible cache bandwidth; actively working apps (compilation, AV scans, software video decode, busy Electron/Chromium tabs, streaming encoders) are the realistic cause of measurable 1% low drops on non-X3D CPUs and single-CCD chips with small core counts.
- Dual-CCD X3D chips benefit most from keeping background work off the V-Cache CCD, though exact % deltas vary widely by workload (Could not find verified source with a controlled standardized benchmark isolating *solely* L3 cache eviction vs. CPU-cycle contention in games).

### Opinions
- On GPB, **do NOT auto-kill unknown or system processes**. Offer opt-in suspension/closing *only* for user-selected foreground distractions (browsers, updaters, launchers), and on dual-CCD X3D systems surface verification/education around AMD chipset drivers + Game Mode rather than hard-coding brittle affinity masks globally (which can conflict with anti-cheat or OS schedulers).

---

## 5. Resizable BAR (ReBAR) / AMD Smart Access Memory (SAM)

### Facts
- **Mechanism:** Legacy PCIe exposed GPU VRAM to the CPU through a **256 MB Base Address Register (BAR)** aperture. ReBAR/SAM removes that cap (requiring UEFI **"Above 4G Decoding"** + **Resizable BAR**, compatible CPU/motherboard/GPU VBIOS, and OS/driver support) so the CPU can map the full VRAM buffer at once.
- **Measured Benchmarks:**
  - **AMD SAM / ReBAR (TechSpot, Jan 6, 2021, Steven Walton, 36 games at 1080p/1440p/4K):** **~3% average gain** across 36 games; outliers up to **+20%** (*Assassin's Creed Valhalla*), **+17%** (*Godfall*), **+16%** (*Borderlands 3*), ~half of games within ±2%, and minor **regressions** in select titles (*Apex Legends*, *Serious Sam 4*).
  - **NVIDIA Whitelist:** Because some games regress or stutter with ReBAR enabled, NVIDIA applies a per-game driver whitelist rather than enabling it unconditionally for every title.
  - **Intel Arc:** ReBAR is architecturally **mandatory**. TechSpot testing (e.g., Arc A380 launch) measured average FPS drops **up to 26% or more** alongside severe 1%/0.1% low stuttering when ReBAR was disabled.
- **Programmatic User-Space Detection:**
  - **Windows — MYTH BUST:** `IDXGIAdapter3::QueryVideoMemoryInfo` (`DXGI_MEMORY_SEGMENT_GROUP_LOCAL` budget) does **NOT** detect ReBAR; it reports total VRAM budget even on a legacy 256 MB BAR.
  - **Windows — Real Methods:**
    1. **Vulkan:** Check `vkGetPhysicalDeviceMemoryProperties` for a heap whose memory type has *both* `VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT` and `VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT`. Size `≈ 256 MiB` → ReBAR off; size `≈ VRAM` → ReBAR on.
    2. **Vendor APIs:** NVIDIA `NVAPI` (`NvAPI_GPU_GetBarInfo`, function ID `0xE4B701E3`, note: verify SDK header/NDA availability); AMD AGS SDK (`agsInit` / `agsGetGPUInfo`).
    3. **Win32 SetupAPI:** Enumerate `GUID_DEVCLASS_DISPLAY` and inspect `CM_Get_Res_Log_Conf` memory descriptors for a "Large Memory Range" (>4 GB) vs. 256 MB window.
  - **Linux (Kernel 6.1+):** Read `/sys/bus/pci/devices/<bdf>/resourceN_resize` (bitmap of supported BAR sizes, bit $n = 2^n$ MiB; see [kernel.org PCI sysfs docs](https://docs.kernel.org/), accessed 2026-12-29) and `lspci -vvv` for active BAR size. Writing `resourceN_resize` requires **unbinding the GPU driver first** (not safe for an active desktop session).
- **DirectX 12 API Evolution:** Microsoft added `D3D12_HEAP_TYPE_GPU_UPLOAD` (Agility SDK) specifically to exploit ReBAR-enabled CPU-writable VRAM without redundant staging copies.

### Estimates
- For modern RTX/Radeon GPUs across mixed game libraries, expect **0% to +5% typical** (occasional +10–20% or small regressions), higher impact at 1080p/1440p than 4K. For Intel Arc, expect **severe** loss without it.

### Opinions
- GPB should **detect and report** ReBAR status read-only (flagging "CRITICAL: Enable ReBAR in BIOS" for Intel Arc, and "Optional / Check BIOS" for AMD/NVIDIA) with **zero** automatic BIOS/firmware writes or unsafe driver unbinding.

---

## 6. System RAM, VRAM Over-Commitment, Paging & "RAM Cleaners"

### Facts
- **VRAM Over-Commitment & PCIe Paging:** When a game needs more VRAM than physically fitted, drivers page assets over the PCIe bus into system RAM, causing sharp 1%/0.1% low collapses and frametime spikes.
  - **Narrow-bus amplification (RTX 4060 Ti 8 GB vs. 16 GB, TechSpot launches May & July 2023):** Both models use **PCIe 4.0 x8**. Theoretical unidirectional link bandwidth: PCIe 4.0 x8 ≈ **15.75 GB/s** (same as PCIe 3.0 x16); **PCIe 3.0 x8 ≈ 7.88 GB/s**. When VRAM stays within budget, PCIe 3.0 vs. 4.0 differs by only ~1–3%; when the 8 GB buffer overflows on PCIe 3.0 x8, reviewers reported severe stuttering and double-digit FPS/1% low losses.
- **Working Set Trimming Myths vs. Reality (`EmptyWorkingSet` / Standby List Cleaners):**
  - Per Microsoft Learn (`psapi.h` `EmptyWorkingSet` / Working Set docs, accessed 2026-12-29), `EmptyWorkingSet` strips resident pages out of a process's physical working set to the standby/modified lists.
  - **Standby memory is NOT "wasted/unusable" RAM** — Windows counts it as available memory and repurposes it immediately for active requests, keeping cached files/assets resident to avoid disk reads.
  - Forcing `EmptyWorkingSet` or purging the standby list (e.g., undocumented `MemoryPurgeStandbyList` calls) during gaming evicts active textures/shaders/code. When the game next accesses them, the CPU stalls on **hard page faults** (re-reading from SSD/NVMe), inducing stutter and worse 1% lows.
  - *Narrow legitimate case:* Trimming an idle background leak *before* launching a game on a severely RAM-starved PC (e.g., 8 GB) can momentarily reduce pressure, though closing the app is strictly better.
- **Pagefile / Swap / `zram` Behavior:**
  - **Windows:** `pagefile.sys` backs virtual memory and works alongside Windows 10/11 in-memory compression. Disabling the pagefile entirely frequently triggers out-of-memory crashes even when free physical RAM appears ample.
  - **Linux (`zram`):** Per [kernel.org zram docs](https://www.kernel.org/doc/html/latest/block/zram.html) (accessed 2026-12-29), `zram` creates a compressed block device inside physical RAM (dynamic allocation; compresses pages on-the-fly with algorithms like `zstd`/`lzo`), avoiding SSD swap latency at the cost of modest CPU compression cycles. Useful on 8–16 GB systems and handhelds (SteamOS/Steam Deck uses 16 GB unified CPU+GPU memory).
- **Single-Channel vs. Dual-Channel RAM:**
  - **TechSpot / Hardware Unboxed** (*"Single Stick vs. Dual Channel RAM: How Much Performance Do You Actually Lose?"*, Steven Walton, **December 12, 2025**; Ryzen 7 9700X, DDR5-6000 CL30, 1×16 GB vs. 2×16 GB, 13 games):
    - 1080p **average FPS: ~12% lower** on single-channel.
    - 1080p **1% lows: ~16% lower** on single-channel (gap narrows at 4K/GPU-bound scenes; APUs/iGPUs suffer far worse because they share RAM bandwidth — commonly 20–50% loss).
    - Even though each DDR5 DIMM has dual 32-bit sub-channels, one physical stick halves total motherboard memory bandwidth vs. two sticks.

### Estimates
- On systems with `≥ 16–32 GB` RAM and an NVMe SSD, leaving Windows memory management/pagefile at system-managed defaults avoids nearly all preventable paging stutter; disabling pagefile or running periodic RAM cleaners has negative expected value.
- On 8 GB VRAM GPUs at 1440p+ with ultra textures/RT/FG, lowering texture quality or disabling FG is typically the single highest-impact fix for sudden frame-time collapses.

### Opinions
- **GPB must NEVER ship a periodic "RAM cleaner" / standby-list purger as a performance booster.** Instead, it should: (1) alert when VRAM nears capacity or shared GPU memory grows, recommending texture/resolution adjustments; (2) alert if single-channel RAM or disabled pagefile is detected; (3) recommend closing heavy idle apps instead of flushing caches; (4) on Linux, optionally advise on `zram` sizing for low-RAM/handheld setups without silently rewriting kernel/fstab configs.

---

## 7. Frame Rate Capping Trade-Offs (Pacing vs. Latency)

### Facts
- **Why Cap with VRR (G-SYNC / FreeSync):** Exceeding the display's max refresh rate exits the VRR window into tearing or high-latency V-Sync buffering.
  - **Blur Busters *G-SYNC 101*** (Jorim Tapley, June 2017; Part 14 "Optimal G-SYNC Settings"): Recommends **VRR On + Driver V-Sync On (safety net) + In-game V-Sync Off + FPS cap 3 FPS below max refresh** (e.g., 57 @ 60 Hz, 117 @ 120 Hz, 141 @ 144 Hz, 237 @ 240 Hz).
  - **NVIDIA Reflex Auto-Cap Formula (with G-SYNC + V-Sync):** Reflex dynamically manages the render queue and caps automatically below max refresh using a wider percentage margin at high Hz. The commonly cited approximation `Hz - (Hz² / 3600)` evaluates exactly to **138.24 FPS @ 144 Hz**, **224 FPS @ 240 Hz**, and **324 FPS @ 360 Hz** (note: empirically observed driver caps of ~138 / ~225 / ~327 FPS are also reported in community testing, reflecting driver/panel exact-refresh-rate and rounding differences vs. the simplified approximation).
- **AMD Anti-Lag 2:** Announced **May 23, 2024** (Technical Preview driver Adrenalin 24.5.1, *Counter-Strike 2* with Valve, GPUOpen SDK). Unlike deprecated driver-injected Anti-Lag+ (which triggered anti-cheat bans in CS2), Anti-Lag 2 is **game-integrated**, aligning input sampling with the render queue in GPU-bound scenes.
- **Limiter Comparison Summary:**

| Limiter | Input Latency | Frame Pacing Consistency | Cross-Platform / Notes |
| :--- | :--- | :--- | :--- |
| **In-Game Limiter** | **Lowest** (~0.5–1 frame lower than external) | Varies (excellent to erratic) | Engine-native; safest with anti-cheat |
| **VRR + Reflex / Anti-Lag 2** | **Lowest overall** (eliminates GPU render queue) | Exceptional | Game-integrated; best when supported |
| **RTSS (RivaTuner Statistics Server)** | Slightly higher (~0.5–1 frame in default async mode; improved with modern front/back-edge modes) | **Best / flattest** frametime graph | Windows only; hooks API (rare anti-cheat caution on some titles) |
| **Driver Cap (NVCP/NVIDIA App/AMD FRTC)** | Low–Moderate (similar to RTSS on modern drivers) | Good, consistent | Windows; anti-cheat safe, global/per-game |
| **Gamescope `-r <fps>`** | Slight micro-compositor overhead vs. uncomposited | **Excellent** (VRR/vblank aligned) | Linux/SteamOS ([ValveSoftware/gamescope](https://github.com/ValveSoftware/gamescope)) |
| **MangoHud `fps_limit`** | Configurable (`early` vs. `late` method; `late` favors latency) | Good (generally less steady than gamescope) | Linux; Vulkan/OpenGL layer |

- **GPU Saturation Rule (Battle(non)sense latency analyses):** Which limiter you pick matters **far less** than preventing the GPU from sitting at 99–100% load. Capping slightly below max sustainable FPS collapses render-queue backpressure, frequently cutting **10–30+ ms** of end-to-end latency in GPU-bound titles.

### Estimates
- For a competitive shooter where native Reflex/Anti-Lag 2 isn't available, capping GPU usage below ~95% with a good in-game cap delivers the best latency-to-pacing balance. For single-player games with uneven native limiters, RTSS (Windows) or `gamescope -r` (Linux) noticeably improves perceived smoothness for a sub-frame latency trade-off (~4–16 ms depending on FPS).

### Opinions
- GPB should **recommend caps in priority order**: (1) Reflex / Anti-Lag 2 + VRR, (2) well-paced in-game limiter, (3) driver-level cap (Windows) / `gamescope -r` (Linux), (4) RTSS only as opt-in for uneven pacing. Never promise zero latency + locked smoothness + max FPS simultaneously — capping trades peak average FPS for lower queue latency, steadier pacing, lower heat/power, and quieter fans.

---

## Summary of Actionable Scope for GPB

| Capability | Realistic GPB Impact | Risk / Safety Notes |
| :--- | :--- | :--- |
| Non-invasive bottleneck classifier (ETW/sysfs) | High diagnostic value | Anti-cheat safe; flag HAGS caveat & FPS caps |
| Explicitly labeled 1%/0.1% lows + stutter count | High trust & reproducibility | Never mix percentile vs. worst-1% mean silently |
| Driver shader cache & first-run warning | Moderate (prevents bad user tweaks) | Cannot replace engine PSO precaching / ASD |
| Background load checklist (no auto-kill) | Low–Moderate (mostly 1% lows) | Opt-in user list only; respect X3D CCDs |
| ReBAR & single/dual-channel detector | High when misconfigured (Arc / 1×DIMM) | Read-only; never auto-edit BIOS or unbind GPU |
| VRAM overflow & anti-RAM-cleaner guardrail | High (avoids self-inflicted stutter) | Never ship periodic `EmptyWorkingSet`/standby flushers |
| Cap / VRR / Reflex / Anti-Lag 2 advisor | High (pacing + 10–30 ms queue drop) | Transparent latency vs. FPS trade-offs |

---

## Key Verified Sources (Accessed 2026-12-29)

1. Intel PresentMon repository — [https://github.com/GameTechDev/PresentMon](https://github.com/GameTechDev/PresentMon) (PresentMon beta Aug 18, 2023; PresentMon 2.0.0 Apr 4, 2024; `GPUBusy`, `FrameTime`, HAGS caveat).
2. Khronos Blog — Dan Ginsburg, *"Reducing Draw Time Hitching with VK_EXT_graphics_pipeline_library"*, Mar 29, 2022 — [https://www.khronos.org/blog/reducing-draw-time-hitching-with-vk-ext-graphics-pipeline-library](https://www.khronos.org/blog/reducing-draw-time-hitching-with-vk-ext-graphics-pipeline-library).
3. Epic Games — *PSO Precaching for Unreal Engine* — [https://dev.epicgames.com/documentation/en-us/unreal-engine/pso-precaching-for-unreal-engine](https://dev.epicgames.com/documentation/en-us/unreal-engine/pso-precaching-for-unreal-engine).
4. Valve Fossilize — [https://github.com/ValveSoftware/Fossilize](https://github.com/ValveSoftware/Fossilize) and Gamescope — [https://github.com/ValveSoftware/gamescope](https://github.com/ValveSoftware/gamescope).
5. VKD3D-Proton — [https://github.com/HansKristian-Work/vkd3d-proton](https://github.com/HansKristian-Work/vkd3d-proton) (`VP_D3D12_VKD3D_PROTON_profile.json` GPL ref, May 22, 2023).
6. Microsoft Learn — `ID3D12PipelineLibrary`, `D3D12_SHADER_CACHE_SUPPORT_FLAGS`, `EmptyWorkingSet` / Working Set & hard page fault docs; DirectX Developer Blog on Advanced Shader Delivery (Aug 2025, Sep/Oct 2025 Agility SDK v1.618, Mar 2026 GDC Agility SDK v1.619, Oct 2026 ecosystem expansion) — cited via publisher/title/date from search output.
7. Linux Kernel Documentation — `zram` compressed RAM block device — [https://www.kernel.org/doc/html/latest/block/zram.html](https://www.kernel.org/doc/html/latest/block/zram.html) and PCI `resourceN_resize` sysfs docs (`docs.kernel.org`, kernel 6.1+).
8. TechSpot / Hardware Unboxed — Steven Walton, *"AMD Smart Access Memory Tested, Benchmarked"*, Jan 6, 2021 (36 games, ~3% avg, +20% max, minor regressions); RTX 4060 Ti 8 GB / 16 GB reviews (May & July 2023); Intel Arc A380 ReBAR-off testing (up to 26%+ drops); *"Single Stick vs. Dual Channel RAM"*, Dec 12, 2025 (Ryzen 7 9700X, DDR5-6000, −12% avg / −16% 1% lows at 1080p) — cited via publisher/title/date from search output.
9. Blur Busters — Jorim Tapley, *G-SYNC 101* (Part 14 Optimal Settings), June 2017; AMD Radeon Anti-Lag 2 Technical Preview (May 23, 2024, Adrenalin 24.5.1, *CS2*); DXVK 2.0 release (Nov 10, 2022) — cited via publisher/title/date from search output.
10. AMD Official Specs — RX 6900 XT (128 MB Infinity Cache), RX 7900 XTX (96 MB), RX 7800 XT (64 MB) — cited via publisher/model from search output.

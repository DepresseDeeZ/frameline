# 01 — Windows Platform Research for GPB

**Document Status:** Draft for verification  
**Author:** `@win-researcher`  
**Access / Research Date:** 2026-12-29  
**Scope:** Windows 10/11 gaming resource usage, power management, Game Mode & HAGS, CPU scheduling & affinity/anti-cheat constraints, graphics APIs & external observability, GPU vendor control APIs, and Windows handheld specifics.

> **Epistemic Convention:** Every major section separates **Facts** (documented OS/API behavior, licenses, or verified benchmark measurements), **Estimates** (typical ranges or inferred overhead where controlled studies vary), and **Opinions** (engineering judgment for GPB's design). Claims without a verified source are explicitly marked **"Could not find verified source."**
>
> **Safety & Realism Boundary:** No Windows setting or user-space utility simultaneously delivers lossless image quality, zero added latency, zero RAM usage, and universal large FPS gains. GPB must never bypass/hide from anti-cheat, silently kill unknown/system processes, persist opaque telemetry/malware-like hooks, apply unrevertible voltage/OC/fan/BIOS/kernel edits, or run a heavy resident daemon.

---

## Executive Summary

1. **Most raw FPS gains on Windows do not come from OS "booster" toggles.** On clean, modern Windows 11 systems, toggling Game Mode or HAGS individually shifts average FPS by roughly 0–3% in typical GPU-bound games; their real value is **frame-time stability (1% lows)** under background contention, feature gating (e.g., DLSS/FSR Frame Generation requires HAGS), and asymmetric CPU routing (AMD dual-CCD X3D).
2. **Thread scheduling is increasingly hardware- and OS-assisted.** Hard affinity (`SetProcessAffinityMask`) overrides both CPU Sets and Intel Thread Director, and is explicitly discouraged by Microsoft and Intel for hybrid CPUs. Worse, kernel anti-cheats (EAC, BattlEye) commonly block external `OpenProcess` handles to live game executables. Soft CPU Sets (`SetProcessDefaultCpuSets`) and background-only throttling (ProBalance-style / EcoQoS on *non-game* tasks) are safer and more compatible.
3. **Non-invasive telemetry is well solved on Windows via ETW + PresentMon.** `GameTechDev/PresentMon` (MIT license; v2.6.1 released Dec 4, 2026) tracks D3D9/11/12, Vulkan, and OpenGL frame pacing without DLL injection. Running without full Administrator rights is possible if the user is in the `Performance Log Users` local group, though cross-user processes and some vendor hardware counters remain restricted.
4. **GPU vendor write controls almost universally require Administrator elevation and hardware/driver validation.** Public SDKs exist for all three vendors—NVIDIA NVAPI (MIT on GitHub) + NVML, AMD ADLX (MIT, v2.0 released Sep 16, 2026), and Intel IGCL (proprietary Intel Software License Agreement, 64-bit Level Zero dependency for telemetry)—but consumer overclocking/fan/voltage writes are constrained by driver locks, hardware support (e.g., Xe2/Lunar Lake iGPUs reject `ctlOverclock`), or undocumented NVAPI ordinals.
5. **Windows handhelds (ROG Ally / Ally X, Legion Go) benefit primarily from reduced shell overhead and shader delivery.** Microsoft's Xbox Full Screen Experience (FSE) saves ~1–1.5 GB RAM (~5–9% background reduction) with near-zero average FPS uplift (0–2 FPS), while Advanced Shader Delivery (ASD, debuted Aug 2025) attacks first-launch and runtime shader compilation stutter at the storefront level.

---

## 1. How Windows Games Use CPU, GPU, RAM, and VRAM

### Facts
- **CPU:** Games split CPU work across main simulation/game-loop threads, render-command recording threads (multi-threaded in DX12/Vulkan; mostly serialized on the Immediate Context in DX11), audio, physics, AI, and asset streaming/decompression.
- **GPU & WDDM:** Graphics commands pass through the Windows Display Driver Model (WDDM) user-mode driver and OS kernel scheduler (`dxgkrnl`) to GPU hardware engines (3D/graphics, compute, copy, video encode/decode). Since Windows 10 v2004 (build 19041) with WDDM 2.7+, HAGS optionally shifts high-frequency scheduling/quanta management to a dedicated GPU scheduling processor ([DirectX Dev Blog, Jun 30, 2020](https://devblogs.microsoft.com/directx/hardware-accelerated-gpu-scheduling/), accessed 2026-12-29).
- **RAM vs. VRAM (DXGI Memory Segment Groups):** Under WDDM Video Memory Manager (VidMm) and DXGI, memory is grouped into `DXGI_MEMORY_SEGMENT_GROUP_LOCAL` (displayed as **Dedicated GPU memory** in Task Manager—physical VRAM on dGPUs, or carved-out/budgeted system RAM on iGPUs) and `DXGI_MEMORY_SEGMENT_GROUP_NON_LOCAL` (displayed as **Shared GPU memory**—system RAM accessed over PCIe on dGPUs) ([DXGI_QUERY_VIDEO_MEMORY_INFO](https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_4/ns-dxgi1_4-dxgi_query_video_memory_info), date not shown in search snippet, accessed 2026-12-29).
- **Per-process VRAM budgeting API:** Applications query `IDXGIAdapter3::QueryVideoMemoryInfo` to read `Budget`, `CurrentUsage`, `AvailableForReservation`, and `CurrentReservation` (in bytes). Exceeding `Budget` risks OS paging/eviction and frame-time stutter ([IDXGIAdapter3::QueryVideoMemoryInfo](https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_4/nf-dxgi1_4-idxgiadapter3-queryvideomemoryinfo), date not shown in search snippet, accessed 2026-12-29).
- **DirectStorage GPU decompression:** Microsoft's DirectStorage API supports compressed asset streaming with GPU decompression formats (`DSTORAGE_COMPRESSION_FORMAT`), shifting decompression off CPU threads when games implement it ([Microsoft Learn: DSTORAGE_COMPRESSION_FORMAT](https://learn.microsoft.com/en-us/windows/win32/api/dstorage/ne-dstorage-dstorage_compression_format), last updated Nov 24, 2026, accessed 2026-12-29).
- **Shader compilation & Advanced Shader Delivery (ASD):** In DX12/Vulkan, uncompiled Pipeline State Objects (PSOs) encountered mid-gameplay stall CPU threads ("shader stutter"). Microsoft introduced **Advanced Shader Delivery** on Aug 20, 2025 to distribute precompiled shader databases (PSDBs) compiled from State Object Databases (SODBs) via storefronts, debuting on ROG Xbox Ally / Ally X ([DirectX Dev Blog, Aug 20, 2025](https://devblogs.microsoft.com/directx/introducing-advanced-shader-delivery/), accessed 2026-12-29). At GDC 2026 (Mar 12, 2026) Microsoft added Agility SDK App Identity and Stats APIs ([DirectX Dev Blog, Mar 12, 2026](https://devblogs.microsoft.com/directx/advanced-shader-delivery-whats-new-at-gdc-2026/), accessed 2026-12-29), and expanded public preview to AMD RDNA GPUs via the Xbox PC app on May 15, 2026 ([DirectX Dev Blog, May 15, 2026](https://devblogs.microsoft.com/directx/advanced-shader-delivery-expands-public-preview-with-amd/), accessed 2026-12-29).

### Estimates
- Exact RAM/VRAM spill latency penalties vary strongly by GPU PCIe generation/width, Resizable BAR status, and scene churn. **Could not find verified source** giving a single universal FPS drop percentage for VRAM over-commitment across modern titles.

### Opinions
- For GPB, **observing** `Budget` vs `CurrentUsage` (and system RAM pressure / hard page faults) to warn the user of texture-setting or background-app memory pressure is high-value and low-risk. Attempting to forcefully trim game or OS working sets is counterproductive (causes page-fault stutter).

---

## 2. Power Plans, Core Parking, CPPC, and EcoQoS (Efficiency Mode)

### Facts
- **Standard Power Plans:**
  - **Balanced:** Default Windows scheme; dynamically scales processor frequency/voltage and parks idle cores.
  - **High Performance:** Reduces aggressive downclocking during short idle intervals to minimize ramp-up latency, at higher idle power draw and temperature.
  - **Ultimate Performance** (`GUID: e9a42b02-d5df-448d-aa00-03f14749eb61`): Designed for workstation editions to eliminate micro-latencies from fine-grained power-saving states. Often hidden on consumer Windows 11 and unlocked via `powercfg -duplicatescheme e9a42b02-d5df-448d-aa00-03f14749eb61`. (Microsoft Learn power-plan documentation referenced via search, exact deep-link URL not returned verbatim; accessed 2026-12-29.)
- **Core Parking Parameters:** Controlled via `powercfg` under `sub_processor` using `CPMINCORES` (minimum % of cores kept unparked) and `CPMAXCORES` (maximum % allowed to unpark). Setting `CPMINCORES` to `100` on AC power prevents Windows from parking cores dynamically—**warning:** this breaks AMD's automatic dual-CCD X3D core-parking mechanism (see Section 4).
- **CPPC (Collaborative Processor Performance Control):** Defined in ACPI 5.0; provides an OS-to-hardware performance communication channel rather than relying solely on legacy discrete P-states. Power policy determines aggressiveness (e.g., Aggressive vs. Efficient Enabled / Balanced). Preferred-core rankings exposed via CPPC are used by Windows 11 when routing threads on both Intel and AMD CPUs.
- **Windows 11 Efficiency Mode / EcoQoS:**
  - Exposed programmatically via `SetProcessInformation` / `SetThreadInformation` using `PROCESS_POWER_THROTTLING_STATE` with the `PROCESS_POWER_THROTTLING_EXECUTION_SPEED` flag (and thread equivalent).
  - Microsoft's **Quality of Service** documentation specifies that EcoQoS reduces execution speed/clock scaling, lowers scheduling priority, and favors efficiency cores on heterogeneous CPUs to save power and reduce heat/fan noise—explicitly targeting background workloads (sync, indexing, updaters), **not** foreground/latency-critical tasks like games ([Microsoft Learn: Quality of Service](https://learn.microsoft.com/en-us/windows/win32/procthread/quality-of-service), date not shown in search snippet, accessed 2026-12-29).
- **OS Scheduler / Branch Prediction Update (Context for Benchmarks):** Windows 11 update **KB5041587** (backported from 24H2 to 23H2; previewed late August 2024, around Aug 27–28, 2024) added optimized AMD Zen branch-prediction code. Hardware Unboxed / Tom's Hardware testing reported **~10% average uplift at 1080p on Ryzen 7 7700X and ~11% on Ryzen 7 9700X**, with individual titles ranging from **0% to ~35%** (e.g., *Gears 5*). *(Exact canonical Tom's Hardware article URL was not captured verbatim beyond search redirect; accessed 2026-12-29.)* This illustrates that OS build/kernel updates often dwarf power-plan tweaks.

### Estimates
- **Balanced vs. High Performance vs. Ultimate Performance:** Across general community/hardware-tester consensus for Windows 11:
  - *Average FPS:* Typically within ~0–1% between Balanced, High Performance, and Ultimate Performance in GPU-bound scenes.
  - *1% lows:* Balanced can show minor ramp-up dips in bursty CPU-bound scenes; High Performance reduces ramp latency; Ultimate Performance offers **virtually zero measurable gain over High Performance** in gaming while raising idle draw/heat.
  - **Source limit:** Could not find verified source with a controlled, reproducible 2025–2026 multi-game benchmark table (mean + 1% low + watts + exact test rig) directly comparing all three plans side by side. Treat qualitative differences as directional, not guaranteed percentages.

### Opinions
- GPB should **never** blindly switch users to `Ultimate Performance` or force `CPMINCORES=100`:
  - On **dual-CCD AMD X3D** CPUs, switching away from **Balanced** or disabling core parking can break CCD isolation and *hurt* gaming FPS.
  - On **laptops/handhelds**, forcing High/Ultimate Performance drains battery and can induce thermal throttling that lowers sustained FPS.
- A safe GPB power profile offers **opt-in, per-game temporary plan switching** with guaranteed revert on game exit (and a warning/blocklist for dual-CCD X3D & battery mode), plus optional **EcoQoS tagging on user-approved non-game background apps** rather than killing them.

---

## 3. Windows Game Mode, HAGS, and Windowed Optimizations

### Facts
- **Windows Game Mode:** Built into Windows 10/11 to suppress background maintenance (e.g., Windows Update driver/OS restarts and notifications) and prioritize active game execution during contention. On dual-CCD AMD Ryzen X3D CPUs, Game Mode (with Xbox Game Bar) is also a prerequisite for AMD's core-parking scheduler coordination (see Section 4).
- **Hardware-Accelerated GPU Scheduling (HAGS):**
  - Introduced in Windows 10 May 2020 Update (v2004, build 19041); requires a **WDDM 2.7+** driver ([DirectX Dev Blog, Jun 30, 2020](https://devblogs.microsoft.com/directx/hardware-accelerated-gpu-scheduling/), accessed 2026-12-29).
  - Enabled by default on Windows 11.
  - **Hard feature requirement:** Required for **NVIDIA DLSS Frame Generation** (and referenced as required by AMD FSR Frame Generation in troubleshooting docs).
  - **Measured rasterized FPS impact:** Early controlled testing by Gamers Nexus and Tom's Hardware on GTX/RTX 20–30 series GPUs found **roughly -1% to +1% (within margin of error)** average FPS change, with isolated minor regressions/stutters on select titles/CPUs (e.g., *F1 2019* on lower-core CPUs noted in GN testing). *(Exact canonical GN/TH article URLs and publication dates were obscured by search redirects; accessed 2026-12-29.)*
  - **Documented conflicts:**
    - **OBS Studio:** The official OBS Studio KB warns that HAGS can cause stuttering, freezing, encoding lag, and capture issues because HAGS acts as an OS/driver-level black box outside OBS's control ([OBS Studio HAGS Guide](https://obsproject.com/kb/hardware-accelerated-gpu-scheduling-hags-guide), date not shown in search snippet, accessed 2026-12-29; corroborated across `obsproject/obs-studio` issues #8746, #10707, #12523).
    - **Legacy VR / video playback edge cases:** Older Meta/Oculus Link setups and specific video editing/playback workloads have reported stutter or glitches with HAGS enabled. **Could not find verified source** quantifying failure rates across 2025–2026 VR runtimes.
- **Optimizations for Windowed Games (Windows 11):**
  - Upgrades legacy DirectX 10 and DirectX 11 windowed/borderless games from the older blt-model presentation to the modern **DXGI flip-model presentation**, reducing presentation latency and unlocking Auto HDR / VRR benefits ([Microsoft Support: Optimizations for windowed games in Windows 11](https://support.microsoft.com/en-us/windows/optimizations-for-windowed-games-in-windows-11-39fee7ab-c42e-47f8-8ae5-13f6194b13a3), date not shown in search snippet; originally detailed in [DirectX Dev Blog: Updates in Graphics and Gaming, Feb 16, 2022](https://devblogs.microsoft.com/directx/updates-in-graphics-and-gaming/), accessed 2026-12-29).
- **Reboot caveat:** Toggling HAGS requires a system reboot to take effect.

### Estimates
- **Game Mode 1% lows:** Secondary/community gaming benchmarks commonly claim **<2–3% average FPS change** on clean high-end systems, with **10–14% 1% low improvements** on mid-range/laptop systems under heavy background load (browsers, Discord, updaters). **Source limit:** These exact percentage figures came from secondary tweak blogs rather than primary controlled peer-reviewed outlets like Gamers Nexus / TechSpot; treat as **unverified directional estimates**, not guaranteed gains.
- **Combined HAGS + Game Mode off:** One cited YouTube benchmark on *Black Myth: Wukong* reported ~5–6% lower average and 1% low FPS when disabling both, likely reflecting driver/queue overhead and background interference. Single-title anecdote only.

### Opinions
- **Default recommendation:** Leave **Game Mode ON**, **Optimizations for Windowed Games ON**, and **HAGS ON** on Windows 11.
- GPB should **detect and explain** HAGS state (e.g., flag "HAGS is OFF — DLSS Frame Gen unavailable" or "OBS stutter detected — HAGS toggle requires reboot"), **never** silently flip HAGS behind the user's back because it forces a reboot and breaks Frame Generation if disabled.

---

## 4. Process Priorities, Affinity, CPU Sets, Hybrid & X3D Scheduling, and Anti-Cheat

### Facts
- **Windows Scheduling Priorities:** Preemptive, priority-driven scheduler with levels **0–31**: `0` (zero-page thread), `1–15` (variable/dynamic priorities; eligible for OS dynamic boosts on foreground/I/O events), and `16–31` (real-time; static, never dynamically boosted). Effective base priority combines process priority class (`IDLE`, `BELOW_NORMAL`, `NORMAL`, `ABOVE_NORMAL`, `HIGH`, `REALTIME`) with thread priority ([Microsoft Learn: Scheduling Priorities](https://learn.microsoft.com/en-us/windows/win32/procthread/scheduling-priorities), date not shown in search snippet, accessed 2026-12-29).
- **Hard Affinity (`SetProcessAffinityMask`):**
  - Header: `winbase.h` (`Kernel32.lib`); minimum OS: Windows XP / Server 2003.
  - Access right required: **`PROCESS_SET_INFORMATION`**.
  - Takes a `DWORD_PTR` bitmask mapping logical processors; **restricted to a single processor group** on systems with >64 logical processors ([Microsoft Learn: SetProcessAffinityMask](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-setprocessaffinitymask), date not shown in search snippet, accessed 2026-12-29).
  - **Precedence:** Hard affinity **strictly overrides** CPU Sets whenever they conflict.
- **CPU Sets (`SetProcessDefaultCpuSets`):**
  - Header: `processthreadsapi.h` (`Kernel32.lib`); minimum OS: Windows 10 / Server 2016.
  - Access right required: **`PROCESS_SET_LIMITED_INFORMATION`** (narrower right than `PROCESS_SET_INFORMATION`).
  - Assigns an array of `ULONG` CPU Set IDs as a process default inherited by threads without explicit thread-selected sets; works seamlessly across >64 logical processors ([Microsoft Learn: SetProcessDefaultCpuSets](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-setprocessdefaultcpusets), [CPU Sets Overview](https://learn.microsoft.com/en-us/windows/win32/procthread/cpu-sets), dates not shown in search snippets, accessed 2026-12-29).
  - Acts as a **"soft" affinity preference** compatible with OS power management; the scheduler may spill over if needed.
- **Process Lasso-style Mechanisms (Bitsum):**
  - **ProBalance:** Background engine (`ProcessGovernor.exe`) monitors CPU load and temporarily lowers the priority class (typically to `BELOW_NORMAL`) of *background* CPU-bound processes that threaten system responsiveness, restoring priority once contention ends. Foreground/interactive apps are excluded by default.
  - **CPU Sets in Process Lasso:** Recommended over hard affinity for directing workloads to P-cores/E-cores or a specific AMD CCD without starving overloaded threads ([Bitsum Docs: CPU Sets](https://bitsum.com/apps/process-lasso/docs/cpu-sets/), date not shown in search snippet, accessed 2026-12-29).
- **Intel Thread Director (P-core / E-core Hybrid CPUs):**
  - On-die hardware microcontroller (12th Gen Intel Core and newer) that classifies thread runtime instruction mix/IPC/memory behavior and exposes hints via the **Hardware Feedback Interface (HFI)** (`IA32_HW_FEEDBACK_CONFIG` MSR / memory-resident table).
  - Windows 11's scheduler natively consumes Thread Director feedback; Windows 10 has limited recognition without full scheduler integration.
  - **Official guidance:** Intel and Microsoft advise against hard-coding `SetThreadAffinityMask` because it overrides Thread Director and can degrade performance or cause stutter ([Intel Game Dev Guide for 12th Gen Hybrid Architecture](https://www.intel.com/content/www/us/en/developer/articles/technical/game-dev-guide-for-12th-gen-intel-core-processor-hybrid-architecture.html), date not shown in search snippet, accessed 2026-12-29).
- **AMD Dual-CCD Ryzen X3D Scheduling (e.g., 7950X3D, 9950X3D):**
  - Asymmetric chiplets: **CCD0** has stacked 3D V-Cache (gaming-preferred); **CCD1** hits higher clock speeds (productivity-preferred). Without intervention, CPPC preferred-core rankings favor raw frequency (CCD1), hurting cache-sensitive games.
  - Automatic mitigation requires a 4-part chain: (1) **AMD Chipset Driver** (`AMD PPM Provisioning File Driver` / `amd3dvcacheSvc`), (2) **Windows Game Mode ON**, (3) **Xbox Game Bar** installed/updated (maintains the Known Good List / KGL game whitelist), and (4) **Balanced** Windows power plan.
  - When a KGL-recognized game runs, the non-X3D CCD is dynamically parked so game threads remain on the 3D V-Cache CCD. Unrecognized games/benchmarks or background apps waking the parked CCD can drop FPS or cause stutter. *(Source: Tom's Hardware / TechPowerUp reviews referenced in search; exact canonical review URLs not returned verbatim; accessed 2026-12-29.)*
- **Anti-Cheat Restrictions (CRITICAL):**
  - Kernel-level anti-cheats such as **Easy Anti-Cheat (EAC)** and **BattlEye** strip/deny external `OpenProcess` handles requesting `PROCESS_SET_INFORMATION` or `PROCESS_VM_WRITE`, returning `Access is denied` to Task Manager, Process Lasso, and third-party optimizers trying to alter a live protected game's affinity or priority.
  - Applying rules on a parent launcher executable (inheritance) or using softer mechanisms (`CPU Sets` / `PROCESS_SET_LIMITED_INFORMATION`) sometimes works for non-protected or launcher-spawned workloads, though heavily protected games may still block direct handle access.

### Estimates
- **Could not find verified source** quantifying average FPS gains from ProBalance alone on modern 8+ core CPUs when no background compile/scan/updater is running (expected gain when idle: ~0%).

### Opinions
- **Never** touch `REALTIME_PRIORITY_CLASS` (starves OS input/audio/DPC handlers and can hang the system).
- **Never** fight or attempt to bypass anti-cheat handle protections. If `OpenProcess` returns `ERROR_ACCESS_DENIED`, GPB must fail gracefully, log "Protected process — skipped," and offer only safe *background-process* throttling (lowering other user apps to `BELOW_NORMAL` or EcoQoS while playing).
- **Do not** auto-apply affinity masks to Intel hybrid CPUs by default. Reserve opt-in CPU Sets rules for documented edge cases (e.g., dual-CCD X3D game missing from Xbox Game Bar's KGL whitelist), with an immediate one-click reset.

---

## 5. DirectX 11 vs. DirectX 12 vs. Vulkan & External Visibility

### Facts

| Dimension | DirectX 11 | DirectX 12 | Vulkan |
| :--- | :--- | :--- | :--- |
| **Command Recording** | Single Immediate Context (+ inefficient Deferred Contexts serialized to Immediate) | Multi-threaded Direct Command Lists + reusable Bundles | Multi-threaded Primary & Secondary `VkCommandBuffer` (`VkCommandPool`) |
| **Work Submission** | Implicit driver management | Explicit via `ID3D12CommandQueue::ExecuteCommandLists` | Explicit via `vkQueueSubmit` |
| **State Management** | Loose, decoupled state blocks (`OMSetBlendState`, etc.) | Immutable **Pipeline State Object (PSO)** (`ID3D12PipelineState`) | Immutable **PSO** (`VkPipeline`) |
| **Runtime Driver Overhead** | High (driver resolves/recompiles states at draw time) | Low (front-loaded to PSO creation) | Low (front-loaded to PSO creation) |
| **Shader Compilation** | FXC / runtime or lazy driver matching | DXC / ahead-of-time; mitigated by **ASD** on supported storefronts | Glslang/DXC → SPIR-V; mitigated by pipeline caches / GPL |
| **Primary Stutter Mode** | Single-thread CPU bottleneck / driver stall | Mid-game PSO compilation stutter if uncached | Mid-game pipeline compilation stutter if uncached |

*(Synthesized from Microsoft Learn DirectX 11/12 programming guides, [ASD announcements](https://devblogs.microsoft.com/directx/introducing-advanced-shader-delivery/), and NVIDIA/Vulkan developer documentation; accessed 2026-12-29.)*

- **External Visibility Without Injection (ETW + DXGI + PresentMon):**
  - **Event Tracing for Windows (ETW)** captures graphics subsystem events at the DXGI / DDI / kernel boundary, working uniformly across **DirectX 9/11/12, Vulkan, and OpenGL** with **zero DLL injection** (low anti-cheat risk).
  - **`GameTechDev/PresentMon`** ([GitHub repo](https://github.com/GameTechDev/PresentMon), **MIT License**):
    - Components: `PresentData/` (ETW collector/analyzer), `IntelPresentMon/` service (merges ETW + vendor SDK telemetry via ADL, NVAPI/NVML, IGCL, WMI), C/C++ API (`PresentMonAPI2.dll`), and D3D11 overlay/capture GUI.
    - Tracks frame lifecycle metrics including CPU duration/busy time, **GPU Busy** (isolating CPU-bound vs. GPU-bound frames), wait time, flip/presentation events, MPO status, and dropped frames.
    - **Verified GitHub Release Timeline:**
      - `v2.3.0`: Dec 16, 2024
      - `v2.4.0`: Nov 10, 2025
      - `v2.5.0`: Mar 25, 2026 *(binaries later pulled due to downstream compatibility conflicts)*
      - `v2.5.1`: Jun 30, 2026
      - `v2.6.0`: Sep 21, 2026
      - `v2.6.1`: Dec 4, 2026
  - **Privilege Requirement for ETW / PresentMon:**
    - By default, starting system-wide kernel/ETW trace sessions requires **Administrator** privileges (otherwise returns `error: failed to start trace session (access denied)`).
    - **Non-admin alternative:** Adding the standard user account to the Windows built-in **`Performance Log Users`** local group (plus sign-out/sign-in to refresh the token) allows starting trace sessions without full admin rights.
    - **Limitations in non-admin mode:** Cannot trace processes owned by other users or elevated accounts (appear as `<error>`), and certain hardware telemetry counters from vendor APIs may still require elevation.

### Estimates
- PresentMon v2.6.x switched to fine-grained per-metric telemetry providers and event-driven polling to reduce idle wake-ups, lowering background CPU overhead compared to continuous high-frequency timer polling. **Could not find verified source** citing an exact CPU% or RAM MB figure for PresentMon Service across hardware configs.

### Opinions
- For GPB on Windows, **embedding or integrating PresentMon v2.6.x (`PresentData` / `PresentMonAPI2.dll`, MIT)** is vastly superior to building custom DLL/DirectX/Vulkan hooks: it avoids anti-cheat flags, covers DX11/DX12/Vulkan/OpenGL uniformly, and ships **GPU Busy** out of the box.

---

## 6. GPU Vendor Control & Telemetry APIs

### Facts

| Vendor / SDK | Repo / Docs & License | Current Version / Tagging | Read (Telemetry) | Write (Clocks / Power / Fan / Voltage) | Privilege / Hardware Caveats |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **NVIDIA NVAPI** | [developer.nvidia.com/nvapi](https://developer.nvidia.com/nvapi) / [github.com/NVIDIA/nvapi](https://github.com/NVIDIA/nvapi) — **MIT License** on public repo libs | Branch-tagged Developer SDKs (e.g., `R615-Developer SDK`, `R620-Developer SDK`; accessed 2026-12-29) | Temps, utilization, default clocks (`NvAPI_GPU_GetClockFrequencies`), fan tach (`NvAPI_GPU_GetTachReading`) | Heavily restricted in public headers; consumer OC offsets & manual fan curves often require undocumented/private NVAPI ordinals or signed/OEM hooks | Write calls return `NVAPI_INVALID_USER_PRIVILEGE` / `NVAPI_ACCESS_DENIED` without **Admin**; NVIDIA locks consumer voltage/clock controls tightly |
| **NVIDIA NVML** | Public NVIDIA Management Library (no GitHub license check performed) | Part of driver / CUDA toolkit | Full telemetry (enterprise + Maxwell+ GeForce) | Power cap via `nvmlDeviceSetPowerManagementLimit` / `_v2` (within VBIOS min/max constraints) | **Always requires Admin/root**; non-admin returns `NVML_ERROR_NO_PERMISSION`. Consumer GeForce supports basic power cap; enterprise EULA/features restricted on GeForce |
| **AMD ADLX** | [github.com/GPUOpen-LibrariesAndSDKs/ADLX](https://github.com/GPUOpen-LibrariesAndSDKs/ADLX) — **MIT License** | **v2.0** (released **Sep 16, 2026**; adds `ADLXPybind` & MCP servers) | Display, 3D graphics, perf metrics, temps, clocks, power, VRAM | `GPUTuning` / `PowerTuning` (Overdrive: clocks, voltage, power limit, fan curves, Zero RPM, memory timings) | **Write operations require Admin** on Windows; read operations may work non-admin depending on driver context; always query capability bounds first |
| **AMD ADL (Legacy)** | [github.com/GPUOpen-LibrariesAndSDKs/display-library](https://github.com/GPUOpen-LibrariesAndSDKs/display-library) | Legacy framework (superseded by ADLX) | Legacy telemetry | Overdrive 8 (`ADL2_Overdrive_Caps`, clock/voltage/fan) | Same Admin requirement for writes; avoid for new code unless supporting legacy GPUs |
| **Intel IGCL** | [github.com/intel/drivers.gpu.control-library](https://github.com/intel/drivers.gpu.control-library) — **Intel Software License Agreement** (proprietary/custom header license) | Base v1.0 (mid-2021+), synced to driver builds (e.g., v306) | `ctlPowerTelemetryGet`, `ctlFan*`, `ctlMemory*` via **oneAPI Level Zero** (`CTL_INIT_FLAG_USE_LEVEL_ZERO`) | `ctlOverclock*` (`GpuFrequencyOffset`, `PowerLimit`, `TemperatureLimit`, VRAM offset, V/F curves) | Telemetry APIs are **64-bit only** (Level Zero loader constraint). Writes require **Admin** (else `CTL_RESULT_ERROR_INSUFFICIENT_PERMISSIONS`). **iGPUs / Lunar Lake / Xe2 integrated graphics** return unsupported (`CTL_RESULT_ERROR_CORE_OVERCLOCK_NOT_SUPPORTED`) |

*(Note: Verify exact redistribution terms of Intel's custom Software License Agreement before bundling IGCL headers/wrappers in a distributed binary.)*

### Estimates
- Standard-user (non-admin) telemetry coverage is generally high for basic clock/temp/usage queries across all three SDKs, while **zero** safe GPU power/clock/fan write operations work without Administrator elevation on Windows.

### Opinions
- **GPB v1 scope:** Keep the main GPB client **non-elevated** and **read-only** for GPU telemetry (via PresentMon Service / NVAPI / ADLX / IGCL). Do *not* chase undocumented NVAPI ordinals for GeForce overclocking/fan overrides—driver updates break them silently and risk instability.
- If GPB later adds opt-in power-limit capping (e.g., eco/quiet mode on laptops/dGPUs), isolate writes behind an explicit UAC-prompted helper, validate min/max VBIOS limits, record original values to disk before applying, and provide a visible **one-click revert** plus automatic crash/exit restore.

---

## 7. Windows Handheld Specifics (ROG Ally / Ally X, Legion Go, Xbox FSE)

### Facts
- **Xbox Full Screen Experience (FSE) / "Xbox Mode":**
  - Microsoft's controller-first full-screen shell for Windows 11 handhelds (ASUS ROG Ally / Ally X, Lenovo Legion Go, and Insider/rollout 24H2/25H2 builds under `Settings > Gaming > Xbox mode`). *(Verified title: "Windows Gaming: Full screen experience" on Microsoft Support; exact canonical URL was malformed in search snippet and omitted rather than fabricated; accessed 2026-12-29.)*
  - **What it changes:** Suppresses non-essential background tasks, desktop Explorer shell elements (taskbar), and startup apps when launched into FSE.
  - **Measured RAM savings:** Real-world testing reported **~5% to 9% lower background RAM usage (~1 GB to 1.5 GB freed)**, relevant on shared-memory/UMA handheld APUs (e.g., AMD Ryzen Z1 Extreme) where system RAM and VRAM share one pool. *(Source: TechPowerUp / community testing surfaced in search; exact canonical URL not returned verbatim; accessed 2026-12-29.)*
  - **Measured FPS impact:** Benchmarks across *Cyberpunk 2077*, *Horizon Zero Dawn*, *Black Myth: Wukong*, and *Counter-Strike 2* show **0 to 2 FPS difference** (within margin of error), with the main benefit being reduced background interruptions/micro-stutter. *(Source: Rock Paper Shotgun / YouTube / community tests; exact canonical URLs not returned verbatim; accessed 2026-12-29.)*
  - **Overlap with manual optimization:** Testers note that systems already stripped of bloatware or running lightweight utilities (e.g., G-Helper on ROG Ally) see virtually zero additional performance gain from Xbox FSE beyond UX convenience.
- **Advanced Shader Delivery on Handhelds:** Microsoft debuted ASD on the **ROG Xbox Ally** and **ROG Xbox Ally X** to eliminate long first-launch shader compilation and mid-game PSO stutter on constrained handheld APUs ([DirectX Dev Blog, Aug 20, 2025](https://devblogs.microsoft.com/directx/introducing-advanced-shader-delivery/), accessed 2026-12-29).

### Estimates
- Exact TDP/battery-life savings from Xbox FSE alone across handheld models: **Could not find verified source** with controlled watt-hour discharge measurements isolating FSE from manual background-app closure.

### Opinions
- On Windows handhelds, GPB should **not** compete with Xbox FSE or OEM shells (or forcibly disable `explorer.exe`). Instead, GPB should detect handheld/UMA + battery state, warn against High/Ultimate Performance plans on battery, track **shared RAM + VRAM pool pressure**, and surface ASD/shader-precache readiness where detectable.

---

## 8. GPB Engineering Implications (Windows)

| Capability | Recommended Approach | Elevation Needed? | Anti-Cheat Risk | Revert Safety |
| :--- | :--- | :--- | :--- | :--- |
| Frame pacing & GPU Busy bottleneck detection | PresentMon v2.6.x (`PresentData` / `PresentMonAPI2.dll`, MIT) | Admin **or** `Performance Log Users` group | **Very low** (ETW, no DLL injection) | Read-only |
| VRAM/RAM budget & pressure alerts | DXGI `QueryVideoMemoryInfo` + OS memory counters | No | None | Read-only |
| Detect Game Mode / HAGS / Windowed Optimizations | Read OS settings & explain trade-offs (e.g., Frame Gen vs OBS) | No (read); reboot for HAGS change | None | Explicit user toggle only |
| Background app contention relief | User-approved allowlist: `BELOW_NORMAL` / EcoQoS on *non-game* apps | No (same-user apps) | None (never touches game) | Auto-restore on game exit |
| Dual-CCD X3D scheduling fix (missing KGL games) | Check Chipset Driver + Game Bar + Balanced plan first; opt-in CPU Sets rule as fallback | No (`PROCESS_SET_LIMITED_INFORMATION`) | Low–Moderate (graceful skip if denied) | Clear CPU Sets on exit |
| Power plan switching (desktop AC only) | Opt-in Balanced → High Performance on AC, blocked on dual-CCD X3D & battery | No (`powercfg` standard for scheme switch in user context; check per policy) | None | Restore original GUID on exit + crash recovery |
| GPU power capping (optional future module) | ADLX (MIT), NVML, IGCL (`ctlOverclock` where supported) | **Yes (UAC helper)** | None | Save original limit; 1-click + exit revert |
| Hard affinity / `REALTIME` priority / RAM cleaners / anti-cheat bypass | **Do not implement** | — | High / Destructive | — |

---

## 9. Source Index (Verified Access Date: 2026-12-29)

1. Microsoft DirectX Dev Blog — *Hardware Accelerated GPU Scheduling* (June 30, 2020): https://devblogs.microsoft.com/directx/hardware-accelerated-gpu-scheduling/
2. Microsoft DirectX Dev Blog — *Updates in Graphics and Gaming* (February 16, 2022): https://devblogs.microsoft.com/directx/updates-in-graphics-and-gaming/
3. Microsoft Support — *Optimizations for windowed games in Windows 11* (date not shown in snippet): https://support.microsoft.com/en-us/windows/optimizations-for-windowed-games-in-windows-11-39fee7ab-c42e-47f8-8ae5-13f6194b13a3
4. Microsoft DirectX Dev Blog — *Introducing Advanced Shader Delivery* (August 20, 2025): https://devblogs.microsoft.com/directx/introducing-advanced-shader-delivery/
5. Microsoft DirectX Dev Blog — *Advanced Shader Delivery: What's New at GDC 2026* (March 12, 2026): https://devblogs.microsoft.com/directx/advanced-shader-delivery-whats-new-at-gdc-2026/
6. Microsoft DirectX Dev Blog — *Advanced Shader Delivery expands Public Preview with AMD* (May 15, 2026): https://devblogs.microsoft.com/directx/advanced-shader-delivery-expands-public-preview-with-amd/
7. Microsoft Learn — *DXGI_QUERY_VIDEO_MEMORY_INFO structure*: https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_4/ns-dxgi1_4-dxgi_query_video_memory_info
8. Microsoft Learn — *IDXGIAdapter3::QueryVideoMemoryInfo method*: https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_4/nf-dxgi1_4-idxgiadapter3-queryvideomemoryinfo
9. Microsoft Learn — *DSTORAGE_COMPRESSION_FORMAT enumeration* (last updated Nov 24, 2026): https://learn.microsoft.com/en-us/windows/win32/api/dstorage/ne-dstorage-dstorage_compression_format
10. Microsoft Learn — *SetProcessDefaultCpuSets function*: https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-setprocessdefaultcpusets
11. Microsoft Learn — *CPU Sets overview*: https://learn.microsoft.com/en-us/windows/win32/procthread/cpu-sets
12. Microsoft Learn — *SetProcessAffinityMask function*: https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-setprocessaffinitymask
13. Microsoft Learn — *Scheduling Priorities*: https://learn.microsoft.com/en-us/windows/win32/procthread/scheduling-priorities
14. Microsoft Learn — *Quality of Service* (EcoQoS): https://learn.microsoft.com/en-us/windows/win32/procthread/quality-of-service
15. Intel Developer Zone — *Game Dev Guide for 12th Gen Intel Core Processor Hybrid Architecture*: https://www.intel.com/content/www/us/en/developer/articles/technical/game-dev-guide-for-12th-gen-intel-core-processor-hybrid-architecture.html
16. Bitsum — *Process Lasso Docs: CPU Sets*: https://bitsum.com/apps/process-lasso/docs/cpu-sets/
17. OBS Project — *Hardware-Accelerated GPU Scheduling (HAGS) Guide*: https://obsproject.com/kb/hardware-accelerated-gpu-scheduling-hags-guide
18. Intel GameTechDev — *PresentMon* (MIT License; v2.3.0 Dec 16, 2024 – v2.6.1 Dec 4, 2026): https://github.com/GameTechDev/PresentMon
19. NVIDIA — *NVAPI Developer Portal*: https://developer.nvidia.com/nvapi
20. NVIDIA — *NVAPI GitHub Repository* (MIT License): https://github.com/NVIDIA/nvapi
21. AMD GPUOpen — *ADLX* (MIT License; v2.0 released Sep 16, 2026): https://github.com/GPUOpen-LibrariesAndSDKs/ADLX
22. AMD GPUOpen — *Display Library (ADL, legacy)*: https://github.com/GPUOpen-LibrariesAndSDKs/display-library
23. Intel — *Graphics Control Library (IGCL)* (Intel Software License Agreement): https://github.com/intel/drivers.gpu.control-library

*(Additional secondary/benchmark sources noted inline without verbatim canonical URLs due to search redirect masking: Hardware Unboxed / Tom's Hardware KB5041587 Aug 2024 coverage, Gamers Nexus / Tom's Hardware early HAGS testing, Tom's Hardware / TechPowerUp dual-CCD X3D Game Bar core-parking reviews, Microsoft Support "Windows Gaming: Full screen experience" & TechPowerUp/Rock Paper Shotgun Xbox FSE coverage.)*

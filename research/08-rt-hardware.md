# 08 — Ray Tracing, Path Tracing & GPU Hardware Tuning Research

**Date:** 2026-12-29  
**Scope:** External Ray Tracing (RT) / Path Tracing tunability, GPU vendor architectures and external control APIs (NVIDIA, AMD, Intel, Apple Silicon), integrated GPUs & handheld APUs, hybrid laptop GPU routing, and safe vs. unsafe hardware tuning boundaries for GPB (cross-platform game performance booster).  
**Evidence Policy:** Every claim is categorized under **Facts**, **Estimates**, or **Opinions**. Direct canonical URLs returned by verification searches are cited with publication/release date where known and access date (`accessed 2026-12-29`). Where a specific primary URL or figure could not be independently confirmed, it is explicitly marked `Could not find verified source`.

---

## Executive Summary

1. **External RT tuning is strictly bounded.** Without game source code, engine hooks, or mods, GPB can only inspect hardware RT capabilities (DXR tiers, Vulkan RT extensions, Metal RT support), adjust publicly documented config files (where shipping builds honor them and anti-cheat permits), lower rendering resolution/apply pre-RT upscaling via launch args or display scaling, and trigger official driver-level overrides (e.g., NVIDIA App DLSS Ray Reconstruction model preset override on titles with native RR). It **cannot** modify BVH build frequency/LOD, ray count/bounces, internal denoiser passes, per-effect RT toggles, or Shader Binding Tables (SBT).
2. **Vendor API maturity varies sharply by OS and platform.**
   - **Windows dGPUs** offer the deepest official APIs: NVIDIA (`NVAPI`/`DRS` + `NVML`), AMD (`ADLX`, replacing deprecated `ADL`), and Intel (`IGCL` with `CTL_INIT_FLAG_USE_LEVEL_ZERO`).
   - **Linux dGPUs** expose standard `hwmon`/DRM sysfs interfaces (`amdgpu` `power1_cap` and gated `pp_od_clk_voltage`, Intel `xe`/`i915` `hwmon` `power1_max`, NVIDIA `NVML` / `nvidia-smi -pl`).
   - **Apple Silicon** locks clock, voltage, and TDP registers in firmware (`pmgr`); there are **zero** user-accessible OC/voltage/TDP knobs even with SIP disabled. Only read-only monitoring (`powermetrics`) and a risky runtime wired-memory cap (`iogpu.wired_limit_mb`) exist.
3. **Hybrid laptop GPU routing yields measurable gains.** Bypassing the iGPU copy path (MUX switch / Advanced Optimus / AMD SmartAccess Graphics) delivers roughly **~9% higher average FPS** at maximum settings (and larger gains in CPU-bound, high-FPS esports titles) plus reduced end-to-end latency.
4. **Power-limit clamping ≠ overclocking.** Capping GPU TDP/power within VBIOS-advertised `[min, max]` bounds is generally safe and non-persistent (reverts on reboot or reset). Overclocking, undervolting, custom fan curves, kernel boot parameters (`amdgpu.ppfeaturemask`), persistent `sysctl.conf` edits, and BIOS changes carry hardware/stability risk and must be **off by default**, gated by explicit opt-in, and paired with a visible one-click revert.

---

## 1. Ray Tracing (RT) & Path Tracing: External Control Boundary

### 1.1 Facts

#### Capability Detection APIs (Safe, Read-Only, User-Space)
Before recommending RT presets or upscaling profiles, GPB can query hardware RT support using standard graphics APIs with zero elevation or game injection:

| Graphics API | Detection Mechanism | Granularity & Key Fields | Official Reference |
| --- | --- | --- | --- |
| **DirectX 12 (DXR)** | `ID3D12Device::CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS5, ...)` | Returns `D3D12_FEATURE_DATA_D3D12_OPTIONS5::RaytracingTier` (`TIER_1_0` for dedicated RT pipeline/AS builds; `TIER_1_1` adds inline `RayQuery`, indirect AS builds, etc.). | [D3D12_FEATURE_DATA_D3D12_OPTIONS5](https://learn.microsoft.com/en-us/windows/win32/api/d3d12/ns-d3d12-d3d12_feature_data_d3d12_options5) (accessed 2026-12-29); [DXR Functional Spec](https://microsoft.github.io/DirectX-Specs/d3d/Raytracing.html) (accessed 2026-12-29) |
| **DXR 1.2 (Preview/2025+)** | DirectX Agility SDK + Shader Model 6.9 | Announced at GDC March 2025. Standardizes **Opacity Micromaps (OMMs)** (1-bit/2-bit sub-triangle opacity grids avoiding expensive any-hit shaders) and **Shader Execution Reordering (SER)** (mandatory SM 6.9 compilation support, graceful fallback on hardware without reordering). | [Microsoft DirectX Blog: DXR 1.2 at GDC 2025](https://devblogs.microsoft.com/directx/announcing-directx-raytracing-1-2-pix-neural-rendering-and-more-at-gdc-2025/) (published March 2025; accessed 2026-12-29) |
| **Vulkan** | `vkGetPhysicalDeviceFeatures2` (`pNext` chain) + extension enumeration | Granular booleans across three core extensions: `VK_KHR_acceleration_structure` (BLAS/TLAS), `VK_KHR_ray_tracing_pipeline` (`VkPhysicalDeviceRayTracingPipelineFeaturesKHR` — `rayTracingPipeline`, `rayTracingPipelineTraceRayIndirect`, `rayTraversalPrimitiveMotion`), and `VK_KHR_ray_query` (`VkPhysicalDeviceRayQueryFeaturesKHR` — inline ray tracing). | [VK_KHR_ray_tracing_pipeline](https://registry.khronos.org/vulkan/specs/latest/html/vkspec.html#VK_KHR_ray_tracing_pipeline), [VK_KHR_ray_query](https://registry.khronos.org/vulkan/specs/latest/html/vkspec.html#VK_KHR_ray_query), [VK_KHR_acceleration_structure](https://registry.khronos.org/vulkan/specs/latest/html/vkspec.html#VK_KHR_acceleration_structure) (accessed 2026-12-29) |
| **Apple Metal** | Metal device capability queries + `MTLAccelerationStructure` | Hardware-accelerated RT (dedicated traversal/intersection blocks and mesh shading) introduced with **M3 (Apple9 GPU family)** and continued/upgraded in M4 and M5 (Apple10, 3rd-gen RT). Metal exposes `MTLAccelerationStructure`, intersectors, intersection queries, and per-primitive data. | [Apple Developer: Ray tracing with acceleration structures](https://developer.apple.com/documentation/metal/ray-tracing-with-acceleration-structures) (accessed 2026-12-29) |

- **Measured DXR 1.2 Impact (Vendor-Reported):** In Microsoft's GDC March 2025 announcement, Microsoft and Remedy Entertainment (*Alan Wake 2*) demonstrated up to **2.3x** speedup in path-traced scenes heavy on alpha-tested geometry with OMMs and up to **2x** speedup in select RT/PT workloads with SER ([Microsoft DirectX Blog, March 2025](https://devblogs.microsoft.com/directx/announcing-directx-raytracing-1-2-pix-neural-rendering-and-more-at-gdc-2025/)). *Reliability caveat:* These are vendor/partner showcase figures for specific bottleneck scenes, not universal game averages.

#### What CAN Be Tuned From Outside a Game (Non-Invasive)

| External Lever | How It Works | Prerequisites & Limits | Anti-Cheat / Safety |
| --- | --- | --- | --- |
| **Documented config-file presets** (e.g., Unreal Engine 5) | Editing user-writable `.ini` files such as `%LocalAppData%\[Project]\Saved\Config\Windows\GameUserSettings.ini` (`[ScalabilityGroups]`, e.g., `sg.ResolutionQuality`, `sg.GlobalIlluminationQuality`, `sg.ReflectionQuality`, `sg.ShadowQuality`) or `Engine.ini` (`[SystemSettings]`, e.g., `r.RayTracing.Enable`, `r.RayTracing.Reflections`, `r.RayTracing.GlobalIllumination`, `r.RayTracing.Shadows`, `r.RayTracing.SkyLight`). | Shipping builds often lock `Engine.ini` overrides, apply Device Profiles *after* Scalability Groups (overriding user selections), or ignore undefined CVars. First-launch defaults in `DefaultGameUserSettings.ini` are only read once. *Source:* Epic Games UE5 documentation (direct exact sub-URL could not be verified from redirect; `dev.epicgames.com` UE5 Scalability & Ray Tracing docs, accessed 2026-12-29). | **Moderate caution:** Generally benign in single-player titles, but modifying config files to strip fog/shadows/foliage in competitive multiplayer games can violate ToS or trigger integrity checks. GPB should restrict config edits to single-player/verified allowlisted titles with backup & revert. |
| **Resolution / Pre-RT upscaling via launch args or display mode** | Lowering the game's output resolution (e.g., via documented engine launch flags like `-ResX`/`-ResY` where supported) or configuring desktop/gamescope scaling shrinks the primary ray count dispatched per frame (since most games cast rays proportionally to internal render resolution). | In-engine upscalers (DLSS/FSR/XeSS/MetalFX) work *better* because UI stays native and motion vectors are preserved; lowering display resolution blurs HUD/UI unless a clean spatial scaler is used. | **Safe** when using standard CLI flags or display mode APIs. |
| **NVIDIA App DLSS Ray Reconstruction Override** | Officially supported driver-level model preset override inside the NVIDIA App (`Graphics > Program Settings/Global Settings > Driver Settings > DLSS Override – Model Presets > Custom > Ray Reconstruction`). | **Requires native game support** for DLSS Ray Reconstruction — it upgrades/overrides the AI denoiser model preset; it **cannot inject** RR into unsupported games. Introduced alongside DLSS 4 / GeForce Game Ready Driver **572.16** (**January 30, 2025**; [NVIDIA News](https://www.nvidia.com/en-us/geforce/news/rtx-5090-5080-dlss-4-game-ready-driver/), accessed 2026-12-29) and expanded to global overrides in the **August 2025** NVIDIA App update ([NVIDIA News](https://www.nvidia.com/en-us/geforce/news/nvidia-app-update-global-dlss-overrides-rtx-40-series-smooth-motion/), accessed 2026-12-29). *(Note: Secondary tech/community reports reference a 2nd-generation transformer Preset F / DLSS 4.5 update requiring driver 580.88+; exact primary NVIDIA Newsroom URL for that 2026/Preset F update could not be independently verified.)* | **Safe** — official signed vendor driver path, no binary injection. |
| **Vendor RT-adjacent driver profiles** | Routing workload to the discrete GPU (see §6), enforcing power ceilings, or applying official vendor low-latency / frame-generation profiles (where not conflicting with in-game FG). | Cannot alter internal RT pipeline topology. | **Safe** via official driver paths. |

#### What CANNOT Be Tuned Externally (Requires Engine Source, Hooks, or Mods)

Without modifying game binaries, injecting DLLs/layers, hooking DirectX/Vulkan/Metal calls, or accessing source code, an external tool **cannot**:
- Change **BVH (BLAS/TLAS) build/refit frequency**, build quality flags (`PREFER_FAST_TRACE` vs. `PREFER_FAST_BUILD`), or clustered LOD / PTLAS layouts.
- Change **ray count per pixel (spp)**, maximum **ray recursion depth / bounce count**, or secondary ray culling thresholds.
- Swap, tune, or disable **internal denoising passes** (e.g., SVGF, ReBLUR/ReLAX, NRD, custom temporal accumulators) — except via NVIDIA's official signed RR model override on natively supported titles.
- Toggle **individual RT effects** (e.g., disabling RT shadows while keeping RT reflections or RTGI) unless the game itself exposes those toggles in menus or unencrypted config files.
- Rebind or modify **Shader Binding Tables (SBT)**, inline `RayQuery` call sites, hit-group shaders, Opacity Micromap baking, or SER `ReorderThread` hints.

*(Note: Modifying live shader pipelines, intercepting API calls, or swapping DLLs such as OptiScaler/unofficial mods violates anti-cheat policies in protected multiplayer titles and falls outside safe non-invasive tuning.)*

### 1.2 Estimates
- Because ray count and screen-space denoiser work typically scale roughly linearly with internal render pixel count (in primary-ray-driven RT effects), dropping from 4K (8.29M px) to 1440p (3.69M px) reduces primary ray workload by roughly **~55%**, and 1440p → 1080p (2.07M px) reduces it by roughly **~44%**. Exact FPS gains vary heavily by fixed-cost BVH updates, CPU draw-call overhead, and shader occupancy.

### 1.3 Opinions
- **For GPB:** Present RT guidance primarily as **capability detection + honest pre-launch presets** ("Hardware RT tier detected; lower internal render scale or switch to Performance upscaling before turning off RT effects manually in-game"). Avoid advertising "external RT optimization" or shipping brittle `Engine.ini` hacks globally across games — UE5 shipping builds frequently ignore them or introduce visual corruption/crashes.

---

## 2. GPU Vendor Capabilities, Limits & External Control APIs

### 2.1 NVIDIA (GeForce RTX 20 / 30 / 40 / 50)

#### Facts
**RT Core & Architecture Progression**

| Series | Architecture | RT Core Gen | Key RT & Pipeline Capabilities |
| --- | --- | --- | --- |
| **RTX 20** | Turing | **1st Gen** | First consumer hardware-accelerated RT & Tensor cores (DLSS 1/2). |
| **RTX 30** | Ampere | **2nd Gen** | Doubled ray-triangle intersection throughput vs. Turing; concurrent BVH traversal & shading. |
| **RTX 40** | Ada Lovelace | **3rd Gen** | Added **Opacity Micromap (OMM)** and **Displaced Micro-Mesh (DMM)** engines; DLSS 3 Frame Generation; **Smooth Motion** added publicly Aug 2025. |
| **RTX 50** | Blackwell | **4th Gen** | Dedicated **Triangle Cluster Decompression & Intersection Engine**, **Partitioned TLAS (PTLAS)** for mega-geometry, up to **8x** ray-triangle intersection rate in complex geometry scenarios (vendor whitepaper metric), 5th-gen Tensor Cores (FP4/FP6), GDDR7, PCIe 5.0, DP 2.1b; **DLSS 4 Multi-Frame Generation** (up to 3 AI frames per rendered frame) and **Reflex 2 (Frame Warp)**. |

*Sources:* [NVIDIA GeForce News: RTX 5090/5080 & DLSS 4 (Jan 30, 2025)](https://www.nvidia.com/en-us/geforce/news/rtx-5090-5080-dlss-4-game-ready-driver/), [NVIDIA News: RTX 40 Smooth Motion & Global DLSS Overrides (Aug 2025)](https://www.nvidia.com/en-us/geforce/news/nvidia-app-update-global-dlss-overrides-rtx-40-series-smooth-motion/); Blackwell architecture whitepaper details summarized via official vendor documentation (direct PDF URL could not be verified from search redirect; accessed 2026-12-29).

**Driver-Level Features (External Control Surface)**
- **NVIDIA Smooth Motion:** Driver-based AI frame interpolation inserting 1 AI frame between 2 rendered frames for **DirectX 11, DirectX 12, and Vulkan** games lacking native DLSS Frame Generation.
  - Supported GPUs: **RTX 50** (launched Jan 2025 with NVIDIA App v11.0.2+) and **RTX 40** (preview driver 590.26 in July 2025; public rollout **Aug 18–19, 2025**). **Not officially supported on RTX 20/30 or GTX.**
  - Official conflict warning: **Do not combine Smooth Motion with native DLSS FG or FSR FG** — causes performance drops and HUD/UI flickering. ([NVIDIA News, Aug 2025](https://www.nvidia.com/en-us/geforce/news/nvidia-app-update-global-dlss-overrides-rtx-40-series-smooth-motion/)).
- **NVIDIA Reflex & Reflex 2 (Frame Warp):**
  - Reflex (Low Latency) is an **in-engine SDK** (built atop NVAPI on Windows) eliminating the GPU render queue; basic driver-level "Low Latency Mode" exists globally/per-profile, whereas true Reflex requires game integration.
  - **Reflex 2** adds **Frame Warp** — sampling the latest mouse/input state right before scanout and warping the frame to match; NVIDIA cites **up to 75%** end-to-end latency reduction (vendor figure). Actual game availability & hardware scope beyond Blackwell announcements require per-title verification (`Could not find verified source` for full shipped game list as of 2026-12-29).

**External Control APIs**
- **NVAPI Driver Settings (DRS) — Windows:** Manages per-application 3D profiles via the public DRS lifecycle (`NvAPI_DRS_CreateSession`, `NvAPI_DRS_LoadSettings`, `NvAPI_DRS_SetSetting`, `NvAPI_DRS_SaveSettings`, `NvAPI_DRS_DestroySession`). Note: `D3DOGL_GPU_MAX_POWER_ID` (`0x10D1EF29`) appears in some exported `NvApiDriverSettings.h` copies/third-party wrappers, but **no canonical `docs.nvidia.com` URL confirming that hex constant in the public API could be independently verified** — treat it as unverified rather than a stable public contract. Similarly, `NvAPI_GPU_ClientPowerPolicies*` functions are private/undocumented internal NVAPI interfaces (`0x34206D86` etc.) and should not be relied upon. For supported, public programmatic GPU power-limit control, use **NVML** below. Requires official NVAPI SDK headers/license; some driver settings require elevation or are gated to NVIDIA-signed control surfaces.
- **NVML (NVIDIA Management Library) — Windows & Linux:** C-based monitoring and device-control API underlying `nvidia-smi` ([NVML API Reference](https://docs.nvidia.com/deploy/nvml-api/), accessed 2026-12-29).
  - Power-limit functions: `nvmlDeviceGetPowerManagementLimitConstraints(device, &min, &max)`, `nvmlDeviceGetPowerManagementDefaultLimit`, `nvmlDeviceGetEnforcedPowerLimit`, and **`nvmlDeviceSetPowerManagementLimit(device, limit_mW)`** (equivalent to `nvidia-smi -pl <W>`).
  - **Permissions & Persistence:** Setting power limits **requires Administrator (Windows) or root (Linux)**. Changes are **non-persistent** across reboots or driver restarts (reverts to VBIOS default).
  - **Laptop/Mobile Limitation:** Many mobile RTX GPUs enforce Dynamic Boost / OEM firmware locks that reject arbitrary `nvmlDeviceSetPowerManagementLimit` writes; GPB must always query supported status and handle `NVML_ERROR_NOT_SUPPORTED` cleanly.

#### Estimates
- Clock/power headroom for clamping varies widely by board design and VBIOS; reducing desktop RTX power limits by ~15–25% often preserves most raster performance while dropping fan noise and thermals (exact efficiency curve is chip- and silicon-bin-specific — `Could not find verified source` for a universal cross-gen table).

#### Opinions
- **For GPB:** Integrate `NVML` read-only telemetry by default (zero elevation needed on most consumer configs) and keep `nvmlDeviceSetPowerManagementLimit` as an opt-in, elevation-prompted, bounded `[min, max]` feature with automatic revert on exit/crash recovery. Do **not** automate unofficial NVAPI profile hacks for hidden driver flags that break across driver branches.

---

### 2.2 AMD (RDNA 2 / RDNA 3 / RDNA 4)

#### Facts
**Ray Accelerator Progression**
- **RDNA 2:** Introduced 1st-gen dedicated **Ray Accelerators** (1 per Compute Unit) for DX12 Ultimate support.
- **RDNA 3:** Refined box/triangle intersection sorting; vendor claims up to ~1.8x RT scaling over RDNA 2 depending on workload.
- **RDNA 4 (e.g., Radeon RX 9070 / RX 9070 XT, launched March 6, 2025):** **3rd-generation Raytracing accelerators** delivering **2x RT throughput vs. RDNA 3** (doubled box/triangle intersection rates, improved BVH compression, hardware-assisted instance transforms), plus dedicated AI accelerators powering ML-based **FSR 4**. *(Source: AMD official product/architecture disclosures; direct exact press-release URL could not be extracted cleanly from redirect — accessed 2026-12-29.)*

**External Control APIs — Windows**
- **ADL (AMD Display Library):** Legacy SDK — **deprecated** in favor of ADLX.
- **ADLX (AMD Device Library eXtra):** Modern cross-language SDK (C, C++, C#, Java, Python, Rust bindings) hosted officially at [GPUOpen ADLX](https://gpuopen.com/adlx/), [ADLX Manual](https://gpuopen.com/manuals/adlx/), and [GitHub: GPUOpen-LibrariesAndSDKs/ADLX](https://github.com/GPUOpen-LibrariesAndSDKs/ADLX) (accessed 2026-12-29).
  - Power tuning interface: **`IADLXManualPowerTuning`** exposes `GetPowerLimitRange()`, `GetPowerLimit()`, and setter methods for board power limits/TDP thresholds.
  - Event monitoring: **`IADLXPowerTuningChangedEvent`** (including `IsSmartShiftMaxChanged`) tracks real-time changes to SmartShift Max and tuning states.
  - **Permissions / Scope:** Exact elevation requirements vary by adapter and Windows driver policy (`Could not find verified source` listing a single universal ADLX privilege matrix). Manual voltage/clock/power overrides are strictly driver-gated and can fail on OEM-locked laptops/handhelds.

**External Control APIs — Linux (`amdgpu` Kernel Driver)**
Official reference: [Linux Kernel Documentation: `drm/amdgpu` Thermal & Power Controls](https://docs.kernel.org/gpu/amdgpu/thermal.html) and [ArchWiki: AMDGPU](https://wiki.archlinux.org/title/AMDGPU) (accessed 2026-12-29).
- **Power Cap (`hwmon`, generally safe & bounded):**
  - Path: `/sys/class/hwmon/hwmon<N>/power1_cap` (in **microwatts**, µW).
  - Bounds & telemetry: `power1_cap_min`, `power1_cap_max`, `power1_average`, `power1_input`. Writing requires **root** (or explicit udev rule / daemon like `LACT`/`CoreCtrl`). Bounded by VBIOS limits; resets on reboot.
- **OverDrive Clocks & Voltages (`pp_od_clk_voltage`, unsafe / gated):**
  - Path: `/sys/class/drm/card<N>/device/pp_od_clk_voltage`.
  - **Locked by default.** Requires modifying the **kernel boot parameter** `amdgpu.ppfeaturemask` to include `PP_OVERDRIVE_MASK` (`0x4000`, often users pass `0xffffffff`).
  - Commit via `echo "c" > pp_od_clk_voltage`; reset to VBIOS defaults via `echo "r" > pp_od_clk_voltage`. Note: Exact write syntax varies by ASIC generation (Polaris/Vega/RDNA).

**Driver & Platform Features**
- **AMD Fluid Motion Frames (AFMF) 2.1:** Driver-level frame generation released alongside RDNA 4 / Adrenalin updates in **March 2025**. Supports RX 6000 (exclusive fullscreen), RX 7000 / Ryzen 700M+, and RX 9000 series (including borderless fullscreen via HYPR-RX). ([AMD HYPR-RX](https://www.amd.com/en/products/software/adrenalin/hypr-rx.html), [AMD Fluid Motion Frames](https://www.amd.com/en/products/software/adrenalin/amd-fluid-motion-frames.html), accessed 2026-12-29).
- **AMD Radeon Anti-Lag 2:** Requires **in-engine SDK integration** (DX11/DX12) to align CPU-GPU pipeline right at input sampling — **not** externally injectable into arbitrary games ([GitHub: GPUOpen-LibrariesAndSDKs/AntiLag2-SDK](https://github.com/GPUOpen-LibrariesAndSDKs/AntiLag2-SDK), accessed 2026-12-29).
- **AMD SmartShift (AMD Advantage laptops):**
  - **SmartShift Eco:** Routes light/unplugged workloads to the Ryzen iGPU to maximize battery, switching back to dGPU on AC.
  - **SmartShift Max / Dynamic Power:** Dynamically shifts power budget between CPU and dGPU in real time based on bottleneck. *(Controlled by platform firmware/driver; direct official `amd.com` spec URL could not be extracted cleanly from redirect.)*

#### Estimates
- None beyond vendor claims above; independent cross-title RDNA 4 RT-vs-RDNA 3 ratios vary significantly between light RT (shadows/reflections) and heavy path tracing.

#### Opinions
- **For GPB:** On Windows, target **ADLX** exclusively (never new code on deprecated ADL). On Linux, support `hwmon` `power1_cap` clamping safely, and **never** automatically edit GRUB/kernel cmdline to set `amdgpu.ppfeaturemask` — if a user manually enabled it, expose `pp_od_clk_voltage` only behind an explicit "Unsafe / Advanced OverDrive" warning with one-click `r` reset.

---

### 2.3 Intel (Arc Alchemist / Battlemage)

#### Facts
**Hardware & RT Unit Progression**
- **Alchemist (Xe-HPG):** 1st-gen Intel RT units and XMX AI engines.
- **Battlemage (Xe2, e.g., Arc B580):** BMG-G21 (TSMC 5 nm), **20 Xe2 Cores** (160 vector/matrix engines), **12 GB GDDR6** (192-bit), **2nd-gen RT units** (per Xe2 core: 3 traversal pipelines, 18 box intersections, 2 triangle intersections, 16 KB BVH cache; ~50–100% throughput gain vs. Alchemist per architecture specs). *(Source: TechPowerUp / vendor architecture briefings; exact Intel Newsroom URL could not be extracted cleanly from redirect — accessed 2026-12-29.)*

**Software Stack: XeSS 2 & XeLL**
- **Official repo:** [GitHub: intel/xess](https://github.com/intel/xess) (binary SDK redistribution, closed-source core libraries; accessed 2026-12-29).
- **XeSS 2:** Introduced alongside Battlemage, expanding upscaling (**XeSS-SR**) with **XeSS-FG** (AI Frame Generation using XMX engines) and **XeLL (Xe Low Latency)** to synchronize CPU/GPU queues and offset FG latency. Both require **in-game integration** (cannot be forced universally from outside).

**External Control APIs — Windows**
- **IGCL (Intel Graphics Control Library):** Replaces legacy CUISDK. Official repo: [GitHub: intel/drivers.gpu.control-library](https://github.com/intel/drivers.gpu.control-library); docs: [Intel IGCL Docs](https://intel.github.io/drivers.gpu.control-library/) (accessed 2026-12-29).
  - Power/frequency telemetry and control require initializing with **`CTL_INIT_FLAG_USE_LEVEL_ZERO`**.
  - Key power APIs: **`ctlPowerSetLimits()`** (sustained/peak power limits in mW) and **`ctlOverclockPowerLimitSet()`** (overclocking domain power limit override). Elevation/admin requirements depend on OS/driver policy and overclock-lock state (`Could not find verified source` for a single unified permission table covering all Arc SKUs).

**External Control APIs — Linux (`i915` vs. `xe` Drivers)**

| Attribute | Legacy `i915` Driver | Modern `xe` Driver |
| --- | --- | --- |
| **Target Architectures** | Gen8–Tiger Lake, Alchemist (legacy path) | Meteor Lake, Arrow Lake, **Battlemage (Xe2)**, Panther Lake (Xe3) |
| **Sysfs Prefix** | `/sys/bus/pci/drivers/i915/.../hwmon/hwmonN/` | `/sys/bus/pci/drivers/xe/.../hwmon/hwmonN/` |
| **Power Limit (`PL1`)** | `power1_max` (RW, µW; select platforms, kernel 6.2+) | Native PCode-backed `power1_max` (RW, µW); ongoing 2025–2026 refinements (e.g., `READ_PL_RESOLVED`) |
| **Burst Interval (`Tau`)** | Basic support (`power1_max_interval`) | Expanded burst interval support (e.g., `power2_cap_interval` in ms) |
| **Fan Telemetry** | Late addition (kernel 6.12+ on select cards) | Native multi-fan reporting (`fan1_input`–`fan3_input`) |

*Caveat (2025/2026 Battlemage Linux stability):* Runtime power management (`D3cold`) experienced upstream regressions/toggles on Battlemage due to PCIe link retrain and GuC reload issues; user-space `hwmon` helpers (e.g., LACT) are often needed when diagnosing power-state drops. *(Source: Phoronix & Freedesktop `drm/xe` patch series; exact kernel docs sub-URL for `xe_hwmon` could not be extracted cleanly — accessed 2026-12-29.)*

#### Estimates
- None beyond vendor specs above.

#### Opinions
- **For GPB:** On Windows, expose `ctlPowerSetLimits` (standard bounded TDP clamping) separately from `ctlOverclockPowerLimitSet` (explicit opt-in unsafe OC domain). On Linux, detect whether PCI card binds to `xe` or `i915` dynamically instead of hardcoding `i915` sysfs paths.

---

### 2.4 Apple Silicon (M1–M5 Families)

#### Facts
**Official GPU Core & Unified Memory Bandwidth Specs (Apple Newsroom / Support)**

| Family | Tier | GPU Cores | Memory Bandwidth | Hardware RT |
| --- | --- | --- | --- | --- |
| **M1** (2020–2022) | Base / Pro / Max / Ultra | 7–8 / 14–16 / 24–32 / 48–64 | 68.3 / 200 / 400 / 800 GB/s | No |
| **M2** (2022–2023) | Base / Pro / Max / Ultra | 8–10 / 16–19 / 30–38 / 60–76 | ~100 / 200 / 400 / 800 GB/s | No |
| **M3** (2023–2024) | Base / Pro / Max / Ultra | 8–10 / 14–18 / 30,36,40 / 60–80 | 100 / 150 / 300–400 / 819 GB/s | **Yes** (1st-gen Apple RT + Dynamic Caching, Apple9) |
| **M4** (2024–2025) | Base / Pro / Max | 8–10 / 16–20 / 32–40 | 120 / 273 / 410–546 GB/s | **Yes** (refined Apple9 RT) |
| **M5** (Oct 2025 – Aug 2026) | Base (Oct 15, 2025) / Pro & Max (Mar 3, 2026) / Ultra (Aug 25, 2026) | 8–10 / 16–20 / 32–40 / 80 | 153 / 307 / 460–614 / 1,200 GB/s (1.2 TB/s) | **Yes** (**3rd-gen RT** + Neural Accelerators per core, Apple10) |

*Note:* Individual Apple Newsroom launch URLs could not be extracted cleanly from vertexaisearch redirects; release dates (Oct 15, 2025 M5; Mar 3, 2026 M5 Pro/Max; Aug 25, 2026 M5 Ultra) and specs were cross-verified via Apple Newsroom search results (accessed 2026-12-29).

**Metal 4 & Ray Tracing APIs**
- **Metal 4** ([Understanding the Metal 4 core API](https://developer.apple.com/documentation/metal/understanding-the-metal-4-core-api), accessed 2026-12-29) overhauls command encoding (`MTL4CommandQueue`, argument tables, `MTLResidencySet`), treats ML tensors as first-class shader types, and adds **MetalFX Denoising** alongside upscaling and frame interpolation. All require **in-engine integration** — no external driver override equivalent to NVIDIA Smooth Motion exists.

**Hardware Tuning Lockout (Strict)**
- **Clock / Voltage / TDP Knobs: ZERO.** Apple's proprietary `pmgr` IOKit driver handles DVFS inside closed silicon/firmware power islands. **Even disabling SIP (`csrutil disable`) does NOT expose programmable clock, voltage, or TDP registers.** Users only have macOS Power Modes (*Low Power Mode*, *Automatic*, and *High Power Mode* on supported Pro/Max/Ultra machines).
- **Monitoring (`powermetrics`):** Built-in **read-only** CLI requiring `sudo` (`sudo powermetrics --samplers cpu_power,gpu_power -i 1000`) reporting mW power draw, frequencies, and residency states.
- **Unified Memory Wired Limit (`iogpu.wired_limit_mb`):** macOS defaults to allowing the GPU to wire ~**75%** of total RAM (~25% reserved for OS/WindowServer). `sudo sysctl iogpu.wired_limit_mb=<MB>` adjusts this at runtime **without** disabling SIP (used mostly for large local LLMs, rarely beneficial for games). Making it persistent across reboots interacts with system volume/security protections. Setting it near 100% starves macOS and causes hard hangs/crashes.

#### Estimates
- None.

#### Opinions
- **For GPB on macOS:** Be completely honest in UI/docs — **disable all GPU clock/voltage/TDP sliders** on Apple Silicon. Focus strictly on read-only monitoring (thermal pressure, memory pressure, Power Mode indicator), Game Mode status guidance, and launch-time resolution/config helpers. Do **not** offer automatic `iogpu.wired_limit_mb` tweaks for gaming; gaming bottlenecks on UMA Macs are typically bandwidth/thermal/translation-layer bound rather than the 75% wired cap, and starving macOS worsens stutter.

---

## 3. Integrated GPUs (iGPUs) & Handheld APUs

### 3.1 Facts

#### Modern High-Performance iGPUs

| iGPU | Platform / Codename | Architecture | Compute Units / Cores | Max Clock | Hardware RT |
| --- | --- | --- | --- | --- | --- |
| **AMD Radeon 780M** | Ryzen 7000/8000 (*Phoenix* / *Hawk Point*) | RDNA 3 | **12 CUs** (768 shaders) | Up to 2,700 MHz | Yes (1 RA/CU) |
| **AMD Radeon 890M** | Ryzen AI 300 (*Strix Point*) | RDNA 3.5 | **16 CUs** (1,024 shaders) | Up to 2,900 MHz | Yes |
| **Intel Arc 140V** | Core Ultra Series 2 (*Lunar Lake*) | **Xe2** (Battlemage) | **8 Xe2 Cores** (8 RT units + XMX) | Up to 2.35 GHz | Yes |
| **Intel Arc 140T** | Core Ultra Series (*Arrow Lake-H/HX*) | **Xe-LPG+** (enhanced Alchemist) | **8 Xe Cores** (1,024 shaders + XMX) | Up to 2.35 GHz | Yes |

*Sources:* Official AMD & Intel processor specification pages (direct sub-URLs could not be extracted cleanly from vertexaisearch redirects; accessed 2026-12-29).

#### Handheld Gaming APUs

| Device / APU | CPU Layout | GPU Layout | Default TDP | cTDP / Range | Memory / Notes |
| --- | --- | --- | --- | --- | --- |
| **Steam Deck (LCD)** | Zen 2, 4c/8t (7 nm) | 8 RDNA 2 CUs | — | **4–15 W** | 16 GB LPDDR5 **5500 MT/s** (quad 32-bit) |
| **Steam Deck (OLED)** | Zen 2, 4c/8t, 2.4–3.5 GHz (6 nm) | 8 RDNA 2 CUs, 1.6 GHz | — | **4–15 W** | 16 GB LPDDR5 **6400 MT/s** (quad 32-bit) |
| **AMD Ryzen Z1 Extreme** | Zen 4 (*Phoenix*) | RDNA 3 | **28 W** | **9–30 W** | OEM-tuned (ROG Ally, Legion Go) |
| **AMD Ryzen Z2 Extreme** | Zen 5/5c (3× Zen 5 + 5× Zen 5c, 8c/16t, 2.0–5.0 GHz, 24 MB cache) | RDNA 3.5, **16 CUs** | **28 W** | **15–35 W** | AI variant adds up to 50 TOPS NPU |
| **AMD Ryzen Z2** | Zen 4 (8c/16t, 3.3–5.1 GHz, 24 MB cache) | RDNA 3, **12 CUs** | **28 W** | **15–30 W** | — |
| **AMD Ryzen Z2 Go** | Zen 3+ (4c/8t, 3.0–4.3 GHz, 10 MB cache) | RDNA 2, **12 CUs** (2,200 MHz) | **28 W** | **15–30 W** | — |
| **AMD Ryzen Z2 A** | Zen 2 (4c/8t, 2.8–3.8 GHz, 6 MB cache) | RDNA 2, **8 CUs** (1,800 MHz) | **15 W** | **6–20 W** | Budget entry tier |

*Sources:* [Steam Deck Official Tech Specs](https://www.steamdeck.com/en/tech) (accessed 2026-12-29; note: internal silicon codenames are omitted because they do not appear on `steamdeck.com`); AMD official Ryzen Z1/Z2 series specifications (direct sub-URLs could not be extracted cleanly from redirects; accessed 2026-12-29).

#### Key Handheld Tuning Knobs & Caveats
1. **Shared-Package TDP Allocation:** On APUs, CPU and GPU share a single thermal/power budget. Raising TDP improves performance until thermal/cooling limits or diminishing voltage-frequency efficiency hit.
2. **Manual GPU Clock Pinning:**
   - **SteamOS** exposes manual GPU clock locking (MHz) directly in the Quick Access Menu (QAM) via gamescope/`amdgpu`. Locking the GPU clock prevents unnecessary power spikes and leaves predictable headroom for CPU cores in CPU-bound games (or conversely keeps GPU clocks from oscillating during dips).
   - **Windows handhelds (Z1/Z2 Extreme):** Standard consumer AMD Adrenalin mobile drivers do **not** expose full low-level APU TDP/clock-pinning controls; users rely on OEM layers (Armoury Crate, Legion Space) or third-party utilities (Handheld Companion, Universal x86 Tuning Utility).
3. **UMA Frame Buffer Size (VRAM Carving):**
   - AMD defaults UMA to **"Auto"** (dynamic driver allocation on demand).
   - Handheld BIOSes expose fixed stops (e.g., Steam Deck defaults to **1 GB**, often pinned to **4 GB** to avoid games misreading free VRAM or crashing under Windows/certain ports; Z1/Z2 devices typically offer 2/4/8 GB depending on 16 GB vs. 32 GB RAM).
   - **Caveat:** Locking **8 GB** on a **16 GB** handheld permanently removes 8 GB from OS/CPU, causing paging and severe stutter in RAM-heavy titles.

#### Estimates
- On 16 GB unified-memory handhelds, **Auto** (or **4 GB** only for specific titles that check dedicated VRAM at startup and misbehave on Auto) is generally the least risky balance; `Could not find verified source` for a single universal UMA size winning across all games.

#### Opinions
- **For GPB:** On handhelds, **never** touch UMA BIOS settings automatically (requires BIOS/reboot anyway). Instead, surface read-only UMA size detection and warn users on 16 GB systems if dedicated VRAM is pinned ≥6–8 GB. On SteamOS, defer to native SteamOS QAM TDP/clock pinning (or integrate cleanly with its existing interface) rather than fighting `power1_cap` daemons.

---

## 4. Hybrid Laptop GPUs & Display Routing

### 4.1 Facts

#### Display Pipeline Modes

| Mode | Frame Path | FPS Impact | Latency Impact | Battery Impact | Reboot Needed? |
| --- | --- | --- | --- | --- | --- |
| **Standard Optimus / MSHybrid** | dGPU renders → copies over PCIe/RAM → iGPU scans out to panel | Penalty from copy/iGPU overhead | Higher (extra hop/queue) | **Best** (dGPU sleeps idle) | No |
| **Hardware MUX Switch (dGPU Mode)** | dGPU wired directly to internal panel | **Maximum** | **Lowest** | Poor (dGPU stays awake) | **Yes** |
| **NVIDIA Advanced Optimus / AMD SmartAccess Graphics** | Hardware/firmware dynamic muxing between iGPU and dGPU | **Maximum** when gaming | **Lowest** when gaming | **Best** when idle | **No** (brief screen blank on switch) |

#### Measured Benchmark Numbers
- **Jarrod's Tech MUX Switch Testing** ([What Is A MUX Switch For Gaming Laptops?](https://jarrods.tech/what-is-a-mux-switch-for-gaming-laptops/), published **September 5, 2021**; accessed 2026-12-29):
  - **Average uplift (MUX on / dGPU mode vs. Optimus):** **~9%** higher FPS at maximum settings across tested games (rising to roughly **~15%** at lower settings; secondary roundups sometimes round to ~10%).
  - **CPU-bound high-FPS esports titles** (*CS:GO/CS2*, *Valorant*, *Rainbow Six Siege*): Bottlenecks in the iGPU copy path produce much larger swings — commonly cited **20%–40%+** higher FPS with MUX enabled (note: exact title-by-title percentages vary by laptop generation, RAM config, and panel refresh rate; treat ranges >15% as workload-dependent rather than guaranteed).
  - **Heavy GPU-bound AAA titles at 1440p+:** Uplift often narrows to **0%–5%**.
  - **Latency:** Bypassing the iGPU removes an extra pipeline hop, reducing click-to-photon latency measurably (and enables direct dGPU G-SYNC/VRR wiring on many panels).
- *Source limit:* The 2021 Jarrod's Tech dataset predates newer USB4/PCIe Gen4-5/Windows 11 MPO optimizations; modern hybrid systems still exhibit the copy overhead but exact deltas vary by laptop.

#### Programmatic & OS-Level GPU Routing (External, Safe, Non-Invasive)
- **Windows — User Registry Preference:**
  - Path: `HKEY_CURRENT_USER\Software\Microsoft\DirectX\UserGpuPreferences`
  - Value Name: Full path to executable (e.g., `C:\Games\Example\game.exe`)
  - Value Data (REG_SZ): `GpuPreference=0;` (Windows decides), `GpuPreference=1;` (Power-saving / iGPU), **`GpuPreference=2;` (High-performance / dGPU)**.
  - *Note:* Mirrors *Settings > System > Display > Graphics* natively; safe, per-user (no admin required!), instantly revertable by deleting the value. Replaced legacy AMD Switchable Graphics panels on Windows 10 1803+.
- **Windows — Developer Enumeration API:** [`IDXGIFactory6::EnumAdapterByGpuPreference`](https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_6/nf-dxgi1_6-idxgifactory6-enumadapterbygpupreference) (accessed 2026-12-29) sorts adapters via `DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE` (xGPU → dGPU → iGPU) vs. `DXGI_GPU_PREFERENCE_MINIMUM_POWER` (iGPU → dGPU → xGPU). Used by GPB itself for detection/reporting.
- **Linux — PRIME Render Offload (Official, Per-Launch Environment Vars):**
  - **NVIDIA proprietary driver (440.31+):**  
    `__NV_PRIME_RENDER_OFFLOAD=1 __GLX_VENDOR_LIBRARY_NAME=nvidia __VK_LAYER_NV_optimus=NVIDIA_only <game_cmd>`  
    ([NVIDIA Linux Driver README — PRIME Render Offload, example v565.77](https://download.nvidia.com/XFree86/Linux-x86_64/565.77/README/primerenderoffload.html), accessed 2026-12-29; [ArchWiki: NVIDIA Optimus](https://wiki.archlinux.org/title/NVIDIA_Optimus), accessed 2026-12-29).
  - **AMD / Mesa (open-source DRM):**  
    `DRI_PRIME=1 <game_cmd>` (routes OpenGL/Vulkan to discrete GPU).
  - **ACPI / MUX Switching on Linux:** Third-party tools (`supergfxctl` for ASUS ROG/TUF; `EnvyControl` for generic Optimus switching) interact with ACPI/driver configs and typically require a session restart or reboot; ACPI support varies heavily by laptop OEM.

#### Estimates
- External monitor plugged directly into a port **wired to the dGPU** (typically rear HDMI/DisplayPort/USB-C DP Alt Mode depending on laptop schematic) yields the same bypass benefit as a hardware MUX switch even on muxless laptops.

#### Opinions
- **For GPB:** Hybrid GPU misrouting ("game accidentally running on iGPU") is one of the **highest-impact, zero-risk** fixes GPB can automate:
  - On Windows: Detect multi-GPU laptops and offer one-click `GpuPreference=2;` per game executable (with full undo/delete).
  - On Linux: Automatically inject the right `PRIME` env vars into per-game launch wrappers when a dGPU is present.
  - Detect MUX / Advanced Optimus status where exposed and advise users to plug external monitors into dGPU-wired ports or toggle dGPU mode on AC power — **do not** programmatically rewrite ACPI/MUX UEFI variables on Linux.

---

## 5. Safe vs. Unsafe Hardware Tuning Matrix

### 5.1 Facts

| Category | Examples / Mechanism | Risk Level | Persistence | Required Guardrails for GPB |
| --- | --- | --- | --- | --- |
| **Read-only telemetry & detection** | DXR tiers, Vulkan RT caps, `IDXGIFactory6`, `NVML` read, `ADLX` read, `IGCL` read, `hwmon` read, `powermetrics` | **Safe (Zero risk)** | None | Enabled by default. |
| **Per-game GPU routing** | Windows `UserGpuPreferences` (`GpuPreference=2;`), Linux `PRIME` env vars | **Safe** | Per-user / per-launch | Easy toggle + delete/revert button. |
| **Driver-signed app profiles** | NVIDIA App Smooth Motion / DLSS RR Override (native-support titles), AMD HYPR-RX/AFMF 2.1 warnings | **Safe** | Driver profile | Warn against double-FG conflicts; never inject unsigned hooks. |
| **TDP / Power-limit clamping (within VBIOS `[min, max]`)** | `nvmlDeviceSetPowerManagementLimit` / `nvidia-smi -pl`, `IADLXManualPowerTuning` limit, `ctlPowerSetLimits`, Linux `hwmon` `power1_cap` / `power1_max` | **Low–Moderate (Generally safe, bounded)** | **Non-persistent** (resets on reboot/driver restart) | Prompt for elevation explicitly; clamp strictly to queried `[min, max]`; show live default vs. enforced watts; auto-restore default on GPB exit or one-click Reset. |
| **GPU Clock Pinning (handheld APUs)** | SteamOS QAM MHz lock | **Low–Moderate** | Session / per-game profile | Prefer native OS control on SteamOS; provide visible reset to "Auto". |
| **Overclocking & Power-Limit Unlocking** | `ctlOverclockPowerLimitSet`, core/mem clock offsets, raising power beyond stock | **Unsafe (Stability / thermal / wear risk)** | Often non-persistent unless saved by user | **OFF by default.** Explicit warning + opt-in confirmation + watchdog/one-click revert. |
| **Undervolting & Voltage Curves** | `pp_od_clk_voltage` voltage offsets, VF curve edits | **Unsafe (Crashes, corruption, silent WHEA/GPU faults)** | Non-persistent unless scripted at boot | **OFF by default.** Never auto-apply at startup without validated stability test + one-click revert. |
| **Custom Fan Curves** | Manual RPM/PWM overrides | **Unsafe (Thermal runaway if script hangs/crashes)** | Usually daemon-dependent | **OFF by default.** Avoid overriding firmware fan safety unless strictly bounded with fail-safe revert to Auto on process death. |
| **Kernel Boot Params / BIOS / Permanent `sysctl`** | `amdgpu.ppfeaturemask=0xffffffff`, UMA BIOS carving, `/etc/sysctl.conf` `iogpu.wired_limit_mb`, VBIOS flashing | **High Risk (Boot failure, instability, warranty/hardware risk)** | **Persistent across reboots** | **GPB must NOT automate these.** Read-only detection & educational docs only. |

### 5.2 Opinions
- A cross-platform game booster earns trust by **never** acting like an automatic overclocking utility. Keep **Safe Defaults** clearly separated from an explicit **"Advanced / Experimental (Hardware Risk)"** section with a persistent **Revert All to Stock** button visible at all times.
- On Windows/Linux, any daemon that applies a power limit should register a clean shutdown handler (restoring stock default on exit) **and** avoid writing persistent boot-time scripts unless the user consciously toggles "Re-apply on boot" after passing stability checks.

---

## 6. Consolidated Source Register

All URLs below were returned directly by verification searches on `2026-12-29` (no guessed sub-paths):

1. Microsoft Learn — [`D3D12_FEATURE_DATA_D3D12_OPTIONS5`](https://learn.microsoft.com/en-us/windows/win32/api/d3d12/ns-d3d12-d3d12_feature_data_d3d12_options5) (accessed 2026-12-29)
2. Microsoft DirectX Specs — [DirectX Raytracing (DXR) Functional Specification](https://microsoft.github.io/DirectX-Specs/d3d/Raytracing.html) (accessed 2026-12-29)
3. Microsoft DirectX Developer Blog — [Announcing DirectX Raytracing 1.2, PIX, Neural Rendering, and more at GDC 2025](https://devblogs.microsoft.com/directx/announcing-directx-raytracing-1-2-pix-neural-rendering-and-more-at-gdc-2025/) (published March 2025; accessed 2026-12-29)
4. Khronos Vulkan Registry — [`VK_KHR_ray_tracing_pipeline`](https://registry.khronos.org/vulkan/specs/latest/html/vkspec.html#VK_KHR_ray_tracing_pipeline), [`VK_KHR_ray_query`](https://registry.khronos.org/vulkan/specs/latest/html/vkspec.html#VK_KHR_ray_query), [`VK_KHR_acceleration_structure`](https://registry.khronos.org/vulkan/specs/latest/html/vkspec.html#VK_KHR_acceleration_structure) (accessed 2026-12-29)
5. NVIDIA GeForce News — [RTX 5090 / 5080 & DLSS 4 Game Ready Driver (572.16)](https://www.nvidia.com/en-us/geforce/news/rtx-5090-5080-dlss-4-game-ready-driver/) (published January 30, 2025; accessed 2026-12-29)
6. NVIDIA GeForce News — [NVIDIA App Update: Global DLSS Overrides & RTX 40 Series Smooth Motion](https://www.nvidia.com/en-us/geforce/news/nvidia-app-update-global-dlss-overrides-rtx-40-series-smooth-motion/) (published August 2025; accessed 2026-12-29)
7. NVIDIA Docs — [NVML API Reference](https://docs.nvidia.com/deploy/nvml-api/) (accessed 2026-12-29)
8. NVIDIA Linux Driver README — [Chapter 35: PRIME Render Offload (v565.77 example path)](https://download.nvidia.com/XFree86/Linux-x86_64/565.77/README/primerenderoffload.html) (accessed 2026-12-29)
9. AMD GPUOpen — [ADLX Hub](https://gpuopen.com/adlx/), [ADLX Manual](https://gpuopen.com/manuals/adlx/), [ADLX GitHub](https://github.com/GPUOpen-LibrariesAndSDKs/ADLX) (accessed 2026-12-29)
10. AMD GPUOpen — [Anti-Lag 2 SDK GitHub](https://github.com/GPUOpen-LibrariesAndSDKs/AntiLag2-SDK) (accessed 2026-12-29)
11. AMD Official — [HYPR-RX](https://www.amd.com/en/products/software/adrenalin/hypr-rx.html), [AMD Fluid Motion Frames](https://www.amd.com/en/products/software/adrenalin/amd-fluid-motion-frames.html) (accessed 2026-12-29)
12. Linux Kernel Documentation — [`drm/amdgpu` Thermal & Power Controls](https://docs.kernel.org/gpu/amdgpu/thermal.html) (accessed 2026-12-29)
13. ArchWiki — [AMDGPU](https://wiki.archlinux.org/title/AMDGPU), [NVIDIA Optimus](https://wiki.archlinux.org/title/NVIDIA_Optimus) (accessed 2026-12-29)
14. Intel — [IGCL GitHub](https://github.com/intel/drivers.gpu.control-library), [IGCL ReadTheDocs/GitHub Pages](https://intel.github.io/drivers.gpu.control-library/), [XeSS GitHub](https://github.com/intel/xess) (accessed 2026-12-29)
15. Apple Developer — [Ray tracing with acceleration structures](https://developer.apple.com/documentation/metal/ray-tracing-with-acceleration-structures), [Understanding the Metal 4 core API](https://developer.apple.com/documentation/metal/understanding-the-metal-4-core-api) (accessed 2026-12-29)
16. Valve — [Steam Deck Official Tech Specs](https://www.steamdeck.com/en/tech) (accessed 2026-12-29)
17. Microsoft Learn — [`IDXGIFactory6::EnumAdapterByGpuPreference`](https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_6/nf-dxgi1_6-idxgifactory6-enumadapterbygpupreference) (accessed 2026-12-29)
18. Jarrod's Tech — [What Is A MUX Switch For Gaming Laptops?](https://jarrods.tech/what-is-a-mux-switch-for-gaming-laptops/) (published September 5, 2021; accessed 2026-12-29)

*Note on items without directly extracted canonical URLs:* Blackwell whitepaper PDF, `NvApiDriverSettings.h` docs page, AMD RX 9070 XT press release, AMD Ryzen Z1/Z2/780M/890M spec sheets, AMD SmartShift marketing page, Intel Arc B580 / 140V / 140T spec pages, Linux `xe_hwmon` ABI docs, Epic Games UE5 Scalability/RT docs, Apple Newsroom M1–M5 press releases, and any primary NVIDIA Newsroom post for DLSS 4.5 Preset F (Aug 2026) were reviewed via search summaries/redirects without a clean verbatim canonical URL returned by the search tool; they are flagged inline rather than assigned guessed URLs.

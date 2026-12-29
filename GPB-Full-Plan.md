# Frameline (formerly GPB) — Full Verified Plan

> Generated: 2026-12-29 | Repository: https://github.com/DepresseDeeZ/frameline | Status: Phases A–D Complete & Independently Verified (Phase E Build Pending User Approval & Rust Toolchain)

## Table of Contents
1. [Phase A & B — Research Findings & Tool Studies](#1-research-findings--tool-studies)
2. [Phase C — Feasibility Report](#2-feasibility-report)
3. [Phase C — Architecture & Design](#3-architecture--design)
4. [Phase D — Execution Plan](#4-execution-plan)
5. [Phase D — Final Build Prompt, Negative Prompt & Swarm Split](#5-final-build-prompt-negative-prompt--swarm-split)

---

## 1. Research Findings & Tool Studies

### Tool Study: capframex

# Real-Code Study: CapFrameX

- **Repository:** `https://github.com/CXWorld/CapFrameX`
- **Local Clone:** `C:\Users\UMANG\.gemini\antigravity\scratch\gpb-plan\study\CapFrameX` (`git clone --depth 1`)
- **Commit Studied:** `46f7632635c42618b958417e90d0a9fd4fa02134`
- **Commit Date:** `2026-12-23T14:01:57+01:00` (`Publish signed CapFrameX 1.9.3.3 release`)
- **Version:** `1.9.3.3` (`release` channel, from `version/Version.txt` and `version/Channel.txt`)
- **Study Date:** `2026-12-29`
- **Primary Sources Checked:** `LICENSE`, `README.md`, `AGENTS.md`, `CLAUDE.md`, `CapFrameX.sln`, `version/Version.txt`, `version/Channel.txt`, `dev-plans/HookFree_Partial_Repaint_DevPlan.md`, `scripts/CPU_LOAD_TEST.md`, `external/CapFrameX.OSD-prebuilt/README.md`, `source/CapFrameX/CapFrameX.csproj`, `source/CapFrameX/app.manifest`, `source/CapFrameX.PresentMonInterface/*`, `source/CapFrameX.Statistics.NetStandard/*`, `source/CapFrameX.Sensor/*`, `source/CapFrameX.Overlay/OverlayService.cs`, `source/CapFrameX.OSD.Integration/HookTargetPolicy.cs`, `source/CapFrameX.RTSSIntegration/RTSSService.cs`, `source/CapFrameX.Data.Session/Classes/*`, `source/CapFrameX.Data/RecordManager.cs`, `source/CapFrameX.Mcp/Tools/BottleneckTools.cs`, `source/LibreHardwareMonitorLib/LibreHardwareMonitorLib.csproj`.

---

## 1. What It Does & Exact License

### Facts
- **Purpose:** CapFrameX is a Windows desktop application for capturing, analyzing, aggregating, comparing, and reporting game frametimes, display timing, latency metrics, and hardware sensor telemetry, plus driving configurable on-screen overlays (`README.md`). It also includes an in-process MCP (Model Context Protocol) HTTP server (`CapFrameX.Mcp`) on `http://localhost:<WebservicePort>/mcp` (default port `1337`).
- **Exact License (`LICENSE`, lines 1–21):**

```text
MIT License

Copyright (c) 2018-2026 DevTechProfile

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

- **Third-Party / Bundled Licenses & Discrepancies:**
  - `LICENSE` appends notices for **Open Hardware Monitor** (MPL-2.0), **Aga.Controls** (BSD-style), **WinRing0** (BSD-style, Copyright 2007–2009 OpenLibSys.org), **jQuery** (MIT), **Knockout** (MIT), **OxyPlot** (MIT), and **LINQBridge** (BSD-style).
  - **Source vs. `LICENSE` discrepancy:** Although `LICENSE` still lists `WinRing0`, zero occurrences of `WinRing0` exist in `source/LibreHardwareMonitorLib/**/*.cs`. The actual project (`source/LibreHardwareMonitorLib/LibreHardwareMonitorLib.csproj`) is **LibreHardwareMonitorLib** (`MPL-2.0`) shipping **PawnIO 2.x** (`PawnIO.sys`, `PawnIO.inf`, `PawnIO.cat`, `PawnIOLib.dll`, `PawnIOLib.h`, plus 23 embedded `.bin` modules).
  - **Bundled PresentMon:** `source/CapFrameX.PresentMonInterface/PresentMon/CX-PresentMon-2.6.1-x64.exe` (1,022,320 bytes), licensed **MIT** (`source/CapFrameX.PresentMonInterface/PresentMon/license.txt`, Copyright (C) 2017–2024 Intel Corporation). Built from `https://github.com/DevTechProfile/CXPresentMon` (`cfx/bugfixes` @ `02c46e05`), based on Intel PresentMon `main` of 2026-12-04 (`9f01bdf5`) plus CapFrameX fixes (signed with Certum certificate on 2026-12-12; `PresentMon/README.md`).
  - **Private OSD Repository:** The core renderer, DirectX hook, Vulkan layer, and WPF tile editor live in the **private** repository `https://github.com/CXWorld/CapFrameX.OSD`. The public repo consumes prebuilt Certum-signed binaries from `external/CapFrameX.OSD-prebuilt/` (`external/CapFrameX.OSD-prebuilt/README.md`), including `cfx_osd_core.dll` (3,382,664 bytes, static CRT as of OSD commit `62f57bc` / 2026-12-23), `cfx_osd_hook.dll` (x64: 3,796,360 bytes; x86: 3,310,984 bytes), and `cfx_osd_vklayer.dll` (x64: 3,788,680 bytes; x86: 3,246,984 bytes). License terms for the private `CapFrameX.OSD` source are **not** present in this public repo.

---

## 2. Internal Architecture & Real Modules

### Facts
- **Solution:** `CapFrameX.sln` contains **45 projects**, targeting **.NET 11** (`net11.0-windows` for the WPF app, `net11.0` for libraries/webservice; legacy `net472` only for installer custom actions; `CLAUDE.md`, `source/CapFrameX/CapFrameX.csproj`). Upgraded from .NET 10 in v1.9.3 (`README.md`).
- **Elevation:** `source/CapFrameX/app.manifest` specifies `<requestedExecutionLevel level="requireAdministrator" uiAccess="false" />`. The app always runs elevated (needed for ETW, PresentMon, `PawnIO`, and global DLL injection).
- **UI & Hosting Stack (`source/CapFrameX/CapFrameX.csproj`):** WPF (`UseWPF=true`) + WinForms (`UseWindowsForms=true`), Prism 9.x + DryIoc IoC, MahApps.Metro + MaterialDesignThemes (pinned to 5.2.1), OxyPlot 2.2 + vendored LiveCharts (`CapFrameX.Charts`), `System.Reactive` (Rx), Serilog, `EmbedIO` embedded HTTP/WebSocket server (`/api/*`, `/ws/*`), and `Jot` state persistence.

Key modules and classes verified in source:

| Layer | Project / Path | Key Classes / Methods | Role |
| --- | --- | --- | --- |
| Main Shell | `source/CapFrameX/` | `CapFrameX.csproj`, `app.manifest` | WPF entry point, DryIoc wiring, native DLL staging (`CapFrameX.Hwinfo.dll`, `CapFrameX.IGCL.dll`, `CapFrameX.ADLX.dll`, `cfx_osd_core.dll`). |
| Capture Backend | `source/CapFrameX.PresentMonInterface/` | `PresentMonCaptureService`, `PresentMonServiceConfiguration`, `CaptureServiceConfiguration`, `PresentMonProcessList`, `PresentRuntimeTracker`, `OnlineMetricService` | Spawns `CX-PresentMon-2.6.1-x64.exe` with `Verb = "runas"`, attaches it to a Windows Job Object (`ChildProcessJob`), parses stdout CSV into Rx `FrameDataStream`, tracks active processes & dominant runtime/present mode. |
| Statistics | `source/CapFrameX.Statistics.NetStandard/` | `FrametimeStatisticProvider`, `TimeBasedMovingAverage`, `SampleBasedMovingAverage`, `SessionExtensions` | Computes FPS/frametime averages, MathNet R-8 quantiles, % low averages/integrals, adaptive stddev, stutter/variance, GPU Active deviation, input lag bounds. |
| Data & Target Selection | `source/CapFrameX.Data/`, `source/CapFrameX.Data.Session/` | `CaptureManager`, `RecordManager`, `CaptureTargetResolver`, `ForegroundProcessTracker`, `Session`, `SessionRun`, `SessionCaptureData`, `SessionInfo`, `SessionSensorData2` | Cuts capture windows, serializes JSON via `Newtonsoft.Json` (`JsonSerializer` / `JsonConvert`), resolves target game automatically via 9-rule cascade. |
| Sensors | `source/CapFrameX.Sensor/`, `source/LibreHardwareMonitorLib/` | `SensorService`, `SingleFlightSensorPoller`, `SensorPollingThreadQoS`, `PawnIo` | Polls LibreHardwareMonitor + optional `CapFrameX.PmcReader.Plugin.dll` on a dedicated single-flight thread set to `ThreadPriority.Lowest` + `THREAD_MODE_BACKGROUND_BEGIN` (`0x00010000`). |
| Overlay Orchestration | `source/CapFrameX.Overlay/`, `source/CapFrameX.OSD.Integration/` | `OverlayService`, `OsdOverlayBridge`, `HookOverlayManager`, `HookTargetPolicy`, `HookMetricsPublisher`, `HookFrametimePublisher`, `MpoSupportProbe` | Dispatches metrics/tile designs across 4 renderers (`Rtss`, `InGame`, `HookFree`, `Off`), enforces anti-cheat/blacklist policy, probes D3DKMT MPO planes. |
| RTSS Integration | `source/CapFrameX.RTSSIntegration/`, `source/CapFrameX.RTSSInterface/` | `RTSSService`, `RTSSCSharpWrapper`, `RTSSCoreControl.cpp`, `RTSSFrameTimeRing.h` | C++/CLI bridge to external RTSS installation discovered via `HKLM\Software\[WOW6432Node\]Unwinder\RTSS\InstallPath`. |
| Vendor Native DLLs | `source/CapFrameX.ADLX/`, `CapFrameX.IGCL/`, `CapFrameX.Hwinfo/` | P/Invoke native C++ DLLs | AMD ADLX, Intel IGCL, and HWiNFO64 shared-memory sensor integration. |
| AI / Remote API | `source/CapFrameX.Mcp/`, `source/CapFrameX.ApiInterface/` | `BottleneckTools` (`cfx_analyze_bottleneck`), `EmbeddedWebServerHost`, `MetricsController` | Local REST/WS API + in-process MCP server (analysis, diagnostics, live capture control, tile profile authoring). |

### Automatic Process Detection & Target Selection
- **`PresentMonProcessList` (`source/CapFrameX.PresentMonInterface/PresentMonProcessList.cs`):** Reads PresentMon CSV rows on an `EventLoopScheduler`, ignores exited processes via `ProcessHelper.IsProcessAlive` (checked only for new entries and once per 1 s prune pass), and aggregates per-process buckets over `ActivityWindowSeconds = 3` completed passes: `presents/s`, `MsGPUBusy` share (capped at `1.0`), `DominantPresentMode` (current + previous pass), and `IsGeneratedFrame` (`FrameType` not in `Application`, `NotSet`, `Unspecified`, `Repeated`, `NA`).
- **`CaptureTargetResolver` (`source/CapFrameX.Data/CaptureTarget/CaptureTargetResolver.cs`, documented in `CLAUDE.md`):** When the user has not manually selected a process and ≥2 processes appear, resolves the target using the first rule matching exactly one process: (1) foreground process on capture hotkey, (2) overlay preview (`vkcube`), (3) GPU dominance (≥10% busy and ≥3× all others), (4) previous target, (5) last foreground owner via `SetWinEventHook(EVENT_SYSTEM_FOREGROUND)` (event-driven, zero polling), (6) only process presenting within 2 s, (7) only known game / game library path, (8) only process presenting via `Hardware: …` mode or generated frames, (9) first process of identical executable name.

---

## 3. How It Hooks Into Games

### Facts
CapFrameX uses **two fundamentally different mechanisms** depending on whether it is *capturing* or *rendering an overlay*:

1. **Frame Capture (Non-Invasive, OS-Level ETW):**
   - `PresentMonCaptureService` spawns `CX-PresentMon-2.6.1-x64.exe` with (`source/CapFrameX.PresentMonInterface/PresentMonServiceConfiguration.cs`):
     ```text
     --stop_existing_session --output_stdout --no_track_input --qpc_time_ms
     --set_circular_buffer_size <pow2> --track_frame_type --track_app_timing
     --write_display_metadata [--track_pc_latency] [--exclude <proc>.exe ...]
     ```
   - Consumes Windows kernel/DXGI/DxgKrnl ETW events out-of-process with **no DLL injection** into the game. CSV output has **32 columns** with `--track_pc_latency` or **31 columns** without (the 12th column header was renamed from `TimeInSeconds` to `TimeInMs` in CX-PresentMon part 8, though `COLUMN_HEADER_WITH_PC_LATENCY` still spells it `TimeInSeconds` and CapFrameX reads by position / `CPUStartQPCTimeInMs`).
   - Tied to CapFrameX via a Windows Job Object (`ChildProcessJob.Attach`) so a killed/crashed CapFrameX terminates PresentMon automatically.
   - Note: `PresentMonCaptureService.TerminateRunningPresentMon()` runs `--terminate_existing_session` synchronously (3 s timeout) before restarting to avoid a race where an old terminator kills the new instance.

2. **Overlay Rendering (4 Selectable Modes via `EOverlayRenderer`: `InGame`, `HookFree`, `Rtss`, `Off`):**
   - **`InGame` (default for new installs since v1.9.2):** Injects `cfx_osd_hook.dll` (DirectX 11/12 swapchain hook) via `LoadLibrary`, or activates the implicit **Vulkan layer** `VK_LAYER_CAPFRAMEX_overlay` (`cfx_osd_vklayer.dll`).
     - Vulkan layers are registered in **both HKLM views** (`always64` and `WOW6432Node`, **never HKCU** because HKCU lacks bitness separation and is ignored for elevated games; `AGENTS.md`). Users can suppress it with `DISABLE_CAPFRAMEX_VULKAN_LAYER=1`.
     - **Shared memory IPC:** Publishes metrics, placement, design, and PresentMon frametime ring (`Global\CfxOsdFrametimesV1`), plus reads frame-generation/upscaler telemetry from `Local\CfxOsdHookFrameCountsV1_<pid>` / `Local\CfxOsdVk…V1_<pid>` (`CLAUDE.md`, `external/CapFrameX.OSD-prebuilt/README.md`).
     - **Compatibility routing:** Automatic probing + `HookCompatibilityProfiles.xml` + `HookCompatibilityProfiles.learned.json` handle Streamline/DLSS-G, FidelityFX/FSR FG, and XeSS-FG proxy swapchains (`vendor-aware`, `generic D3D12`, `no FidelityFX lifecycle hooks`, `earlyInjectionModule`, `injectionDelayMilliseconds`; `README.md`).
     - **Safety & Anti-Cheat Gate (`source/CapFrameX.OSD.Integration/HookTargetPolicy.cs`):** Refuses injection on module scan matches (`easyanticheat`, `beclient`, `battleye`, `vac_module`), Call of Duty **Ricochet** (detected externally via `Randgrid.sys` up to 2 folders above the exe or running `atvi-randgrid*` driver service using `PROCESS_QUERY_LIMITED_INFORMATION`), and hard-coded blacklist (`AoE2DE_s`, `AoMRT_s`, `cs2`, `VALORANT-Win64-Shipping`). When blocked or on `D3D9`, automatically falls back to `HookFree` without changing the saved selection.
   - **`HookFree` (non-injecting):** Renders a topmost, transparent BGRA8 composition swapchain window using `cfx_osd_core.dll` (Direct2D + DirectComposition). Injects nothing into games. Runs `MpoSupportProbe` (`D3DKMTGetMultiPlaneOverlayCaps` + `HKLM\SOFTWARE\Microsoft\Windows\Dwm\OverlayTestMode`) to warn when MPO planes are unavailable (`CLAUDE.md`).
   - **`Rtss` (optional external dependency):** Feeds formatted strings/graphs to a separately installed RivaTuner Statistics Server. `RTSSService.DecideLaunch` (`source/CapFrameX.RTSSIntegration/RTSSService.cs`) intentionally **defers launching RTSS while a Vulkan game is already running**, because RTSS pulls in `RTSSHooksLoader64` mid-frame and cannot bind its implicit Vulkan layer post-`vkCreateInstance`.
   - **`Off`:** No overlay window, no injection, no RTSS feed; PresentMon captures, sensors, and remote API (`/api/osd`, `/ws/osd`) continue to operate.

---

## 4. How It Captures and Presents Frames

### Facts
- **Frame Generation / Upscaling:** **N/A for performing frame generation or upscaling.** CapFrameX does not synthesize, warp, or upscale game frames. It *observes* and *reports* third-party upscalers/FG (DLSS-G, FSR-FG, XeSS-FG, AFMF) via PresentMon's `FrameType` column and (in `InGame` mode) hook/Vulkan layer telemetry (`README.md`, `external/CapFrameX.OSD-prebuilt/README.md`).
- **Capture Pipeline:** `PresentMonCaptureService` streams CSV rows → `CaptureManager` maintains a rolling archive and cuts capture windows on QPC timestamps (handling frame-generation pairs that share `CPUStartQPCTimeInMs` via `DropFramesOfFirstStartTime` and `NormalizeTimes`, documented in `CLAUDE.md`) → `RecordManager` saves JSON files named `CapFrameX-<process>.exe-yyyy-MM-ddTHHmmss.json` (`CaptureServiceConfiguration.GetCaptureFilename`) using `Newtonsoft.Json`.
- **JSON Capture Schema (`source/CapFrameX.Data.Session/Classes/`):**
  - Top-level `Session`: `{ Hash, Info: SessionInfo, Runs: SessionRun[] }`.
  - `SessionInfo`: `AppVersion`, `Id`, `Processor`, `GameName`, `ProcessName`, `CreationDate`, `DeviceName` (not published to cloud), `Motherboard`, `OS`, `SystemRam`, `BaseDriverVersion`, `GPUDriverVersion`, `DriverPackage`, `GPU`, `GPUCount`, `GpuCoreClock`, `GpuMemoryClock`, `Comment`, `ApiInfo`, `ResizableBar`, `WinGameMode`, `HAGS`, `PresentationMode`, `DisplayLayer`, `ResolutionInfo`.
  - `SessionRun`: `Hash`, `PresentMonRuntime`, `CaptureData`, `SensorData` (legacy), `SensorData2` (dictionary of `SessionSensorEntry { Name, Type, StableIdentifier, Values[] }`, aligned with `MeasureTime` and `BetweenMeasureTime`; missing slots filled forward/backward via `FillMissingValues`), `RTSSFrameTimes[]`, `PmdGpuPower[]`, `PmdCpuPower[]`, `PmdSystemPower[]`, `SampleTime`.
  - `SessionCaptureData` (parallel arrays per frame): `TimeInSeconds[]`, `MsBetweenPresents[]`, `MsInPresentAPI[]`, `MsBetweenDisplayChange[]`, `MsUntilRenderComplete[]`, `MsUntilDisplayed[]`, `QPCTime[]`, `PresentMode[]`, `AllowsTearing[]`, `SyncInterval[]`, `Dropped[]`, `FrameType[]`, `PcLatency[]`, `AnimationError[]`, `GpuActive[]`, `CpuActive[]`, `LayerIndex[]`.
- **Hook-Free Overlay Presentation Pipeline (`dev-plans/HookFree_Partial_Repaint_DevPlan.md` §16):**
  - Uses `DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL` (`BufferCount = 2`, DirectComposition premultiplied BGRA8) with a **retained root surface** and **partial `Present1` dirty rectangles** (`syncBackBuffer` copies previous changes from buffer 1 because DXGI does not bring flip-sequential back buffers up to date outside dirty rects). Charts live in a separate child composition swapchain (`SteppedChartLayer`) capped at `kHookFreeMaxPresentHz = 10.0` (10 Hz).
  - Design updates are throttled to `OSDRefreshPeriod` (`HookFreeDesignFeed.Decide`), while drawn-state signatures skip repaints when formatted text/bar extents haven't visibly changed.
  - Hiding during capture (`AutoDisableOverlay`): if `DominantPresentMode` is `Hardware…`, sends one empty frame to keep the window composed so DWM does not reassign MPO planes (avoiding a 1–2 s display loss observed with cloaking/SW_HIDE); otherwise cloaks the window (`CLAUDE.md`).

---

## 5. How It Measures Performance (Exact Math)

All formulas below are taken verbatim from `source/CapFrameX.Statistics.NetStandard/` and `source/CapFrameX.Mcp/Tools/BottleneckTools.cs`. Let $f_i$ be frametime in ms (`MsBetweenPresents`, or display time `MsBetweenDisplayChange`), $n$ be frame count, and $\text{fps}_i = 1000 / f_i$. Quantiles call `MathNet.Numerics.Statistics.ArrayStatistics.Quantile` (**R-8** definition: linear interpolation of approximate medians, $p_k = (k - 1/3) / (n + 1/3)$ per `CLAUDE.md` and [Math.NET Numerics docs](https://numerics.mathdotnet.com/api/MathNet.Numerics.Statistics/Statistics.htm), verified 2026-12-29). Results are rounded with `MidpointRounding.AwayFromZero`.

### Facts
- **Average FPS / Average Frametime (`FrametimeStatisticProvider.cs`):**
  - $\text{FPS}_{\text{avg}} = \dfrac{n \cdot 1000}{\sum_{i=1}^{n} f_i}$ (same formula for `EMetric.GpuActiveAverage` over `GpuActive`).
  - $\text{FT}_{\text{avg}} = \dfrac{\sum_{i=1}^{n} f_i}{n}$ (same for `GpuActiveAverage`, `CpuActiveAverage`).
- **Percentiles (`P99`, `P95`, `Median`, `P5`, `P1`, `P0.2`, `P0.1`):**
  - FPS mode: $\text{Quantile}(\{\text{fps}_i\}, q)$ with $q \in \{0.99, 0.95, 0.5, 0.05, 0.01, 0.002, 0.001\}$.
  - Frametime mode (reversed): $\text{Quantile}(\{f_i\}, 1 - q)$ (e.g., `P1` = 99th percentile frametime; `P0.1` = 99.9th).
- **x% Low Average (`OnePercentLowAverage`, `ZerodotTwoPercentLowAverage`, `ZerodotOnePercentLowAverage`):**
  - `GetPercentageHighAverageSequence(f, p)` with $p = 1 - x$ ($x \in \{0.01, 0.002, 0.001\}$):
    $$\text{FT}_{x\%\text{LowAvg}} = \text{mean}\big(\{f_i : f_i \ge \text{Quantile}(f, 1 - x)\}\big), \qquad \text{FPS}_{x\%\text{LowAvg}} = \dfrac{1000}{\text{FT}_{x\%\text{LowAvg}}}$$
  - (Same formula used for `GpuActiveOnePercentLowAverage` over `GpuActive`.)
- **x% Low Integral (MSI Afterburner-equivalent; `GetPercentageHighIntegralSequence`):**
  - Sort frametimes descending: $f_{(1)} \ge f_{(2)} \ge \dots \ge f_{(n)}$, total time $T = \sum f_i$.
  - Accumulate $S_k = \sum_{j=1}^{k} f_{(j)}$ until $S_k \ge T \cdot x$ ($x \in \{0.01, 0.002, 0.001\}$).
  - Return $f_{(k)}$ (or $1000 / f_{(k)}$ in FPS mode).
- **Adaptive Standard Deviation (`AdaptiveStd`):**
  - Frametime: $\sqrt{\dfrac{\sum_{i=1}^{n} (f_i - \bar{f}_{\text{win}}(i))^2}{n - 1}}$, where $\bar{f}_{\text{win}}(i)$ is the backward time-based moving average (`TimeBasedMovingAverage`) over `IntervalAverageWindowTime` ms.
  - FPS: same formula using $\text{fps}_i$ minus the unweighted mean FPS of samples inside the backward frametime window reaching `IntervalAverageWindowTime` ms (`GetFpsAdaptiveStandardDeviation`).
- **Stuttering & Low FPS Time:**
  - `GetMovingAverage(f)`: `SampleBasedMovingAverage` with window size `Convert.ToInt32(Math.Sqrt(mean(f)) * 10)`. Crucially, samples exceeding $3 \times$ their predecessor are clamped to the predecessor's value in the moving-average sum so spikes do not mask themselves (`SampleBasedMovingAverage.cs`).
  - `GetStutteringCountPercentage(f, k)`: $100 \cdot \dfrac{|\{i : f_i > k \cdot \text{mean}(f)\}|}{n}$.
  - `GetOnlineStutteringTimePercentage(f, k)`: $100 \cdot \dfrac{\sum_{f_i > k \cdot \text{mean}(f)} f_i}{\sum f_i}$.
  - `GetStutteringTimePercentage(f, k)`: $100 \cdot \dfrac{\sum_{f_i > k \cdot \text{MA}_i} f_i}{\sum f_i}$.
  - `GetLowFPSTimePercentage(f, k, \theta)`: $100 \cdot \dfrac{\sum_{f_i \le k \cdot \text{MA}_i \land 1000/f_i < \theta} f_i}{\sum f_i}$.
- **Inter-Frame Variance Percentages (`GetVariancePercentages`):**
  - Buckets consecutive absolute deltas $|f_i - f_{i-1}|$ into `[<2 ms, 2–4 ms, 4–8 ms, 8–12 ms, >=12 ms]`, returning shares rounded to 4 decimals.
- **GPU Busy & GPU Active Deviation (`SessionExtensions.cs`, `OnlineMetricService.cs`):**
  - Raw `MsGPUBusy` and `MsCPUBusy` come directly from PresentMon (`--track_app_timing` / DxgKrnl).
  - $\text{GpuActiveDeviation\%} = \text{Round}\!\left(\left|\dfrac{\text{mean}(\text{GpuActive}) - \text{mean}(f)}{\text{mean}(f)} \times 100\right|\right)$.
- **Input Lag Approximation (`SessionExtensions.CalculateInputLagTimes`):**
  - Uses PresentMon's estimate: for each displayed frame (accumulating any preceding `Dropped` frames into `droppedFramesInputLagTime`):
    - `LowerBound = MsUntilDisplayed[i]`
    - `UpperBound = (MsBetweenPresents[i_prev] - MsInPresentAPI[i_prev-1]) + droppedFramesInputLagTime + MsBetweenPresents[i] + MsUntilDisplayed[i]`
    - `Expected = 0.5 * (LowerBound + UpperBound)`
- **Outlier Removal (`GetOutlierAdjustedSequence`):**
  - Only `DeciPercentile` is implemented (drops the slowest `max(1, ceil(n * 0.001 - 1e-9))` frames while preserving order). `InterquartileRange`, `ThreeSigma`, and `TwoDotFiveSigma` are **unimplemented** and silently return the unmodified sequence!
- **Run-to-Run Outlier Detection (`GetOutlierFlags`):** Flags a run when $|\text{val}_i - \text{median}| / \text{median} \times 100 > \text{outlierPercentage}$.
- **Built-in Bottleneck Classifier (`source/CapFrameX.Mcp/Tools/BottleneckTools.cs`):**
  - Exposed **only via MCP** (`cfx_analyze_bottleneck`), using static sensor-only thresholds (does **not** use `MsGPUBusy` vs `MsCPUBusy` or `MsGPUWait`/`MsCPUWait`!):
    1. `power-limited`: `GPU Power Limit >= 0.99` on ≥5% of samples (high conf ≥25%).
    2. `thermal-throttling`: `GPU Core Temp max >= 83°C` or `CPU Package Temp max >= 95°C`.
    3. `gpu-bound`: `GPU Load avg >= 95%` and `CPU Max Thread Load avg < 70%` (borderline ≥90%).
    4. `cpu-bound`: `GPU Load avg < 90%` and `CPU Max Thread Load avg > 80%` (borderline ≥70%).
    5. `balanced`: `GPU Load avg >= 90%` and `CPU Max Thread Load avg ∈ [70%, 80%]`.
    6. Otherwise `unknown`.
- **Sensors (`source/CapFrameX.Sensor/SensorService.cs`):** Polls LibreHardwareMonitor (CPU/GPU/Memory/Storage) + optional `CapFrameX.PmcReader.Plugin.dll` (ring-0 PMC counters), plus native ADLX/IGCL/HWiNFO64 adapters. Polling interval is `min(SensorLoggingRefreshPeriod, OSDRefreshPeriod)` during logging, else `OSDRefreshPeriod`.

---

## 6. CPU, GPU, VRAM, and RAM Cost

### Facts (First-Party Repo Measurements & Primary Sources)
- **Bundled `CX-PresentMon` Memory & CPU (fixed leak):**
  - `source/CapFrameX.PresentMonInterface/PresentMon/README.md` (verified 2026-12-29): Upstream Intel PresentMon 2.6.0 grew to **~260 MB RAM and 1 full CPU core** on *Bodycam* (RX 9060 XT) due to unmatched app-timing entries (`GameTechDev/PresentMon#695`). With CapFrameX's stale-entry pruning fix (also merged upstream), an **86-minute live session** measured **7.7–7.9 MB RAM and 0.1% CPU** at 40 and 60 minutes.
  - Upstream Intel PresentMon 2.6.0 reduced ETW flush/loop CPU usage by **up to 78%** vs. 2.5.1, and 2.6.1 switched idle service threads from 100–250 ms polling to event-driven waits ([PresentMon releases](https://github.com/GameTechDev/PresentMon/releases), accessed 2026-12-29; corroborated by TechPowerUp / igor'sLAB search summaries, 2026-12-29).
  - ETW session buffer footprint: Intel `main` (Dec 2026, #746) lowered initial real-time ETW buffers from **256 × 64 KB (16 MB)** to **32 × 64 KB (2 MB)**, still growing up to **1,024 × 64 KB (64 MB)** under load (`PresentMon/README.md`).
- **Hook-Free Overlay GPU / CPU Draw Cost (`dev-plans/HookFree_Partial_Repaint_DevPlan.md`, RTX 5090, *Doom: The Dark Ages* FSR FG, 2026-11-09 & 2026-11-10):**
  - Classic rows (GPU hardware device): root repaint **0.65 ms GPU**, chart update **0.02 ms GPU**. On WARP (CPU): root repaint **2.7 ms**, chart update **0.4 ms**.
  - `FUSION` 98-widget tile design (476×1020 px = 486k px, 141% zoom):
    - *Legacy full repaint:* **3.0–3.3 ms** (`rootGpu` avg, demo) / **~1.4 ms** (game), **7.2–8.7 ms** (WARP demo) / **~8 ms** (game, max ~10 ms). Repainted **33–40×/10 s idle** and **41–59×/10 s capturing**.
    - *Partial repaint (Phase 2, 10 Hz capped, ~17–19% pixels / 95k px dirty):* **0.75–0.8 ms** (hardware demo) / **0.39–0.41 ms** (game capture 2026-11-10, 32 tiles, 10 rects), **1.5–2.1 ms** (`rootGpu` WARP demo; render-thread wall-clock **2.2–5.8 ms** vs. 3.2–6.8 ms full).
    - Chart layer (`SteppedChartLayer`, 10 Hz): **0.02–0.04 ms GPU** (game capture 2026-11-10).
- **Hook-Free Back Buffer Footprint (calculated from dimensions in DevPlan):** 476×1020×4 bytes = **~1.94 MB** per swapchain buffer (2 buffers for `FLIP_SEQUENTIAL` ≈ 3.9 MB, plus small chart swapchain).
- **CapFrameX.exe (.NET 11 + WPF) RAM, CPU, and VRAM:** **No reproducible measured numbers inside the repo.** (`scripts/Measure-CpuLoad.ps1` exists specifically to measure it, and notes CPU time/cycles, working set, private bytes, and handles, but no `report.md` output is committed.)
- **Disk Size of Key Native Payloads (measured directly in clone):** `CX-PresentMon-2.6.1-x64.exe` = 1.02 MB; five prebuilt OSD DLLs combined = ~17.1 MB (`cfx_osd_core.dll` 3.38 MB, x64/x86 hooks 7.11 MB, x64/x86 Vulkan layers 7.04 MB).

### Estimates
- **CapFrameX.exe (.NET 11 + WPF) RAM Usage:** Typical secondary/community reports put WPF/.NET CapFrameX around **150–300+ MB working set** depending on loaded session history (unverified against v1.9.3.3 on .NET 11 — **treat as estimate / unmeasured for 1.9.3.3**).
- **CapFrameX.exe VRAM Usage:** **Unmeasured** (no primary benchmark found; WPF hardware acceleration + DirectComposition overlay surfaces consume some GPU memory).

---

## 7. Latency Cost (ETW/PresentMon vs. RTSS vs. Hook-Free)

### Facts
- **Hook-Free Overlay Present Impact on Saturated GPU (`dev-plans/HookFree_Partial_Repaint_DevPlan.md`, 2026-11-09, RTX 5090, *Doom: The Dark Ages* FSR FG, GPU ~97–100% busy, median display interval 7.56–7.60 ms):**

| Variant | stdev (ms) | p99 (ms) | >1.25× median | P1 FPS | slips/s (>1.2 ms GPU excess) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Overlay off (classic session) | 0.73 | 10.39 | 1.62% | 96.3 | 2.60 |
| Classic rows, hardware device | 0.92 | 10.92 | 3.12% | 91.6 | 5.15 |
| Classic rows, hardware, GPU prio -7 | 0.95 | 10.88 | 3.39% | 92.1 | 4.70 |
| Classic rows, WARP (CPU) | 0.71 | 10.35 | 1.67% | 95.9 | 2.55 |
| Overlay off (FUSION session) | 0.61 | 9.27 | 0.95% | 107.9 | 1.75 |
| FUSION legacy, hw run 1 / run 2 | 1.48 / 0.97 | 11.63 / 10.95 | 9.17% / 4.68% | 85.7 / 91.2 | 10.60 / 8.91 |
| FUSION legacy, WARP run 1 / run 2 | 0.66 / 1.12 | 9.73 / 11.22 | 1.10% / 4.37% | 102.7 / 89.1 | 2.50 / 6.35 |

  - **Key measured finding:** Even when a chart-only tick's own GPU work is **0.02 ms**, a *second GPU client presenting on a saturated adapter* added **~0.5 ms** to the game frame in flight (vs. ~0.1 ms baseline noise). Legacy root repaints added **~1.9 ms** per hit frame.
  - **After Phase 2 partial repaint (single capture, 2026-11-10, different session):** Display intervals >1.25× median dropped from 122–239 (legacy) to **15** (vs. 8–43 off-range from 2026-11-09); frames near the 1 Hz root repaint showed 0.86 ms mean GPU excess (0 of 20 >1.5 ms); chart ticks (10 Hz) showed 0.3–0.8 ms excess on 105/179 ticks. *Note:* This was **one run** from a different session; the 5-run interleaved series was still marked "to do" in §16.5–16.8.
- **In-Game Overlay Hide/Show Cost (`CLAUDE.md`):**
  - Before 2026-10-31 (releasing/rebuilding GPU resources inside `Present`): **~5 ms** late frame at capture start (*Mafia: The Old Country*, RX 9070 XT) and **~45 ms** stall when showing again. Fixed by keeping OSD resources alive and merely skipping draws.
  - Hook-free cloak/`SW_HIDE` on MPO plane: **1–2 s** of lost display frames while DWM reassigned planes (fixed by presenting one empty frame instead when `DominantPresentMode` is `Hardware…`).
- **Sensor Polling Mitigation (`source/CapFrameX.Sensor/SensorService.cs` & `SingleFlightSensorPoller.cs`):** Comments note Ryzen clock collection moves the thread across physical cores; therefore CapFrameX uses a single-flight worker with `ThreadPriority.Lowest` + `THREAD_MODE_BACKGROUND_BEGIN` (`0x00010000`) to avoid stealing cores from game threads. No numeric DPC latency measurement is committed in the repo.
- **ETW / PresentMon & RTSS Latency Overhead:**
  - **Direct side-by-side latency comparison inside CapFrameX repo:** **Unmeasured.**
  - **External context:** PresentMon runs out-of-process over ETW (zero synchronous `Present` stall in the game's render loop, though kernel/ETW trace emission touches traced processes and DxgKrnl, and CSV rows arrive in ~1 s waves; `scripts/CPU_LOAD_TEST.md`, `PresentMon/README.md`). RTSS injects directly into `Present` — a widely cited community estimate places RTSS OSD rendering overhead around **~0.3–0.4 ms** per presentation stage (**unverified secondary community benchmark; see `closed-thirdparty.md` for primary RTSS verification**).

---

## 8. Strengths & Weaknesses

### Strengths (Facts + Evidence)
- **Best-in-class capture & math depth:** MIT-licensed, bundles patched `CX-PresentMon-2.6.1`, captures 32 columns including `MsGPUBusy`, `MsCPUBusy`, `MsGPUWait`, `MsCPUWait`, `MsPCLatency`, `MsAnimationError`, `FrameType`, and MPO `LayerIndex`.
- **Anti-cheat-aware safety model:** `HookTargetPolicy` refuses DLL injection for EAC, BattlEye, VAC, Ricochet (detected out-of-process!), CS2, and VALORANT, falling back automatically to the non-injecting `HookFree` overlay.
- **Honest self-measurement:** Built-in `Measure-CpuLoad.ps1`, `MpoCheck.ps1`, `FrameGenTrace.ps1`, and documented `HookFree_Partial_Repaint_DevPlan.md` expose exact DWM/MPO/present costs.
- **Thoughtful sensor hygiene:** Single-flight poller, `THREAD_MODE_BACKGROUND_BEGIN`, `WinRing0` fully replaced by `PawnIO 2.x`, Job Object cleanup for PresentMon.
- **Zero-polling target selection:** Uses `SetWinEventHook(EVENT_SYSTEM_FOREGROUND)` + PresentMon activity buckets instead of polling `GetForegroundWindow` or `Process.GetProcesses`.

### Weaknesses (Facts)
- **Windows-only & heavy runtime:** Requires **.NET 11 Desktop Runtime (x64)** + WPF + WinForms + `EmbedIO` + MCP server in one monolithic elevated process (`requireAdministrator`).
- **Always-elevated security surface:** Running the entire GUI, web server (`localhost:1337`), and MCP server as Administrator expands blast radius compared to a tiny privileged helper daemon + unprivileged UI.
- **Kernel driver dependency for deep CPU/motherboard sensors:** Ships `PawnIO.sys` (PnP kernel driver) for MSR/SMU/SMBus access, which can interact with Windows Code Integrity / Memory Integrity.
- **Partial closed-source core:** While the main repo is MIT, the new in-game/hook-free/Vulkan OSD (`CXWorld/CapFrameX.OSD`) is **private**, preventing independent auditing/forking of its hook/layer code.
- **Coarse bottleneck analysis & unimplemented outlier modes:** `BottleneckTools` ignores PresentMon's `MsGPUBusy`/`MsCPUWait`/`MsGPUWait` pipeline metrics and relies only on static GPU/CPU load % + temp thresholds; IQR/3σ/2.5σ outlier removal silently no-op.
- **Overlay still contends with saturated GPUs:** Even at 0.02 ms GPU work, a separate hook-free `Present` on a GPU-bound game adds ~0.5 ms to the frame in flight (`DevPlan` §3, §16.8).
- **HKLM-wide Vulkan layer registration:** Installer registers `VK_LAYER_CAPFRAMEX_overlay` globally for all Vulkan processes (passive when `Off`, unless `DISABLE_CAPFRAMEX_VULKAN_LAYER=1` is set).
- **Optional RTSS dependency:** Users wanting RTSS OSD or frame limiting must install closed-source RTSS separately.
- **Out-of-date `LICENSE` notices & AV risk:** `LICENSE` still references `WinRing0` despite migration to `PawnIO`; unsigned CX-PresentMon builds triggered Defender `Trojan:Win32/Bearfoos.B!ml` until Certum-signed (`PresentMon/README.md`).

### Opinions
- CapFrameX 1.9.3.3 is far more technically sophisticated than its older reputation ("PresentMon wrapper + RTSS") suggests, and its `HookFree_Partial_Repaint_DevPlan.md` is essential reading for anyone designing a gaming overlay. However, its monolithic elevated .NET 11 WPF architecture and private OSD core are the wrong foundation for a lean, cross-platform, always-on performance daemon.

---

## 9. Concrete Ways GPB Can Improve on It

### Opinions / Design Recommendations (Grounded in Facts Above)
1. **Tiny Native Rust Daemon + Privilege Separation:** Replace the elevated .NET 11 + WPF + EmbedIO + MCP monolith with a small Rust background daemon (targeting single-digit MB RAM and near-0% idle CPU via event-driven waits, following PresentMon 2.6.1's lesson) and keep the GUI/CLI completely unprivileged. Isolate any ETW/elevated telemetry into a minimal helper boundary.
2. **Cross-Platform Capture Abstraction:** Define one normalized frametime/timing schema (matching CapFrameX's useful fields: `present_ts`, `frame_ms`, `display_ms`, `gpu_busy_ms`, `cpu_busy_ms`, `cpu_wait_ms`, `gpu_wait_ms`, `present_mode`, `frame_type`, `dropped`) backed by:
   - **Windows:** PresentMon / ETW (non-invasive, zero injection).
   - **Linux / SteamOS:** Vulkan implicit layer / MangoHud-compatible CSV / gamescope / DRM feedback.
   - **macOS:** Documented non-invasive options (MetricKit / Metal HUD telemetry limits; no injection).
3. **Built-In, Pipeline-Aware Lightweight Bottleneck Finder (No AI/MCP Required):** Do **not** rely solely on CapFrameX's `BottleneckTools` load-% heuristics (`GPU < 90% && CPU max-thread > 80%`). Directly compare **GPU Busy vs. Frametime** (ratio `gpu_busy / frametime`), **CPU Busy vs. CPU Wait**, **GPU Wait**, **VRAM residency/pressure**, **thermal/power-limit flags**, and **frame-gen/display-sync state** in pure deterministic Rust, emitting a compact verdict + confidence + top 1–2 actionable hints (with zero LLM calls).
4. **Zero-Stutter Overlay Strategy:** Learn directly from CapFrameX's RTX 5090 measurements:
   - Default to **no overlay / tray-only** during normal play and benchmarking.
   - Never inject DLLs or register global implicit Vulkan layers unconditionally; keep any capture non-invasive.
   - If offering an optional external overlay on Windows, avoid presenting a separate GPU swapchain at 10–60 Hz over a 99%-busy GPU — prefer low-frequency (≤1 Hz) updates, retained partial repaints, or WARP/CPU rasterization when tested to be cleaner, and hide via empty frame (not cloak) when the game holds an MPO plane.
5. **Clean Licensing & Security Hygiene:** Keep 100% of GPB open-source (no private OSD dependency), never bundle legacy `WinRing0`, audit third-party notices automatically against the build graph, sign release binaries to prevent Defender false positives, and never ship an always-on elevated HTTP/MCP server by default.
6. **Accurate Statistical Rigor:** Implement all promised outlier methods (or remove unimplemented enum values so users aren't silently handed raw data), document quantile definition (e.g., R-8), and compute true display-change metrics separately from app-present metrics so frame-generation pairs aren't misrepresented.
7. **Reuse the Best Patterns (Clean-Room):** Adopt CapFrameX's `SingleFlightSensorPoller` + `THREAD_MODE_BACKGROUND_BEGIN` sensor-thread QoS, `ChildProcessJob` teardown for subprocesses, `SetWinEventHook(EVENT_SYSTEM_FOREGROUND)` event-driven target detection, and `D3DKMTGetMultiPlaneOverlayCaps` MPO check.

---

## 10. Summary Matrix: Facts vs. Estimates vs. Opinions

| Category | Claims in This Document |
| --- | --- |
| **Facts** | Commit `46f76326` (2026-12-23, v1.9.3.3), verbatim MIT `LICENSE`, `WinRing0` absent / `PawnIO 2.x` present in `LibreHardwareMonitorLib.csproj`, 45-project `.NET 11` solution, `requireAdministrator`, private `CapFrameX.OSD` prebuilt DLL sizes, PresentMon 2.6.1 CLI args & 86-min 7.7–7.9 MB / 0.1% CPU verification, exact formulas in `FrametimeStatisticProvider.cs`/`SessionExtensions.cs`/`BottleneckTools.cs`, RTX 5090 *Doom: The Dark Ages* hook-free overlay timing tables from `dev-plans/HookFree_Partial_Repaint_DevPlan.md`, `HookTargetPolicy.cs` rules, `RTSSService.cs` Vulkan deferral, `PresentMon` 2.6.0/2.6.1 upstream CPU reductions. |
| **Estimates** | Typical CapFrameX.exe WPF/.NET working set (~150–300+ MB, from community/secondary sources, unmeasured on v1.9.3.3 / .NET 11); unmeasured VRAM usage; secondary RTSS ~0.3–0.4 ms OSD figure. |
| **Opinions** | All architectural evaluations in §8 (Opinions) and all GPB design recommendations in §9. |

---

## 11. Sources & Access Dates

- **Primary (Local Cloned Repo, Commit `46f7632635c42618b958417e90d0a9fd4fa02134`, 2026-12-23, accessed 2026-12-29):**
  - `https://github.com/CXWorld/CapFrameX` — `LICENSE`, `README.md`, `AGENTS.md`, `CLAUDE.md`, `CapFrameX.sln`, `version/Version.txt`, `version/Channel.txt`, `dev-plans/HookFree_Partial_Repaint_DevPlan.md`, `scripts/CPU_LOAD_TEST.md`, `external/CapFrameX.OSD-prebuilt/README.md`, `source/CapFrameX/CapFrameX.csproj`, `source/CapFrameX/app.manifest`, `source/CapFrameX.PresentMonInterface/PresentMon/README.md`, `source/CapFrameX.PresentMonInterface/PresentMon/license.txt`, `source/CapFrameX.PresentMonInterface/PresentMonCaptureService.cs`, `source/CapFrameX.PresentMonInterface/PresentMonServiceConfiguration.cs`, `source/CapFrameX.PresentMonInterface/PresentMonProcessList.cs`, `source/CapFrameX.PresentMonInterface/CaptureServiceConfiguration.cs`, `source/CapFrameX.PresentMonInterface/OnlineMetricService.cs`, `source/CapFrameX.Statistics.NetStandard/FrametimeStatisticProvider.cs`, `source/CapFrameX.Statistics.NetStandard/TimeBasedMovingAverage.cs`, `source/CapFrameX.Statistics.NetStandard/SampleBasedMovingAverage.cs`, `source/CapFrameX.Statistics.NetStandard/SessionExtensions.cs`, `source/CapFrameX.Sensor/SensorService.cs`, `source/CapFrameX.Sensor/SingleFlightSensorPoller.cs`, `source/CapFrameX.Overlay/OverlayService.cs`, `source/CapFrameX.OSD.Integration/HookTargetPolicy.cs`, `source/CapFrameX.RTSSIntegration/RTSSService.cs`, `source/CapFrameX.Data.Session/Classes/{Session,SessionInfo,SessionRun,SessionCaptureData,SessionSensorData2}.cs`, `source/CapFrameX.Data/RecordManager.cs`, `source/CapFrameX.Mcp/Tools/BottleneckTools.cs`, `source/LibreHardwareMonitorLib/LibreHardwareMonitorLib.csproj`.
- **External Primary / Reputable Sources (accessed 2026-12-29):**
  - Intel PresentMon upstream releases (v2.6.0 / v2.6.1 CPU & event-driven thread optimizations): `https://github.com/GameTechDev/PresentMon/releases`
  - CapFrameX PresentMon fork referenced by repo README: `https://github.com/DevTechProfile/CXPresentMon`
  - Math.NET Numerics `Statistics` (default R-8 quantile definition): `https://numerics.mathdotnet.com/api/MathNet.Numerics.Statistics/Statistics.htm`
  - CapFrameX official site (overview/WinRing0→PawnIO migration context): `https://www.capframex.com/`
  - Note: Secondary search summaries (TechPowerUp, igor'sLAB) referenced in §6 were accessed via web-search redirect on 2026-12-29; direct article deep-links were not returned by the search tool, so rely on `https://github.com/GameTechDev/PresentMon/releases` as the primary link.

---

### Tool Study: closed-gpu-suites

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

---

### Tool Study: closed-thirdparty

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

---

### Tool Study: gamemode

# Feral GameMode — Primary-Source Code Study

- **Study date:** 2026-12-29
- **Upstream repository:** https://github.com/FeralInteractive/gamemode
- **Cloned commit (HEAD):** `a74b8106a2236d1f2696aa44c93bc4c8ef13b42e` (`2026-06-15T13:02:24+01:00`, `"Use apt rather than apt-get"`)
- **Declared version:** `1.8.2` (`meson.build:5`)
- **Local clone path:** `C:\Users\UMANG\.gemini\antigravity\scratch\gpb-plan\study\GameMode`

> **Evidence tags used throughout:**
> - **[FACT]** Directly verified in the cloned source tree at commit `a74b8106a2236d1f2696aa44c93bc4c8ef13b42e`, official repo metadata, or an identified secondary source.
> - **[ESTIMATE]** Engineering range or qualitative order-of-magnitude not directly benchmarked in this study.
> - **[OPINION]** Architectural judgment or design recommendation for GPB.

---

## 1. What It Does & Exact License

### Purpose [FACT]
Feral GameMode is a Linux user-space daemon and client-library pair that lets games (or launchers/supervisors) request temporary OS- and process-level tuning while a game runs (`README.md:2-16`). Optimizations implemented in this commit include:
- CPU scaling governor switching (plus Intel RAPL-based iGPU power-balance fallback)
- ACPI platform profile switching (`/sys/firmware/acpi/platform_profile`)
- Process nice/renice across all threads in `/proc/<pid>/task`
- I/O priority adjustment (`SYS_ioprio_set`, best-effort class `IOPRIO_CLASS_BE`)
- Soft real-time scheduler policy (`SCHED_ISO | SCHED_RESET_ON_FORK`, non-upstream kernels only)
- Screensaver inhibiting via `org.freedesktop.ScreenSaver.Inhibit`
- Split-lock mitigation toggle (`/proc/sys/kernel/split_lock_mitigate`, currently buggy — see §8)
- GPU performance mode (AMD `power_dpm_force_performance_level`, NVIDIA `GPUPowerMizerMode`) and NVIDIA core/memory clock offsets via `nvidia-settings`
- CPU core pinning (`sched_setaffinity`) or parking (`/sys/devices/system/cpu/cpuN/online`) with hybrid P/E-core and multi-CCD X3D L3-cache autodetection
- AMD dual-CCD 3D V-Cache mode switching (`amd_x3d_mode`: `frequency` / `cache`)
- Custom `start` / `end` shell scripts with timeout

### Exact License [FACT]
**BSD 3-Clause License (Revised)** (`README.md:169`; full text from `LICENSE.txt:1-26`):

> Copyright (c) 2017-2025, Feral Interactive and the GameMode contributors
> All rights reserved.
>
> Redistribution and use in source and binary forms, with or without
> modification, are permitted provided that the following conditions are met:
>
>  * Redistributions of source code must retain the above copyright notice,
>    this list of conditions and the following disclaimer.
>  * Redistributions in binary form must reproduce the above copyright
>    notice, this list of conditions and the following disclaimer in the
>    documentation and/or other materials provided with the distribution.
>  * Neither the name of Feral Interactive nor the names of its contributors
>    may be used to endorse or promote products derived from this software
>    without specific prior written permission.
>
> THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
> AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
> IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
> ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR CONTRIBUTORS BE
> LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR
> CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF
> SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS
> INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN
> CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE)
> ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
> POSSIBILITY OF SUCH DAMAGE.

- **Third-party dependency note [FACT]:** `inih` (used only by `daemon/` via `subprojects/inih.wrap` fallback) is licensed under the New BSD license (`README.md:171`, `meson.build:177-182`).
- **GPB licensing takeaway [OPINION]:** BSD-3-Clause permits reference, reuse, or porting of ideas/code with copyright notice retention and no endorsement implication.

---

## 2. Internal Architecture & Real Modules/Files

Built with **Meson >= 1.3.1** (`meson.build:7`), C11, depending on `libsystemd` (or `libelogind`, or `no-daemon` for multilib client-only builds), `dbus-1`, `threads`, `dl`, and `inih` (`meson.build:82-186`).

```
Game Process (with gamemoderun / libgamemodeauto.so.0 OR direct gamemode_client.h)
    │  __attribute__((constructor)) / __attribute__((destructor))
    │  dlopen("libgamemode.so.0")
    ▼
libgamemode.so.0 (lib/client_impl.c)
    │  D-Bus session bus (libdbus-1)
    │  - Unsandboxed: com.feralinteractive.GameMode
    │  - Flatpak/Snap: org.freedesktop.portal.Desktop / org.freedesktop.portal.GameMode
    │  - Prefers *ByPIDFd (unix fd), falls back to *ByPID / direct methods
    ▼
gamemoded (daemon/, sd-bus session-bus service, systemd user unit)
    ├── gamemode-dbus.c      (D-Bus vtable, Game objects, signals, ScreenSaver inhibitor)
    ├── gamemode-context.c   (refcount, linked list of clients, reaper thread, enter/leave)
    ├── gamemode-config.c    (inih parser, 4-tier merge, inotify watcher, safety flag)
    ├── gamemode-sched.c     (renice across /proc/pid/task, SCHED_ISO)
    ├── gamemode-ioprio.c    (SYS_ioprio_set IOPRIO_CLASS_BE across /proc/pid/task)
    ├── gamemode-cpu.c       (P/E & X3D topology, sched_setaffinity pinning, core parking)
    ├── gamemode-gpu.c       (NVIDIA/AMD config validation + gpuclockctl invocation)
    ├── gamemode-wine.c      (wine-preloader cmdline + WINEPREFIX dosdevices resolution)
    └── gamemode-tests.c     (self-test suite invoked by `gamemoded -t`)
           │
           │  pkexec (Polkit auth, passwordless for members of `gamemode` group)
           ▼
Privileged helpers installed in LIBEXECDIR (util/)
    ├── cpugovctl            (/sys/devices/system/cpu/cpu*/cpufreq/scaling_governor)
    ├── gpuclockctl          (nvidia-settings / sysfs power_dpm_force_performance_level)
    ├── cpucorectl           (/sys/devices/system/cpu/cpu*/online)
    ├── procsysctl           (/proc/sys/kernel/split_lock_mitigate)
    ├── platprofctl          (/sys/firmware/acpi/platform_profile)
    └── x3dmodectl           (/sys/bus/platform/drivers/amd_x3d_vcache/*/amd_x3d_mode)
```

### Key File Map [FACT]

| Component | Repository Path | Role |
|---|---|---|
| Build root & options | `meson.build`, `meson_options.txt` | Targets, compiler hardening flags, `with-privileged-group` (`gamemode`), `with-sd-bus-provider` |
| Wrapper launcher | `data/gamemoderun` | Prepends `libgamemodeauto.so.0` to `LD_PRELOAD` and `exec`s `$GAMEMODERUNEXEC "$@"` |
| Running-game inspector | `data/gamemodelist` | Shell script scanning `/proc/*/maps` for `libgamemodeauto.so.0` (misses direct API clients) |
| Auto-load shim | `lib/client_loader.c` | Defines `GAMEMODE_AUTO` and includes `gamemode_client.h` |
| Header-only loader | `lib/gamemode_client.h` | `dlopen`s `libgamemode.so.0` (fallback `libgamemode.so`), binds symbols; constructor/destructor hooks when `GAMEMODE_AUTO` is set |
| D-Bus client lib | `lib/client_impl.c` | Session-bus client (`libdbus-1`), sandbox detection (`/.flatpak-info` or `$SNAP`), `pidfd` → PID fallback |
| Daemon entry | `daemon/gamemoded.c` | CLI (`-d`, `-l`, `-r[PID]`, `-s[PID]`, `-R`, `-t`, `-h`, `-v`), double-fork `daemonize()`, signal handlers |
| D-Bus server | `daemon/gamemode-dbus.c` | `sd-bus` vtable on `/com/feralinteractive/GameMode`, per-game fallback objects `/com/feralinteractive/GameMode/Games/<pid>`, `org.freedesktop.ScreenSaver` inhibitor |
| Orchestrator | `daemon/gamemode-context.c` | Singleton `GameModeContext`, atomic refcount, client singly-linked list, `pthread_rwlock_t`, reaper thread, enter/leave/reload |
| Config manager | `daemon/gamemode-config.c`, `daemon/gamemode-config.h` | Loads `SYSCONFDIR`, `/etc`, `$XDG_CONFIG_HOME` / `$HOME/.config`, `$PWD`; `inotify` watches; blocks `[gpu]` in unsafe dirs |
| Scheduling | `daemon/gamemode-sched.c` | Per-thread `setpriority(PRIO_PROCESS, tid, -renice)`, `sched_setscheduler(..., SCHED_ISO \| SCHED_RESET_ON_FORK, ...)` |
| I/O priority | `daemon/gamemode-ioprio.c` | Raw `syscall(SYS_ioprio_set, IOPRIO_WHO_PROCESS, tid, ...)` for `IOPRIO_CLASS_BE` only |
| CPU topology/pinning | `daemon/gamemode-cpu.c` | Reads `/sys/devices/cpu_core/cpus`, L3 cache sizes, `cpuinfo_max_freq`; pins via `sched_setaffinity` or parks via `cpucorectl` |
| GPU control | `daemon/gamemode-gpu.c` | Requires `apply_gpu_optimisations=accept-responsibility`; caps NVIDIA offsets (`+200`/`+2000` MHz); blocks AMD `manual` |
| Wine resolver | `daemon/gamemode-wine.c` | Detects `/wine(-preloader)` and `/wine64(-preloader)`, reads `/proc/<pid>/cmdline` + `WINEPREFIX` env, resolves Windows exe via `dosdevices/` |
| Shared helpers | `common/common-pidfds.c`, `common-governors.c`, `common-power.c`, `common-profile.c`, `common-splitlock.c`, `common-gpu.c`, `common-external.c` | `pidfd_open`/`/proc/self/fdinfo` translation, cpufreq globbing, Intel RAPL energy reads, sysfs readers, `fork`/`execvp`/`select` timeout runner |
| Privileged helpers | `util/cpugovctl.c`, `util/gpuclockctl.c`, `util/cpucorectl.c`, `util/procsysctl.c`, `util/platprofctl.c`, `util/x3dmodectl.c` | Root-executed binaries invoked via `pkexec` |
| Policy / PAM / systemd | `data/polkit/actions/com.feralinteractive.GameMode.policy.in`, `data/polkit/rules.d/gamemode.rules.in`, `data/pam_limits/10-gamemode.conf.in`, `data/systemd/sysusers.d/gamemode.conf.in`, `data/systemd/user/gamemoded.service.in`, `data/dbus/com.feralinteractive.GameMode.service.in` | Auth policy (`allow_*=no`, group override `YES`), PAM `nice -10`, `g gamemode - -`, D-Bus activation |

---

## 3. How It Hooks Into Games [FACT]

1. **`LD_PRELOAD` wrapper (`gamemoderun` + `libgamemodeauto.so.0`):**
   - `data/gamemoderun:4-9` prepends `libgamemodeauto.so.0` to `LD_PRELOAD` and executes `env LD_PRELOAD="${LD_PRELOAD}" $GAMEMODERUNEXEC "$@"`.
   - Note: `README.md:53` notes GameMode is **not** injected into the wrapper? Actually `data/gamemoderun:9` runs `exec env LD_PRELOAD=... $GAMEMODERUNEXEC "$@"`, so any child command spawned by `GAMEMODERUNEXEC` (and `GAMEMODERUNEXEC` itself if dynamically linked) inherits `LD_PRELOAD`.
   - `lib/client_loader.c:34-35` defines `GAMEMODE_AUTO`, which marks `gamemode_request_start()` with `__attribute__((constructor))` and `gamemode_request_end()` with `__attribute__((destructor))` in `lib/gamemode_client.h:250-291`. Every dynamically linked process launched under `gamemoderun` automatically registers on load and unregisters on clean exit.
2. **Opt-in C header API (`lib/gamemode_client.h`):**
   - Games or launchers include `gamemode_client.h` without link-time dependency on `libgamemode`. On first call it `dlopen("libgamemode.so.0", RTLD_NOW)` (falling back to `"libgamemode.so"`).
   - Exposed functions: `gamemode_request_start`, `gamemode_request_end`, `gamemode_query_status`, `gamemode_request_restart`, `gamemode_request_start_for(pid)`, `gamemode_request_end_for(pid)`, `gamemode_query_status_for(pid)`, `gamemode_error_string`.
3. **D-Bus API (`daemon/gamemode-dbus.c:395-431`):**
   - Bus name: `com.feralinteractive.GameMode`, object path: `/com/feralinteractive/GameMode`, interface: `com.feralinteractive.GameMode`.
   - All methods are marked `SD_BUS_VTABLE_UNPRIVILEGED`:
     - Direct: `RegisterGame(i)->i`, `UnregisterGame(i)->i`, `QueryStatus(i)->i`, `RestartGamemode(i)->i`
     - Supervisor: `RegisterGameByPID(ii)->i`, `UnregisterGameByPID(ii)->i`, `QueryStatusByPID(ii)->i`
     - `pidfd` variants: `RegisterGameByPIDFd(hh)->i`, `UnregisterGameByPIDFd(hh)->i`, `QueryStatusByPIDFd(hh)->i`
     - Management/introspection: `RefreshConfig()->i`, `ListGames()->a(io)`, property `ClientCount(i)`, signals `GameRegistered(io)` and `GameUnregistered(io)`.
   - Per-client fallback objects at `/com/feralinteractive/GameMode/Games/<pid>` (`com.feralinteractive.GameMode.Game`) expose `ProcessId`, `Executable`, `Requester`, `Timestamp`.
4. **Sandbox / Portal routing (`lib/client_impl.c:111-128, 224-226`):**
   - Checks `lstat("/.flatpak-info")` (`st_size > 0`) or `getenv("SNAP") != NULL`. If sandboxed, routes D-Bus calls to `org.freedesktop.portal.Desktop` / `/org/freedesktop/portal/desktop` / `org.freedesktop.portal.GameMode`.
5. **`pidfd` translation with fallback (`lib/client_impl.c:202-216, 309-316`; `common/common-pidfds.c`):**
   - Client opens `pidfd`s via `pidfd_open()` and sends them as `DBUS_TYPE_UNIX_FD` (`"hh"`). The daemon reads `/proc/self/fdinfo/<fd>` for the `Pid:` field to avoid PID spoofing across PID namespaces. On error, the client permanently flips `static int use_pidfs = 0` for that process and retries using raw integer PIDs.
   - Note: `common/common-pidfds.c` does **not** keep the `pidfd` open after resolving it to `pid_t`! Once registered, the daemon tracks only `pid_t`.
6. **Executable resolution & filtering (`daemon/gamemode-context.c:1270-1311`; `daemon/gamemode-wine.c`):**
   - Resolves `/proc/<pid>/exe` via `readlinkat`. If tail matches `/wine`, `/wine64`, `/wine-preloader`, or `/wine64-preloader`, parses `/proc/<pid>/cmdline` + `WINEPREFIX` env and maps `<drive>:\...` through `<prefix>/dosdevices/` + `realpath`.
   - Applies substring (`strstr`) whitelist/blacklist checks (`daemon/gamemode-config.c:225-234`) for both client and supervisor executables.
7. **PID tracking & reaping (`daemon/gamemode-context.c:662-685, 1217-1259`):**
   - Single background reaper thread wakes every `reaper_freq` seconds (default `5`), runs: (1) Intel RAPL iGPU energy ratio check, (2) `kill(client->pid, 0) != 0` expiration loop, (3) silent re-application of `sched_setaffinity` pinning (for newly spawned threads), and (4) `inotify` config-change check.
   - Note: There is **no** continuous process scanner or automatic game detection; games must opt in via `gamemoderun`/`LD_PRELOAD`, native `gamemode_client.h`, or a supervisor calling `*ByPID[Fd]`.

---

## 4. How It Captures / Presents Frames

**N/A.** [FACT] GameMode does **not** capture, intercept, inject into, or present frames. It contains no Vulkan/OpenGL/DirectX/DRM/Wayland/X11 swapchain or compositor code (`daemon/meson.build`, `lib/meson.build`, `util/meson.build`). All frame production and presentation remain untouched inside the game and display stack.

---

## 5. How It Measures Performance

**N/A (status & energy ratio only).** [FACT] GameMode does **not** measure FPS, frame times, 1% lows, GPU utilization, or VRAM usage.
- Its runtime telemetry is limited to:
  1. **Active state / client list:** `QueryStatus` / `QueryStatusByPID[Fd]` returning `0` (inactive), `1` (active, client not registered), `2` (active, client registered), `-1` (error), `-2` (rejected) (`lib/gamemode_client.h:47-63`, `daemon/gamemode-context.c:971-1025`). `ClientCount`, `ListGames`, and `/Games/<pid>` expose PID, executable path, requester PID, and registration Unix timestamp.
  2. **Intel RAPL power ratio (for governor switching only):** `common/common-power.c:83-165` reads `/sys/class/powercap/intel-rapl/intel-rapl:0/intel-rapl:0:*/{name,energy_uj}` for `"core"` and `"uncore"` (iGPU), computes `igpu_energy_delta_uj / cpu_energy_delta_uj` every `reaper_freq` seconds (`daemon/gamemode-context.c:526-539`), and compares against `igpu_power_threshold` (default `0.3`). It does not expose this ratio via D-Bus or log it as a benchmark.
  3. **Self-test suite:** `gamemoded -t` (`daemon/gamemode-tests.c`) checks install/activation/governor/renice/GPU/config behavior — not game performance.

---

## 6. CPU, GPU, VRAM, and RAM Cost

No live measurement was executed in this study (host OS is Windows 11, and GameMode is Linux-only).

| Resource | Status | Value / Evidence |
|---|---|---|
| **CPU (idle)** | [ESTIMATE] / secondary consensus | Near-zero (~0%): main loop blocks in `sd_bus_wait(bus, (uint64_t)-1)` (`daemon/gamemode-dbus.c:716`); reaper thread blocks in `pthread_cond_timedwait` waking every `reaper_freq=5` s (`daemon/gamemode-context.c:1232`). Consistent with secondary reporting (Phoronix / community summaries). |
| **CPU (active, per 5 s tick)** | [UNMEASURED] | Every 5 s reaper tick runs `kill(pid, 0)` per client, opens `/proc/<pid>/task` to re-apply `sched_setaffinity` on every thread when pinning is active (`daemon/gamemode-cpu.c:479-504`), optionally reads two RAPL sysfs files, and polls non-blocking `inotify` (`daemon/gamemode-context.c:1241-1255`). Transition cost on enter/leave spawns up to 6 sequential `fork`+`execvp("pkexec", ...)` helpers (default 5 s timeout each, `common/common-external.c:40`). |
| **CPU (edge-case bug)** | [FACT] | If `require_supervisor=1` and a client dies without supervisor unregistering it, `auto_expire` spins in an infinite `while (removing)` loop logging errors (see §8). |
| **RAM** | [ESTIMATE] / unmeasured directly | Small C binary with fixed-size structs (`GameModeContext`, linked list of `GameModeClient` ~`PATH_MAX` bytes each, `GameModeConfig` ~16 KB for 4×32×256-byte script/filter arrays). Typical secondary claims cite "a few megabytes" RSS, **unmeasured directly here**. |
| **GPU** | [FACT] | 0% compute/graphics overhead — no GPU commands submitted. (Optional `gpuclockctl` changes clocks/power mode only.) |
| **VRAM** | [FACT] | 0 bytes — no GPU allocations or surfaces. |

**FPS / real-world gain caveat [FACT, secondary]:** Phoronix coverage of GameMode (accessible via search results on `phoronix.com`, dates spanning early releases through 1.8.x) consistently notes that GameMode provides **0% gain** when a system already runs the `performance` governor; its primary historical uplift came from switching distros defaulting to `powersave`/`ondemand` to `performance` on demand. On **integrated GPUs**, Phoronix also documented cases where forcing the CPU `performance` governor *hurt* FPS by starving the shared CPU+iGPU power/thermal envelope — directly motivating GameMode's Intel RAPL `igpu_desiredgov=powersave` heuristic (`common/common-power.c`). Exact per-game FPS percentages were **not** verified from a primary benchmark table in this session and are intentionally omitted rather than invented.

---

## 7. Latency Cost / Scheduling Benefits

### Latency Cost [FACT / ESTIMATE]
- **Client startup latency:** `libgamemodeauto.so.0` constructor runs `dlopen("libgamemode.so.0")` and a **blocking** synchronous D-Bus round-trip (`dbus_pending_call_block`, `lib/client_impl.c:258`), during which the daemon may synchronously execute `pkexec` helpers (`cpugovctl`, `platprofctl`, `procsysctl`, `x3dmodectl`, `gpuclockctl`, `cpucorectl`) and custom `start` scripts (up to `script_timeout=10` s each) while holding `pthread_rwlock_wrlock(&self->rwlock)` (`daemon/gamemode-context.c:854-869`). `lib/gamemode_client.h:76-77` explicitly warns: *"dbus requests can and will block while the daemon handles the request."*
- **In-game per-frame latency cost:** [FACT] 0 µs directly from IPC (once registered, the game never calls GameMode during rendering). Minor OS jitter is possible every `reaper_freq=5` s if `pin_cores` walks `/proc/<pid>/task` and calls `sched_setaffinity` on every thread (`daemon/gamemode-cpu.c:479-504`).

### Scheduling & Tuning Benefits [FACT]
1. **CPU Governor (`cpugovctl`, `common/common-governors.c`):** Switches all `scaling_governor` sysfs nodes to `desiredgov` (default `performance`), reducing DVFS ramp-up latency. On Intel systems with RAPL `core`+`uncore`, switches to `igpu_desiredgov` (default `powersave`) when `iGPU_W / CPU_W > 0.3`.
2. **Platform Profile (`platprofctl`, `common/common-profile.c`):** Writes `/sys/firmware/acpi/platform_profile` (default `performance`) *before* governor so firmware TDP/fan limits don't cap clocks (`daemon/gamemode-context.c:579-582`).
3. **Nice / Renice (`daemon/gamemode-sched.c:71-149`):** Iterates every TID in `/proc/<pid>/task` and calls `setpriority(PRIO_PROCESS, tid, -renice)` (default `renice=0`, i.e., disabled; range 1–20 maps to nice -1..-20). Requires PAM limits (`data/pam_limits/10-gamemode.conf.in`: `@gamemode - nice -10` — note `renice > 10` exceeds the shipped PAM cap!).
4. **`SCHED_ISO` (`daemon/gamemode-sched.c:152-203`):** Attempts `sched_setscheduler(client, SCHED_ISO | SCHED_RESET_ON_FORK, {0})`. Upstream Linux does **not** implement `SCHED_ISO` (returns `EINVAL`); only patched kernels (e.g., MuQSS/PDS) support it. Default is `off`; `auto` requires `get_nprocs() > 3` to avoid priority inversion on dual-core systems (`daemon/README.md:30-31`).
5. **I/O Priority (`daemon/gamemode-ioprio.c`):** Sets `IOPRIO_CLASS_BE` (default `0`, highest best-effort) across all TIDs via `SYS_ioprio_set`. `IOPRIO_CLASS_RT` is not supported (requires `CAP_SYS_ADMIN`).
6. **`split_lock_mitigate` (`common/common-splitlock.c`, `util/procsysctl.c`):** Intended to write `0` to `/proc/sys/kernel/split_lock_mitigate` while active (default `disable_splitlock=1`) to prevent severe kernel slowdowns from unaligned atomic ops common in Wine/Proton games. **Bug in HEAD:** currently writes `initial_split_lock_mitigate` back instead of `0` (see §8).
7. **Core Pinning / Parking & X3D (`daemon/gamemode-cpu.c`, `util/x3dmodectl.c`):**
   - `pin_cores=yes` is **enabled by default** (`daemon/gamemode-cpu.c:270-272`). Autodetection checks `/sys/devices/cpu_core/cpus` (Intel P-cores) first, then largest L3 cache per core (AMD dual-CCD X3D), then within 10% of max `cpuinfo_max_freq` (big.LITTLE). Refuses to apply if `< 4` cores remain (`daemon/gamemode-cpu.c:333`).
   - `park_cores` (default off) offlines non-target cores via `cpucorectl` (`online=0`).
   - `amd_x3d_mode_desired` (`frequency` / `cache`) toggles `/sys/bus/platform/drivers/amd_x3d_vcache/*/amd_x3d_mode` via `x3dmodectl`.

---

## 8. Revert & Safety Model in Real Code

### How Revert Works [FACT]
GameMode holds all saved baseline state **strictly in daemon RAM** inside `struct GameModeContext` (`daemon/gamemode-context.c:77-115`):
- `initial_cpu_mode[64]`, `initial_profile[64]`, `initial_split_lock_mitigate`, `initial_x3d_mode[64]`, `stored_gpu` (`GameModeGPUInfo*`), `cpu->online` mask, and `idle_inhibitor`.
- **On enter (refcount `0 -> 1`, `daemon/gamemode-context.c:569-612`):** Snapshots profile, governor, split-lock, and x3d mode; applies profile → governor → screensaver inhibit → split-lock → x3d → GPU (reads `stored_gpu` first, then applies `target_gpu`) → core parking → `start` scripts.
- **On client unregister (`daemon/gamemode-context.c:962-966`):** When refcount hits `1 -> 0`, calls `game_mode_context_leave(self)` which reverses: profile → GPU (`stored_gpu`) → unpark CPU → uninhibit screensaver → split-lock → x3d → governor → disable iGPU opt → `end` scripts. Then calls `game_mode_remove_client_optimisations()` (`ioprio` → `IOPRIO_DEFAULT=4`, `renice` → `0`, `sched_setaffinity` → all `online` cores).
- **If a game crashes (`SIGKILL` / abort without running destructor):** The reaper thread detects `kill(pid, 0) != 0` within `reaper_freq` (default 5 s) and calls `game_mode_context_unregister(self, pid, pid)` (`daemon/gamemode-context.c:672-676`).
- **If `gamemoded` receives `SIGINT`/`SIGTERM`:** `sigint_handler` (`daemon/gamemoded.c:84-93`) calls `game_mode_context_destroy()` and `_Exit(EXIT_SUCCESS)`.
- **If `gamemode.ini` changes:** `inotify` triggers `game_mode_reload_config_internal()` which removes all optimizations, leaves GameMode, reloads config, re-enters, and re-applies (`daemon/gamemode-context.c:1185-1212`).

### Safety Guards [FACT]
- **Config privilege separation (`daemon/gamemode-config.c:309-317, 425-431`):** `[gpu]` options are ignored unless loaded from `/usr/share/gamemode` or `/etc` (`load_protected=true`); `$HOME/.config` and `$PWD` are marked unsafe.
- **GPU opt-in & caps (`daemon/gamemode-gpu.c:61-67, 104-128`):** Requires literal `apply_gpu_optimisations=accept-responsibility`; hard-caps NVIDIA offsets at `+200` MHz core and `+2000` MHz memory; rejects AMD `manual` mode.
- **Polkit default-deny (`data/polkit/actions/com.feralinteractive.GameMode.policy.in`):** All 6 helper actions set `<allow_any>no</allow_any>`, `<allow_inactive>no</allow_inactive>`, `<allow_active>no</allow_active>`. Passwordless execution is granted only to members of the `gamemode` group (`data/polkit/rules.d/gamemode.rules.in`).
- **Renice/ioprio drift guard (`daemon/gamemode-sched.c:129-137`, `daemon/gamemode-ioprio.c:163-170`):** Refuses to overwrite a thread's nice or ioprio if its current value does not match `expected` (prevents clobbering changes made by another tool).
- **Script timeout (`common/common-external.c:151-153`):** Kills timed-out external processes with `SIGKILL` after `script_timeout` (default 10 s; helpers default 5 s).
- **Core-count floor (`daemon/gamemode-cpu.c:333`):** Refuses pinning/parking that would leave `< 4` cores active.

### Real Revert / Correctness / Safety Bugs Found at HEAD (`a74b8106`) [FACT]
These were discovered directly by reading the cloned source:

1. **No persistent revert journal (crash recovery missing):** Because all saved values live only in `GameModeContext` memory, if `gamemoded` itself is `SIGKILL`ed, OOM-killed, crashes, or the session dies before `leave()` completes, global OS state (`scaling_governor`, `platform_profile`, parked offline CPUs, GPU clocks/power mode, `amd_x3d_mode`) remains stuck until reboot or manual reset.
2. **`game_mode_disable_splitlock()` never passes `0` (`daemon/gamemode-context.c:234-262`):**
   ```c
   long value_num = self->initial_split_lock_mitigate;
   ...
   if (disable && value_num == 0)
       return 0;
   if (value_num == -1)
       return 0;
   sprintf(value_str, "%ld", value_num);
   ```
   When `disable == true` and `initial_split_lock_mitigate` is `1`, it calls `procsysctl split_lock_mitigate 1` instead of `0`! It effectively no-ops disabling split-lock mitigation (and also triggers an unnecessary `pkexec` call).
3. **`config_get_ioprio_value()` breaks `ioprio=off` and `"reset"` (`daemon/gamemode-config.c:810-839`):**
   - Checks `"default"` instead of `"reset"` (documented in `example/gamemode.ini:40`).
   - Runs `value = CLAMP(0, 7, value)` **even when `value == IOPRIO_DONT_SET` (`-2`)**, silently turning `ioprio=off` into `ioprio=0` (highest best-effort priority)!
4. **`auto_expire` + `require_supervisor=1` infinite loop (`daemon/gamemode-context.c:672-676, 921-924`):** If `require_supervisor=1` and a game exits without the supervisor unregistering it, `auto_expire` calls `game_mode_context_unregister(self, pid, pid)`, which is rejected with `-2` because `requester == client`. `removing` stays `true`, causing the reaper thread to spin indefinitely.
5. **Nested `pthread_rwlock_rdlock` (`daemon/gamemode-context.c:818-829`):** `game_mode_context_register()` takes a read lock and calls `game_mode_context_has_client()`, which acquires a second read lock on the same `rwlock` (POSIX undefined/deadlock risk under writer-preferring policies).
6. **Governor deduplication bug (`common/common-governors.c:81-91`):** Checks `strncmp(fullpath, governors[i], PATH_MAX)` (wrong index `i`, always empty slot) and uses `continue` on the inner loop — so shared cpufreq policy symlinks are never actually deduplicated.
7. **Non-async-signal-safe shutdown handler (`daemon/gamemoded.c:84-93`):** `sigint_handler` invokes `game_mode_context_destroy()`, which calls `LOG_MSG`, `pthread_join`, `pkexec`/`fork`, `free`, and `pthread_rwlock_destroy` directly inside signal context.
8. **Blind `execvp("pkexec", ...)` & `renice`/`ioprio` restore mismatch:**
   - Restoring `renice` always resets to `0` (`daemon/gamemode-sched.c:94-95`) and `ioprio` always resets to `IOPRIO_DEFAULT` (`4`) (`daemon/gamemode-ioprio.c:133-134`), ignoring whatever non-default value a process originally had.
   - `gpuclockctl` relies on `DISPLAY`/`XAUTHORITY` inherited from the daemon (`util/gpuclockctl.c:150-181, 297-299`) and calls `nvidia-settings` via `PATH` — problematic on Wayland-only sessions and inside privileged helper execution.
   - `config_get_gamemode_end_scripts` copies `sizeof(self->values.startscripts)` (`daemon/gamemode-config.c:709-712`, benign today because array sizes match).
   - `common-governors.c` and `common-profile.c` read sysfs files with `ftell` (`contents[length]` VLA) without checking `length > 0` or null-terminating cleanly in `get_gov_state()` (`common/common-governors.c:127-145`).

---

## 9. Strengths & Weaknesses

### Strengths [FACT / OPINION]
- **Tiny, dependency-light C architecture [FACT]:** Zero runtime bloat, BSD-3-Clause license, clean header-only `dlopen` client ABI (`gamemode_client.h`) so games never break if `gamemoded` isn't installed.
- **Sandbox-aware [FACT]:** Automatic Flatpak/Snap portal routing (`org.freedesktop.portal.GameMode`) and `pidfd` support to resist PID-namespace spoofing.
- **Thoughtful hardware heuristics [FACT]:** Intel RAPL iGPU power-ratio guard, ACPI platform profile ordering before CPU governor, hybrid P/E-core and AMD X3D L3-cache autodetection, Wine/Proton `dosdevices` executable resolution.
- **Layered safety intent [FACT]:** Unsafe-dir `[gpu]` lockout, explicit `accept-responsibility` keyphrase, default-deny Polkit actions, NVIDIA hard caps, drift checks on renice/ioprio.

### Weaknesses [FACT / OPINION]
- **Linux-only [FACT]:** Hardwired to `/proc`, `/sys`, `systemd`/`elogind` `sd-bus`, D-Bus, Polkit, `pkexec`, and Linux syscalls (`pidfd_open`, `SYS_ioprio_set`, `sched_setaffinity`). No Windows or macOS story.
- **Polkit helper privilege boundary friction [FACT, secondary-confirmed on Arch Wiki / NixOS / GitHub issues]:**
  - Users not in the `gamemode` group hit silent failures or graphical Polkit password prompts (`pkexec` on every transition — up to 6 separate helper invocations!). In constrained/fullscreen game sessions (e.g., SteamOS Gaming Mode), prompts can fail silently or hang.
  - Because `gamemoded` is a *user* session daemon calling `pkexec` helpers rather than a single minimal root broker with a typed protocol, every enter/leave pays fork/exec + Polkit overhead and lacks atomic transactions.
  - `data/pam_limits/10-gamemode.conf.in` hardcodes `nice -10`, silently blocking `renice=11..20`.
- **SteamOS / immutable-root caveats [FACT, secondary-confirmed on `igalia.com` / SteamOS discussions]:**
  - SteamOS ships a read-only root filesystem (`/`, `/usr`). Dropping custom Polkit rules, PAM limits, or sysusers entries requires `steamos-readonly disable` and gets wiped on OS updates.
  - Valve's Steam Deck Gaming Mode already manages power profiles/governors natively via `gamescope` + system daemons, so `gamemoded` conflicts with or duplicates host policy unless carefully configured.
- **Opt-in hooking gap [FACT]:** Requires `gamemoderun` (`LD_PRELOAD`), native API integration, or an external supervisor. No automatic process watcher, and `LD_PRELOAD` does not work cleanly with static binaries, setuid launchers, or certain anti-cheat systems.
- **No crash-persistent revert journal & multiple verified bugs [FACT]:** See §8 (split-lock no-op bug, `ioprio=off` clamp bug, `auto_expire` infinite loop with `require_supervisor=1`, non-async-signal-safe `SIGTERM` handler).
- **NVIDIA GPU tuning tied to X11 [FACT]:** `gpuclockctl` uses `nvidia-settings` requiring `DISPLAY` and `XAUTHORITY` (`util/gpuclockctl.c:297-299`).

---

## 10. Concrete Ways GPB Can Improve on GameMode [OPINION]

1. **Persistent, transactional revert journal (WAL on disk):**
   - Before mutating *any* OS/process setting, fsync a JSON/TOML journal entry (`{key, original_value, target_value, owner_pid, start_time, applied_at}`) to disk. On GPB startup *and* on session teardown, replay unclosed journal entries in reverse order if the value still matches what GPB wrote (drift-safe rollback). Survives `SIGKILL`, BSOD/kernel panic, power loss, and daemon crashes — fixing GameMode's biggest reliability gap.
2. **Process matching without `LD_PRELOAD`:**
   - Use OS-native process lifecycle events (ETW / WMI / Toolhelp on Windows; `netlink` proc connector or `pidfd` + cgroup watchers on Linux) paired with verified executable path/signature/window heuristics — avoiding `LD_PRELOAD` fragility, static-binary blind spots, and anti-cheat friction. Retain an explicit opt-in CLI/IPC API as a secondary path.
3. **True cross-platform policy abstraction:**
   - Define a uniform capability interface (`PowerPlan`, `ProcessPriority`, `IoPriority`, `Affinity`, `GpuPowerMode`, `SleepInhibit`, `TimerResolution`) backed by native platform adapters:
     - **Windows:** Power Schemes / `PowerSetActiveScheme`, `SetPriorityClass`, `SetProcessAffinityMask` / `SetProcessDefaultCpuSets` (hybrid P/E cores), `PROCESS_POWER_THROTTLING_EXECUTION_SPEED`, NVAPI/ADL/IGCL (where permitted), `SetThreadExecutionState`.
     - **Linux:** `cpufreq`/`amd-pstate`/`intel_pstate`, `platform_profile`, `power-profiles-daemon` / `tuned` D-Bus (instead of fighting them!), `sched_setaffinity`, `setpriority`, `ioprio_set`, `systemd-inhibit`.
4. **Clean, single-broker privilege boundary:**
   - Instead of spawning up to 6 `pkexec` processes per game launch, use a minimal, single privileged helper/service accepting **typed, allowlisted, revertible transactions** over IPC with explicit peer-credential checks (and no `PATH`-resolved `execvp` calls). Batch enter/leave into one round-trip, never block the game's main thread or startup path, and degrade gracefully with clear diagnostics on immutable OSes (SteamOS/Bazzite) or unprivileged accounts.
5. **Save exact per-process & per-thread baselines:**
   - Record each process's actual original nice/priority class, I/O priority, and CPU affinity mask (instead of assuming `0` / `4` / all cores like GameMode does), and key identity by `(pid, process_start_time)` or `pidfd` (never bare `pid_t`).
6. **Built-in observability & honest A/B testing:**
   - Expose structured before/after diffs of applied tweaks, revert confirmation status, and optional telemetry (frame-time/CPU/power metrics via separate observer adapters) so GPB can *prove* whether each tweak actually helped — avoiding GameMode's blind defaults (like forcing `performance` on iGPU systems without RAPL).
7. **Rigorous automated tests for every config flag & revert path:**
   - Unit + integration tests verifying edge values (`ioprio=off`, `disable_splitlock=1` actually writes `0`, `require_supervisor=1` + dead child, concurrent config reload, crash-recovery replay) so silent no-ops and infinite loops cannot ship.
8. **Respect host-managed gaming stacks:**
   - Detect SteamOS/gamescope, `power-profiles-daemon`, Windows Game Mode, and third-party tuning daemons before applying conflicting changes; report conflicts transparently rather than overwriting them.

---

## 11. Summary: Facts vs. Estimates vs. Opinions

- **Facts (primary-source verified):**
  - Repository: `FeralInteractive/gamemode` @ `a74b8106a2236d1f2696aa44c93bc4c8ef13b42e` (`2026-06-15`), version `1.8.2`, BSD-3-Clause license (`LICENSE.txt`).
  - No frame capture/presentation; no FPS/frame-time/VRAM measurement (status API + Intel RAPL energy ratio only).
  - Real bugs confirmed in HEAD: `game_mode_disable_splitlock()` writes initial value instead of `0`; `config_get_ioprio_value()` clamps `IOPRIO_DONT_SET` (`-2`) to `0` and checks `"default"` instead of `"reset"`; `auto_expire` loops infinitely when `require_supervisor=1`; nested `pthread_rwlock_rdlock` in `game_mode_context_register()`; broken deduplication in `common/common-governors.c`; non-async-signal-safe `sigint_handler`; RAM-only revert state.
  - Secondary-source confirmations (`phoronix.com`, `archlinux.org`, `nixos.org`, `igalia.com`, `github.com/FeralInteractive/gamemode` issues/PRs) consulted 2026-12-29 for Polkit/group friction, SteamOS read-only root caveats, and powersave-vs-performance/iGPU benchmark context.
- **Estimates:**
  - Idle CPU (~0%) and RAM footprint ("a few MB" RSS) inferred from architecture + secondary consensus; **not** directly measured on Linux in this session.
  - Per-tick reaper cost and `pkexec` transition latency depend on host Polkit/kernel/hardware; **unmeasured** directly.
- **Opinions:**
  - §10 recommendations for GPB (on-disk transactional revert journal, non-`LD_PRELOAD` process detection, single typed privilege broker, per-process baseline capture, built-in A/B verification, host-stack conflict detection).

## 12. References
- Primary source tree (cloned 2026-12-29): https://github.com/FeralInteractive/gamemode/commit/a74b8106a2236d1f2696aa44c93bc4c8ef13b42e
  - `LICENSE.txt`, `README.md`, `meson.build`, `meson_options.txt`, `example/gamemode.ini`
  - `lib/client_loader.c`, `lib/client_impl.c`, `lib/gamemode_client.h`, `lib/meson.build`
  - `daemon/gamemoded.c`, `daemon/gamemode-dbus.c`, `daemon/gamemode-context.c`, `daemon/gamemode-config.c`, `daemon/gamemode-config.h`, `daemon/gamemode-sched.c`, `daemon/gamemode-ioprio.c`, `daemon/gamemode-cpu.c`, `daemon/gamemode-gpu.c`, `daemon/gamemode-wine.c`, `daemon/gamemode-tests.c`, `daemon/README.md`, `daemon/meson.build`
  - `common/common-pidfds.c`, `common/common-governors.c`, `common/common-power.c`, `common/common-profile.c`, `common/common-splitlock.c`, `common/common-gpu.c`, `common/common-external.c`, `common/common-helpers.h`
  - `util/cpugovctl.c`, `util/gpuclockctl.c`, `util/cpucorectl.c`, `util/procsysctl.c`, `util/platprofctl.c`, `util/x3dmodectl.c`, `util/meson.build`
  - `data/gamemoderun`, `data/gamemodelist`, `data/dbus/com.feralinteractive.GameMode.service.in`, `data/polkit/actions/com.feralinteractive.GameMode.policy.in`, `data/polkit/rules.d/gamemode.rules.in`, `data/pam_limits/10-gamemode.conf.in`, `data/systemd/sysusers.d/gamemode.conf.in`, `data/systemd/user/gamemoded.service.in`
- Secondary context (searched 2026-12-29; full article URLs behind search redirects, exact benchmark percentages omitted):
  - Phoronix (`phoronix.com`): GameMode governor (`powersave` vs `performance`) and iGPU power-budget findings.
  - Arch Wiki (`archlinux.org`), NixOS Discourse (`nixos.org`): `gamemode` group / Polkit authentication prompts for `cpugovctl`.
  - Igalia (`igalia.com`) & Steam Community (`steamcommunity.com`): SteamOS read-only root filesystem caveats.
  - GitHub Issues/PRs (`github.com/FeralInteractive/gamemode`): `split_lock_mitigate` feature discussion (Issue #425 / PR #446, Dec 2023; shipped in 1.8.1/1.8.2).

---

### Tool Study: gamescope

# Study Notes: `ValveSoftware/gamescope`

- **Repository:** `https://github.com/ValveSoftware/gamescope`
- **Inspected commit:** `7b1e43e0d713808195b561b1544a9c37ad6ad2a0`
- **Commit date:** `2026-12-22T13:26:22-07:00` (`steamcompmgr: query live geometry before synthetic ConfigureNotify`)
- **Local clone:** `C:\Users\UMANG\.gemini\antigravity\scratch\gpb-plan\study\gamescope`
- **Study date:** `2026-12-29`
- **Evidence policy:** Claims are explicitly separated into **Facts** (verified directly in source code, `LICENSE`, build files, or cited external sources), **Estimates** (bounded approximations / community measurements with stated limits), and **Opinions** (engineering judgment for GPB).

---

## 1. What It Does & Exact License

### Facts

- **Purpose:** `gamescope` ("the micro-compositor formerly known as steamcompmgr", `README.md:1`) is a Linux Wayland/XWayland micro-compositor designed to run in two primary modes:
  1. **Embedded mode (DRM/KMS):** Runs standalone directly on a DRM/KMS display session (e.g., SteamOS Gaming Mode), accepting game frames via Wayland/XWayland, flipping them directly to hardware display planes via `libliftoff`/DRM atomic KMS when possible, and falling back to an async Vulkan compute compositor (`README.md:3-7`, `src/Backends/DRMBackend.cpp:5133-5225`).
  2. **Nested mode (Wayland/SDL/OpenVR/Headless):** Runs as a sandboxed micro-compositor on top of an existing desktop compositor or VR overlay, spoofing virtual screen resolution/refresh rate and exposing upscaling, frame limiting, HDR, and isolation (`README.md:9-12`, `src/main.cpp:984-1010`).
- **License (multi-component `LICENSE`, lines 1–102):**
  - Core `gamescope`: **BSD 2-Clause License**
    > `Copyright (c) 2013-2022, Valve Corporation`
    > `Copyright (c) 2022, NVIDIA CORPORATION`
    > `All rights reserved.`
    > `Redistribution and use in source and binary forms, with or without modification, are permitted provided that the following conditions are met:` (1) retain copyright notice/conditions/disclaimer in source; (2) reproduce in documentation/materials for binary form (`LICENSE:1-25`).
  - Tetrahedral 3D LUT code from OpenColorIO: **BSD 3-Clause "New" or "Revised" License** (`Copyright Contributors to the OpenColorIO Project`, `LICENSE:29-56`).
  - ReShade effects compiler from ReShade: **BSD 3-Clause License** (`Copyright 2014 Patrick Mours. All rights reserved.`, `LICENSE:60-74`).
  - Code adapted from `wlroots`: **MIT License** (`Copyright (c) 2017, 2018 Drew DeVault`, `Copyright (c) 2014 Jari Vetoniemi`, `Copyright (c) 2023 The wlroots contributors`, `LICENSE:78-102`).
- **Required external dependencies / build system:** Meson (`>=0.60.0`) + C++20 (and C++23 override for `Lilypad` + `gamescope` target, `meson.build:1-10`, `src/meson.build:142-229`). Forces Meson fallbacks for forked/pinned `libliftoff` (`>=0.5.0, <0.6.0`) and `vkroots` (`meson.build:8-15`, `src/meson.build:160-165`). Uses `wlroots-0.20` (`src/meson.build:28-40`), `wayland-server >= 1.23` (`src/meson.build:17`), `libdrm >= 2.4.113` (`src/meson.build:14`), `libdisplay-info >= 0.4.0` (`src/meson.build:42-48`), `luajit` (`src/meson.build:153`), `glslang`/`glslangValidator` (`src/meson.build:52`), and Vulkan-Headers `>= 1.4.335` (`VK_EXT_present_timing` revision 3) for the WSI layer (`layer/meson.build:2-8`).
- **Primary source links:**
  - `LICENSE`: https://github.com/ValveSoftware/gamescope/blob/7b1e43e0d713808195b561b1544a9c37ad6ad2a0/LICENSE
  - `README.md`: https://github.com/ValveSoftware/gamescope/blob/7b1e43e0d713808195b561b1544a9c37ad6ad2a0/README.md
  - `meson.build`: https://github.com/ValveSoftware/gamescope/blob/7b1e43e0d713808195b561b1544a9c37ad6ad2a0/meson.build

---

## 2. Internal Architecture & Real Modules / Files

### Facts

The repository builds a main `gamescope` binary, a Vulkan implicit layer shared library (`libVkLayer_FROG_gamescope_wsi_<arch>.so`), and helper binaries (`gamescopectl`, `gamescopereaper`, `gamescopestream`, `gamescope-type`, `gamescope_hotkey_example`, `gamescope_color_microbench`, `gamescope_color_tests`) (`src/meson.build:220-267`, `layer/meson.build:14-27`).

| Module / File | Lines | Key Structs / Functions / Role |
|---|---:|---|
| `src/main.cpp` | 1,137 | CLI parsing (`gamescope_options`), `CAP_SYS_NICE` privilege check (`SetNice(-20)` / `SetRealtime()`), `UpdateCompatEnvVars()`, backend selection (`auto_select_backend()`), `gamescope_*` ConVar env overrides (`src/main.cpp:60-170, 607-703, 887-1020`). |
| `src/steamcompmgr.cpp` / `.hpp` / `_shared.hpp` | 12,089 (cpp) | Window manager and composition/pacing loop. Tracks `steamcompmgr_win_t` (`XWAYLAND` or `XDG`), `commit_queue`, `paint_all()`, `hold_done_commit()`, `handle_done_commit()`, `steamcompmgr_should_vblank_window()`, `update_runtime_info()`, `statsThreadMain()` / `stats_printf()` (`src/steamcompmgr_shared.hpp:132-270`, `src/steamcompmgr.cpp:1671-1740, 3397-4245, 7620-7745, 8840-8945`). |
| `src/wlserver.cpp` / `.hpp` | 3,836 non-blank (cpp) | Wayland server & XWayland orchestrator built on `wlroots-0.20` and `Lilypad`. Structs: `wlserver_t`, `gamescope_xwayland_server_t`, `ResListEntry_t`, `NonToplevelCommit_t`. Manages multiple XWayland servers (`--xwayland-count`), content overrides (`handle_override_window_content`), `xdg_shell`, `layer_shell_v1`, pointer constraints, relative pointer, and input routing (`src/wlserver.hpp:43-250`). |
| `src/rendervulkan.cpp` / `.hpp` | 5,023 (cpp) | Vulkan device/queue setup, texture pooling (`CVulkanTexture`), descriptor sets, compute shader pipelines, color management LUTs, ReShade hook, `CompositeTiming_t`, and `vulkan_composite()` (`src/rendervulkan.hpp:36-260`, `src/rendervulkan.cpp:340-430, 535-710, 960-1050, 4297-4660`). |
| `src/commit.cpp` / `.h` | 90 (h) | `commit_t` (refcounted `IWaitable` holding `wlr_buffer`, `CVulkanTexture`, optional `upscaledTexture`, `CAcquireTimelinePoint`, `PresentTiming`, `m_nCommitFence`, and latch/present timestamps). |
| `src/Timeline.cpp` / `.h` | 213 (cpp) | DRM syncobj timeline wrapper: `CTimeline` (`drmSyncobjFDToHandle`, `ImportDmabufFences` via `DMA_BUF_IOCTL_EXPORT_SYNC_FILE`) and `CTimelinePoint<Acquire|Release>` (`drmSyncobjTimelineSignal`, `drmSyncobjTimelineWait`, `DRM_IOCTL_SYNCOBJ_EVENTFD`). |
| `src/vblankmanager.cpp` / `.hpp` | 433 non-blank / 143 | `CVBlankTimer`: timerfd + nudge-thread wakeup scheduler tracking `m_ulLastDrawTime`, `m_ulRollingMaxDrawTime`, `kDefaultMinVBlankTime` (350 µs in code; comment says 1.3 ms), `kDefaultVBlankRedZone` (1.65 ms in code; comment says 0.3 ms), `kDefaultVBlankDrawTimeMinCompositing` (2.4 ms), `kDefaultVBlankRateOfDecayPercentage` (98%), and `VRRWakeupOffset()` (`src/vblankmanager.hpp:23-140`). *(Note the stale inline comments vs actual constants.)* |
| `src/backend.h` / `src/backends.h` | 528 (h) | Abstract interfaces `IBackend`, `IBackendConnector`, `IBackendFb`, `IBackendPlane`, `INestedHints`, `BackendConnectorHDRInfo`, `BackendPresentFeedback`. |
| `src/Backends/DRMBackend.cpp` | 5,801 | Standalone DRM/KMS backend: atomic modesetting, `libliftoff` plane assignment (`drm_prepare_liftoff`, `liftoff_output_apply`), `DRM_MODE_PAGE_FLIP_ASYNC`, `VRR_ENABLED`, `HDR_OUTPUT_METADATA`, `COLOR_PIPELINE` / `CDRMColorOp`, `IN_FENCE_FD` / `OUT_FENCE_PTR`, kernel version gate for explicit sync (`src/Backends/DRMBackend.cpp:1958-2000, 3715-3988, 4384-4520, 5133-5260, 5553-5585`). |
| `src/Backends/WaylandBackend.cpp` | 3,506 | Nested Wayland client backend (`linux-dmabuf-v1`, `presentation-time`, `frog-color-management-v1`, `color-management-v1`). |
| `src/Backends/SDLBackend.cpp` | 1,029 | Nested SDL2 Vulkan-swapchain backend (`UsesVulkanSwapchain() == true`, `SupportsTearing() == false`). |
| `src/Backends/HeadlessBackend.cpp` | 279 | Offscreen virtual display (`CHeadlessBackend`), no HDR/VRR/tearing/modifiers (`src/Backends/HeadlessBackend.cpp:29-55, 187-218`). |
| `src/Backends/OpenVRBackend.cpp` | 2,164 non-blank | Outputs gamescope as a SteamVR overlay. |
| `layer/VkLayer_FROG_gamescope_wsi.cpp` | 2,375 | Implicit Vulkan WSI layer (`VK_LAYER_FROG_gamescope_wsi_<family>`), built with `vkroots`. Activated via `ENABLE_GAMESCOPE_WSI=1` and disabled via `DISABLE_GAMESCOPE_WSI=1` (`layer/VkLayer_FROG_gamescope_wsi.json.in:12-17`). |
| `src/mangoapp.cpp` / `src/mangoapp_control.h` | 284 / 81 | System V IPC (`ftok("mangoapp", 65)`, `msgget`/`msgsnd`/`msgrcv`) streaming `mangoapp_msg_v1` telemetry and relaying `mangoapp_ctrl_msgid1_v1` control messages. |
| `src/reshade_effect_manager.cpp` / `.hpp` | 1,714 non-blank (cpp) | Embeds ReShade's FX→SPIR-V compiler (`src/reshade/source/*.cpp`) for post-process shaders on graphics+compute queues. |
| `src/WaylandServer/` | 7 headers | Protocol implementations: `LinuxDrmSyncobj.h`, `GamescopeLimiter.h`, `SwapchainTiming.h`, `GamescopeActionBinding.h`, `Reshade.h`. |
| `src/shaders/` | 14 `.comp` | Compiled via `glslang` into C headers (`src/meson.build:67-86`): `cs_composite_blit`, `cs_composite_blur`, `cs_composite_blur_cond`, `cs_composite_rcas`, `cs_composite_rcas_1px`, `cs_easu` / `_fp16` (FSR1), `cs_nis` / `_fp16` / `_hdr_linear` / `_hdr_linear_fp16` (NIS v1.0.3), `cs_sgsr` (SGSR1), `cs_gaussian_blur_horizontal`, `cs_rgb_to_nv12`. |
| `protocol/` | 14 XMLs | Upstream + Frog + Valve private Wayland protocols (`gamescope-swapchain.xml`, `gamescope-limiter.xml`, `gamescope-control.xml`, `gamescope-xwayland.xml`, `gamescope-pipewire.xml`, `gamescope-reshade.xml`, `gamescope-input-method.xml`, `gamescope-private.xml`, `gamescope-action-binding.xml`, `frog-color-management-v1.xml`, `color-management-v1.xml`, `wlr-layer-shell-unstable-v1.xml`, `xdg-toplevel-icon-v1.xml`). |
| `src/Script/Script.cpp` | — | LuaJIT + sol2 scripting engine for runtime ConVar overrides (`gamescope_*` env vars / default scripts). |

**Layer composition stack (`src/rendervulkan.hpp:37-47`):** Up to `k_nMaxLayers = 8` layers: Fade Plane, Base Plane (game/app), Override Underlays (nested dropdown ancestors), Override Plane (dropdowns/popups), External Overlay (`mangoapp`), Primary Overlay (Steam Overlay), Cursor.

---

## 3. How It Hooks Into Games

### Facts

`gamescope` does **not** inject into game memory or patch game rendering code. It intercepts presentation strictly at the OS display/WSI boundary:

1. **Private Wayland + XWayland session (`src/wlserver.hpp`, `src/main.cpp:1097`):**
   - Spawns its own `wl_display` and exports `GAMESCOPE_WAYLAND_DISPLAY` (plus `DISPLAY` for one or more embedded XWayland servers).
   - Child games connect either natively via Wayland (`--expose-wayland` / `xdg-shell`) or through XWayland, receiving a spoofed resolution/refresh rate and isolated input seat.
   - `UpdateCompatEnvVars()` forces `vk_xwayland_wait_ready=false` (so Mesa doesn't stall waiting on buffers; gamescope owns sync), `XWAYLAND_FORCE_ENABLE_EXTRA_MODES=1`, `SDL_VIDEO_MINIMIZE_ON_FOCUS_LOSS=0`, and creates `GAMESCOPE_LIMITER_FILE` as a legacy fallback (`src/main.cpp:657-701`).
   - Also sets Steam-specific capability env vars under `--steam` (`STEAM_GAMESCOPE_NIS_SUPPORTED`, `STEAM_GAMESCOPE_TEARING_SUPPORTED`, `STEAM_GAMESCOPE_VRR_SUPPORTED`, `STEAM_GAMESCOPE_HDR_SUPPORTED`, `STEAM_GAMESCOPE_DYNAMIC_FPSLIMITER`, `STEAM_USE_MANGOAPP`, `src/main.cpp:610-655`).
2. **Vulkan Implicit WSI Layer — XWayland Bypass (`layer/VkLayer_FROG_gamescope_wsi.cpp`, `layer/VkLayer_FROG_gamescope_wsi.json.in`):**
   - Registered in `share/vulkan/implicit_layer.d/` as `VK_LAYER_FROG_gamescope_wsi_<family>` (`type: "GLOBAL"`, gated by `ENABLE_GAMESCOPE_WSI=1` / `DISABLE_GAMESCOPE_WSI=1`).
   - In `CreateSwapchainKHR` (`layer/VkLayer_FROG_gamescope_wsi.cpp:1550-1755`), it intercepts Vulkan swapchain creation:
     - Checks `gamescopeSurface->canBypassXWayland(hdrColorspace)`. If eligible, creates a Wayland-backed swapchain and overrides the X11 window's buffer submission path via `gamescope_swapchain_override_window_content` (`layer/VkLayer_FROG_gamescope_wsi.cpp:2092`, `protocol/gamescope-swapchain.xml:65-77`) — input still flows via XWayland's `WL_SURFACE_ID`.
     - **Always forces `VK_PRESENT_MODE_MAILBOX_KHR` to the underlying driver** (`layer/VkLayer_FROG_gamescope_wsi.cpp:1613-1627`), stripping `VK_SWAPCHAIN_CREATE_PRESENT_TIMING_BIT_EXT` from the driver request and implementing FIFO pacing itself via `gamescope_swapchain_set_present_mode` (`layer/VkLayer_FROG_gamescope_wsi.cpp:2094-2097`).
     - Forces the driver-facing colorspace to `VK_COLOR_SPACE_SRGB_NONLINEAR_KHR` while reporting the real HDR colorspace (`HDR10_ST2084` / `EXTENDED_SRGB_LINEAR`) to gamescope via `gamescope_swapchain_swapchain_feedback` (`layer/VkLayer_FROG_gamescope_wsi.cpp:1624, 1745-1753`).
     - Listens to the `gamescope_limiter` Wayland protocol (`src/WaylandServer/GamescopeLimiter.h`, `protocol/gamescope-limiter.xml`) — superseding `GAMESCOPE_LIMITER_FILE` for containerized apps — to force FIFO or trigger swapchain recreation (`VK_ERROR_OUT_OF_DATE_KHR`) for frame-limiter-aware clients like DXVK / VKD3D-Proton (`layer/VkLayer_FROG_gamescope_wsi.cpp:2127-2135`).
     - Bridges `VK_EXT_present_timing` (rev 3) and `VK_GOOGLE_display_timing` (`VkPresentTimesInfoGOOGLE`) to `gamescope_swapchain_set_present_timing` / `set_present_time` (`layer/VkLayer_FROG_gamescope_wsi.cpp:2002-2033`).
3. **Display backends (`src/main.cpp:984-1010`):**
   - `CDRMBackend` (Linux standalone KMS/atomic session, requires `libdrm`), `CWaylandBackend` (nested Wayland), `CSDLBackend` (nested SDL2 Vulkan swapchain), `COpenVRBackend` (VR overlay), `CHeadlessBackend` (no window/DRM).
   - Feature parity differs sharply across backends (verified directly in source):
     - `SupportsTearing()`: `DRMBackend` returns `g_bSupportsAsyncFlips` (`DRM_CAP_ATOMIC_ASYNC_PAGE_FLIP` and not `GAMESCOPE_DISABLE_ASYNC_FLIPS`, `DRMBackend.cpp:1761-1770, 5553-5555`); `WaylandBackend.cpp:2367` returns **`false`**; `SDLBackend.cpp:517` returns **`false`**; `HeadlessBackend.cpp:214` returns `false`.
     - `SupportsExplicitSync()`: `DRMBackend.cpp:5566-5585` enforces **Linux kernel >= 6.8** ("for eventfd fixes"), returns `false` on non-Linux, and requires `g_bSupportsSyncObjs && !cv_drm_debug_disable_explicit_sync`.
     - `SupportsPlaneHardwareCursor()`: `DRMBackend` returns `true`; `WaylandBackend` and `SDLBackend` return `false`.
     - `CWaylandConnector::IsHDRActive()`: hardcoded `return false; // XXX: blah` (`WaylandBackend.cpp:1215-1219`).

---

## 4. How It Captures & Presents Frames

### Facts

1. **Buffer ingestion & explicit sync:**
   - Frames enter as `wlr_buffer` / DMA-BUF attributes (`wlr_dmabuf_attributes`), wrapped in `CVulkanTexture` (`src/rendervulkan.hpp:133-195`).
   - Explicit sync uses `wp_linux_drm_syncobj_manager_v1` (`src/WaylandServer/LinuxDrmSyncobj.h`). Acquire/release points are `CAcquireTimelinePoint` / `CReleaseTimelinePoint` backed by DRM syncobj handles (`src/Timeline.cpp`).
   - During composition, `vulkan_composite()` attaches each layer's `acquirePoint` as a Vulkan timeline semaphore wait (`cmdBuffer->AddDependency(...)`, `src/rendervulkan.cpp:4525-4532`) so the GPU waits without stalling the CPU thread.
   - On DRM scanout, `drm_prepare_liftoff()` sets `IN_FENCE_FD` to `g_nAlwaysSignalledSyncFile` (or `-1` if `drm_debug_disable_in_fence_fd` is set or driver returns `-EPERM`, triggering an automatic runtime fallback, `DRMBackend.cpp:3769-3773, 3968-3989`).
2. **Direct scanout vs partial vs full composition (`src/Backends/DRMBackend.cpp:5133-5260`):**
   - When `CDRMBackend::Present()` runs, it tries **direct scanout / hardware planes (`drm_prepare` → `drm_prepare_liftoff` → `liftoff_output_apply`)** unless forced to composite by any of: `cv_composite_force`, first frame, FSR/NIS/SGSR active, blur active, `NEAREST`/`PIXEL` scaling with non-1.0 scale, cursor without hardware plane, color slider in use, fade out, ReShade effect active, `g_bOutputHDREnabled` with `g_bHDRItmEnable` or missing color-mgmt hardware support, heatmap debug, or `g_uOutputRotation != 0`.
   - With `>= 3` layers and `!kDisablePartialComposition`, it attempts partial composition (compositing overlays while scanning out the base game plane directly). It falls back to full composition if overlay colorspaces mismatch (comment notes uploading 3D/shaper LUTs through registers on change is "SUPER SLOW", `DRMBackend.cpp:5246-5256`).
3. **Async Vulkan compute composition (`src/rendervulkan.cpp:344-420, 545-705, 4465-4660`):**
   - Prefers a **compute-only queue family** (`VK_QUEUE_COMPUTE_BIT` without `VK_QUEUE_GRAPHICS_BIT`) so compositor work can overlap with the game's graphics queue.
   - Exceptions in source: disabled when `ENABLE_VKBASALT=1`, when `GAMESCOPE_FORCE_GENERAL_QUEUE` is set, or unconditionally on **Intel GPUs (`vendorID == 0x8086`)** citing `https://gitlab.freedesktop.org/drm/xe/kernel/-/issues/4452` (`src/rendervulkan.cpp:346-419`).
   - Requests `VK_QUEUE_GLOBAL_PRIORITY_REALTIME_EXT` when `CAP_SYS_NICE` is present, falling back to regular priority on `VK_ERROR_NOT_PERMITTED_KHR` (`src/rendervulkan.cpp:545-705`).
   - Note on **ReShade effects** (`README.md:94-101`, `src/rendervulkan.cpp:4476-4496`, `src/reshade_effect_manager.cpp:1683-1826`): runs on general graphics+compute queues and calls `g_device.wait(seq)` synchronously before composition — explicitly documented in `README.md` as increasing latency.
4. **Scaling & sharpening shaders (`src/rendervulkan.cpp:967-995, 4539-4625`, `src/shaders/`):**
   - **Linear / Nearest / Pixel / Integer / Fit / Fill / Stretch** (`-S`, `-F`).
   - **FSR 1.0 (`-F fsr`):** Two-pass compute: `cs_easu` (or `cs_easu_fp16`) into `g_output.tmpOutput` (`DRM_FORMAT_ABGR2101010` for HDR, `DRM_FORMAT_ARGB8888` for SDR), followed by `cs_composite_rcas` (or `cs_composite_rcas_1px` on Qualcomm Adreno `0x5143`, `src/rendervulkan.cpp:971-979`).
   - **SGSR 1 (`-F sgsr`):** Single-pixel-per-thread compute pass `cs_sgsr` (`src/shaders/cs_sgsr.comp:30-33`: "One pixel per thread, four as EASU does keeps too many gathers live here") followed by `cs_composite_rcas`.
   - **NIS v1.0.3 (`-F nis`):** `cs_nis` / `cs_nis_fp16` (or `cs_nis_hdr_linear` / `_fp16` for scRGB linear HDR), using precomputed scaler & USM coefficient textures, followed by `SHADER_TYPE_BLIT` pass to composite all layers.
   - Sharpness scale: `0` (max) to `20` (min), default `2` (`src/main.cpp:183, 315`).
5. **HDR & Color Management:**
   - Supports HDR10 PQ (`VK_COLOR_SPACE_HDR10_ST2084_EXT`) and scRGB (`VK_COLOR_SPACE_EXTENDED_SRGB_LINEAR_EXT`) via `gamescope_swapchain`, `frog-color-management-v1`, and `color-management-v1`.
   - Uses OpenColorIO-derived tetrahedral 3D LUTs + shaper LUTs in compute (`bindColorMgmtLuts`) or DRM `COLOR_PIPELINE` / `GAMMA_LUT` / `DEGAMMA_LUT` / `CTM` / `HDR_OUTPUT_METADATA` (`DRMBackend.cpp:4434-4516`).
   - Supports SDR→HDR inverse tone mapping (`--hdr-itm-enabled`), mura compensation map (`--mura-map`), and HDR luminance heatmap debug mode (`--hdr-debug-heatmap`).
6. **VRR, Tearing & Frame Limiter:**
   - **VRR (`--adaptive-sync`):** Sets DRM `VRR_ENABLED` property on CRTC (`DRMBackend.cpp:4508`). Uses `k_ulVRRScheduleFudge = 200'000` ns (0.2 ms) in `steamcompmgr.cpp:7650`. Contains a noted hack skipping external overlay (`mangoapp`) base-plane repaints while VRR is active to avoid VRR flicker (`steamcompmgr.cpp:8926-8934`).
   - **Tearing (`--immediate-flips`):** Sets `DRM_MODE_PAGE_FLIP_ASYNC` on atomic commit when `async || g_bForceAsyncFlips` (`DRMBackend.cpp:4408-4409`). Only supported on `DRMBackend`.
   - **Frame limiter (`--framerate-limit`):** `update_runtime_info()` broadcasts `1` over `gamescope_limiter` protocol (and `GAMESCOPE_LIMITER_FILE`), forcing clients into FIFO pacing (`steamcompmgr.cpp:7626-7640`, `protocol/gamescope-limiter.xml:37-46`). On fixed refresh, `steamcompmgr_should_vblank_window()` divides display refresh (`nVblankDivisor = nRefreshHz / nTargetFPS`, rounding down, e.g., `60 / 59 -> 60 fps`, `60 / 25 -> 30 fps`, `src/main.cpp:221`). Under VRR, it gates frame callbacks against `last_commit_first_latch_time + g_SteamCompMgrLimitedAppRefreshCycle` (`steamcompmgr.cpp:7715-7733`).
7. **Capture / Streaming:** PipeWire export (`src/pipewire.cpp`, `gamescopestream`) and screenshots (`CScreenshotManager`, PNG/AVIF to `/tmp/gamescope_*.png|avif`). For NVIDIA compatibility, `vulkan_get_rgb10_capture_format()` probes linear `storage/sampled` support on `VK_FORMAT_A2R10G10B10_UNORM_PACK32` and falls back to `DRM_FORMAT_XBGR2101010` to avoid R/B channel swap (`src/rendervulkan.cpp:3928-3945`).

---

## 5. How It Measures Performance

### Facts

1. **Stats pipe (`-T, --stats-path`):** Dedicated thread `statsThreadMain` (`gamescope-stats`) opens a FIFO/path and writes newline-delimited events every **300 frames** from `paint_all()`: `fps=%f\n` and `focus=steam\n` or `focus=%i\n` (`src/steamcompmgr.cpp:1671-1740, 3440-3456`). Events drop if queue size exceeds 50. It does **not** log per-frame frametime percentiles, GPU/CPU load, or latency to `--stats-path`.
2. **Mangoapp IPC (`src/mangoapp.cpp:31-51, 195-282`):** Streams `mangoapp_msg_v1` over a System V message queue (`ftok("mangoapp", 65)`), carrying:
   - `app_frametime_ns` (delta between app frame nudges),
   - `visible_frametime_ns` (delta between output vblank commits),
   - `latency_ns` (passed as `~0ull` in inspected `mangoapp_nudge_app_frame` / `mangoapp_output_update` call sites, `src/mangoapp.cpp:256, 277`),
   - `outputWidth`, `outputHeight`, `displayRefresh`, `scanoutRefreshmHz` (tracks actual VRR scanout), `upscaler`, `wantedUpscaler`, `fsrSharpness`, `bAppWantsHDR`, `bSteamFocused`, `engineName[40]`.
3. **GPU timestamp profiling (`src/rendervulkan.cpp:146-147, 4297-4460`):** `CompositeTiming_t` uses a Vulkan `VkQueryPool` with `CmdWriteTimestamp(..., VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT, ...)` (begin/mid/end slots) when `log_composite_timing` is set to `debug`. Logs average microseconds per pass every 2 seconds.
4. **Present timing & latency feedback (`protocol/gamescope-swapchain.xml`, `src/commit.h:76-82`):** Tracks `CLOCK_MONOTONIC` timestamps per commit (`earliest_latch_time`, `latch_time`, `predicted_present_time`, `earliest_present_time`, `present_time`), returning `queue_end`, `dequeued`, and `pixel_out` via `gamescope_swapchain::present_timing` (exposed to Vulkan apps as `VK_EXT_present_timing`).
5. **GPUVis / ftrace tracing (`src/gpuvis_trace_utils.h`):** Instruments `paint_all`, `wait fence`, `commit done`, `vblank timerfd wakeup`, `got vblank`, `flip commit`, `xwayland_surface_commit`, and `page_flip_handler` (`src/main.cpp:908`, `src/commit.cpp:52`, `src/steamcompmgr.cpp:3419, 4244`, `src/Backends/DRMBackend.cpp:945, 5697`).
6. **Color microbenchmark:** Repo includes `gamescope_color_microbench` (`src/color_bench.cpp`, `src/meson.build:253`) using Google Benchmark. Not executed here (Linux target).

---

## 6. CPU, GPU, VRAM, and RAM Cost

### Facts

- No controlled, reproducible benchmark dataset comparing `gamescope` native/FSR/NIS/SGSR CPU%, GPU ms, VRAM MB, and RSS MB against bare X11/Wayland was found in the repository or from Phoronix (Phoronix has not published a dedicated standalone `gamescope` FPS-overhead benchmark suite; search accessed `2026-12-29`: https://www.phoronix.com/).
- Architectural facts verified in source that drive resource cost:
  - Allocates extra output buffers (`outputImages`, `outputImagesPartialOverlay`, `outputImages8bpc`), intermediate upscale buffer (`tmpOutput` in `ABGR2101010` or `ARGB8888`), NIS coefficient textures, optional `overrideBlitImages`, and LUT textures (`src/rendervulkan.cpp:4506-4550`, `src/steamcompmgr_shared.hpp:189`).
  - Runs at least one extra XWayland process (`--xwayland-count`, default `1`) alongside the `gamescope` main/wlserver/steamcompmgr/vblank-nudge/stats threads.
  - On direct scanout (embedded DRM, matching scale, no filters/color-mgmt fallback), GPU composition cost is **0 compute dispatches** (`src/Backends/DRMBackend.cpp:5201-5222`).

### Estimates (UNVERIFIED community ranges — NOT controlled lab measurements)

| Metric | Reported Estimate | Status / Reliability |
|---|---|---|
| Native passthrough FPS cost (embedded DRM direct scanout) | ~0% to -2% / -3% | **Unmeasured** by controlled lab suite; broad community consensus via search (`2026-12-29`). |
| GPU compute time per FSR1/NIS/SGSR pass | **Unmeasured** (no primary ms table found) | Must be measured directly with `log_composite_timing=debug` on target hardware (Steam Deck / dGPU / iGPU). |
| System RAM footprint | ~50 MB – 150 MB (typical reported range) | **Unmeasured** (community estimate, excludes XWayland/game RSS). |
| VRAM footprint | ~100 MB – 300 MB (typical reported range) | **Unmeasured** (varies with resolution, HDR 10-bit/FP16 intermediates, and `tmpOutput` / swapchain image counts). |
| CPU overhead | Low in embedded DRM; higher if nested or spawning `mangoapp` + ReShade | **Unmeasured** (no controlled % table found). |

> **GPB Note:** Treat all numbers in the table above as rough hypotheses until GPB benchmarks `gamescope` directly on Linux with `log_composite_timing=debug`, `/usr/bin/time -v`, `nvidia-smi` / `amdgpu_top`, and `gpuvis`.

---

## 7. Latency Cost

### Facts (Architectural)

- **Embedded DRM direct scanout:** Single compositor layer; game DMA-BUF flips directly to DRM/KMS plane with zero GPU copy (`README.md:5-6`, `src/Backends/DRMBackend.cpp:5204-5222`).
- **Async compute composition:** Uses a compute-only queue with `VK_QUEUE_GLOBAL_PRIORITY_REALTIME_EXT` (when `CAP_SYS_NICE` is set) so scaling/overlay composition overlaps the game's graphics work (`src/rendervulkan.cpp:367-420, 545-558`). Falls back to general queue on Intel (`0x8086`) or without `CAP_SYS_NICE`, increasing contention.
- **Nested mode:** Adds a second compositor stage (Game → gamescope → Host Wayland/SDL compositor → Display). `WaylandBackend` and `SDLBackend` both return `SupportsTearing() == false` (`src/Backends/WaylandBackend.cpp:2367`, `src/Backends/SDLBackend.cpp:517`), preventing immediate tearing flips in nested mode.
- **Built-in frame limiter (`--framerate-limit`):** Explicitly switches clients into **FIFO** pacing via `gamescope_limiter` / `GAMESCOPE_LIMITER_FILE` (`protocol/gamescope-limiter.xml:42-46`, `src/steamcompmgr.cpp:7626-7637`). Frame pacing queues frames tightly for flat frametimes at the cost of extra buffered frames of button-to-photon latency.
- **ReShade post-processing:** Runs on the general graphics+compute queue and calls synchronous `g_device.wait(seq)` (`src/rendervulkan.cpp:4493-4494`), stalling composition and adding latency as explicitly warned in `README.md:94-97`.
- **VBlank wakeup margin:** `CVBlankTimer` wakes before vblank using a rolling max draw time with `kDefaultMinVBlankTime = 350 µs`, `kDefaultVBlankRedZone = 1.65 ms`, and `kDefaultVBlankDrawTimeMinCompositing = 2.4 ms` (`src/vblankmanager.hpp:25-30`), trading a small late-latch buffer against missed vblanks.

### Estimates (Community-reported button-to-photon measurements — treat with caution)

No peer-reviewed or Phoronix/Digital Foundry primary URL with exact raw OSLTT CSV data was directly retrieved during this run. Community 240 fps slow-motion video testing (widely cited on Reddit/GitHub issues, accessed `2026-12-29`) reports the following approximate Steam Deck scaling behavior:

- **Embedded mode base compositor overhead (direct scanout, uncapped):** ~0 to <1 ms over bare metal (structural estimate).
- **Nested mode vs embedded mode:** ~5 to 16+ ms extra (roughly ~1 extra frame depending on host compositor direct-scanout/explicit-sync behavior).
- **SteamOS / gamescope frame limiter (reported community 240 fps camera averages, Steam Deck LCD/OLED):**
  - Uncapped (native refresh): ~31.8 ms – 34.3 ms
  - 60 fps cap (at 60 Hz): ~75.8 ms (~+44 ms vs uncapped)
  - 50 fps cap (at 50 Hz): ~94.2 ms
  - 40 fps cap (at 40 Hz): ~121.1 ms
  - 30 fps cap (at 60 Hz / 30 Hz): ~145.9 ms – 186 ms
- *Reliability limit:* High-speed camera tests have ±4.17 ms granularity per 240 fps frame and depend heavily on the specific game, engine frame queue (`DXVK_MAX_FRAME_LATENCY`), and display refresh config. **Could not find verified primary OSLTT dataset URL** in this search pass.

---

## 8. Strengths & Weaknesses

### Facts & Source-Backed Weaknesses

- **Strengths:**
  - True zero-copy direct scanout + multi-plane hardware composition (`libliftoff` + DRM atomic KMS) in embedded mode.
  - Async realtime-priority Vulkan compute queue (`VK_QUEUE_GLOBAL_PRIORITY_REALTIME_EXT` with `CAP_SYS_NICE`) isolates compositing from game graphics work.
  - Built-in low-overhead spatial upscalers (FSR1, NIS v1.0.3, SGSR1) + HDR10/scRGB + tetrahedral 3D LUT color management + VRR + tearing (DRM).
  - Process isolation without injecting code into game memory (XWayland bypass layer works strictly at Vulkan WSI surface/swapchain level).
  - Rich Wayland protocol surface (`gamescope-swapchain`, `gamescope-limiter`, `VK_EXT_present_timing` rev 3) and LuaJIT ConVar scripting.
  - Permissive BSD-2/BSD-3/MIT licensing.
- **Weaknesses:**
  - **Linux-only:** Deeply tied to Wayland, XWayland, DRM/KMS, `libdrm` syncobjs, `libinput`, `CAP_SYS_NICE`, and System V IPC (`mangoapp`). `SupportsExplicitSync()` explicitly returns `false` outside Linux and requires **kernel >= 6.8** (`DRMBackend.cpp:5566-5585`).
  - **Nested mode compromises:** No tearing (`SupportsTearing() == false` in `WaylandBackend` and `SDLBackend`), no hardware cursor plane, `CWaylandConnector::IsHDRActive()` stubbed to `false`, and extra host-compositor latency/copy risk.
  - **Frame limiter latency trade-off:** Forces FIFO queue pacing via `gamescope_limiter`, trading smoothness for multi-frame button-to-photon lag.
  - **Multi-GPU / vendor quirks:**
    - Intel (`0x8086`) disables compute-only queue due to kernel regression (`drm/xe/kernel#4452`, `rendervulkan.cpp:406-417`).
    - NVIDIA lacks linear `XRGB2101010` storage image support (`rendervulkan.cpp:3928-3945`).
    - Community/issue reports document NVIDIA multi-GPU/hybrid DMA-BUF handoff errors, `vkImportSemaphoreFdKHR` crashes with upscalers, and `nvidia-drm` flip-event timeouts on overlay/focus transitions (GitHub issues, accessed `2026-12-29`).
  - **ReShade stall:** Synchronous `g_device.wait(seq)` on general gfx+compute queue kills async overlap.
  - **Minimal built-in telemetry:** `--stats-path` only emits `fps=` and `focus=` every 300 frames; `mangoapp` relies on legacy SysV message queues (`ftok("mangoapp", 65)`), which complicate container/flatpak/multi-instance isolation.
  - **High maintenance complexity:** ~12k-line monolithic `steamcompmgr.cpp`, ~5.8k-line `DRMBackend.cpp`, ~5k-line `rendervulkan.cpp`, and mandatory pinned fallback forks (`libliftoff`, `vkroots`).
  - **Anti-cheat note:** While gamescope itself does not modify game memory, enabling global Vulkan implicit layers or running under custom compositors/wrappers should still be documented transparently; never hook or bypass anti-cheat checks.

### Opinions

- `gamescope` is currently the gold-standard **display-layer** performance tool on Linux/SteamOS handhelds, especially for embedded DRM sessions where direct scanout and HDR/VRR work cleanly.
- For desktop Linux users already running a modern Wayland compositor with tearing/VRR/explicit sync (KWin, Hyprland, Sway), nested `gamescope` is often redundant unless the user specifically needs virtual resolution spoofing, FSR/NIS/SGSR scaling for older games, or sandbox isolation.

---

## 9. Concrete Ways GPB Can Improve on `gamescope`

All recommendations respect BSD/MIT license terms (preserve copyright notices if reusing shaders/helpers) and anti-cheat safety (zero game-memory injection, zero anti-cheat tampering).

### Opinions / Actionable Design Ideas for GPB

1. **Dual-mode frame limiter with low-latency default (solve gamescope's biggest complaint):**
   - Do **not** blindly force compositor-side FIFO pacing like `gamescope_limiter` does.
   - Default to **engine-side / driver-side / jitter-free sleep-before-submit pacing** (e.g., `DXVK_FRAME_RATE` + `DXVK_MAX_FRAME_LATENCY=1` on Linux/Proton, or per-platform explicit frame pacing) when low latency matters, and offer strict compositor FIFO pacing only as an opt-in "ultra-smooth / battery-saver" mode with an explicit latency-tradeoff tooltip.
2. **Real cross-platform abstraction instead of Linux-only DRM lock-in:**
   - Keep `gamescope` strictly as a **Linux/SteamOS backend adapter** (launch wrapper invoking system `gamescope` when installed — do not bundle/fork its 12k-line `steamcompmgr`!).
   - On Windows and macOS, use native OS paths (Windows: DXGI/PresentMon/Power/Game Mode/affinity; macOS: Game Mode, display mode switching, thermal/memory pressure monitoring) rather than attempting to port a Wayland micro-compositor.
3. **Structured, low-overhead telemetry (replace SysV IPC + 300-frame `stats-path`):**
   - Replace `ftok("mangoapp", 65)` SysV queues and 300-frame `fps=` text dumps with structured ring-buffer/JSONL/socket telemetry capturing **per-frame frametimes, 1% / 0.1% lows, composition mode (direct scanout vs partial vs full), active upscaler pass time (ms), and `VK_EXT_present_timing` latency** — with zero polling overhead when the HUD is hidden.
4. **Preflight compatibility & GPU-quirk guardrails:**
   - Automatically detect before launching `gamescope`:
     - Embedded DRM vs nested session (warn when nested disables tearing/HDR/hardware cursor).
     - Hybrid/multi-GPU setups (auto-suggest `--prefer-vk-device` or `--backend sdl` on NVIDIA+iGPU where DMA-BUF Wayland handoff is known to fail).
     - Kernel version (`< 6.8` lacks explicit sync in `DRMBackend.cpp:5573`), `CAP_SYS_NICE` availability (warn that missing cap falls back to regular-priority compute), and Intel `0x8086` compute-queue fallback.
5. **Preserve async compute overlap for post-processing:**
   - Unlike `gamescope`'s synchronous `g_device.wait(seq)` ReShade path, warn users loudly before enabling any post-process pass that breaks async compute overlap or forces full composition (disabling direct scanout).
   - For games with native FSR2/FSR3/DLSS/XeSS/MetalFX, recommend **in-game temporal upscaling over external spatial FSR1/NIS/SGSR** because external post-upscalers cannot use motion vectors or depth and always force a composition pass.
6. **Clean reuse policy (if any):**
   - Any direct reuse of BSD-2/BSD-3/MIT shaders or helpers (e.g., `cs_sgsr.comp`, `cs_easu`, `cs_nis`) must retain upstream `LICENSE` notices and attribution. Better yet, on Linux invoke the user's distro/SteamOS-shipped `gamescope` binary with generated, reversible launch arguments so GPB stays lightweight and survives SteamOS immutable updates.

---

## 10. Source Index

### Primary Sources (Inspected Directly)
- `ValveSoftware/gamescope` commit `7b1e43e0d713808195b561b1544a9c37ad6ad2a0` (`2026-12-22`), https://github.com/ValveSoftware/gamescope/tree/7b1e43e0d713808195b561b1544a9c37ad6ad2a0
  - `LICENSE`, `README.md`, `meson.build`, `src/meson.build`, `layer/meson.build`, `layer/VkLayer_FROG_gamescope_wsi.json.in`, `protocol/meson.build`, `protocol/gamescope-swapchain.xml`, `protocol/gamescope-limiter.xml`
  - `src/main.cpp`, `src/backend.h`, `src/wlserver.hpp`, `src/steamcompmgr.cpp`, `src/steamcompmgr_shared.hpp`, `src/rendervulkan.hpp`, `src/rendervulkan.cpp`, `src/commit.h`, `src/Timeline.h`, `src/Timeline.cpp`, `src/vblankmanager.hpp`, `src/mangoapp.cpp`, `src/mangoapp_control.h`, `src/reshade_effect_manager.cpp`, `src/shaders/cs_sgsr.comp`
  - `src/WaylandServer/LinuxDrmSyncobj.h`, `src/WaylandServer/GamescopeLimiter.h`, `src/WaylandServer/SwapchainTiming.h`
  - `src/Backends/DRMBackend.cpp`, `src/Backends/WaylandBackend.cpp`, `src/Backends/SDLBackend.cpp`, `src/Backends/HeadlessBackend.cpp`
  - `layer/VkLayer_FROG_gamescope_wsi.cpp`
- Kernel issue referenced in `src/rendervulkan.cpp:410`: https://gitlab.freedesktop.org/drm/xe/kernel/-/issues/4452

### Secondary / Web Sources (Accessed `2026-12-29`)
- Arch Wiki — Gamescope: https://wiki.archlinux.org/title/Gamescope *(via search)*
- Phoronix search (no standalone FPS-overhead benchmark article located): https://www.phoronix.com/
- Note: Web search results for community latency/VRAM/RAM numbers returned Google redirect links (`vertexaisearch.cloud.google.com`) pointing to Reddit/GitHub issue threads; those figures are explicitly labeled **Estimates / Unmeasured** above rather than verified primary benchmarks.

---

### Tool Study: lsfg-vk

# Real-Code Study: `lsfg-vk` (v2.1.0)

**Date:** 2026-12-29  
**Study Target:** `lsfg-vk` (Lossless Scaling Frame Generation on Linux)  
**Primary Repository:** `https://git.lsfg-vk.dev/lsfg-vk.git` (migrated away from legacy GitHub `PancakeTAS/lsfg-vk`; official site: `https://lsfg-vk.dev/`)  
**Shallow Clone Path:** `C:\Users\UMANG\.gemini\antigravity\scratch\gpb-plan\study\lsfg-vk`  
**Inspected Commit:** `c75507c6896ca57c65aac4f90f655f5f8814be4b` — `2026-12-21T16:17:34+01:00` — `PancakeTAS <pancake@mgnet.work>` — `meta: Update version to v2.1.0`  
**Verification Basis:** Direct inspection of cloned source code and `LICENSE.txt` plus official `lsfg-vk.dev` documentation/release posts. No code was modified or built (Linux-specific Vulkan layer; host OS is Windows 11).

> **Epistemic Discipline:** Throughout this note, statements are explicitly tagged as **Facts** (directly verified from source files, `LICENSE.txt`, or cited official pages), **Estimates** (derived/order-of-magnitude reasoning from code structure), or **Opinions** (engineering judgment for GPB).

---

## 1. What It Does & Exact License

### Facts
- **Purpose:** `lsfg-vk` is a C++20 Linux **implicit Vulkan layer** (`VK_LAYER_LSFGVK_frame_generation`, with optional 32-bit multilib suffix `_x86`) that intercepts `vkQueuePresentKHR`, copies swapchain frames into a separate compute-only Vulkan 1.2 device, runs optical-flow frame interpolation shaders extracted at runtime from the user's proprietary **Lossless Scaling** `lsfg-vk.dll` (LSFG 3.1 or LSFG 4.0), and inserts `multiplier - 1` interpolated frames before presenting the real frame (`CMakeLists.txt`, `lsfg-vk-layer/VkLayer_LSFGVK_frame_generation.json.in`, `lsfg-vk-pipeline/src/lsfgvk.cpp`, `lsfg-vk-layer/src/modes/vsync.cpp`).
- **Exact Repository License (`LICENSE.txt`):** **Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International (CC BY-NC-ND 4.0)**.
  - Quoted header from `LICENSE.txt` (lines 1–2):
    > `Attribution-NonCommercial-NoDerivatives 4.0 International`
  - Key quoted grant from `LICENSE.txt` Section 2(a)(1):
    > `a. reproduce and Share the Licensed Material, in whole or in part, for NonCommercial purposes only; and`
    > `b. produce and reproduce, but not Share, Adapted Material for NonCommercial purposes only.`
  - Every core `.cpp`/`.hpp` file carries `/* SPDX-License-Identifier: CC-BY-NC-ND-4.0 */`.
- **Exception — Public C ABI Header (`lsfg-vk-layer/include/lsfg-vk-layer/api.h`):** Explicitly **MIT License** (`Copyright (c) 2026 PancakeTAS`) so external tools like MangoHud can include the interop structs (`LSFGVKCreateQuery`, `LSFGVKCreateInfo`, `LSFGVKPresentQuery`, `LSFGVKPresentInfo`, `LSFGVKMangoHudInfo`, `LSFGVKMangoHudPresentQuery`) without triggering CC-BY-NC-ND restrictions.
- **No `README.md` in root** of the cloned commit (`c75507c6`). Documentation lives on `https://lsfg-vk.dev/` (accessed 2026-12-29).
- **Hard External Proprietary Dependency:** `lsfg-vk` does **not** include the optical-flow or frame-generation shaders. At runtime it requires the user's legally obtained `lsfg-vk.dll` from the commercial Steam app *Lossless Scaling* (`lsfg-vk-config/src/config.cpp:findDll()`, `lsfg-vk-pipeline/src/library.cpp`).
- **Note on Repository Migration:** The project migrated off GitHub (`PancakeTAS/lsfg-vk`) to self-hosted `https://git.lsfg-vk.dev/lsfg-vk.git` (source: `https://lsfg-vk.dev/`, accessed 2026-12-29).

### Opinions
- **GPB License Constraint:** Because `lsfg-vk` is **CC BY-NC-ND 4.0**, GPB **must not** copy, port, or redistribute adapted source code from `lsfg-vk-pipeline`, `lsfg-vk-layer`, `lsfg-vk-config`, `lsfg-vk-helper`, `lsfg-vk-cli`, or `lsfg-vk-ui`. Only architectural lessons and the MIT-licensed interop ABI (`api.h`, if GPB ever wanted MangoHud/lsfg-vk compatibility detection) are reusable without separate permission from PancakeTAS.

---

## 2. Internal Architecture & Real Modules/Files

### Facts
`CMakeLists.txt` (C++20, `cmake_minimum_required(VERSION 3.10)`) defines six subdirectories:

| Module | Key Files | Role |
|---|---|---|
| `lsfg-vk-helper` | `include/lsfg-vk-helper/vkhelper.hpp`, `src/vkhelper.cpp` | Thin Vulkan-Hpp wrapper: instance creation, physical device selection (by PCI bus ID / device name / `vendorID:deviceID`), queue family lookup, FP16 capability check (`shaderFloat16`), pipeline cache persistence (`~/.cache/lsfg-vk/cache_<tag>_<uuid>.bin`), descriptor pool/layout (`eUpdateAfterBindPool`), image/sampler/buffer/memory helpers, timeline semaphore & fence helpers, opaque-FD export/import, `blitImage` (nearest filter). |
| `lsfg-vk-pipeline` | `include/lsfg-vk/lsfgvk.hpp`, `src/lsfgvk.cpp`, `src/pipeline.cpp`, `src/library.cpp`, `src/library/dll.cpp`, `src/library/patch.cpp`, `src/pipelines/v3_1.cpp`, `src/pipelines/v4_0.cpp`, `shaders/LSFG31_Mipmaps.hlsl`, `shaders/LSFG40_Mipmaps.hlsl` | Core frame-generation engine (`lsfgvk::Instance`, `lsfgvk::Context`, `lsfgvk::Pipeline`, `lsfgvk::ShaderLibrary`). Uses a **dedicated Vulkan 1.2 compute device** (`vk::ApiVersion12`) with `VK_KHR_synchronization2`, `VK_KHR_external_memory_fd`, `VK_KHR_external_semaphore_fd`, `timelineSemaphore`, `shaderImageGatherExtended`, and optional `shaderFloat16`. |
| `lsfg-vk-config` | `include/lsfg-vk-utils/config.hpp`, `src/config.cpp` | TOML v2 config parsing/writing (`thirdparty/toml++/toml.hpp`), env-var overrides (`LSFGVK_ENV`, etc.), `inotify` live reload (`ConfigWatcher`), `findDll()` Steam library search, `identifyProcess()`, `fixDllPath()` (maps `Lossless.dll` / `LosslessScaling.dll` / folder path to `lsfg-vk.dll`). |
| `lsfg-vk-layer` | `include/lsfg-vk-layer/api.h`, `src/layer.cpp`, `src/hooks.hpp`, `src/hooks.cpp`, `src/wrapper.hpp`, `src/wrapper.cpp`, `src/modes/vsync.hpp`, `src/modes/vsync.cpp`, `src/logger.cpp`, `VkLayer_LSFGVK_frame_generation.json.in` | Shared library (`liblsfg-vk-layer.so` / `liblsfg-vk-layer.x86.so`) exposing `vkNegotiateLoaderLayerInterfaceVersion` (interface v2). Bridges game Vulkan device to `lsfgvk::Instance`/`Context` via opaque FDs. |
| `lsfg-vk-cli` | `src/main.cpp`, `src/benchmark.cpp`, `src/debug.cpp`, `src/healthcheck.cpp`, `src/validate.cpp` | CLI with 4 commands: `validate`, `healthcheck` (detects legacy v1/LD_PRELOAD/v2-dev files and duplicate installs across `/usr`, `/usr/local`, `~/.local`), `benchmark`, and `debug` (runs on image folder; optional `librenderdoc.so` capture hooks via `thirdparty/renderdoc/renderdoc_app.h`). |
| `lsfg-vk-ui` | `src/main.cpp`, `src/configuration.cpp`, `src/interface.cpp`, `resources/UI.qml` + widgets/panes/dialogs | Qt6 Quick (`Qt6::Quick`) GUI editing `conf.toml` with 150 ms debounced writes (`m_writeAt` in `configuration.cpp:75`). Optional (`LSFGVK_BUILD_UI=OFF` by default). |

#### Notable Real-Code Details in `lsfg-vk-pipeline`
- **PE32+ DLL Resource Parsing (`src/library/dll.cpp`):** `parseDll()` reads `lsfg-vk.dll` into memory, validates DOS (`0x5A4D`), PE (`0x00004550`), and PE32+ (`0x20B`) headers, locates the resource section, walks `RT_RCDATA` (ID `10`), skips the language directory, and extracts raw SPIR-V word arrays keyed by numeric resource ID.
- **SPIR-V Binary Patching (`src/library/patch.cpp`):**
  - `patchBindings()` scans SPIR-V instructions for `OpDecorate` (opcode `71`) with decoration `Binding` (`33`) and binding index `>= 4`, rewriting them in place to match `lsfg-vk`'s single unified descriptor set layout.
  - `patchGenerate()` inserts `0x00000031, 0x00020011` at word index 8 if missing and patches an opcode `25` field to `0x04`, `0x0B`, or `0x02` to emit 3 variants (`generate0`, `generate1`, `generate2`) corresponding to bit-depth variants (RGBA8, A2B10G10R10, RGBA16F).
- **Resource IDs & Shader Variants (`src/library.cpp`):**
  - **LSFG 3.1:** 1 base shader (`lsfg3.1-generate`, rid `1`, patched into 3 bit-depth variants) + 24 stage shaders (`alpha0..3`, `beta0..4`, `gamma0..4`, `delta0..4`, `epsilon0..4`) with separate **Quality** (`rid`) and **Performance** (`rid + 24`) IDs, plus **FP16** offset `+48`.
  - **LSFG 4.0:** 3 base shaders (`mipmaps1` rid `101`, `prepare` rid `102`, `generate` rid `103` patched into 3 variants) + 11 `BASE2` shaders (`alpha0..5`, `beta0..4`, rids `104..114`, FP16 offset `+30`) + 19 bidirectional shaders (`gamma0..6`, `delta0..5`, `epsilon0..5`, rids `115..133`, each instantiated twice as `.fwd` and `.bwd` by patching bindings differently). If any LSFG 4.0 shader is missing in the DLL, `ShaderLibrary` catches the exception and gracefully leaves `m_lsfg4 = false` (falling back to LSFG 3.1).
- **In-Repo HDR Mipmap Shaders (`shaders/LSFG31_Mipmaps.hlsl`, `shaders/LSFG40_Mipmaps.hlsl`):** Compiled via `dxc -spirv -T cs_6_2 -E main` (`cmake/Shaders.cmake`). Both use `[numthreads(32, 32, 1)]` with `groupshared` memory (`float gs[32][32]` for LSFG 3.1 `r8` luma mipmaps; `float3 gs[32][32]` for LSFG 4.0 `rgba8` color mipmaps) and implement PQ (`ST2084`), HLG, scRGBnl, DCI-P3, Linear, and sRGB transfer functions.
- **Compile-Time Pipeline Signatures & Lifetime-Based VRAM Aliasing (`src/pipeline.cpp`, `src/pipelines/v3_1.cpp`, `src/pipelines/v4_0.cpp`):**
  - Pipeline graphs are constructed at **compile time** via `consteval PipelineSignature buildPipelineSignature(...)`.
  - Non-pinned, non-external transient images are packed into **one shared `VkDeviceMemory` allocation** (`m_allocations[0]`) using a greedy interval-packing heuristic over `[lifetime.first, lifetime.second]`. Pinned images (e.g., `alpha` outputs, `betaTemporalImage`, `gamma` outputs in v4.0) go into `m_allocations[1]`. External I/O images get dedicated opaque-FD allocations (`m_externalAllocations`).
  - Pre-pass and main-pass are pre-recorded into simultaneous-use command buffers split at `s.split()` (`m_cmdbufs[0]` = pre-pass, `m_cmdbufs[1]` = main-pass). Per-frame timestamp updates (`timestamp = (index + 1) / (total + 1)`) use `cmdbuf->updateBuffer()` in `buildTransCmdbuf()` (`pipeline.cpp:864-930`).
  - `calculateMaxIters()` (`lsfgvk.cpp:139-143`) scales LSFG 4.0 pyramid depth based on `min(width, height) * flow`, clamped to `[6, 10]`.
- **Single Descriptor Set ("Bindless"-style):** `bindings[0]` = uniform buffer (`UniformBuffer`: `timestamp`, `iteration`, `transferFunction`, `colorSpace`, `resolutionInvScale`, `uiThreshold`), `bindings[1..3]` = 3 samplers (clamp-to-border black, clamp-to-border white, clamp-to-edge compare-always), `bindings[4..]` = sampled/storage image arrays (`eUpdateAfterBindPool`).
- **Observed Minor Bugs / Quirks in v2.1.0 Source:**
  1. `lsfg-vk-config/src/config.cpp:499`: `if (executable.find("wine") != std::string::npos || executable.find("proton"))` — missing `!= std::string::npos` on the second clause, so `npos` evaluates true and `/proc/self/maps` is scanned even for non-Wine/non-Proton executables.
  2. `lsfg-vk-layer/src/hooks.cpp:84-112`: `Layer::update()` hot-reloads `model`, `multiplier`, `flowScale`, `performanceMode`, `colorSpace`, `transferFunction`, and `logLevel`, but does **not** reload `pacingMode`, `overridePresentMode`, or `preserveSwapchainImageCount`.
  3. `lsfg-vk-layer/src/wrapper.cpp:87-108`: Calls `setenv("DISABLE_LSFGVK", "1", 1)` and `unsetenv("DISABLE_LSFGVK")` around lazy `lsfgvk::Instance` creation to avoid recursive self-hooking (process-global env mutation; potential race if another thread calls `getenv` concurrently).
  4. `lsfg-vk-layer/src/layer.cpp:651-656`: When no profile matches (`!global->layer->active()`), `vkNegotiateLoaderLayerInterfaceVersion` deletes `global` and returns `VK_ERROR_INITIALIZATION_FAILED` — relying on the Vulkan loader to cleanly unload/skip the implicit layer rather than returning success with passthrough.
  5. `lsfg-vk-layer/VkLayer_LSFGVK_frame_generation.json.in`: Declares `"api_version": "1.4.350"` while the internal compute device creates a Vulkan 1.2 instance.

---

## 3. How It Hooks Into Games

### Facts
- **Mechanism:** Linux **Vulkan implicit layer** installed to `<datadir>/vulkan/implicit_layer.d/VkLayer_LSFGVK_frame_generation.json` (and `.x86.json` for 32-bit multilib) (`lsfg-vk-layer/CMakeLists.txt:41-43`).
  - Manifest `"type": "GLOBAL"`, `"disable_environment": { "DISABLE_LSFGVK": "1" }`.
  - No `LD_PRELOAD` or game binary patching in v2 (though `lsfg-vk-cli/src/healthcheck.cpp:20-45` documents its historical evolution from `LD_PRELOAD` -> explicit layer -> implicit layer).
- **Hooked Vulkan Functions (`lsfg-vk-layer/src/layer.cpp:629-647`):**
  - `vkGetInstanceProcAddr`, `vkCreateInstance`, `vkDestroyInstance`
  - `vkGetDeviceProcAddr`, `vkCreateDevice`, `vkDestroyDevice`
  - `vkCreateSwapchainKHR`, `vkDestroySwapchainKHR`
  - `vkGetPhysicalDeviceSurfaceSupportKHR` (filters to queues with `eGraphics` flag so it can blit to swapchain images)
  - `vkQueuePresentKHR`
- **Injected Extensions & Features (`lsfg-vk-layer/src/hooks.cpp`):**
  - Instance: `VK_KHR_get_physical_device_properties2`, `VK_KHR_external_memory_capabilities`, `VK_KHR_external_semaphore_capabilities`.
  - Device: `VK_KHR_external_memory`, `VK_KHR_external_memory_fd`, `VK_KHR_external_semaphore`, `VK_KHR_external_semaphore_fd`, `VK_KHR_timeline_semaphore` (+ forces `timelineSemaphore = VK_TRUE`).
- **Process Identification Order (`lsfg-vk-config/src/config.cpp:469-555`):**
  1. `LSFGVK_ENV` env var (bypasses `conf.toml`, uses env vars directly)
  2. `LSFGVK_PROFILE` env var (selects named profile)
  3. Executable suffix match via `readlink("/proc/self/exe")`
  4. Wine/Proton executable suffix match via `/proc/self/maps` lines ending in `.exe`
  5. Process name exact match via `/proc/self/comm`
  6. `SteamAppId` env var exact match
  If none match, the layer unloads (`global = nullptr`).
- **Config File & Env Vars:**
  - Config path priority: `LSFGVK_CONFIG` -> `$XDG_CONFIG_HOME/lsfg-vk/conf.toml` (ignored if `LSFGVK_FLATPAK` is set) -> `$HOME/.config/lsfg-vk/conf.toml` -> `/etc/lsfg-vk/conf.toml`.
  - Global env overrides: `LSFGVK_DLL_PATH`, `LSFGVK_NO_FP16`, `LSFGVK_LOG_LEVEL`, `LSFGVK_LOG_FILE`.
  - Profile env vars (when `LSFGVK_ENV` set): `LSFGVK_MODEL`, `LSFGVK_MULTIPLIER`, `LSFGVK_FLOW_SCALE`, `LSFGVK_PERFORMANCE_MODE`, `LSFGVK_COLOR_SPACE`, `LSFGVK_TRANSFER_FUNCTION`, `LSFGVK_PACING_MODE`, `LSFGVK_OVERRIDE_PRESENT_MODE`, `LSFGVK_PRESERVE_SWAPCHAIN_IMAGE_COUNT`.
- **MangoHud Cooperation (`lsfg-vk-layer/include/lsfg-vk-layer/api.h`, `hooks.cpp:166-190`, `vsync.cpp:162-202`):**
  - Responds to `LSFGVK_STRUCTURE_TYPE_CREATE_QUERY` (`0x4C530000`) and appends `LSFGVK_STRUCTURE_TYPE_CREATE_INFO` (`0x4C530001`) so MangoHud knows whether `lsfg-vk` is active and whether `requiresVsync` is true (warning MangoHud not to override present mode or limit FPS).
  - Handles `LSFGVK_STRUCTURE_TYPE_PRESENT_QUERY` (`0x4C530002`), appends `LSFGVK_STRUCTURE_TYPE_PRESENT_INFO` (`0x4C530003`) with per-frame `presentIndex`, and forwards `VkPresentTimingsInfoEXT` timing queries for MangoHud Next.

---

## 4. How It Captures and Presents Frames

### Facts
- **Swapchain Modification (`lsfg-vk-layer/src/modes/vsync.cpp:20-48`):**
  - Adds `VK_IMAGE_USAGE_TRANSFER_DST_BIT | VK_IMAGE_USAGE_TRANSFER_SRC_BIT` to `info.imageUsage`.
  - Unless `preserveSwapchainImageCount` is true, increments `info.minImageCount` by `(multiplier - 1) + 1` (inserted frames + delayed real frame), clamped to `min(minImageCount, 8U, surfaceCaps.maxImageCount)`.
  - If `overridePresentMode` is true (default), forces `info.presentMode = VK_PRESENT_MODE_FIFO_KHR` (and also rewrites `VkSwapchainPresentModeInfoEXT::pPresentModes` inside `QueuePresentKHR` at `vsync.cpp:207-218`).
- **Cross-Device Zero-CPU-Copy Data Flow (`lsfg-vk-layer/src/wrapper.cpp`):**
  1. `lsfgvk::Context` exports 3 Linux opaque file descriptors (`exportFds()`):
     - `sourceFd`: 2-layer 2D image array (`iteration % 2` stores the latest real frame alongside the previous real frame).
     - `destinationFd`: 1-layer 2D image holding the current interpolated output frame.
     - `syncFd`: shared timeline semaphore coordinating the game queue and the internal compute queue.
  2. Game swapchain formats are mapped to `R8G8B8A8` (sRGB or UNORM), `A2B10G10R10_UNORM_PACK32` (10-bit), or `R16G16B16A16_SFLOAT` (16-bit) (`hooks.cpp:387-402`, `wrapper.cpp:242-247`).
  3. On `QueuePresentKHR`:
     - **`dispatch()`** waits on `m_completionFence` (1 s timeout) if the previous frame's last acquire is still in flight, records a `vkCmdBlitImage` (`eNearest`) from the game's `presentImage` into `sourceImage[iteration % 2]`, submits it to the game queue signaling `syncSemaphore`, then calls `lsfgvk::Context::dispatch(imagesToInsert)` which submits the **pre-pass** command buffer (mipmap generation + optical flow feature pyramid / beta passes).
     - For each generated frame `i` in `0 .. imagesToInsert - 1`:
       - Calls `vkAcquireNextImageKHR` (blocking `UINT64_MAX`) on the swapchain.
       - **`acquire()`** records a `vkCmdBlitImage` from `destinationImage` into the newly acquired swapchain image, submits it waiting on `syncSemaphore`, and queues the next transition + **main-pass** command buffer (LSFG 3.1: `gamma`, `delta`, `epsilon`, `generate`; LSFG 4.0: `generate`).
       - Calls downstream `vkQueuePresentKHR` for the generated frame.
     - Finally calls downstream `vkQueuePresentKHR` for the **original real frame**.
- **Only One Pacing Mode in v2.1.0:** `enum class PacingMode { Vsync }` (`lsfg-vk-config/include/lsfg-vk-utils/config.hpp:51-54`). There is **no** software timer/deadline frame-pacing thread; `vsync.hpp:13-22` explicitly documents that it relies solely on FIFO VSync to pace frames.
- **UI/HUD & Motion Vectors:** Because `lsfg-vk` operates solely on the final post-processed swapchain image (no game engine depth buffer, velocity buffer, or separate UI layer), HUD elements are processed with the rest of the frame (`UniformBuffer.uiThreshold` is hardcoded to `0.5F` in `pipeline.cpp:427`).

---

## 5. How It Measures Performance

### Facts
- **Inside the Vulkan Layer (`lsfg-vk-layer`):** **No internal FPS counter, frame-time timer, `VkQueryPool` GPU timestamping, or latency telemetry exists.** Verified by repo-wide search across `lsfg-vk-*/src` for `chrono`, `QueryPool`, `timestamp`, `fps`, and `FPS`.
  - Operational visibility is strictly `LOG(Debug/Info/Warning/Error)` to `stderr` (and optional `logFile`), plus passing frame-index / `VkPresentTimingsInfoEXT` hints to **MangoHud Next** (`api.h`, `vsync.cpp`).
- **Offline Synthetic Benchmark (`lsfg-vk-cli/src/benchmark.cpp`):**
  - Attempts `sched_setscheduler(0, SCHED_FIFO, {.sched_priority = 40})` (prints a warning if unprivileged/fails).
  - Runs a tight loop calling `ctx.dispatch(imageCount, true)` + `imageCount * ctx.acquire(true)` with **`unsignaled = true`** (no real game rendering, no swapchain blits, no presentation wait!).
  - Measures **CPU wall-clock elapsed time** using `std::chrono::high_resolution_clock::now()` over `opts.duration` seconds (default 10 s).
  - Reports: `Iterations`, `Images per iteration`, `Total images`, `Elapsed time`, `Throughput` (images/sec), `Time per iteration` (ms), `Base FPS`, and `Output FPS`.
  - **Does NOT measure:** VRAM usage, system RAM usage, GPU utilization, GPU power draw, real game frame-time 1%/0.1% lows, or input/motion-to-photon latency.
- **Note on `benchmark.cpp` Loop:** The loop does **not** call `ctx.idle()` after the loop exits before computing `elapsed` (though `Context::~Context()` calls `idle()` at destruction, after printing results). Also `ctx.dispatch()` waits on the previous iteration's fence on the *next* iteration, so the final iteration may still be in flight when `now` is sampled (over long 10 s runs this error is small — ~1 iteration).

---

## 6. CPU, GPU, VRAM, and RAM Cost

### Verified Published Numbers (Facts)
- **GPU Compute Cost (synthetic `lsfg-vk-cli benchmark`, NOT in-game):**  
  Source: `lsfg-vk` v2.1.0 release blog post (`https://lsfg-vk.dev/`, released 2026-12-21, accessed 2026-12-29), run at **2560×1440**, flow scale `1.0`:
  - **LSFG 4.0, 2× (`-w 2560 -h 1440 -m 2 -f 1.0 -l 1`):** `Time per iteration: 1.19 ms`, `Throughput: 843.07 images/s`, `Base FPS: 843.07 fps`, `Output FPS: 1686.14 fps`.
  - **LSFG 3.1, 2× (`-w 2560 -h 1440 -m 2 -f 1.0 -l 0`):** `Time per iteration: 0.66 ms`, `Throughput: 1519.57 images/s`, `Base FPS: 1519.57 fps`, `Output FPS: 3039.14 fps`.
  - **LSFG 4.0, 4× (`-m 4 -l 1`):** `Time per iteration: 1.43 ms` (for 3 generated images), `Throughput: 2104.39 images/s`, `Output FPS: ~2805.85 fps`.
  - *Source limit:* The search snippet from the v2.1.0 blog post did not confirm the exact GPU model used for those specific runs (previous references mention RTX 5080 as a high-end test card, so **do not treat these ms numbers as representative of mid-range GPUs or handhelds**).
- **Relative FP16 Speedup (official claim, no raw table verified for specific GPUs):**  
  Source: `lsfg-vk` v2.0.0 release notes (`https://lsfg-vk.dev/`, September 2026, accessed 2026-12-29): on GPUs with a 2:1 FP16 ratio (most AMD laptops / handhelds like Steam Deck), FP16 shaders run **2×–3× faster** than FP32 without quality loss.
- **Relative VRAM Reduction (official claim, no absolute MiB figure published):**  
  Source: `lsfg-vk` v2.0.0 release notes (`https://lsfg-vk.dev/`, September 2026, accessed 2026-12-29): the v2 bindless pipeline with lifetime-based aliasing uses **~30% as much memory** as v1.

### Unmeasured Metrics (Facts — Could Not Find Verified Primary Source)
- **Absolute VRAM consumption (MiB) at 720p/1080p/1440p/4K** for LSFG 3.1 vs 4.0 in v2.1.0: *Could not find verified measured source.* (Code logs exact sizes at `Debug` level: `Allocated memory of size X` in `pipeline.cpp:229, 392`.)
- **CPU utilization (%) and System RAM (MiB):** *Could not find verified measured source.*
- **Steam Deck (RDNA 2, 800p) v2.1.0 `ms/iter` numbers:** *Could not find verified measured source.*
- **In-game overhead (swapchain blit + fence stall + driver context switch between game queue and compute queue):** *Could not find verified measured source.*

### Estimates (Derived from Source Code)
- **Minimum External I/O Image Memory:** For 1920×1080 RGBA8 (4 B/px), `sourceImage` (2 layers) ≈ `15.8 MiB`, `destinationImage` (1 layer) ≈ `7.9 MiB`, total I/O alone ≈ `23.7 MiB` (doubles for RGBA16F `16-bit`, ≈ `47.5 MiB`). At 3840×2160 RGBA16F, I/O alone ≈ `190 MiB`. Extra swapchain images (`multiplier` additional backbuffers) add another `~16–64 MiB` at 1080p–4K on top of aliased internal pyramid/feature buffers (`m_allocations[0..1]`).
- **CPU Overhead:** Low per frame during steady state because command buffers are pre-recorded (`eSimultaneousUse`) and no CPU-side image copies occur. Main CPU costs are `vkAcquireNextImageKHR` (up to `multiplier - 1` blocking calls per real frame), `vkQueueSubmit` (2+ per real frame + 2 per generated frame), `vkWaitForFences`, and occasional `poll()` on the `inotify` FD.
- **Note on Dedicated Queue Overhead:** `lsfg-vk` creates its own separate Vulkan 1.2 device (`Instance::Instance` in `lsfgvk.cpp:80-124`) rather than submitting compute passes on the game's device. On discrete GPUs this adds cross-device opaque-FD import and timeline semaphore handshakes (`dispatch`/`acquire` bounce between the game queue and internal compute queue), and prevents sharing driver pipeline/memory state cleanly.

---

## 7. Latency Cost

### Verified Measured Numbers
- *Could not find verified end-to-end hardware input-latency / LDAT / high-speed camera measurements for `lsfg-vk` v2.1.0.*

### Architectural Latency Analysis (Facts + Estimates)
- **Fact (from code):** `lsfg-vk` cannot generate frame $t + \alpha$ until **two consecutive real frames** ($t-1$ and $t$) have finished rendering and been blitted into `sourceImage`. Therefore, it **structurally delays** presentation of the real frame $t$ until after:
  1. GPU blit of frame $t$ into `sourceImage`,
  2. Pre-pass + main-pass optical-flow generation of all `multiplier - 1` interpolated frames,
  3. Blit + `vkQueuePresentKHR` of every interpolated frame,
  4. `vkQueuePresentKHR` of real frame $t$ (`vsync.cpp:225-315`).
- **Fact (from `vsync.hpp` + `vsync.cpp`):** `overridePresentMode = true` forces `VK_PRESENT_MODE_FIFO_KHR` (VSync) and increases swapchain `minImageCount` by `(multiplier - 1) + 1`, increasing queue depth if the game is GPU-bound or running above `refresh / multiplier`.
- **Fact (from `lsfgvk.cpp:217-225`, `wrapper.cpp:290-303`):** Both `ContextWrapper::dispatch()` and `lsfgvk::Context::dispatch()` synchronously block on completion fences for the previous iteration before starting the next.
- **Estimate:** At a steady base FPS $F_b$ with frame period $T_b = 1000 / F_b\text{ ms}$:
  - Interpolating between $t-1$ and $t$ adds at least **~1 full base frame period** of presentation latency (e.g., **+33.3 ms at 30 base FPS**, **+25.0 ms at 40 base FPS**, **+16.7 ms at 60 base FPS**), plus GPU frame-generation compute time ($\approx 0.7\text{–}1.5\text{ ms}$ on high-end desktop GPUs; likely several ms on handheld APUs like Steam Deck — unmeasured in v2.1.0), plus any FIFO VSync queueing delay.
  - Because `lsfg-vk` does **not** alter game simulation or input polling rates, perceived responsiveness remains tied to (or worse than) the base frame rate.

---

## 8. Strengths & Weaknesses

### Facts & Code-Backed Observations
**Strengths**
1. **Clean zero-CPU-copy Vulkan pipeline:** Uses opaque FD external memory + timeline semaphores + pre-recorded `eSimultaneousUse` command buffers + lifetime-aliased `VkDeviceMemory` allocations (`pipeline.cpp`, `wrapper.cpp`).
2. **Real FP16 & HDR support:** Supports `shaderFloat16`, 8/10/16-bit formats, PQ/HLG/scRGB/DCI-P3 color spaces, and LSFG 3.1 + 4.0 fallback (`library.cpp`, `LSFG31_Mipmaps.hlsl`, `LSFG40_Mipmaps.hlsl`).
3. **Broad Vulkan 1.2 baseline & multilib support:** Lowers internal device target to Vulkan 1.2; supports 32-bit multilib (`LSFGVK_LAYER_MULTILIB_X86`) and Flatpak runtime extensions (`dist/flatpak/`).
4. **Live config reload & clean MangoHud ABI:** Uses `inotify` for live tuning of model/multiplier/flow/HDR settings and provides a well-scoped MIT-licensed C ABI (`api.h`) so MangoHud reports real vs. generated presents accurately.
5. **Lightweight architecture:** Pure C++20 shared library + optional Qt6 UI; no Electron/heavy always-running daemon.

**Weaknesses**
1. **Restrictive license (`CC BY-NC-ND 4.0`):** Cannot be commercially used or forked/redistributed with modifications (`LICENSE.txt`).
2. **Proprietary DLL extraction dependency:** Completely unusable without the user purchasing *Lossless Scaling* and pointing to `lsfg-vk.dll`. Fragile binary SPIR-V patching (`patchBindings` / `patchGenerate`) breaks whenever upstream *Lossless Scaling* changes DLL resource IDs or descriptor bindings.
3. **Linux-only:** Relies on `VK_KHR_external_memory_fd`, `VK_KHR_external_semaphore_fd`, `/proc/self/{exe,maps,comm}`, and `inotify`. Cannot run on Windows (where Win32 handles replace FDs) or macOS (Metal / SIP / no Vulkan implicit layer model for native games).
4. **Single crude frame-pacing mode (`Vsync` only):** `vsync.hpp` candidly admits frame pacing is stuttery and incorrect whenever base FPS is not locked precisely to `display_refresh / multiplier`.
5. **Anti-cheat & compatibility risk:** Implicit Vulkan layers hooking `vkQueuePresentKHR` and modifying swapchains can be blocked, crash, or flagged by strict anti-cheat systems (e.g., EAC/BattlEye in protected online games; exact per-game policy varies — source: community/docs references, `https://lsfg-vk.dev/`, accessed 2026-12-29). **No built-in anti-cheat deny-list** exists in `identifyProcess()` (`config.cpp`), so users must manually avoid enabling profiles on anti-cheat titles.
6. **No built-in in-game telemetry / adaptive fallback:** Zero FPS/frame-time/VRAM logging inside the layer; no automatic multiplier reduction or bypass when base FPS drops or FG GPU cost eats too much headroom.
7. **Final-image-only artifacts:** No motion vectors, depth buffer, or HUD mask from the engine, so fast motion, thin geometry, and static HUD overlays can exhibit ghosting/warping.
8. **Minor real-code bugs:** `config.cpp:499` missing `!= std::string::npos` on `"proton"`; `Layer::update()` misses pacing flags; non-thread-safe `setenv`/`unsetenv` in `wrapper.cpp`.

---

## 9. Concrete Ways GPB Can Improve on `lsfg-vk` (License-Safe & Anti-Cheat-Safe)

### Opinions & Architectural Recommendations (Grounded in Findings Above)
1. **Clean-room design with permissive licensing:** Do **not** copy or derive code from `lsfg-vk` (CC BY-NC-ND 4.0). Do **not** extract, patch, or redistribute proprietary shaders from `lsfg-vk.dll`. If GPB ever exposes optional frame generation, use either **openly licensed** algorithms (e.g., MIT/Apache/BSD shaders or vendor SDKs like AMD FSR 3 / XeSS-FG where in-engine) or keep GPB focused on **zero-injection, OS-sanctioned optimization** first.
2. **Built-in anti-cheat safety gate (non-negotiable):** Unlike `lsfg-vk`'s blind `identifyProcess()` matching, GPB should ship a conservative opt-in allowlist (and known anti-cheat process/module deny-list — EAC, BattlEye, Vanguard, Ricochet, etc.) that **refuses** any Vulkan/present-layer attachment automatically for protected titles, defaulting to **external, read-only/OS-API tuning** instead.
3. **Real telemetry & honest A/B measurement:** `lsfg-vk` has zero in-layer timing. GPB should measure real end-to-end metrics (OS-native PresentMon/ETW on Windows, MangoHud/`VK_EXT_present_timing` on Linux/SteamOS, GPU/VRAM/RAM/power delta) and expose **before/after** comparisons with 1% / 0.1% lows and frame-time variance — never just synthetic `ctx.dispatch` throughput loops.
4. **Adaptive, deadline-aware pacing (if GPB ever integrates presentation layers):** Instead of `lsfg-vk`'s VSync-only `VsyncSwapchain` that stutters off-divisor, any presentation layer should handle VRR/mailbox/deadline pacing, skip generation when the base frame misses its budget (auto-bypass), and report real vs. generated frames clearly via an open ABI (compatible with MangoHud's MIT `api.h` concepts).
5. **Avoid cross-device overhead & global env mutation:** On the same GPU, running lightweight compute passes on an async compute queue of the **same device** (when supported) avoids extra opaque-FD round-trips and driver-level context switches. Never mutate process-global env vars (`setenv`/`unsetenv`) at runtime in a loaded library.
6. **Cross-platform honesty:** Treat Linux/SteamOS Vulkan layers as an optional, opt-in Linux-only module (explicit layer `VK_INSTANCE_LAYERS`, not forced global implicit layer), while using OS-native, sanctioned optimizations on Windows and macOS (e.g., power/scheduler profiles, launch presets, Gamescope/GameMode orchestration, memory/thermal monitoring).
7. **Fix basic UX pitfalls observed in `lsfg-vk`:**
   - Validate all reloaded config fields (don't silently ignore pacing flags on hot reload).
   - Add an explicit VRAM budget check before allocating intermediate pyramids (critical on 8–16 GB UMA handhelds like Steam Deck / ROG Ally).
   - Keep `healthcheck` diagnostics — that part of `lsfg-vk-cli` (`healthcheck.cpp`) is a genuinely strong UX pattern for detecting stale/duplicate installs across distro paths.

---

## 10. Sources & Access Dates

| Source | Type | Date / Commit | Claims Supported |
|---|---|---|---|
| `https://git.lsfg-vk.dev/lsfg-vk.git` (local clone `study/lsfg-vk`) | Primary (source + `LICENSE.txt`) | Commit `c75507c6896ca57c65aac4f90f655f5f8814be4b` (2026-12-21), accessed 2026-12-29 | License (CC BY-NC-ND 4.0; MIT for `api.h`), full module architecture, Vulkan hooks, DLL parsing/SPIR-V patching, HDR mipmap shaders, VSync pacing, `benchmark.cpp`, `healthcheck.cpp`, bugs/quirks. |
| `https://lsfg-vk.dev/` (project site & v2.0.0 / v2.1.0 release notes) | Primary (official docs/blog) | v2.0.0: Sept 2026; v2.1.0: Dec 21, 2026; accessed 2026-12-29 | Migration from GitHub to `git.lsfg-vk.dev`, FP16 2×–3× claim, ~30% memory claim vs v1, synthetic 1440p benchmark numbers (`1.19 ms` LSFG 4.0 2×, `0.66 ms` LSFG 3.1 2×, `1.43 ms` LSFG 4.0 4×). |
| `https://github.com/PancakeTAS/lsfg-vk` | Legacy repo reference | Accessed 2026-12-29 | Historical origin before self-hosted migration. |
| Community/Steam Deck guides (via `search_web`: `windowsforum.com`, `pcguide.com`, `reddit.com`) | Secondary (clearly marked where used) | Accessed 2026-12-29 | Anti-cheat incompatibility warnings and qualitative latency reports (no hard measured ms cited from secondary sources). |

---

### Tool Study: mangohud

# MangoHud — Real-Code Technical Study

**Date:** 2026-12-29  
**Repository:** `https://github.com/flightlessmango/MangoHud`  
**Local clone:** `C:\Users\UMANG\.gemini\antigravity\scratch\gpb-plan\study\MangoHud` (`git clone --depth 1`)  
**Commit inspected:** `bfb68085df9f11341284360d946697f88dd2c50c`  
**Commit date:** `2026-12-28T20:21:55+01:00` (*"Make MinGW and params workflows manual-only"*)  
**Declared project version:** `v0.8.5-rc1` (`meson.build:3`)  
**Primary method:** Direct inspection of cloned source code, build scripts, and `LICENSE`, supplemented by web searches for overhead/latency benchmarks and anti-cheat risk context.

> Evidence is explicitly tagged throughout as **Fact** (verified directly in source code or primary docs), **Estimate** (bounded engineering estimate or unverified secondary report), or **Opinion** (design judgment for GPB).

---

## 1. What It Does & Exact License

### Facts
- MangoHud is an open-source Vulkan and OpenGL overlay for monitoring FPS, frametimes, temperatures, CPU/GPU load, VRAM/RAM usage, clocks, power, fan speed, throttling, battery, I/O, network, and FEX/ftrace stats, plus frame rate limiting, present-mode/vsync overrides, and CSV benchmark logging (`README.md:3`, `src/overlay_params.h`, `src/logging.cpp`).
- The inspected commit also contains two companion/newer modes:
  1. **`mangoapp`** (`src/app/main.cpp`, opt-in via `-Dmangoapp=true`): a standalone GLFW/OpenGL3 overlay process designed to run with `gamescope --mangoapp -- %command%`, fed by SysV message queues (`README.md:274-279`, `src/app/main.cpp:6-63`).
  2. **`mangohud-next`** (`mangohud-next/`, opt-in via `-Dwith_mangohud_next`): an in-progress **server/client rewrite** using `vkroots`, a daemon server (`mangohud-server`) that polls hardware metrics out-of-process, a D-Bus control/snapshot API (`io.mangohud.socket`), and YAML configuration (`mangohud-next/README.md`, `mangohud-next/server/README.md`, `meson.build:371-373`).
- **Exact license (`LICENSE:1-21`):**

```text
MIT License

Copyright (c) 2020 flightlessmango

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

- **Build-system license & stack (`meson.build:1-373`):** `license : 'MIT'`, C99 + C++20, Meson `>=1.7.0`, statically linking Dear ImGui, ImPlot, and (fallback) spdlog; linking `vulkan`, `libdrm`, optionally `libtracefs`, X11/Wayland/xkbcommon, D-Bus, NVML, XNVCtrl, and MinHook on `windows`/`mingw`.

---

## 2. Internal Architecture & Real Modules

### Facts
The repository builds up to four distinct architectural pieces:

| Component | Key files | Purpose |
|---|---|---|
| **Vulkan Layer** (`libMangoHud.so`) | `src/vulkan.cpp` (2,486 lines), `src/mangohud.json.in`, `src/mangohud.version` | Implicit Vulkan layer (`VK_LAYER_MANGOHUD_overlay_@cpu_family@`), Dear ImGui rendering into the game swapchain, frame limiting, present-mode override. |
| **OpenGL / EGL / GLX Layer** (`libMangoHud_shim.so` + `libMangoHud_opengl.so`) | `src/gl/shim.c`, `src/gl/wayland_shim.c`, `src/gl/inject_glx.cpp`, `src/gl/inject_egl.cpp`, `src/gl/gl_hud.cpp`, `src/gl/gl_renderer.cpp`, `src/elfhacks.c` | `LD_PRELOAD` shim intercepting `dlsym` and GLX/EGL entry points, lazy-loading `libMangoHud_opengl.so` via `dlopen(..., RTLD_NOW \| RTLD_LOCAL \| RTLD_DEEPBIND)`. |
| **Shared HUD, Metrics & Logging Core** | `src/overlay.cpp`, `src/overlay_params.h`, `src/hud_elements.cpp`, `src/fps_metrics.h`, `src/fps_limiter.h`, `src/logging.cpp`, `src/control.cpp`, `src/blacklist.cpp` | ImGui layout, config parsing/hot-reload (`src/notify.cpp`), background threads for HW polling (`mangohud-hwinfo`), GPU collectors (`mangohud-nvidia`, `mangohud-amdgpu`, `mangohud-gpufd`), FPS percentiles (`mangohud-fpsmet`), async CSV logger (`mangohud-log`). |
| **CPU/Mem/GPU Collectors** | `src/cpu.cpp`, `src/memory.cpp`, `src/gpu.cpp`, `src/gpu.h`, `src/gpu_metrics_util.h`, `src/nvidia.cpp`, `src/amdgpu.cpp`, `src/gpu_fdinfo.cpp`, `src/battery.cpp`, `src/iostats.cpp`, `src/net.cpp` | Reads Linux `/proc`, `/sys`, hwmon, DRM `fdinfo`, RAPL/zenpower/zenergy, NVML, and XNVCtrl. |
| **`mangoapp` & `mangohudctl`** | `src/app/main.cpp`, `src/app/control.c`, `src/app/mangoapp_proto.h` | Separate overlay process for Gamescope + SysV IPC control utility (`ftok("mangoapp", 65)`). `src/meson.build:326` explicitly notes `#TODO MangoHud layer itself currently doesn't support it`. |
| **Windows Stubs** | `src/win/main.cpp`, `src/win/dxgi.cpp`, `src/win/d3d11_hook.cpp`, `src/win/d3d12_hook.cpp`, `src/win/kiero.cpp`, `src/cpu_win32.cpp`, `src/nvapi.cpp` | Incomplete MinHook + Kiero DLL-injection scaffolding (`AllocConsole`, `renderTypes()`, `get_device_id_dxgi()`); D3D11/D3D12 backends are disabled in `meson.build:245-248`. |
| **`mangohud-next` Rewrite** | `mangohud-next/client/layer.cpp`, `mangohud-next/client/frame_limiter.h`, `mangohud-next/client/presentation_timing.cpp`, `mangohud-next/server/metrics/metrics.h`, `mangohud-next/ipc/` | Splits hardware polling into a standalone server (`mangohud-server`) communicating with clients over IPC, using `vkroots` for Vulkan interception and D-Bus (`io.mangohud.socket1`) for runtime control/JSON metric snapshots. |

- **Exported symbol surface (`src/mangohud.version:1-15`):** Only `mangohud_wl_*`, `mangohud_wayland_surface_color`, `overlay_GetInstanceProcAddr`, `overlay_GetDeviceProcAddr`, `vkNegotiateLoaderLayerInterfaceVersion`, `glX*`, `egl*`, `dlsym`, `mangohud_find_glx_ptr`, and `mangohud_find_egl_ptr` are exported; all else is `local: *` with `-Wl,-Bsymbolic-functions` and `-Wl,--exclude-libs,ALL` (`src/meson.build:193`).
- **IPC fragmentation:** Legacy MangoHud uses a **Unix domain socket** (`src/control.cpp`, custom `:cmd=param;` framing parsed byte-by-byte in `process_char`), `mangoapp`/`mangohudctl` uses **SysV message queues** (`src/app/control.c:40-41`), and `mangohud-next` uses **D-Bus** (`bin/mangohud.in:26-79`).

---

## 3. How It Hooks into Games

### Facts

1. **Launcher script (`bin/mangohud.in:1-115`):**
   - Running `mangohud <game>` sets `MANGOHUD=1` and appends `libMangoHud_shim.so` (via `$LIB` token or absolute libdir) to `LD_PRELOAD` — avoiding duplicates so the Steam runtime does not break (`bin/mangohud.in:103-114`).
   - Hardcoded `DISABLE_LD_PRELOAD` bypass list: `cs2.sh` and `RiseOfTheTombRaider.sh` (`bin/mangohud.in:13-16`). For those, only `MANGOHUD=1` is exported (Vulkan layer only, no `LD_PRELOAD`).
   - `--dlsym` is accepted as a no-op because `dlsym` hooking is enabled by default (`bin/mangohud.in:82-85`).

2. **Vulkan implicit layer (`src/mangohud.json.in:1-20`, `src/vulkan.cpp:2374-2486`):**
   - Installed to `<datadir>/vulkan/implicit_layer.d/MangoHud.<cpu_family>.json`.
   - Declares `"name": "VK_LAYER_MANGOHUD_overlay_@cpu_family@"`, `"type": "GLOBAL"`, `"api_version": "1.3.0"`, `"enable_environment": { "MANGOHUD": "1" }`, and `"disable_environment": { "DISABLE_MANGOHUD": "1" }`.
   - Exports `vkNegotiateLoaderLayerInterfaceVersion` (interface version 2), returning `overlay_GetInstanceProcAddr` and `overlay_GetDeviceProcAddr` (`src/vulkan.cpp:2374-2389`).
   - Hooks (`name_to_funcptr_map`, `src/vulkan.cpp:2391-2437`): instance/device creation & destruction, `vkCreateSwapchainKHR`, `vkDestroySwapchainKHR`, `vkQueuePresentKHR`, `vkCreateSampler`, command buffer lifecycle (`Allocate`/`Free`/`Reset`/`Begin`/`End`/`CmdExecuteCommands`), queue submission (`QueueSubmit`, `QueueSubmit2`, `QueueSubmit2KHR`, `QueueBindSparse`, `QueueWaitIdle`, `DeviceWaitIdle`), queue family queries, Wayland surface creation/destruction, and debug utils labels.
   - `overlay_CreateSwapchainKHR` adds `VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT` to the swapchain images (`src/vulkan.cpp:1639-1640`) unless the swapchain is protected (`VK_SWAPCHAIN_CREATE_PROTECTED_BIT_KHR`) or there is no graphics queue. It also overrides `createInfo.presentMode` if `vulkan_present_mode` is configured and supported (`src/vulkan.cpp:1644-1652`).
   - `mangohud-next` registers a separate implicit layer `VK_LAYER_MANGOHUD_NEXT_overlay_@cpu_family@` (`MANGOHUD_NEXT=1`, `api_version: 1.3.221`) implemented with `vkroots`, adding external memory/DMA-BUF/sync extensions (`VK_KHR_external_memory_fd`, `VK_EXT_external_memory_dma_buf`, `VK_KHR_present_id`, `VK_KHR_present_wait`) in `mangohud-next/client/layer.cpp:74-89`.

3. **OpenGL / GLX / EGL via `LD_PRELOAD` (`src/gl/shim.c`, `src/gl/inject_glx.cpp`, `src/gl/inject_egl.cpp`):**
   - `src/gl/shim.c` exports wrapper stubs for `glXSwapBuffers`, `glXSwapBuffersMscOML`, `glXDestroyContext`, `glXGetProcAddress[ARB]`, and EGL equivalents (`eglSwapBuffers`, `eglSwapInterval`, `eglGetDisplay`, `eglGetPlatformDisplay[EXT]`, `eglGetProcAddress`, `eglDestroyContext`, `eglDestroySurface`, `eglTerminate`).
   - Overrides **`dlsym()`** (`src/gl/shim.c:285-346`) to redirect lookups of those GLX/EGL (and Wayland color tracking) symbols to MangoHud's hooks — skipping redirection if `eglStreamPostD3DTextureANGLE` is detected (`shim.c:298-303`). Contains opt-in experimental workarounds `MANGOHUD_DLSYM_RTLD_DEFAULT_FIX` and `MANGOHUD_DLSYM_RTLD_NEXT_BAD_FIX` (`shim.c:293-336`), with explicit comments noting NVIDIA crashes and `RTLD_NEXT` breakage.
   - `inject_egl.cpp:47-84` uses `elfhacks` (`eh_find_obj`/`eh_find_sym`) to locate the real `eglGetProcAddress` inside `*libEGL.so.*`, `*libEGL_mesa.so.*`, or `*libEGL_nvidia.so.*` to bypass recursion.
   - On `zink` renderers, `gl_hud.cpp:107-109` bails out so the Vulkan layer handles the overlay instead.

4. **Process blacklist (`src/blacklist.cpp:25-77`):**
   - Hardcodes ~50 launcher/browser/compositor executables (`steam`, `gamescope`, `Battle.net.exe`, `EpicGamesLauncher.exe`, `steamwebhelper`, `vrcompositor`, `InsurgencyEAC.exe`, etc.) and engine `GTK`. When blacklisted, `find_ptr()` in `src/vulkan.cpp:2443` passes through all Vulkan calls except instance/device create/destroy, and GL hooks skip ImGui creation.

---

## 4. How It Captures and Presents Frames

### Facts

1. **Vulkan overlay rendering (`src/vulkan.cpp:883-1154`, `1380-1430`, `1726-1792`):**
   - Does **not** capture frame pixels; it renders **Dear ImGui geometry directly onto the game's swapchain image** inside `overlay_QueuePresentKHR` -> `before_present()` -> `render_swapchain_display()`.
   - Render pass uses `VK_ATTACHMENT_LOAD_OP_LOAD` and `VK_ATTACHMENT_STORE_OP_STORE` (`src/vulkan.cpp:1405-1406`) with `initialLayout = VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL` and `finalLayout = VK_IMAGE_LAYOUT_PRESENT_SRC_KHR`.
   - Inserts a `VkImageMemoryBarrier` transitioning the image from `PRESENT_SRC_KHR` -> `COLOR_ATTACHMENT_OPTIMAL` across `VK_PIPELINE_STAGE_ALL_GRAPHICS_BIT` (`src/vulkan.cpp:922-944`), plus a queue-family transfer barrier back to `present_queue->family_index` if the graphics and present queues differ (`src/vulkan.cpp:1079-1102`).
   - Every presented frame with visible HUD: resets a per-image command buffer, **calls `MapMemory` -> `memcpy` -> `FlushMappedMemoryRanges` -> `UnmapMemory`** for both vertex and index buffers (`src/vulkan.cpp:968-992`), binds the ImGui pipeline/font descriptor set/push constants (including HDR transfer function), records `CmdDrawIndexed`, and submits a command buffer waiting on `VK_PIPELINE_STAGE_ALL_COMMANDS_BIT` (`src/vulkan.cpp:1114-1148`).
   - When `n_wait_semaphores == 0` and graphics queue != present queue, inserts an extra empty submit to signal `draw->cross_engine_semaphore` (`src/vulkan.cpp:1113-1126`).
   - Finally replaces `present_info.pWaitSemaphores` with `&draw->semaphore` before forwarding to the real `vkQueuePresentKHR` (`src/vulkan.cpp:1777-1780`).
   - Saves and restores global Dear ImGui contexts around rendering so games that also use ImGui do not clash (`src/vulkan.cpp:890-891`, `1152`; `src/gl/gl_hud.cpp:171`, `210`).

2. **OpenGL overlay rendering (`src/gl/inject_glx.cpp`, `src/gl/inject_egl.cpp`, `src/gl/gl_hud.cpp`):**
   - Intercepts `glXSwapBuffers` / `glXSwapBuffersMscOML` / `eglSwapBuffers`.
   - Calls `imgui_render()` *before* the real `SwapBuffers` call, using `ImGui_ImplOpenGL3_NewFrame` / `RenderDrawData`.
   - Global mutex (`static std::mutex global_lock`) serializes GL swap/context operations (`inject_glx.cpp:36`, `inject_egl.cpp:34`).

3. **Frame limiter (`src/fps_limiter.h:1-92` vs `mangohud-next/client/frame_limiter.h:1-65`):**
   - **Legacy (`src/fps_limiter.h`):**
     - **Pure sleep, NO busy-wait spinloop:** calls `std::this_thread::sleep_for(std::chrono::nanoseconds(sleep_time))` (`fps_limiter.h:29`).
     - Adaptive overshoot correction: `overhead = (actual_elapsed) - sleep_time`, reset to `0` if `< 0` or `> target / 2` (`fps_limiter.h:31-35`). Because it overwrites `overhead` directly with the single last sample (no smoothing), jittery OS wakeups can oscillate.
     - Supports `fps_limit_method = late` (default, `src/overlay_params.cpp:898`) vs `early`. In `overlay_QueuePresentKHR`, `limit(true)` runs before `before_present()` and `limit(false)` runs *after* `vkQueuePresentKHR` (`src/vulkan.cpp:1734-1735`, `1788-1789`).
     - **Bug spotted in real code:** `src/gl/inject_glx.cpp:249` calls `fps_limiter->limit(true)` *after* `glx.SwapBuffersMscOML(...)` instead of `fps_limiter->limit(false)` (unlike `glXSwapBuffers` at line 232 and `eglSwapBuffers` at line 258).
   - **`mangohud-next` (`mangohud-next/client/frame_limiter.h`):**
     - Still sleep-only (`std::this_thread::sleep_for`), but paces at **`acquire`** time (`vkAcquireNextImageKHR`-style wrapper honoring `timeout` budgets).
     - Smooths sleep/acquire overhead with an **EMA (`1/16`)** clamped to `min(interval / 20, 100 us)` (`frame_limiter.h:55-58`).

---

## 5. How It Measures Performance

### Facts

1. **Frametime & FPS sampling (`src/overlay.cpp:228-311`):**
   - Uses `os_time_get_nano()` (`src/mesa/util/os_time.c`) delta between consecutive present calls (`update_hud_info`, `overlay.cpp:302-310`).
   - Maintains a 200-entry `frametime_data` `std::vector<float>` (`overlay.cpp:47`), updated via **`push_back()` + `erase(begin())`** every frame and scanned with `std::min_element` + `std::max_element` every frame (`overlay.cpp:239-240`, `284-285`).
   - Default `fps_sampling_period` is `500000000` ns (500 ms) (`src/overlay_params.cpp:893`). At that interval, `hw_update_thread` (`mangohud-hwinfo`) wakes via `try_to_lock` (`overlay.cpp:192-203`).
   - Also calls `gpus->update_throttling()` every frame on the present thread (`overlay.cpp:243-244`), which in `src/gpu_metrics_util.h:71-88` does `push_back` + `erase(begin())` on two 200-element vectors.

2. **1% / 0.1% lows calculation (`src/fps_metrics.h:47-93`, `src/logging.cpp:80-108`):**
   - Background thread (`mangohud-fpsmet`) stores up to **`max_size = 10000` frametimes** in `std::vector<float>`, discarding frames `> 100000` ms (`fps_metrics.h:31`, `127`). When full, it calls `frametimes.erase(frametimes.begin())` (`fps_metrics.h:133`).
   - On each calculation pass: copies the vector, sorts descending (`std::greater<float>()`), and computes:
     - **`AVG`:** `1000.f / (sum / sorted_values.size())` (harmonic mean of FPS, i.e., `1000 / mean_frametime_ms`, `fps_metrics.h:59-64`).
     - **Percentiles (`0.01` = 1%, `0.001` = 0.1%, `0.97` = 97%):** `idx = val * sorted_values.size() - 1; value = 1000.f / sorted_values[idx]` (`fps_metrics.h:81-85`).
   - **Important semantic detail:** MangoHud's "1% low" and "0.1% low" are **single-frame percentile cutoffs** (the 1% / 0.1% slowest frame time converted to FPS), **not** the average of the slowest 1% / 0.1% of frames (unlike some benchmark tools that distinguish "1% low average" from "99th/99.9th percentile").
   - Note also a minor race window in `reset_metrics()` (`fps_metrics.h:150-155`): `while (run){}` busy-waits without holding `mtx`, and `run` / `resetting` are plain `bool`s rather than `std::atomic<bool>`.

3. **Hardware collectors (Linux):**
   - **Polling constants (`src/gpu_metrics_util.h:46-48`):** `METRICS_UPDATE_PERIOD_MS = 500`, `METRICS_POLLING_PERIOD_MS = 25`, `METRICS_SAMPLE_COUNT = 20` (40 Hz background polling averaged over 500 ms).
   - **CPU (`src/cpu.cpp`):** Reads `/proc/stat` for utilization (`cpu.cpp:25`, `39-99`), `/sys/devices/system/cpu/cpu*/cpufreq/scaling_cur_freq` for clocks (`cpu.cpp:260`), `/sys/class/thermal/` and `/sys/class/hwmon/` for temps (`cpu.cpp:614`, `674`), and multiple power sources: RAPL, `k10temp`, `zenpower`, `zenergy`, `amdgpu` APU power, `xgene`, and `/run/power-monitor/power/cores_total` (`deckard`) (`cpu.cpp:460-550`).
   - **Memory (`src/memory.cpp`):** Reads `/proc/meminfo` (system RAM/swap, `memory.cpp:21-38`), `/proc/<pid>/statm` (process RSS/virt/shared, `memory.cpp:71-109`), `/sys/fs/cgroup/.../memory.stat` (`anon + shmem`, `memory.cpp:139-169`), and `spd5118` hwmon for DDR5 RAM temps (`memory.cpp:40-69`).
   - **NVIDIA (`src/nvidia.cpp`):** Background thread `mangohud-nvidia`. Uses NVML (`nvmlDeviceGetUtilizationRates` every 25 ms; temp/VRAM/clocks/power/fan/process VRAM cached at 500 ms, `nvidia.cpp:89-165`), plus `nvmlDeviceGetCurrentClocksThrottleReasons` (`nvidia.cpp:168-179`). Fallback to XNVCtrl on X11 when NVML is absent (`nvidia.cpp:183-247`).
   - **AMD (`src/amdgpu.cpp`):** Background thread `mangohud-amdgpu`. Parses binary sysfs `gpu_metrics` tables (`v1.3` desktop GPUs, `v2.1`–`v2.3` APUs, `v3.0` APUs, `amdgpu.cpp:16-250`), plus sysfs/hwmon nodes (`gpu_busy_percent`, `mem_info_vram_used`, `mem_info_gtt_used`, `temp*_input`, `freq*_input`, `power1_average`/`power1_input`, `power1_cap` only if enabled to avoid GPU hangs, `amdgpu.cpp:427-433`, `528-555`), and DRM `fdinfo` for per-process VRAM (`amdgpu.cpp:310`). Sleeps `100 ms` when `no_display` and not logging (`amdgpu.cpp:378-383`).
   - **Intel / ARM / Qualcomm (`src/gpu.h:45-49`, `src/gpu_fdinfo.cpp`):** Background thread `mangohud-gpufd` polling every 500 ms via DRM `fdinfo` for `i915`, `xe`, `panfrost`, `panthor`, `msm_dpu`, and `msm_drm`.

4. **CSV logging (`src/logging.cpp:1-438`):**
   - Columns: `fps,frametime,cpu_load,cpu_power,gpu_load,cpu_temp,gpu_temp,gpu_core_clock,gpu_mem_clock,gpu_vram_used,gpu_power,ram_used,swap_used,process_rss,cpu_mhz,elapsed` (ns), preceded by a system-info header (`os,cpu,gpu,ram,kernel,driver,cpuscheduler`).
   - Also writes `<name>_summary.csv` with `0.1% Min FPS, 1% Min FPS, 97% Percentile FPS, Average FPS`, plus averages and peaks (`logging.cpp:69-169`).
   - Default `log_interval = 0` (`src/overlay_params.cpp:926`), meaning **`record_frame()` writes synchronously on the present thread every frame** (`logging.cpp:365-380`) AND **`write_sample()` calls `m_output_file.flush()` on every single sample** (`logging.cpp:259`). Setting `log_interval > 0` moves writes to the `mangohud-log` thread.
   - **Privacy/security note:** `upload_file()` / `upload_files()` (`logging.cpp:38-55`) shell out to `curl` posting logs to `https://flightlessmango.com/logs` with hardcoded `log[game_id]=26506` and `log[user_id]=176`, then call `xdg-open`.

---

## 6. CPU, GPU, VRAM, and RAM Cost

### Facts (from source inspection)
- **Thread count per game process (legacy):** Up to 5+ background threads inside the game process itself: `mangohud-hwinfo`, `mangohud-fpsmet`, GPU collector (`mangohud-nvidia`, `mangohud-amdgpu`, or `mangohud-gpufd`), `mangohud-log` (when `log_interval > 0`), plus config-watcher (`notify_thread`).
- **Controlled benchmark numbers:** **Unmeasured.** Neither the cloned repository nor Phoronix / primary benchmark sources surfaced in search contain a reproducible, controlled A/B measurement table (baseline vs MangoHud, with hardware/game/version/sample count) for exact CPU%, GPU%, VRAM MiB, or RAM MiB cost.
- **Architectural cost drivers directly visible in code:**
  - In-process `fread`/`fopen` polling of `/sys/bus/pci/devices/.../gpu_metrics` every **25 ms (40 Hz)** (`src/amdgpu.cpp:19`, `src/gpu_metrics_util.h:47`), plus `nvmlDeviceGetUtilizationRates` every **25 ms** (`src/nvidia.cpp:89`, `268`).
  - `std::vector::erase(begin())` every frame on `frametime_data` (200 floats), `Throttling::power`/`thermal` (200 floats each), and `fpsMetrics::frametimes` (up to 10,000 floats once saturated — ~40 KB `memmove` per frame).
  - Synchronous `m_output_file.flush()` on every logged frame when `log_interval = 0` (`src/logging.cpp:259`).
  - Per-frame Vulkan `MapMemory`/`FlushMappedMemoryRanges`/`UnmapMemory` for vertex and index buffers (`src/vulkan.cpp:968-992`).
  - Duplicate font atlas/pipeline/command-pool allocations per `VkSwapchainKHR` (`struct swapchain_data`, `src/vulkan.cpp:154-194`).

### Estimates (secondary reports — NOT primary verified benchmarks)
- Community discussions and GitHub issue threads commonly report **<1%–2% FPS overhead** in typical 60–300 FPS games (often within run-to-run noise), rising noticeably only in uncapped synthetic tests running at thousands of FPS (e.g. `vkcube`/`glxgears`), with **~10–30 MB RAM** and **<15–20 MB VRAM** estimates. Treat these as rough community estimates, **not** verified lab measurements.
- Several `flightlessmango/MangoHud` GitHub issues report micro-stutter tied to specific GPU sensor polling (e.g. clocks/power sensors) and elevated CPU usage in `mangoapp` under VRR on certain setups.

---

## 7. Latency Cost

### Facts (architectural analysis from code)
- **Overlay pass itself (when enabled, no FPS limit):**
  - Renders inside `overlay_QueuePresentKHR` *after* the game finishes its frame and *before* forwarding `vkQueuePresentKHR` (`src/vulkan.cpp:1762-1786`).
  - Uses full-stage barriers (`VK_PIPELINE_STAGE_ALL_GRAPHICS_BIT` and `VK_PIPELINE_STAGE_ALL_COMMANDS_BIT`, `src/vulkan.cpp:937-938`, `1114`, `1132`), serializing overlay draw after all prior queued commands on `present_queue`.
  - On multi-queue engines where the present queue lacks graphics support and no wait semaphore is passed, adds an extra `vkQueueSubmit` round-trip (`cross_engine_semaphore`, `src/vulkan.cpp:1113-1126`).
  - **No controlled millisecond measurement** of overlay-only latency (e.g. Reflex/PCLAT/high-speed camera) was found in primary sources: **Unmeasured.**
- **Frame limiter latency (`fps_limit`):**
  - **Legacy `fps_limit_method = late` (default):** sleeps right after `vkQueuePresentKHR` / `SwapBuffers` (`src/vulkan.cpp:1788-1789`, `src/fps_limiter.h:59-67`), keeping input sampling closer to the next frame's start than `early`, though it cannot shorten GPU queue depth by itself.
  - **Pure `sleep_for` without spin-wait:** avoids burning a CPU core, but introduces OS timer-slack wakeup jitter (and legacy unsmoothed `overhead = over` can overshoot/oscillate).
  - **`mangohud-next` limiter:** sleeps at image **acquire** time with smoothed EMA overhead (`1/16`, capped at `min(interval/20, 100 us)`), which aligns better with swapchain backpressure.
- **Secondary / community reports (Estimate):** High-speed camera testing on Steam Deck games (e.g., *The Witcher 3* at 30 FPS, discussed across Steam/GitHub Gamescope issues and community guides) reports that Gamescope's compositor frame limiter adds substantial latency (often tens of milliseconds more than in-game caps — secondary reports cite ~80 ms in-game vs ~150–195 ms Gamescope at 30 FPS), while MangoHud's limiter typically sits lower than Gamescope's compositor cap but still trails engine-internal limiters or `DXVK_FRAME_RATE` + `DXVK_MAX_FRAME_LATENCY=1` in pacing consistency. Verify with direct hardware measurement before quoting specific ms values in GPB specs.

---

## 8. Strengths & Weaknesses

### Strengths (Facts & Opinions)
- **Fact:** Battle-tested, MIT-licensed, open-source C/C++ codebase covering Vulkan, GLX, EGL, Wayland, X11, NVIDIA (NVML/XNVCtrl), AMD (`gpu_metrics` v1.3–v3.0 + hwmon + fdinfo), Intel (`i915`/`xe`), and ARM/Qualcomm GPUs (`panfrost`/`panthor`/`msm`).
- **Fact:** Explicit `mangohud-next` server/client architecture already emerging upstream to solve in-process polling overhead and unify IPC/JSON metric export.
- **Fact:** Respects existing ImGui contexts, protected swapchains, and zink fallback; provides rich CSV + summary reporting and `blacklist` support.
- **Opinion:** Very clean minimal exported symbol table (`mangohud.version`) and zero always-on heavy runtime dependency (no Electron/Chromium/Python runtime in the hot path).

### Weaknesses (Facts & Opinions)
- **Fact — Anti-cheat & hooking risk:**
  - `LD_PRELOAD` + `dlsym()` interception (`src/gl/shim.c`) is intrusive and already needs a hardcoded `DISABLE_LD_PRELOAD` list for `cs2.sh` and `RiseOfTheTombRaider.sh` (`bin/mangohud.in:13-16`).
  - Exposes image-quality/rendering overrides (`af`, `picmip`, `bicubic` — `src/overlay_params.h:357-358`, `README.md:315`, `322`) that are inappropriate for competitive multiplayer games and have community warnings against use with VAC/EAC/BattlEye.
  - While standard Vulkan implicit layers are broadly tolerated on Linux/SteamOS today (VAC/Proton EAC/BattlEye), any in-process DLL/layer injection carries nonzero policy risk if an anti-cheat tightens integrity checks.
- **Fact — Linux-only in practice:** `src/win/` is incomplete scaffolding (D3D11/D3D12 disabled in `meson.build:245-248`); no macOS/Metal support.
- **Fact — In-process polling & hot-path inefficiencies:** 40 Hz polling threads inside the game process, `std::vector::erase(begin())` every frame (including up to 10,000 floats in `fpsMetrics`), `fopen`/`fclose` on `gpu_metrics` 40×/s in `amdgpu.cpp:19`, synchronous CSV `flush()` per frame when `log_interval = 0`, and `ALL_COMMANDS_BIT` / `ALL_GRAPHICS_BIT` barriers in Vulkan.
- **Fact — Real bugs/rough edges found:** `inject_glx.cpp:249` calls `fps_limiter->limit(true)` instead of `false` after `glXSwapBuffersMscOML`; `fps_metrics.h:150-155` busy-waits on a non-atomic `bool run`; `logging.cpp:39` hardcodes `flightlessmango.com` upload IDs; `mangohudctl` SysV IPC doesn't work with the main Vulkan/GL layer (`src/meson.build:326`).
- **Fact — Hardcoded `mangohud-next` complexity:** Pulls 10+ Vulkan external memory/sync/present extensions onto every game's `VkDevice` (`mangohud-next/client/layer.cpp:74-89`).

---

## 9. Concrete Ways GPB Can Improve on MangoHud

*(Opinions grounded in the verified code facts above; respects MIT license terms and anti-cheat safety.)*

1. **Out-of-process telemetry by default (never inside the game hot path):**
   - Adopt the core lesson of `mangohud-next` *from day one*: run CPU/GPU/RAM/power collectors in a lightweight GPB daemon (or on-demand collector) and read **zero** `/proc`/`/sys`/NVML files inside a game's render/present thread.
   - On Windows, prefer **out-of-process ETW / PresentMon** rather than DLL injection (`src/win/`'s Kiero/MinHook approach), keeping zero anti-cheat footprint.
2. **Strict anti-cheat-safe defaults:**
   - **Never** ship `LD_PRELOAD` + `dlsym` overrides by default for protected/multiplayer games, and **never** include LOD/mip/anisotropy/texture-filtering overrides (`picmip`, `af`, `bicubic`) in GPB's overlay or optimizer.
   - Offer an **external / no-injection monitoring mode** as the default; treat Vulkan implicit layer opt-in strictly as an explicit per-game user choice with clear anti-cheat compatibility labeling.
3. **Zero-allocation, cache-friendly frame tracking:**
   - Replace `std::vector::erase(begin())` with fixed-size **ring buffers** (for frametime graph, throttling history, and 10k-sample percentile window) and compute `min`/`max` incrementally or on the display refresh tick (e.g., 2–4 Hz), not every frame.
   - Fix percentile labeling explicitly: report both **99th/99.9th percentile FPS** (MangoHud's formula) and **true 1%/0.1% low average** if shown, so users aren't confused.
   - Use **buffered asynchronous binary/CSV logging** (flush on a timer or 64 KB batch, never `fflush()` per frame on the present thread) and **no hardcoded third-party upload endpoints**.
4. **Lower-overhead Vulkan presentation & smarter frame pacing:**
   - Use tighter Vulkan pipeline stage masks (e.g., `COLOR_ATTACHMENT_OUTPUT_BIT` / `FRAGMENT_SHADER_BIT` instead of `ALL_COMMANDS_BIT` / `ALL_GRAPHICS_BIT`) and persistent mapped staging/vertex buffers (avoid per-frame `vkMapMemory`/`vkUnmapMemory`).
   - Use **acquire-time pacing with EMA-smoothed sleep overhead** (like `mangohud-next/client/frame_limiter.h`) plus an optional short hybrid spin-wait (e.g., final 100–250 µs configurable for users who prioritize pacing over CPU wakeups) — and document clearly that **in-game or DXVK/VKD3D limiters** remain lowest-latency when available.
5. **Single, unified IPC & config schema:**
   - Don't split control across Unix sockets (`:cmd=param;`), SysV `msgget`, and D-Bus. Use one local, authenticated IPC channel (e.g., Unix socket on Linux/macOS, named pipe on Windows) with a single versioned config schema (no silent reload surprises or undocumented env-var precedence wars).
6. **Adaptive sensor polling:**
   - Keep persistent open file descriptors for `gpu_metrics` (instead of `fopen`/`fclose` 40×/s), pause/backoff polling cleanly when the HUD is hidden and logging is off, and avoid reading hazardous sysfs nodes (like AMD `power1_cap` on older GPUs) unless explicitly requested — carrying over MangoHud's hard-won safety guard (`src/amdgpu.cpp:428-431`).
7. **License compliance:**
   - MangoHud is **MIT** (`LICENSE:1-21`). If GPB reuses any snippet, constant quirk (e.g. RDNA3 hotspot bit quirk or `gpu_metrics` struct layout), or algorithm directly, preserve the exact `Copyright (c) 2020 flightlessmango` MIT notice in a third-party notices file. Prefer clean-room implementations tailored to GPB's cross-platform architecture.

---

## 10. Primary Sources & Access Date

All repository citations verified directly against `flightlessmango/MangoHud` commit `bfb68085df9f11341284360d946697f88dd2c50c` (`2026-12-28`, accessed `2026-12-29`):

- Repo root & license: `https://github.com/flightlessmango/MangoHud/blob/bfb68085df9f11341284360d946697f88dd2c50c/LICENSE`
- Build config: `https://github.com/flightlessmango/MangoHud/blob/bfb68085df9f11341284360d946697f88dd2c50c/meson.build` and `src/meson.build`
- Launcher & implicit layer: `bin/mangohud.in`, `src/mangohud.json.in`, `src/mangohud.version`
- Vulkan layer: `src/vulkan.cpp`
- OpenGL/GLX/EGL hooks: `src/gl/shim.c`, `src/gl/inject_glx.cpp`, `src/gl/inject_egl.cpp`, `src/gl/gl_hud.cpp`
- Core overlay, limiter, metrics, logging, IPC, blacklist: `src/overlay.cpp`, `src/overlay_params.h`, `src/overlay_params.cpp`, `src/fps_limiter.h`, `src/fps_metrics.h`, `src/logging.cpp`, `src/control.cpp`, `src/blacklist.cpp`, `src/app/main.cpp`, `src/app/control.c`
- Hardware collectors: `src/gpu.h`, `src/gpu.cpp`, `src/gpu_metrics_util.h`, `src/amdgpu.cpp`, `src/nvidia.cpp`, `src/gpu_fdinfo.cpp`, `src/cpu.cpp`, `src/memory.cpp`
- Windows scaffolding: `src/win/main.cpp`, `src/win/dxgi.cpp`
- `mangohud-next`: `mangohud-next/README.md`, `mangohud-next/server/README.md`, `mangohud-next/client/layer.cpp`, `mangohud-next/client/frame_limiter.h`, `mangohud-next/client/mangohud.json.in`, `mangohud-next/server/metrics/metrics.h`
- Upstream issues / secondary discussions referenced qualitatively (not as lab benchmarks): `https://github.com/flightlessmango/MangoHud/issues` (accessed `2026-12-29` via web search).

---

### Tool Study: steamtimizer

# Real-Code Study: `Steamtimizer`

- **Study Date:** 2026-12-29
- **Primary Source Repository:** [`CyrixJD115/Steamtimizer`](https://github.com/CyrixJD115/Steamtimizer) (cloned shallowly to `study/Steamtimizer`)
- **Commit Studied:** `81a79ef9f7bbaa541789caf27165dab2f95a81c2` — committed `2026-12-11T23:55:56-06:00` by `CyrixJD115` (`"Windows: recognize the launcher behind a backslash path; tests pass there"`)
- **Discovery Note:** Exact-name web search (`search_web`) returned no indexed results for `"Steamtimizer"` because the repository is newly created (`2026-12-08`), has `0` stars, `0` forks, and `0` published releases/tags as of `2026-12-29`. It was located via the public GitHub REST Search API (`https://api.github.com/search/repositories?q=Steamtimizer`, accessed `2026-12-29`), which returned exactly 1 matching repository (`CyrixJD115/Steamtimizer`).
- **Workspace Language & Size:** Rust (`edition = "2024"`, workspace version `0.1.0`), 2 crates (`steamtimizer-core`, `steamtimizer`), 28 `.rs` files totaling **7,275 lines** (including unit tests and GUI code).

> **Evidence Labels:** Throughout this document, claims are explicitly separated into **Facts** (verified directly from source code, `LICENSE`, repository metadata, or cited primary URLs), **Estimates** (analytical engineering assessments without direct benchmark measurements), and **Opinions** (design judgments and recommendations for GPB).

---

## 1. What It Does & Exact License

### Facts
- **Purpose:** Steamtimizer is an unofficial, Linux-first desktop GUI (built with `iced 0.14`) and CLI (`clap 4.6`) manager for per-game Vulkan frame generation and launch tuning across Steam libraries (`README.md`, `app/steamtimizer/Cargo.toml`). It orchestrates external tools rather than implementing frame generation, upscaling, or overlays itself:
  - **Frame generation engines:**
    - `lsfg-vk` (via user's own paid Steam copy of Lossless Scaling, App ID `993090`, using its `lsfg-vk` beta branch for `lsfg-vk` 2.x)
    - `OpenFG` ([`sky-is-green/openfg`](https://github.com/sky-is-green/openfg), MIT, created `2026-10-30`, pushed `2026-12-29`, 5 stars) — 2x–4x, built from source via CMake/Ninja
    - `FrameFlux` ([`Project-BIG-official/FrameFlux`](https://github.com/Project-BIG-official/FrameFlux), LGPL-2.1, created `2026-09-06`, pushed `2026-09-17`, 3 stars) — 2x–6x, prebuilt x86-64-v2/v3/v4 binary downloaded from GitHub releases
  - **Launch-wrapper tooling (optional per-game):** `gamescope` (upscaling/FSR/NIS/SGSR/linear/nearest/pixel, fit, sharpness, cursor lock, VRR, HDR), `DXVK_FRAME_RATE` / `VKD3D_FRAME_RATE` / MangoHud frame caps, `MangoHud` overlay (both standard and explicit-layer mode below `lsfg-vk`), Feral `gamemoderun`, PRIME/DRI discrete GPU offload, Proton env toggles (`PROTON_USE_NTSYNC`, `PROTON_USE_WOW64`, `PROTON_ENABLE_WAYLAND`, `DXVK_HDR` / `PROTON_ENABLE_HDR`), and custom env vars / args (`app/core/src/launch.rs`).
- **Platform Support:** Linux is supported (packaged as an AppImage via `app/packaging/make-appimage.sh`). Windows builds are explicitly marked **EXPERIMENTAL** (`README.md`, `app/steamtimizer/src/main.rs:6-7`, `.github/workflows/release.yml`): Windows can scan Steam libraries and display games, but frame generation layers and the launcher shell script are Linux-only.
- **Sibling Project:** Comments in `app/core/src/fglayers.rs:16`, `app/core/src/vdf.rs:1`, and `app/core/src/steamcfg.rs:63` indicate shared code/format with [`CyrixJD115/Arktimizer`](https://github.com/CyrixJD115/Arktimizer) (`GPL-3.0`, created `2026-12-05`, pushed `2026-12-12`, 0 stars, accessed `2026-12-29`).
- **Exact License:** `GPL-3.0-only` (`app/Cargo.toml:8`). The repository `LICENSE` file (674 lines) is the verbatim GNU General Public License Version 3, 29 June 2007, with no additional exceptions or addenda. Key opening excerpt from `LICENSE`:
  > `GNU GENERAL PUBLIC LICENSE`  
  > `Version 3, 29 June 2007`  
  > `Copyright (C) 2007 Free Software Foundation, Inc. <https://fsf.org/>`  
  > `Everyone is permitted to copy and distribute verbatim copies of this license document, but changing it is not allowed.`
- **Third-Party License Boundaries (stated in `README.md`):** Steamtimizer does not bundle `lsfg-vk`, Lossless Scaling, `OpenFG`, `FrameFlux`, `gamescope`, or `MangoHud`. `OpenFG` and `FrameFlux` are downloaded from their upstream GitHub repositories when the user explicitly clicks Install.
- **Release Status:** As of `2026-12-29`, `CyrixJD115/Steamtimizer` has **0** GitHub releases and **0** git tags (queried via GitHub REST API). CI builds Linux AppImage (on `ubuntu-22.04`) and Windows portable `.exe` (on `windows-latest`) on push (`.github/workflows/ci.yml`).
- **Network & Telemetry:** Source-wide scan of all `.rs` files found **zero** telemetry, analytics, or background update-check calls. The only network code is `curl` invocation inside `app/core/src/fglayers.rs:282-304` (HTTPS-only with `--proto =https --proto-redir =https`), triggered solely on user-initiated `OpenFG`/`FrameFlux` install or update.

### Legal Reuse Note for GPB
- **Fact:** Because Steamtimizer is `GPL-3.0-only`, copying its Rust source code directly into GPB requires GPB to be distributed under a GPL-3.0-compatible copyleft license. If GPB chooses MIT, Apache-2.0, BSD, or proprietary licensing, GPB **must not** copy code from Steamtimizer (clean-room reimplementation of ideas/formats only, or separate GPL-compatible licensing).

---

## 2. Internal Architecture & Real Modules/Files

### Facts
Two-crate Cargo workspace (`app/Cargo.toml`):
- **Release profile:** `lto = "thin"`, `strip = true`, `codegen-units = 4`.
- **Dependencies:** `steamtimizer-core` uses only `anyhow`, `toml_edit`, `serde`, `toml`, `serde_json`, `sha2` (zero async runtime, zero HTTP crate — shells out to `curl`, `tar`, `cmake`, `vulkaninfo`, `kscreen-doctor`, `hyprctl`, `xrandr`, `lsfg-vk-cli`, `tasklist`). The `steamtimizer` binary adds `clap`, `iced` (`tokio`, `image`, `advanced`), `png`, `image` (header dimensions only), `libc`, and `winresource` (build-dep).

#### Core Crate (`app/core/src/`, `steamtimizer-core`)
| File | Lines | Key Symbols & Role |
|---|---:|---|
| `lib.rs` | 24 | Crate doc explaining implicit-layer + optional-launcher architecture; re-exports 11 modules. |
| `steam.rs` | 245 | `steam_roots()`, `libraries()`, `is_tool()`, `read_manifest()`, `scan()`, `cover()`, `lossless_dll()`, `running_appids()`. Scans native/symlink/Flatpak Steam roots (and `Program Files` on Windows); filters runtimes/Proton/tools (`LOSSLESS_SCALING = 993_090`). Reads `/proc/<pid>/environ` for `SteamAppId=` to detect running games. |
| `vdf.rs` | 114 | `Vdf`, `parse_vdf()`, `Tokens`. Read-only Valve KeyValues (VDF/ACF) text parser. |
| `lsfg.rs` | 467 | `Settings`, `Preset`, `PRESETS` (`Quality`, `Balanced`, `Smooth`, `Max FPS`), `Profile`, `Config`, `SaveReport`, `validate()`, `backups()`. Edits `lsfg-vk` v2 `conf.toml` via `toml_edit` preserving comments/other profiles; matches games by `SteamAppId`; validates with `lsfg-vk-cli validate -c`; writes atomically (`.conf.toml.steamtimizer-tmp` + `fs::rename`) with session backup in `$XDG_STATE_HOME/steamtimizer/backups/`. Keeps at least 1 `[[profile]]` because `lsfg-vk` rejects empty configs. |
| `launch.rs` | 683 | `Filter`, `Fit`, `Scaling`, `RENDER_STEPS`, `Cap`, `Engine` (`Lsfg`, `OpenFg`, `FrameFlux`), `OpenFg`, `Hud`, `Launch`, `Store`, `Ctx`, `Plan`, `offload_env()`, `cap_fps()`, `plan()`. Persists per-game settings in `~/.config/steamtimizer/games.toml`. Builds env vars and `argv` (`gamemoderun`, `gamescope ... --`, `%command%`, extra args). Sets `DISABLE_LSFGVK=1` when another engine is active and `ENABLE_GAMESCOPE_WSI=0` when gamescope + `lsfg-vk` + non-HDR. |
| `fglayers.rs` | 734 | `Tool`, `Record`, `State` (`Missing`/`Managed`/`External`), `state()`, `cpu_level()`, `build_tools_missing()`, `build_tools_hint()`, `install()`, `install_frameflux()`, `install_openfg()`, `uninstall()`. Installs layers user-locally into `~/.local/share/fg-layers/<tool>/` + registers JSON manifest in `~/.local/share/vulkan/implicit_layer.d/` (no root). Picks x86-64-v2/v3/v4 asset for FrameFlux and verifies GitHub SHA-256 `digest` before extraction; builds OpenFG from newest `main` commit tarball via CMake+Ninja. Leaves externally installed layers untouched. |
| `mangohud.rs` | 244 | `LAYERS`, `TOGGLE_KEY`, `Layout`, `Position`, `config_path()`, `limiter()`, `config_text()`, `write_config()`, `env()`, `steam_line()`. Writes isolated per-game `~/.config/steamtimizer/mangohud/<appid>.conf` (never edits user `MangoHud.conf`). Uses `VK_INSTANCE_LAYERS=VK_LAYER_MANGOHUD_overlay_x86_64:VK_LAYER_MANGOHUD_overlay_x86` for `Hud::Output` mode so MangoHud loads *below* implicit `lsfg-vk` and counts generated frames (labeled `FG`). |
| `steamcfg.rs` | 524 | `launcher_path()`, `is_launcher()`, `self_exe()`, `write_launcher()`, `LaunchLine`, `shell_words()`, `argv_words()`, `steam_running()`, `localconfigs()`, `find_app()`, `all_options()`, `read_options()`, `write_options()`, `set_launcher()`, `line_with_launcher()`. Position-aware VDF span editor modifying only `UserLocalConfigStore.Software.Valve.Steam.apps.<appid>.LaunchOptions` when Steam is closed, with backup + read-back verification + atomic rename. Generates `#!/bin/sh` wrapper `steamtimizer-launch` calling `$ST run -- "$@"`, falling back to `exec "$@"` if binary disappears. |
| `detect.rs` | 274 | `Display`, `Gpu`, `Tools`, `Status`, `detect()`, `display()`, `gpus()`, `base_fps()`. Detects `lsfg-vk` manifest & CLI version (`lsfg-vk-cli healthcheck`), Lossless Scaling DLL & beta branch (`BetaKey`), display mode via `kscreen-doctor` → `hyprctl` → `xrandr`, GPUs via `vulkaninfo --summary`, and `gamescope`/`mangohud`/`gamemoderun` on `PATH`. |
| `bench.rs` | 75 | `Run`, `Result_`, `parse()`, `run()`. Shells out to `lsfg-vk-cli benchmark` and parses `Base FPS` and `Output FPS`. |
| `diag.rs` | 127 | `LaunchRecord`, `begin_launch()`, `last_launch()`, `all_launches()`, `LsfgReport`, `parse_log()`, `lsfg_report()`. Writes `logs/<appid>.launch.toml`, deletes prior `logs/<appid>.lsfg.log`, and parses `lsfg-vk` log lines (`Loaded lsfg-vk layer version`, `Using profile with name`, `Multiplier:`, live reloads, `[ERROR]`/`[WARN]`). |
| `util.rs` | 91 | `home()`, `xdg()`, `open()`, `lsfg_config_path()`, `config_dir()`, `data_dir()`, `state_dir()`, `backup_dir()`, `now_secs()`, `human_size()`, `ago()`, `ago_short()`. |

#### Binary Crate (`app/steamtimizer/src/`)
| File | Lines | Role |
|---|---:|---|
| `main.rs` | 67 | Dispatches GUI (default), `Cmd::Run` (launcher entry), or CLI; restores `SIGPIPE` on Unix; `AttachConsole` on Windows. |
| `run.rs` | 92 | `status()`, `build()`, `run()`, `exec()`. Invoked by `steamtimizer-launch`: reads `SteamAppId`, builds `Plan`, writes MangoHud config + launch record, replaces itself via Unix `CommandExt::exec()` so Steam tracks the game process directly. On any error or exec failure, falls back to launching original `cmd` unchanged. |
| `cli.rs` | 491 | Subcommands: `gui`, `run`, `launcher`, `mangohud`, `bench`, `log`, `status`, `engines`, `install`, `uninstall`, `list`, `on`, `off`. |
| `gui/mod.rs` | 501 | `App` state, `Message`, `Page` (`Games`, `Bench`, `Activity`, `Guide`, `Settings`), `Tab` (`FrameGen`, `Launch`, `Status`), 2-second `iced::time::every` polling subscription (mtime check on `conf.toml`, `refresh_running()`, `steam_running()`). |
| `gui/update.rs` | 618 | All state mutations, background threads for `bench::run` and `fglayers::install`/`uninstall`, `Message::Undo` (restores `lsfg-vk` `conf.toml` only). |
| `gui/tab_fg.rs`, `tab_launch.rs`, `tab_status.rs`, `games.rs`, `bench.rs`, `activity.rs`, `guide.rs`, `settings.rs`, `style.rs`, `widgets.rs` | 1,890 total | UI views (`iced`), including automated screenshot capture (`--screenshot`) and `LSFGVK` pipeline diagram in `guide.rs`. |

- **Data Flow (Launch Path):**
  1. **Implicit-only path (`lsfg-vk`):** Steam launches game with `SteamAppId` set → Vulkan loader loads implicit `lsfg-vk` layer → `lsfg-vk` matches `active_in = ["<appid>"]` in `~/.config/lsfg-vk/conf.toml` → watches file for live reload of `multiplier`, `flow_scale`, `performance_mode`.
  2. **Launcher path (OpenFG, FrameFlux, gamescope, caps, MangoHud, GameMode, GPU offload, Proton env):** Steam runs `steamtimizer-launch %command%` → `exec "$ST" run -- %command%` → `run::build()` creates `Plan` → `diag::begin_launch()` writes record & clears old log → `exec()` replaces process with `[gamemoderun] [gamescope ... --] <game> [args]` and merged env vars.

---

## 3. How It Hooks Into Games / Steam / OS

### Facts
- **No direct DLL injection, memory patching, or process attachment:** Stated in `app/core/src/lib.rs:11` and verified across all 28 `.rs` files (no `ptrace`, `LD_PRELOAD` written by Steamtimizer itself, `WriteProcessMemory`, or driver patching). Note: `gamemoderun` internally uses `LD_PRELOAD` for `libgamemodeauto`, and `lsfg-vk`/`OpenFG`/`FrameFlux`/`MangoHud` are Vulkan layers that *do* run inside the game's Vulkan process space.
- **Vulkan Implicit Layer Registration:**
  - `lsfg-vk` is assumed pre-installed in system or user `vulkan/implicit_layer.d/`.
  - `OpenFG` (`VK_LAYER_OPENFG_frame_generation`) and `FrameFlux` (`VK_LAYER_PROJECTBIG_FrameFlux`) are installed by `fglayers.rs` into `~/.local/share/vulkan/implicit_layer.d/` as `"type": "GLOBAL"` implicit layers controlled via env vars (`OPENFG_ENABLE=1` / `DISABLE_OPENFG=1`; `ENABLE_FRAMEFLUX=1` / `DISABLE_FRAMEFLUX=1`).
- **Vulkan Explicit Layer Reordering Trick (`mangohud.rs:4-8`):** For `Hud::Output` ("All frames"), Steamtimizer sets `VK_INSTANCE_LAYERS=VK_LAYER_MANGOHUD_overlay_x86_64:VK_LAYER_MANGOHUD_overlay_x86` *instead* of `MANGOHUD=1`. Because the Vulkan loader places explicitly named layers *below* implicit layers, MangoHud sits between `lsfg-vk` and the ICD driver, counting generated frames. Source cites [MangoHud issue #1732](https://github.com/flightlessmango/MangoHud/issues/1732) (`"Feature request: Display generated / “fake” frames"`, open, created `2025-06-24`, verified via GitHub API `2026-12-29`).
- **Steam Integration:**
  - Reads `libraryfolders.vdf`, `appmanifest_<appid>.acf`, `compatdata/<appid>`, and `appcache/librarycache/<appid>/` (read-only).
  - Writes `userdata/<account>/config/localconfig.vdf` (`LaunchOptions` only) **exclusively** when `steam_running()` returns `false`, after backing up the file to `backups/localconfig-<account>-<ts>.vdf` and verifying read-back equality.
- **Running Process Detection:**
  - Linux `steam::running_appids()` iterates every `/proc/<pid>/environ` looking for `SteamAppId=`.
  - Linux `steamcfg::steam_running()` iterates every `/proc/<pid>/comm` matching `steam` or `steamwebhelper`.
  - Windows `steamcfg::steam_running()` spawns `tasklist /FI "IMAGENAME eq steam.exe" /NH`.
- **Anti-Cheat Interaction:** Steamtimizer contains **no** automated anti-cheat detection, allowlist, or automatic blocking. The only mention in the entire codebase is one UI hint (`app/steamtimizer/src/gui/tab_fg.rs:146`): `"Online games with anti-cheat: a layer runs inside the game. Try single player first."` Note that `fglayers.rs` registers OpenFG and FrameFlux as global implicit Vulkan layers offered to every Vulkan game launched on the system (even though inactive unless env vars are set).

---

## 4. How It Captures and Presents Frames

### Facts
- **Steamtimizer itself: N/A.** It has no swapchain hooks, capture APIs, shaders, optical flow, or frame presentation pipeline.
- **Delegated Frame Capture/Presentation:** All frame interception, optical flow, interpolation, scaling, and presentation are delegated to external components:
  - Frame generation: `lsfg-vk`, `OpenFG`, or `FrameFlux` (Vulkan implicit layers).
  - Scaling/composition/HDR/VRR/cursor lock: `gamescope` (nested Wayland micro-compositor invoked with `-W/-H`, `-w/-h`, `-r`, `-F <filter>`, `-S <fit>`, `--sharpness <0..20>`, `-f`, `--force-grab-cursor`, `--adaptive-sync`, `--hdr-enabled`, `--mangoapp`). Note the inverted sharpness mapping in `launch.rs:529`: `20 - s.sharpness.min(100) / 5` (`0` = sharpest, `20` = softest).
  - Under `gamescope` + `lsfg-vk` + HDR off, Steamtimizer sets `ENABLE_GAMESCOPE_WSI=0` because `lsfg-vk`'s FIFO V-Sync pacing conflicts with gamescope's WSI layer (`launch.rs:496`, warning at `544`).

---

## 5. How It Measures Performance

### Facts
- **No Built-In Game Telemetry / Frame-Time Capture:** Steamtimizer does **not** record frame times, 1%/0.1% lows, CPU/GPU busy, VRAM/RAM usage, temperatures, or latency during gameplay.
- **External Benchmark Wrapper (`bench.rs`):** Shells out to `lsfg-vk-cli benchmark -w <W> -h <H> -m <M> -f <flow> -t <secs> [-p] [-g <gpu>]` and regex-free parses `Base FPS :` and `Output FPS :`. The GUI "full test (~30 s)" sweeps `performance_mode = [false, true]` × `flow_scale = [1.0, 0.75, 0.5]` (6 × 3 s runs + startup overhead) and classifies headroom against `refresh / multiplier` (`>= 3x`: `"plenty of headroom"`, `>= 1.5x`: `"fine"`, `>= 1x`: `"tight: may cost game fps"`, `< 1x`: `"too slow for your screen"` in `app/steamtimizer/src/gui/bench.rs:34-40`).
  - *Scope Limit:* Only benchmarks `lsfg-vk` (synthetic standalone throughput); does **not** benchmark `OpenFG` or `FrameFlux`, nor end-to-end game FPS or GPU contention. (The numbers `486.99 fps` / `973.97 fps` in `app/core/src/bench.rs:69` are unit-test fixture text, **not** a real hardware benchmark.)
- **Launch Verification (`diag.rs`):** Checks whether `lsfg-vk` actually loaded by reading `LSFGVK_LOG_FILE` (`logs/<appid>.lsfg.log`), which `lsfg-vk` only creates after matching a profile. For `OpenFG` and `FrameFlux`, no log parser exists; Status only reports that the launcher set `OPENFG_ENABLE=1` or `ENABLE_FRAMEFLUX=1` (`app/steamtimizer/src/gui/tab_status.rs:75`).
- **In-Game Overlay:** Delegates all live FPS/frametime/hardware display to `MangoHud` (default `Right Shift + F12`).

---

## 6. CPU, GPU, VRAM, and RAM Cost

### Facts
- **Published/Measured Benchmarks for Steamtimizer Itself:** **Unmeasured.** Could not find any published CPU, GPU, VRAM, or RAM measurements for `CyrixJD115/Steamtimizer` (repo created `2026-12-08`, 0 releases, 0 stars, no benchmark docs).
- **Resident Process Behavior During Gameplay:**
  - Launcher mode (`steamtimizer-launch` → `steamtimizer run`) uses `CommandExt::exec()` on Unix (`app/steamtimizer/src/run.rs:80-82`), so **0** Steamtimizer processes remain running while the game runs. On Windows, `exec()` falls back to `c.status()` waiting for exit (`run.rs:87`).
  - The GUI window (`iced 0.14` + `wgpu`) only runs while open. While open, `App::tick()` polls every **2,000 ms** (`app/steamtimizer/src/gui/mod.rs:291`), executing `fs::metadata` on `conf.toml`, scanning every `/proc/<pid>/environ` (`steam::running_appids()`), scanning every `/proc/<pid>/comm` (`steamcfg::steam_running()`), and on `Activity`/`Status` tabs re-reading all `logs/*.launch.toml` files (`diag::all_launches()`).
- **One-Time Launch Latency Sources:** `run::build()` synchronously executes `kscreen-doctor` / `hyprctl` / `xrandr`, optionally `vulkaninfo --summary` (if `dgpu = true`), and checks `PATH` + `fglayers::state()` (scans all `implicit_layer.d/*.json` directories) before calling `exec()`.

### Estimates (Unmeasured — Architectural Analysis Only)
- **During gameplay (GUI closed):** CPU ~0%, GPU ~0%, VRAM 0 MB, RAM 0 MB from Steamtimizer itself (after `exec()`). All runtime cost belongs to the active Vulkan FG layer (`lsfg-vk` / `OpenFG` / `FrameFlux`), `gamescope`, and `MangoHud`.
- **While GUI is open:** Likely modest RAM (tens of MB, typical Rust `iced`/`wgpu` app plus decoded Steam cover textures loaded into `app.covers` in `app/steamtimizer/src/gui/mod.rs:384-394` — unbounded if a user has hundreds of games), plus minor periodic `/proc` CPU wakeups every 2 s (and `tasklist.exe` process spawn every 2 s on Windows, which is comparatively heavier!).
- **Game-launch startup delay:** Likely tens to a few hundred milliseconds due to subprocess spawns (`kscreen-doctor`/`xrandr`, `vulkaninfo` when `dgpu` is enabled), unmeasured.

---

## 7. Latency Cost

### Facts
- **Steamtimizer itself:** Does not sit in the frame presentation path once `exec()` hands control to the game; **0 ms** direct per-frame latency from Steamtimizer itself.
- **Delegated Frame Generation Latency:** Steamtimizer's own UI (`app/steamtimizer/src/gui/guide.rs:67`) honestly warns: *"It makes motion look smoother, not the game respond faster: it adds a little input delay. It suits slower games and controllers better than competitive shooters."* It also configures FIFO V-Sync pacing by default for `lsfg-vk` (`override_present_mode = true`, `app/core/src/lsfg.rs:45`) and caps base FPS to `refresh / multiplier` (`detect::base_fps()`), both of which govern frame queuing and end-to-end latency.
- **Measured End-to-End Latency for Steamtimizer / OpenFG / FrameFlux:** **Unmeasured** in this repository (no latency benchmark data or sources found in repo).

---

## 8. Strengths & Weaknesses

### Strengths (Facts & Supported Opinions)
- **Fact — Non-invasive, clean Rust architecture:** Zero background daemon needed during gameplay (`exec()` handoff on Unix); zero telemetry; small, readable 2-crate codebase with unit tests covering TOML editing, VDF span replacement, launch command generation, archive path traversal protection, CPU ISA level detection, and log parsing.
- **Fact — Thoughtful safety around config edits:** `toml_edit` preserves user comments and unrelated `lsfg-vk` profiles; validates via `lsfg-vk-cli validate` before atomic write; refuses to edit `localconfig.vdf` while Steam is running; verifies `LaunchOptions` read-back before atomic rename; fails open so a broken/removed launcher never prevents a game from starting.
- **Fact — Clever Vulkan layer ordering:** Correctly distinguishes implicit (`MANGOHUD=1`) vs explicit (`VK_INSTANCE_LAYERS=...`) MangoHud ordering so users can verify generated FPS vs real base FPS without modifying global `MangoHud.conf`.
- **Fact — Supply-chain checks on FrameFlux:** Enforces HTTPS-only `curl`, verifies GitHub asset SHA-256 `digest` before extracting, rejects archive `..` or absolute paths (`pick_member()`), and checks x86-64-v2/v3/v4 flags.
- **Fact — Honest user guidance:** Explicitly states frame generation adds input latency, recommends capping base FPS to `refresh / multiplier`, warns about `OpenFG`/`FrameFlux` immaturity and `gamescope` + HDR + `lsfg-vk` WSI conflicts.

### Weaknesses (Facts & Supported Opinions)
- **Fact — Incomplete Undo/Revert:** `Message::Undo` (`update.rs:503-523`) only restores `lsfg-vk`'s `conf.toml`. Backups of `localconfig.vdf` exist in `backups/` but have no UI undo button; `games.toml` and generated `mangohud/*.conf` have no backup/undo journal at all.
- **Fact — No Automated Anti-Cheat Protection:** Global implicit layers (`OpenFG`, `FrameFlux`) are registered for all Vulkan apps without an anti-cheat allowlist/denylist or automatic skip/warning per game; only a generic text hint exists.
- **Fact — Asymmetric Supply-Chain Verification for OpenFG:** `install_openfg()` (`fglayers.rs:559-587`) pulls the latest unpinned commit of `main` and records the SHA-256 *after* download rather than verifying against a signed release or pinned commit hash.
- **Fact — Polling & Windows Port Rough Edges:** 2-second `/proc/<pid>/environ` scanning on Linux and 2-second `tasklist.exe` spawning on Windows (`steamcfg.rs:208-213`). Windows has no frame-gen or launch orchestration. Display detection (`detect.rs:183-224`) only covers `kscreen-doctor`, `hyprctl`, and `xrandr` (no GNOME/Mutter `gdbus` or Sway `swaymsg`).
- **Fact — Minor Launch-Plan Clutter & Gaps:** Sets `DXVK_FRAME_RATE`/`VKD3D_FRAME_RATE` unconditionally on native games too (`launch.rs:475-476`). Proton detection (`run.rs:32`) relies on a substring match (`"/proton"`). `lsfg-vk` validation silently passes (`Ok(false)`) when `lsfg-vk-cli` is absent. `diag.rs` cannot verify whether `OpenFG`/`FrameFlux` actually initialized. `bench.rs` only tests `lsfg-vk` synthetically, never real games or end-to-end latency.
- **Fact — Brand-New / Unproven Maturity:** Created `2026-12-08`, last pushed `2026-12-12`, 0 releases, 0 stars, single author, Linux-only core features, depends on similarly nascent upstream layers (`OpenFG`, `FrameFlux`).
- **Fact — GPL-3.0-only License:** Copyleft prevents code reuse inside permissively licensed or commercial closed-source projects.

---

## 9. Concrete Ways GPB Can Improve On It

*(Opinions / Design Recommendations — respecting GPL-3.0 boundaries and anti-cheat safety; zero code copied from Steamtimizer)*

1. **Unified Transactional Revert Journal (OS + Config + Steam):** Extend Steamtimizer's partial `conf.toml` backup model into a single atomic snapshot journal covering *all* touched state (`localconfig.vdf`, power plans, sysctl/governor, GPU power limit, app config files) with crash recovery and true one-click revert in the UI.
2. **Proactive Anti-Cheat Fail-Safe (No Evasion):** Before enabling any Vulkan implicit/explicit layer or launcher hook, check static metadata (curated allowlist/denylist, AreWeAntiCheatYet flags, shipped anti-cheat DLL/runtime filenames, user toggle) and automatically downgrade protected multiplayer titles to safe Tier 0/1 OS settings (never registering global implicit layers unnecessarily when disabled).
3. **Real End-to-End Bottleneck & Latency Telemetry:** Replace isolated synthetic FG throughput tests (`lsfg-vk-cli benchmark`) with non-invasive real-game telemetry (PresentMon/ETW on Windows, MangoHud CSV/frame-timing on Linux) separating **real rendered FPS** vs **generated displayed FPS**, GPU Busy vs frame time, 1%/0.1% lows, and stutter spikes.
4. **True Cross-Platform Scope & Lightweight Event-Driven Watching:** Keep zero-resident-daemon launch handoff (`exec()` on Linux) while avoiding periodic 2 s `tasklist.exe` / full `/proc/*/environ` polling (use event-driven checks, PID-filtered lookups, or OS notifications), and add first-class Windows (non-injection PresentMon/power/affinity/driver profiles) and honest macOS support alongside Linux/SteamOS.
5. **Pinned & Verified External Layer Management:** If GPB ever offers optional third-party open-source layer installation (opt-in, user-local, single-player only), pin known-good release tags/commits and verify cryptographic hashes or signatures *before* building or registering — closing the unpinned-`main` gap in `fglayers.rs:install_openfg()`.
6. **Broader Desktop/Handheld Display Detection & Clean Env Scoping:** Support GNOME/Mutter, Sway, and gamescope-session display queries (not just KDE/Hyprland/X11), detect Proton from Steam's manifest/compatdata metadata rather than argv substring matching, and emit `DXVK_*`/`VKD3D_*` env vars only for Proton/Wine games.
7. **On-Demand Cover Art & Bounded Memory:** Lazy-load/resize/cache Steam cover thumbnails instead of loading every library image handle eagerly at boot.

---

## 10. Sources & Access Dates

| Source | Type | Date / Commit | Accessed |
|---|---|---|---|
| [CyrixJD115/Steamtimizer](https://github.com/CyrixJD115/Steamtimizer) | Primary source code, `LICENSE`, `README.md`, `CHANGELOG.md`, workflows | Commit `81a79ef9f7bbaa541789caf27165dab2f95a81c2` (`2026-12-11`), created `2026-12-08` | `2026-12-29` |
| [GitHub REST Search API (`q=Steamtimizer`)](https://api.github.com/search/repositories?q=Steamtimizer) | Primary discovery metadata | Live query (`total_count = 1`, 0 releases/tags) | `2026-12-29` |
| [CyrixJD115/Arktimizer](https://github.com/CyrixJD115/Arktimizer) | Sibling repo metadata (GitHub API) | Created `2026-12-05`, pushed `2026-12-12`, `GPL-3.0` | `2026-12-29` |
| [sky-is-green/openfg](https://github.com/sky-is-green/openfg) | Upstream dependency metadata (GitHub API) | Created `2026-10-30`, pushed `2026-12-29`, `MIT` | `2026-12-29` |
| [Project-BIG-official/FrameFlux](https://github.com/Project-BIG-official/FrameFlux) | Upstream dependency metadata (GitHub API) | Created `2026-09-06`, pushed `2026-09-17`, `LGPL-2.1` | `2026-12-29` |
| [flightlessmango/MangoHud#1732](https://github.com/flightlessmango/MangoHud/issues/1732) | Primary issue reference cited by `mangohud.rs` | Created `2025-06-24`, state: `open` | `2026-12-29` |

---

### Research: 01-windows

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

---

### Research: 02-linux-steamos

# Research 02: Linux & SteamOS Gaming Stack

**Project:** Frameline (formerly GPB — Cross-Platform Game Performance Booster)  
**Author:** `linux-researcher-2`  
**Date / Access Date for All Web Sources:** 2026-12-29  
**Epistemic Labeling:** Every section explicitly separates **Facts** (verified from official docs, source repositories, cloned code studies, or cited releases), **Estimates** (bounded engineering ranges or secondary community observations with stated reliability limits), and **Opinions** (Frameline design recommendations and architectural judgments).  
**Source Discipline:** Direct canonical URLs are provided only where verified verbatim in tool outputs or sibling primary-source study notes. Where search results returned HTTP redirects (`vertexaisearch.cloud.google.com`) rather than direct article URLs, the publisher, release/topic, and date are cited honestly without inventing deep links. Unverified figures are explicitly marked **"Could not find verified source"**.

**Cross-References (Primary-Source Code Studies in This Repo):**
- [`study-notes/gamemode.md`](../study-notes/gamemode.md) — `FeralInteractive/gamemode` @ `a74b8106` (v1.8.2, 2026-06-15, BSD-3-Clause)
- [`study-notes/gamescope.md`](../study-notes/gamescope.md) — `ValveSoftware/gamescope` @ `7b1e43e0` (2026-12-22, BSD-2 / BSD-3 / MIT)
- [`study-notes/mangohud.md`](../study-notes/mangohud.md) — `flightlessmango/MangoHud` @ `bfb68085` (v0.8.5-rc1, 2026-12-28, MIT)
- [`research/04-frame-pacing.md`](04-frame-pacing.md) — Bottlenecks, shader stutter, zram, and capping trade-offs

---

## Executive Summary

Modern Linux gaming (late 2026) is fundamentally a **layered translation and compositing stack**: Windows binaries execute through **Wine/Proton** inside a containerized **Steam Linux Runtime** (`soldier` 2.0, `sniper` 3.0, or **Runtime 4.0**), translating D3D9/10/11 via **DXVK** and D3D12 via **VKD3D-Proton** to Vulkan, synchronizing Windows NT primitives in-kernel via **NTSYNC** (Linux **6.14+**), and presenting through Wayland compositors supporting tearing (`wp_tearing_control_manager_v1`), explicit sync (`wp_linux_drm_syncobj_manager_v1`), VRR, and HDR (`wp_color_manager_v1`).

For **Frameline**, Linux is *not* a single uniform target:
- **Immutable handheld/console OSes** (SteamOS, Bazzite, ChimeraOS) wipe root (`/`, `/usr`) changes on OS updates and already ship `gamescope`-managed power/TDP controls. Frameline must run cleanly in **user space** (or optional Flatpak/AppImage/system-respecting CLI wrapper) and **defer to host-managed Gaming Mode controls** rather than fighting them.
- **Mutable enthusiast desktops** (Arch/CachyOS, Nobara, Fedora, Ubuntu) expose `cpufreq`/`amd-pstate`, `sched_ext` BPF schedulers (e.g., `scx_lavd`), standalone `gamemoded`, and desktop Wayland compositors where nested `gamescope` is frequently redundant.
- **Safety boundary:** Frameline should **never** promise simultaneous lossless quality, zero latency, zero RAM, and universal large FPS gains; **never** tamper with or hide from anti-cheat; **never** ship unsafe BIOS/voltage/fan/kernel edits without explicit warning and visible one-click revert; and **never** use heavy always-running runtimes.

---

## 1. Proton & Wine Architecture

### Facts

```text
[ Windows Game (.exe / Win32 / D3D9-12) ]
                  │
       (Wine / Proton Layer, per-game prefix: compatdata/<appid>/pfx/)
                  │
        ┌─────────┴─────────┐
        ▼                   ▼
 [DXVK: D3D8/9/10/11]  [VKD3D-Proton: D3D12]
        └─────────┬─────────┘
                  ▼
        [Vulkan Graphics API]
                  │
        [Fossilize: shader/pipeline pre-warm & replay]
                  │
        [Steam Linux Runtime container (pressure-vessel)]
          ├── 2.0 "soldier" (Debian 10 — Proton 5.13–7.0)
          ├── 3.0 "sniper"  (Debian 11 — Proton 8.0–10.0, CS2, Dota 2)
          └── 4.0 "Runtime 4" (Debian 13.2 — Proton 11.0+, 64-bit Steam client)
                  │
        [Host Linux Kernel, Mesa / NVIDIA Driver, Display Server]
```

- **Proton & Wine baseline (late 2026):**
  - **Wine 11.0** (stable release, January 2026; reported by Phoronix, accessed 2026-12-29): matured WoW64 architecture (including 16-bit app support), out-of-the-box `ntsync` driver support (kernel 6.14+), and updated Wayland/Vulkan drivers.
  - **Proton** ([ValveSoftware/Proton](https://github.com/ValveSoftware/Proton), accessed 2026-12-29): Valve's Wine fork bundling DXVK, VKD3D-Proton, FAudio, controller/Steam integration, and per-game patches. Each title runs inside an isolated prefix under `compatdata/<appid>/pfx/`.
  - **Proton 10 → Proton 11:** Proton 10 rolled through late 2025 (e.g., 10.0-3). Public betas of **Proton 11** began in early 2026, stable **Proton 11** shipped in July 2026 rebased on Wine 11.0, and **Proton 11.0-3** released in late November 2026 (Phoronix / 9to5Linux / PC Guide coverage, accessed 2026-12-29). *(Note: Secondary snippet ambiguity around D3D9→DXVK default switching in Proton 11 was excluded as unverified; DXVK has handled D3D9 in Proton since earlier generations.)*
- **DXVK** (`doitsujin/dxvk`, [releases](https://github.com/doitsujin/dxvk/releases), accessed 2026-12-29): Vulkan translation layer for D3D9/10/11 (and legacy D3D8). **v3.2** introduced present-timing support; **v3.2.1** released **December 8, 2026** with a workaround for an NVIDIA Blackwell driver issue (Phoronix + GitHub releases, accessed 2026-12-29).
- **VKD3D-Proton** (`HansKristian-Work/vkd3d-proton`, [releases](https://github.com/HansKristian-Work/vkd3d-proton/releases), accessed 2026-12-29): Valve's D3D12→Vulkan translation fork supporting hardware ray tracing (DXR) and NVIDIA Reflex extensions where supported.
  - **v3.1** (**October 28, 2026**): Shader Model 6.9, `VK_EXT_descriptor_heap` groundwork, `KHR_opacity_micromap` (DXR 1.2), expanded NVAPI intrinsics, AgilitySDK 619 feature exposure.
  - **v3.2** (**December 4, 2026**): major `DXIL-SPIRV` complex control-flow overhaul, resource management updates, and default safeguards preventing specific GPU hangs (Phoronix / igor'sLAB, accessed 2026-12-29).
- **Fossilize** ([ValveSoftware/Fossilize](https://github.com/ValveSoftware/Fossilize), accessed 2026-12-29): Vulkan serialization layer recording hardware-agnostic pipeline states and shader modules. Steam distributes pre-captured shader caches and runs `fossilize_replay` locally to pre-warm the GPU driver cache before launch, reducing runtime shader-compilation stutter (also cross-referenced in [`research/04-frame-pacing.md`](04-frame-pacing.md)).
- **Steam Linux Runtime / `pressure-vessel`** ([ValveSoftware/steam-runtime](https://github.com/ValveSoftware/steam-runtime), accessed 2026-12-29): OCI-like container runtime isolating games and Proton from host distro library drift (`glibc`, etc.):
  - **2.0 ("soldier"):** Debian 10 base (Proton 5.13–7.0).
  - **3.0 ("sniper"):** Debian 11 (Bullseye) base (Proton 8.0–10.0, native titles like *Counter-Strike 2* and *Dota 2*).
  - **4.0 ("Runtime 4"):** Released **late November 2025** on a **Debian 13.2** base (skipping Debian 12). Switched most libraries to `x86_64`-only (keeping `i386` only where Proton/diagnostics require it), replaced classic SDL 2 with `sdl2-compat` on SDL 3, backs **Proton 11.0+**, and hosts the native 64-bit Linux Steam client (Phoronix, accessed 2026-12-29).

### Estimates
- **Could not find verified source** for an exact cross-game FPS overhead table comparing Proton 11.0-3 + DXVK 3.2.1 + VKD3D-Proton 3.2 against native Windows 11 across AMD/NVIDIA/Intel GPUs. Community benchmarks vary widely by title (near-parity or occasional wins on AMD/DXVK vs. notable overhead in specific D3D12/NVIDIA/RT titles).
- Background `fossilize_replay` CPU/disk cost scales with game shader count and CPU thread count; it runs *before* launch (or in the background) and does not guarantee zero stutter if a game updates shaders ahead of Valve's cache or disables Steam pre-caching.

### Opinions
- Frameline should **never** bundle its own Proton, DXVK, or VKD3D-Proton binaries or force custom DLL swaps into game prefixes (which breaks updates, bloats disk footprint, and increases anti-cheat risk). Instead, Frameline should **inspect and surface** the active Proton/Runtime/DXVK/VKD3D versions, confirm Fossilize pre-caching status, and expose safe environment-variable hints (e.g., `DXVK_FRAME_RATE`, `DXVK_MAX_FRAME_LATENCY=1`) inside reversible launch profiles.

---

## 2. Synchronization Primitives: eSync, Fsync (`futex_waitv`), and NTSYNC

### Facts

| Primitive | Mechanism | Linux Kernel Status & Version | Merge / Release Date | Key Strength / Limitation |
| :--- | :--- | :--- | :--- | :--- |
| **Base Wine (`wineserver`)** | IPC round-trips to `wineserver` daemon | All kernels | Historical baseline | Correct NT semantics; high syscall/context-switch overhead in multithreaded games |
| **eSync** | POSIX `eventfd` objects in-process | Mainline (uses standard `eventfd`) | Historical (pre-Fsync) | Avoids `wineserver` round-trips; consumes many file descriptors, risking `ulimit -n` exhaustion |
| **Fsync (`futex_waitv`)** | Wait on multiple futexes (`futex_waitv` syscall) | Mainline **`futex_waitv` in Linux 5.16** *(note: earlier Wine Fsync prototypes required out-of-tree futex patches)* | **January 2022** | Eliminates `eventfd` FD pressure; still does not perfectly match all NT wait/mutex/semaphore semantics |
| **NTSYNC (`/dev/ntsync`)** | Dedicated in-kernel char device implementing NT mutexes, semaphores, events directly | Framework stub (`BROKEN`) in **Linux 6.10**; **completed & API frozen in Linux 6.14** | **March 2025** (6.14 stable) | Native NT semantics + no `wineserver` round-trips + no `eventfd` FD exhaustion + mainline kernel |

- **User-space adoption (late 2026):**
  - **Wine 10.xx (2025)** laid integration groundwork; **Wine 11.0 (January 2026)** brought out-of-the-box `ntsync` support requiring Linux **6.14+** and exposed `/dev/ntsync` (Phoronix / WineHQ / KernelNewbies, accessed 2026-12-29).
  - **GE-Proton** (around 10-9 / 10-10 onward) and Valve's Proton line support `/dev/ntsync` detection (`PROTON_USE_NTSYNC=1` in compatible builds). **Could not find verified source** confirming exact default-on status (without env var) inside Valve's Proton 11.0-3 release notes verbatim; Frameline should probe `/dev/ntsync` existence and Proton version rather than assuming.
  - **Permission/device check:** Presence of `/dev/ntsync` indicates kernel driver availability; distro udev/module packaging determines whether `ntsync` loads automatically at boot.
- **Related scheduling primitive — `sched_ext`:** Merged into mainline **Linux 6.12** (**November 2024**), allowing BPF-implemented CPU schedulers (e.g., `scx_lavd`) to load dynamically from user space with automatic fallback to the default kernel scheduler on crash (see §9, CachyOS).

### Estimates
- Compared to baseline `wineserver` sync, `ntsync` primarily reduces CPU overhead and **improves 1% lows and frame pacing** in heavily multithreaded, CPU-bound Windows games; GPU-bound titles typically see minimal average FPS change (secondary reporting, accessed 2026-12-29). **Could not find verified source** with a standardized Phoronix percentage table isolating `ntsync` vs `fsync` (`futex_waitv`) vs `esync` on Proton 11.

### Opinions
- For Frameline on Linux, **read-only capability detection + clear recommendation** is far safer than trying to patch kernels or blindly set sync env vars:
  - Detect kernel version (`uname -r`): `< 5.16` (note missing `futex_waitv`), `5.16–6.13` (`fsync` via `futex_waitv` available), `>= 6.14` (check `/dev/ntsync` exists and is readable/writable).
  - Warn if `ntsync` module exists on disk (`modinfo ntsync`) but `/dev/ntsync` is absent; do *not* silently edit `/etc/modules-load.d/` without explicit user consent and one-click revert.

---

## 3. Feral GameMode (`gamemoded`)

> Full primary-source code audit: [`study-notes/gamemode.md`](../study-notes/gamemode.md) (`FeralInteractive/gamemode` @ `a74b8106`, `2026-06-15`, version `1.8.2`, **BSD-3-Clause**).

### Facts
- **Architecture:** User-space session daemon (`gamemoded`, `sd-bus`) + client shim (`libgamemodeauto.so.0` via `gamemoderun` `LD_PRELOAD` OR header-only `dlopen` API `lib/gamemode_client.h`) + 6 root-executed helpers invoked via `pkexec` (`cpugovctl`, `gpuclockctl`, `cpucorectl`, `procsysctl`, `platprofctl`, `x3dmodectl`).
- **Controls implemented:**
  - CPU `scaling_governor` (`desiredgov=performance`, plus Intel RAPL `core`/`uncore` power-ratio heuristic reverting to `igpu_desiredgov=powersave` when `iGPU_W / CPU_W > 0.3`).
  - ACPI platform profile (`/sys/firmware/acpi/platform_profile`, applied before governor).
  - Per-thread `renice` across `/proc/<pid>/task` (`1..20`, though shipped PAM limit `10-gamemode.conf.in` caps `nice -10`).
  - I/O priority via `SYS_ioprio_set` (`IOPRIO_CLASS_BE` only).
  - Soft real-time `SCHED_ISO | SCHED_RESET_ON_FORK` (returns `EINVAL` on upstream Linux; patched kernels only).
  - CPU core pinning (`pin_cores=yes` default, Intel P-core / AMD dual-CCD X3D L3-cache autodetection) and optional core parking (`online=0`, floor of `< 4` active cores).
  - AMD dual-CCD X3D mode (`amd_x3d_mode`: `frequency` / `cache`).
  - GPU performance mode (AMD `power_dpm_force_performance_level`, NVIDIA `GPUPowerMizerMode` + capped offsets `+200`/`+2000` MHz via X11-dependent `nvidia-settings`), requiring literal `apply_gpu_optimisations=accept-responsibility` in protected `/etc` or `/usr/share/gamemode` config.
- **D-Bus & CLI API:**
  - Bus `com.feralinteractive.GameMode`, object `/com/feralinteractive/GameMode`: `RegisterGame*`, `UnregisterGame*`, `QueryStatus*`, `RestartGamemode`, `RefreshConfig`, `ListGames`, plus `pidfd` variants (`*ByPIDFd`) and Flatpak/Snap portal routing (`org.freedesktop.portal.GameMode`).
  - CLI: `gamemoded -d | -l | -r[PID] | -s[PID] | -R | -t | -h | -v`; wrapper `gamemoderun`; inspector `gamemodelist`.
- **Verified bugs / gaps in HEAD (`a74b8106`):**
  1. **RAM-only revert state** — if `gamemoded` itself is `SIGKILL`ed or crashes, global OS state (`scaling_governor`, parked cores, GPU clocks) stays stuck until reboot/manual reset.
  2. **`game_mode_disable_splitlock()` no-op bug** — writes `initial_split_lock_mitigate` (`1`) back instead of `0`.
  3. **`config_get_ioprio_value()` bug** — clamps `IOPRIO_DONT_SET` (`-2`) to `0` (highest priority) and checks `"default"` instead of `"reset"`.
  4. **`auto_expire` infinite loop** when `require_supervisor=1` and a child exits without supervisor unregistering it.
  5. **X11 tie-in for NVIDIA GPU tuning** (`nvidia-settings` relies on `DISPLAY`/`XAUTHORITY`).
  6. **Polkit friction** — users outside `gamemode` group hit silent failures or password prompts via up to 6 sequential `pkexec` calls; read-only SteamOS wipes custom Polkit/PAM rules on updates.

### Estimates
- Idle CPU ~0% and RAM footprint of "a few MB" RSS (architectural + secondary consensus; **unmeasured directly** on Linux in this repo).
- **FPS gain caveat:** Secondary Phoronix coverage consistently shows **~0% gain** when a distro already runs the `performance` governor; on shared-TDP iGPUs, forcing CPU `performance` without power-budget awareness can *lower* FPS (motivating GameMode's RAPL fallback).

### Opinions
- Frameline should **not** replicate GameMode's 6-`pkexec` pattern or RAM-only rollback. Use a **disk-persisted WAL revert journal** (drift-safe rollback on crash/restart), respect host-managed `power-profiles-daemon` / `tuned` / SteamOS Gaming Mode, and invoke `gamemoded` optionally as an external adapter where installed rather than replacing it inside SteamOS Gaming Mode.

---

## 4. `gamescope` Micro-Compositor

> Full primary-source code audit: [`study-notes/gamescope.md`](../study-notes/gamescope.md) (`ValveSoftware/gamescope` @ `7b1e43e0`, `2026-12-22`, **BSD-2 / BSD-3 / MIT**).

### Facts
- **Two operating modes:**
  1. **Embedded mode (DRM/KMS):** Standalone session (used by SteamOS Gaming Mode). Uses `libliftoff` + DRM atomic KMS for zero-copy **direct scanout** to hardware planes when no filter/scaling/rotation/LUT fallback forces composition.
  2. **Nested mode (Wayland / SDL / OpenVR / Headless):** Runs inside an existing desktop compositor to spoof virtual resolution/refresh rate, isolate focus, or apply spatial upscaling.
- **Explicit sync & tearing backend parity (verified in source):**
  - `DRMBackend`: supports `DRM_MODE_PAGE_FLIP_ASYNC` tearing (`--immediate-flips`), VRR (`VRR_ENABLED`), HDR10 PQ / scRGB, hardware cursor plane, and explicit sync **gated on Linux kernel >= 6.8** (`DRMBackend.cpp:5566-5585`).
  - `WaylandBackend` and `SDLBackend`: both return **`SupportsTearing() == false`** and `SupportsPlaneHardwareCursor() == false`; `CWaylandConnector::IsHDRActive()` is hardcoded `return false`.
- **Vulkan implicit WSI layer (`VK_LAYER_FROG_gamescope_wsi_<arch>`):** Bypasses XWayland presentation via `gamescope_swapchain_override_window_content`, forces `VK_PRESENT_MODE_MAILBOX_KHR` to the driver while pacing FIFO itself, and bridges `VK_EXT_present_timing` rev 3.
- **Built-in scaling shaders (all single-frame spatial, no motion vectors):** **Linear, Nearest, Pixel, Integer, Fit, Fill, Stretch**, **FSR 1.0** (`cs_easu` + `cs_composite_rcas`), **NIS v1.0.3** (`cs_nis`, including HDR linear variants), and **SGSR 1** (`cs_sgsr`). Runs on an async compute-only Vulkan queue with `VK_QUEUE_GLOBAL_PRIORITY_REALTIME_EXT` (when `CAP_SYS_NICE` is set), **disabled on Intel GPUs (`0x8086`)** citing [`drm/xe/kernel#4452`](https://gitlab.freedesktop.org/drm/xe/kernel/-/issues/4452).
- **ReShade hook:** Runs synchronously on the general queue (`g_device.wait(seq)`), explicitly increasing latency.
- **Frame limiter (`--framerate-limit`):** Signals clients via `gamescope_limiter` Wayland protocol (and legacy `GAMESCOPE_LIMITER_FILE`) to enter **FIFO** pacing — producing flat frame times at the cost of extra queued latency.
- **Telemetry:** `--stats-path` writes only `fps=` and `focus=` every 300 frames; `mangoapp` uses legacy SysV message queues (`ftok("mangoapp", 65)`).

### Estimates
- Community estimates (unverified by a controlled lab dataset — see `study-notes/gamescope.md` §6–§7):
  - Embedded DRM direct scanout overhead: ~0% to -2%/-3% FPS, ~0 to <1 ms latency.
  - System RAM ~50–150 MB, VRAM ~100–300 MB (varies with HDR intermediates, swapchain count, and resolution).
  - Nested mode adds ~1 extra frame (~5–16+ ms) of latency when the host compositor cannot scan out/tear.
  - SteamOS/gamescope FIFO frame limiter (community 240 fps camera reports, ±4.17 ms precision, **no primary OSLTT CSV URL found**): caps at 60/40/30 FPS add tens of ms versus uncapped rendering (secondary reports cite ~+44 ms at 60 FPS cap and ~146–186 ms total at 30 FPS cap).

### Opinions
- On desktop Linux running a modern Wayland compositor (KWin, Hyprland, Sway) with VRR/tearing/explicit sync, **nested `gamescope` is frequently redundant** unless resolution spoofing, FSR1/NIS/SGSR for legacy games, or window isolation is specifically needed.
- Frameline should treat `gamescope` as an **optional launch-wrapper backend** (invoking the distro/SteamOS binary, never bundling/forking its 12k-line `steamcompmgr.cpp`), and should **prefer in-game temporal upscalers (FSR2/3/4, DLSS, XeSS) and engine/DXVK frame limiters** over `gamescope`'s spatial shaders and FIFO limiter whenever low latency or image quality matters.

---

## 5. MangoHud

> Full primary-source code audit: [`study-notes/mangohud.md`](../study-notes/mangohud.md) (`flightlessmango/MangoHud` @ `bfb68085`, `v0.8.5-rc1`, `2026-12-28`, **MIT**).

### Facts
- **Hook architecture:**
  - **Vulkan:** Implicit layer `VK_LAYER_MANGOHUD_overlay_<arch>` (`enable_environment: { "MANGOHUD": "1" }`), drawing Dear ImGui directly into the game's swapchain inside `vkQueuePresentKHR` with `ALL_GRAPHICS_BIT` / `ALL_COMMANDS_BIT` barriers and per-frame `MapMemory`/`UnmapMemory`.
  - **OpenGL/GLX/EGL:** `LD_PRELOAD` shim (`libMangoHud_shim.so`) overriding **`dlsym()`** and GLX/EGL swap entry points. Carries a hardcoded `DISABLE_LD_PRELOAD` bypass list (`cs2.sh`, `RiseOfTheTombRaider.sh`).
  - **Modes:** Classic in-process overlay, **`mangoapp`** (separate GLFW process for `gamescope` via SysV IPC), and in-progress **`mangohud-next`** (`mangohud-server` out-of-process collector + `vkroots` client + D-Bus `io.mangohud.socket1`).
- **Telemetry & logging:**
  - Polls `/sys/.../gpu_metrics` (AMD v1.3–v3.0), NVML (NVIDIA), DRM `fdinfo` (Intel `i915`/`xe`, ARM/Qualcomm), `/proc/stat`, `/proc/<pid>/statm`, cgroup memory, and hwmon at **25 ms (40 Hz)** inside the game process, aggregated over 500 ms.
  - CSV logging records `fps, frametime, cpu_load, cpu_power, gpu_load, temps, clocks, vram, ram, rss, elapsed` plus summary `0.1% / 1% Min FPS` (note: **single-frame percentile cutoffs**, not average of slowest 1%/0.1%). Default `log_interval=0` writes synchronously with `m_output_file.flush()` on every frame.
  - Contains a hardcoded `curl` uploader pointing to `https://flightlessmango.com/logs` with fixed IDs (only invoked on user upload hotkey — privacy note).
- **Frame limiter:** Legacy uses pure `std::this_thread::sleep_for` (no spinloop) with unsmoothed overshoot tracking (`fps_limit_method=late` default). `mangohud-next` paces at image-acquire time with an EMA (`1/16`) smoothed sleep correction.
- **Anti-cheat note:** Exposes image-quality overrides (`af`, `picmip`, `bicubic`) inappropriate for competitive multiplayer; `LD_PRELOAD` + `dlsym` hooking carries higher scrutiny than pure Vulkan layers or external read-only collectors.

### Estimates
- Community reports typically cite **<1%–2% FPS overhead** in 60–300 FPS games (often within run-to-run noise), rising in uncapped synthetic tests (thousands of FPS), with ~10–30 MB RAM and <15–20 MB VRAM (secondary estimates; **unmeasured** in a controlled lab table here).

### Opinions
- Frameline should learn directly from `mangohud-next`: **do all hardware polling out-of-process**, use fixed-size ring buffers (avoiding MangoHud's `std::vector::erase(begin())` on 10,000 floats), flush logs asynchronously in batches, **omit** `LD_PRELOAD`/`dlsym` defaults and texture/LOD overrides (`picmip`/`af`/`bicubic`), and **never** hardcode third-party telemetry/log upload endpoints.

---

## 6. Vulkan Implicit & Explicit Layers

### Facts
- **Layer types & discovery** (Khronos Vulkan Loader docs, LunarG documentation, accessed 2026-12-29):
  - **Explicit layers:** Must be requested by the application at `vkCreateInstance` or forced via environment variables (used for validation, profiling, debugging).
  - **Implicit layers:** Loaded **automatically** into *every* Vulkan application discovered by the loader unless gated by manifest `enable_environment` / `disable_environment` variables (used by Steam Overlay, `gamescope` WSI, MangoHud, Mesa device-select, `lsfg-vk`).
  - **JSON manifests:** Specify layer name, library path (`.so`), API version, entry points (`vkNegotiateLoaderLayerInterfaceVersion`), and enable/disable env vars. Standard Linux system/user paths include `/usr/share/vulkan/{implicit,explicit}_layer.d/` and `~/.local/share/vulkan/{implicit,explicit}_layer.d/`.
- **Loader environment variables** (Vulkan Loader **1.3.234+**, LunarG docs, accessed 2026-12-29):
  - **`VK_INSTANCE_LAYERS`:** Deprecated (still supported) colon-delimited override list; treated identically to `VK_LOADER_LAYERS_ENABLE` and overrides disables.
  - **`VK_LOADER_LAYERS_ENABLE` / `VK_LOADER_LAYERS_DISABLE`:** Modern glob-based filters (`DISABLE` evaluated first, then `ENABLE`).
  - **`VK_LAYER_PATH` / `VK_ADD_LAYER_PATH` / `VK_IMPLICIT_LAYER_PATH` / `VK_ADD_IMPLICIT_LAYER_PATH`:** Search-path overrides for JSON manifests.
  - **Security restriction:** The loader **completely ignores** all layer path override variables on elevated-privilege (`setuid`/`setgid`/root) binaries to block arbitrary library injection (Khronos `Vulkan-Loader` docs, accessed 2026-12-29).
- **Overhead sources:**
  - Extra trampoline/dispatch-table indirection on intercepted Vulkan calls.
  - Instance/device startup latency from parsing JSON manifests and constructing dispatch chains.
  - State tracking (handle maps, swapchain image barriers, extra command-buffer submits) — lightweight for thin WSI pass-throughs, heavy for full validation layers or overlays inserting `ALL_COMMANDS_BIT` barriers.
- **Anti-cheat & safety implications:**
  - Implicit layers inject arbitrary `.so` code directly into the game's address space, making them both a legitimate overlay mechanism *and* a known cheat-injection vector.
  - Linux Proton anti-cheat runtimes (EAC/BattlEye/VAC) broadly tolerate well-known signed/system overlays (Steam, `gamescope` WSI, standard MangoHud Vulkan layer), **not** arbitrary unknown hooks or `LD_PRELOAD` overrides. Strict anti-cheats can inspect loaded modules/dispatch tables, sanitize layer env vars, block execution, or trigger flags if an unrecognized layer intercepts rendering or mutates game visuals.

### Estimates
- Thin pass-through implicit layers typically add **microseconds per frame** (dispatch indirection only), whereas layers performing GPU draws, full pipeline barriers, CPU-side handle locking, or synchronous waits can add **sub-millisecond to multi-millisecond** variance. **Could not find verified source** isolating exact dispatch-only latency benchmarks across modern desktop Vulkan drivers.

### Opinions
- Frameline should treat **zero in-process injection** (external sysfs/DRM/process telemetry) as the default monitoring mode.
- Any Frameline Vulkan layer (if ever built) should be: (1) **explicit opt-in per game** (never unconditionally enabled globally), (2) gated by `enable_environment` + `disable_environment` manifest flags, (3) free of rendering/LOD/shader tampering, and (4) clearly tagged with anti-cheat caution notices. Never attempt to hide layers from anti-cheat.

---

## 7. Wayland vs. X11 for Gaming

### Facts
- **Core architectural difference:** X11 centralizes rendering through the X server (forcing global compositing or brittle compositor unredirection hacks). Wayland merges compositor and display server; games submit buffers directly via DMA-BUF/Vulkan/EGL, with legacy X11 games running via **XWayland**.
- **Key Wayland gaming protocol milestones** (`wayland-protocols` releases, Freedesktop / Phoronix / ItsFOSS coverage, accessed 2026-12-29):

| Protocol / Interface | XML | `wayland-protocols` Version | Release Date | Gaming Function |
| :--- | :--- | :--- | :--- | :--- |
| **`wp_tearing_control_manager_v1`** | `tearing-control-v1.xml` | **1.30** | **November 21, 2022** | Lets fullscreen clients opt into immediate tearing flips (bypassing forced compositor VSync) |
| **`wp_linux_drm_syncobj_manager_v1`** | `linux-drm-syncobj-v1.xml` | **1.34** | **March 20, 2024** | **Explicit sync** via DRM syncobj acquire/release timeline fences — resolved NVIDIA flicker/stutter/out-of-order frame bugs |
| **`wp_color_manager_v1`** | `color-management-v1.xml` | **1.41** | **February 17, 2025** | Standardized wide-gamut / PQ / scRGB color management & HDR output |

- **NVIDIA Explicit Sync:** NVIDIA driver **555+** paired with `linux-drm-syncobj-v1`-capable compositors eliminated the severe flickering/frame-ordering failures caused by NVIDIA's incompatibility with implicit DMA-BUF fencing (accessed 2026-12-29).
- **VRR (FreeSync / G-Sync / Adaptive Sync):** Modern Wayland compositors (KDE Plasma, GNOME, Hyprland, Sway, `gamescope`) support per-output/fullscreen VRR with Low Framerate Compensation (LFC) and independent multi-monitor refresh rates — whereas X11 VRR frequently breaks in multi-monitor or composited setups.
- **HDR:** **Structurally impossible on X11** (lacks wide-gamut/PQ/HDR metadata architecture). Wayland is the sole HDR path on Linux, either natively via `wp_color_manager_v1` (KDE Plasma, GNOME) or via `gamescope` (`--hdr-enabled`).
- **Tearing & Latency:** Direct scanout + `wp_tearing_control_manager_v1` brings native Wayland latency to parity with uncomposited X11. XWayland historically added buffering/pacing issues, mitigated by `linux-drm-syncobj-v1` and `gamescope`'s XWayland bypass layer.

### Estimates
- Historical secondary testing commonly estimates **~1–3 ms** extra latency for XWayland vs native Wayland when bypassing is inactive, and **0 to <1 ms** parity when direct scanout + tearing control is active. **Could not find verified source** with a 2026 OSLTT lab suite comparing X11 vs native Wayland vs XWayland across KDE Plasma 6.4+, GNOME, and Hyprland on identical hardware.

### Opinions
- X11 should be considered **legacy fallback only** in Frameline's Linux design. Frameline's preflight diagnostic panel should detect `XDG_SESSION_TYPE` (`wayland` vs `x11`), compositor name, active VRR/HDR/tearing support, NVIDIA driver version (`>= 555` check for explicit sync), and kernel version (`>= 6.8` check for `gamescope` DRM explicit sync).

---

## 8. SteamOS & Steam Deck Specifics

### Facts

#### SteamOS Immutable Architecture & Recent Releases
- **Immutable root (`steamos-readonly`):** Arch Linux base using an **A/B atomic partition layout** where `/` and `/usr` are mounted read-only (Igalia / Valve docs / community technical references, accessed 2026-12-29). Failed OS updates roll back to the previous image slot.
- **Update survival map:**
  - **Wiped on every OS update:** Changes to `/`, `/usr`, packages installed via `pacman` after `sudo steamos-readonly disable`, custom Polkit rules under `/usr/share/polkit-1/`, or PAM limits under `/usr/lib/`.
  - **Survives OS updates:** `/home` (user data, Steam library, Flatpaks installed in user scope, AppImages, Distrobox containers in `~/.local/share/containers`, user systemd units in `~/.config/systemd/user/`, `~/.config/MangoHud/`, `~/.local/share/vulkan/`). *(Note: `/etc` uses an overlay/merge — some files survive, though system-managed files can conflict or be replaced; do not rely on editing `/etc` for Frameline persistence.)*
- **SteamOS release progression (2025–2026):**
  - **SteamOS 3.7** (stable **mid-2025**): upgraded Arch base, **Linux kernel 6.11**, **KDE Plasma 6.2.5**, updated Mesa, expanded AMD handheld support, and VRR frame-limiting support (Valve SteamOS release notes / Phoronix, accessed 2026-12-29).
  - **SteamOS 3.8** (testing & stable through **2026**): progressed to **Linux kernel 6.16 / 6.18** across point releases (e.g., 3.8.10–3.8.28 reported) and **KDE Plasma 6.4+** with Wayland desktop defaults and expanded handheld/hardware alignment (Valve SteamOS release notes / OpenSourceFeed / OSTechNix, accessed 2026-12-29). *(Note: Exact release date of SteamOS 3.8.0 GA — **Could not find verified source**; note also that kernel 6.16/6.18 enables `ntsync` availability if `CONFIG_NTSYNC` is enabled in Valve's kernel config — Frameline should probe `/dev/ntsync` dynamically rather than assuming.)*
- **Flatpak & Distrobox constraints:** Flatpak apps run sandboxed (requiring explicit portals such as `org.freedesktop.portal.GameMode` or `--filesystem` overrides to inspect `/proc`/`/sys`, which conflicts with system-wide tuning daemons). Distrobox runs rootless containers inside `/home`, surviving updates, but still shares the host kernel and lacks privileged `cpufreq`/`amdgpu` writes unless explicitly authorized.

#### Steam Deck Hardware & Power Controls (Official Specs)
Per Valve's official specifications ([steamdeck.com](https://www.steamdeck.com/) LCD & OLED tech specs, accessed 2026-12-29):

| Spec | Steam Deck LCD | Steam Deck OLED |
| :--- | :--- | :--- |
| **APU / Node** | AMD Zen 2 + RDNA 2, 7 nm "Aerith" | AMD Zen 2 + RDNA 2, 6 nm "Sephiroth" |
| **CPU** | 4C / 8T, 2.4–3.5 GHz | 4C / 8T, 2.4–3.5 GHz |
| **GPU** | 8 RDNA 2 CUs, up to **1600 MHz** (1.6 TFLOPS FP32) | 8 RDNA 2 CUs, up to **1600 MHz** (1.6 TFLOPS FP32) |
| **APU Power (TDP)** | **4W – 15W** | **4W – 15W** |
| **Unified Memory (UMA)** | **16 GB** LPDDR5 (quad 32-bit), **5500 MT/s** (~88 GB/s) | **16 GB** LPDDR5 (quad 32-bit), **6400 MT/s** (~102.4 GB/s) |
| **Session** | Embedded `gamescope` (Gaming Mode) / KDE Plasma (Desktop) | Embedded `gamescope` (Gaming Mode) / KDE Plasma (Desktop) |

- **GPU clock & DPM sysfs control:** Gaming Mode's Quick Access Menu (QAM) exposes per-game TDP cap (3–15 W UI slider vs 4–15 W rated APU envelope) and manual GPU clock pinning (up to **1600 MHz**), backed by `amdgpu` sysfs (`/sys/class/drm/card0/device/power_dpm_force_performance_level` and clock bounds).
  - **Verified quirk:** Community/Steam bug trackers document cases where state transitions/heavy loads cause the driver or power daemon to revert `power_dpm_force_performance_level` back to `auto` while the UI slider still shows a manual clock, requiring toggling off/on (Steam Community discussions, accessed 2026-12-29).
  - **Trade-off:** Pinning GPU to 1600 MHz removes DVFS ramp micro-stutters but steals shared TDP budget from the 4C/8T Zen 2 CPU in CPU-bound games.
- **Handheld UMA / shared memory allocation:**
  - Out of the box, SteamOS configures a **1 GB static UMA Frame Buffer Size**, dynamically bursting into remaining LPDDR5 as needed by the GPU/driver.
  - Users can raise the static reservation to **2 GB or 4 GB** inside BIOS/UEFI (*Setup Utility → Advanced → UMA Frame Buffer Size*). Raising to 4 GB leaves only **12 GB** for CPU/OS — helping some games that query dedicated VRAM upfront, while hurting RAM-hungry titles (e.g., *Red Dead Redemption 2* has historically favored 1 GB; Valve GitHub issues / PiMyLifeUp, accessed 2026-12-29).

### Estimates
- Exact battery-life deltas for TDP pinning and manual GPU clock locks are strongly game-dependent; **could not find verified source** for a universal wattage-to-FPS curve across LCD vs OLED.
- Static 4 GB UMA vs 1 GB dynamic burst shows game-specific trade-offs rather than a guaranteed uplift; treat BIOS UMA tuning strictly as an **advanced, game-specific experiment** with explicit revert instructions (not an automated tweak).

### Opinions
- **Frameline SteamOS Deployment Rule:**
  1. Ship a **self-contained user-space package** (AppImage / static binary or user-scope tarball under `~/.local/`) so zero `steamos-readonly disable` is required and updates never wipe Frameline.
  2. In **SteamOS Gaming Mode**, run strictly in **"Coexist / Advisory" mode**: read metrics & show diagnostics/launch-option recommendations, and **do not overwrite** `power_dpm_force_performance_level`, TDP caps, or `gamescope` frame limits managed by Steam's QAM (avoiding silent drift and power-daemon conflicts).
  3. **Never** automate BIOS/UEFI UMA Frame Buffer changes; surface current dedicated vs GTT/shared UMA memory usage and provide plain-language, reversible guidance only.

---

## 9. Other Gaming Linux Distributions Relevant to Frameline

### Facts

| Distro | Base & Update Model | Root Filesystem | Default Gaming / Kernel Highlights | Key Frameline Implications |
| :--- | :--- | :--- | :--- | :--- |
| **SteamOS** | Arch Linux; A/B atomic image | **Immutable (read-only)** | Embedded `gamescope` session; Valve-tuned Mesa/kernel (6.11 in 3.7; 6.16/6.18 reported in 3.8); Flatpak-first | Zero root edits; coexist with QAM TDP/clock/`gamescope` controls; survive updates in `/home` |
| **Bazzite** | Fedora Atomic (`rpm-ostree` / image-based); transactional + rollback | **Immutable (read-only)** | SteamOS-like Game Mode for desktops & non-Deck handhelds (ROG Ally, Legion Go) + preconfigured NVIDIA support | Treat like SteamOS for persistence (no `/usr` edits); detect handheld daemons (`hhd` etc. where present) so TDP controls don't clash |
| **ChimeraOS** | Arch/immutable appliance; image updates | **Immutable (read-only)** | Pure couch-gaming console booting straight to Steam Big Picture; minimal desktop surface | No desktop GUI assumptions; prioritize CLI/gamepad-friendly / WebUI or headless diagnostic mode |
| **CachyOS** | Arch Linux; rolling release | **Mutable** | `x86-64-v3`/`v4` optimized packages, custom kernels (e.g., BORE), first-class **`sched-ext` (`scx_lavd`, `scx_loader`)** ([CachyOS `sched-ext` Wiki](https://wiki.cachyos.org/configuration/sched-ext/), accessed 2026-12-29) | Check active `scx` scheduler before applying conflicting CPU pinning/nice tweaks; don't force `performance` over an already-tuned kernel |
| **Nobara** | Fedora; rolling/point desktop | **Mutable** | Maintained by GloriousEggroll; preloaded drivers, codecs, Wine/Proton deps, OBS, gaming kernel/desktop fixes | Standard user/Polkit expectations work; detect existing GameMode/kernel patches and avoid double-applying tweaks |

- **`sched-ext` & `scx_lavd` detail:**
  - `sched-ext` (mainline Linux **6.12**, Nov 2024) loads BPF schedulers from user space via `scx_loader` / `scx-scheds` without recompiling or rebooting; crashes fail safe back to the kernel's default EEVDF scheduler (CachyOS Wiki / LWN / Mocaccino coverage, accessed 2026-12-29).
  - **`scx_lavd`** (Latency-Critical Virtual Deadline) tracks thread communication (e.g., frequent `futex()` calls common in game engines) to prioritize latency-critical threads and improve tail latency / 1% lows, automatically started/stopped via `scx_loader` or game hooks (LWN coverage, accessed 2026-12-29).

### Estimates
- **Could not find verified source** for an apples-to-apples, controlled 2026 FPS benchmark comparing SteamOS vs Bazzite vs ChimeraOS vs CachyOS (`scx_lavd`) vs Nobara on identical hardware; distro deltas are typically dominated by kernel version, Mesa/NVIDIA driver version, shader cache state, and default CPU governor/scheduler rather than package branding.

### Opinions
- Frameline should fingerprint the host distro along **four orthogonal capability axes** rather than hardcoding distro names:
  1. **Immutability:** Read-only root check (e.g., `statvfs` / `/run/ostree-booted` / `steamos-readonly`) → determines persistence path & disables `/usr`/`/etc` writes automatically.
  2. **Session type:** Embedded `gamescope` Gaming Mode vs desktop Wayland vs legacy X11.
  3. **Active host tuning daemons:** Detect `gamemoded`, `power-profiles-daemon`, `tuned`, `scx_loader` / `/sys/kernel/sched_ext/state`, and SteamOS/handheld TDP daemons — report conflicts openly instead of silently overriding them.
  4. **Privileges & sandbox:** Native host vs Flatpak/container + `CAP_SYS_NICE` + `/dev/ntsync` availability.

---

## 10. Summary: Facts vs. Estimates vs. Opinions

- **Facts (verified):**
  - Core stack versions as of 2026-12-29: Wine 11.0 (Jan 2026), Proton 11 (stable July 2026; 11.0-3 late Nov 2026), DXVK v3.2.1 (Dec 8, 2026), VKD3D-Proton v3.1 (Oct 28, 2026) & v3.2 (Dec 4, 2026), Steam Linux Runtime 4.0 (late Nov 2025, Debian 13.2).
  - Kernel milestones: `futex_waitv` (Linux 5.16, Jan 2022), `sched_ext` (Linux 6.12, Nov 2024), `ntsync` (stub 6.10; complete & frozen 6.14, Mar 2025).
  - Wayland milestones: `wp_tearing_control_manager_v1` (`wayland-protocols` 1.30, Nov 21, 2022; 1.31 introduced `fractional-scale-v1`), `wp_linux_drm_syncobj_manager_v1` (1.34, Mar 20, 2024), `wp_color_manager_v1` (1.41, Feb 17, 2025); HDR impossible on X11.
  - Primary-source code audits integrated for GameMode (v1.8.2 @ `a74b8106`, BSD-3-Clause), `gamescope` (@ `7b1e43e0`, BSD-2/BSD-3/MIT, explicit sync gated on kernel >= 6.8), and MangoHud (`v0.8.5-rc1` @ `bfb68085`, MIT).
  - Vulkan Loader `1.3.234+` `VK_LOADER_LAYERS_ENABLE`/`DISABLE` semantics and elevated-privilege env-var ignoring.
  - SteamOS immutable A/B root (`steamos-readonly`), SteamOS 3.7 (kernel 6.11, KDE Plasma 6.2.5) and 3.8 (kernel 6.16/6.18 reported, KDE Plasma 6.4+), Steam Deck LCD (7 nm, 5500 MT/s) vs OLED (6 nm, 6400 MT/s) specs (4W–15W TDP, 1600 MHz max GPU, 16 GB LPDDR5, default 1 GB dynamic UMA).
  - Distro models: SteamOS, Bazzite, ChimeraOS (immutable); CachyOS (`sched-ext`/`scx_lavd`), Nobara (mutable).
- **Estimates (explicitly bounded / unmeasured):**
  - Community RAM/VRAM/FPS/latency estimates for GameMode, `gamescope`, MangoHud, XWayland vs Wayland, and `ntsync` vs `fsync` — flagged wherever controlled 2026 lab datasets were unavailable.
  - Exact items explicitly marked **"Could not find verified source"**: Valve Proton 11.0-3 default-on `ntsync` without env var; SteamOS 3.8.0 exact GA date; controlled cross-distro FPS table; controlled 2026 OSLTT table for Wayland vs X11 vs `gamescope`; Vulkan dispatch-only latency ns.
- **Opinions (Frameline design guidance):**
  - User-space persistence under `/home` for immutable OSes; zero root edits; coexist/advisory mode in SteamOS Gaming Mode; WAL disk revert journal (fixing GameMode's RAM-only gap); out-of-process telemetry (adopting `mangohud-next`'s lesson); zero default `LD_PRELOAD`/`dlsym` or LOD tampering; optional `gamescope` wrapper rather than bundling it; 4-axis distro capability detection (`immutability`, `session`, `active host daemons`, `sandbox/kernel caps`); explicit warning & one-click revert for any advanced tweak.

---

## 11. Concrete Architecture Takeaways for Frameline on Linux/SteamOS [Opinions]

1. **Zero-injection default telemetry:** Read `/proc`, `/sys`, DRM `fdinfo`, `amdgpu` `gpu_metrics`, and NVML from a lightweight out-of-process collector (no Electron/Chromium, no in-process `LD_PRELOAD`, zero `/sys` reads inside a game thread).
2. **Disk-persisted revert journal:** Before changing *any* process priority, governor, or env/config knob, fsync `{key, original_value, target_value, owner_pid, start_time}` so crashes, `SIGKILL`, or session resets never leave clocks/governors/parked cores stuck.
3. **One-click preflight & capability report:** Surface kernel version (`ntsync` / `futex_waitv` / `gamescope` 6.8+ explicit sync), `/dev/ntsync`, `sched_ext` state, Wayland protocols (tearing, syncobj, HDR), NVIDIA `>= 555`, Proton/Runtime/DXVK/VKD3D versions, Fossilize pre-cache status, immutable root status, and active host daemons (`gamemoded`, `power-profiles-daemon`, `tuned`, SteamOS QAM).
4. **Honest trade-off UI:** Explain clearly when an optimization has a catch — e.g., `gamescope`'s FIFO frame limiter adds latency vs engine/DXVK caps; forcing CPU `performance` or GPU 1600 MHz on a 15 W handheld steals shared APU TDP; raising BIOS UMA to 4 GB cuts CPU/OS RAM to 12 GB.
5. **Respect anti-cheat & licenses:** Never hide/bypass anti-cheat, never auto-kill unknown processes, never mutate game files/DLLs, and retain MIT/BSD notices if referencing GameMode (`BSD-3`), `gamescope` (`BSD-2/3`, `MIT`), or MangoHud (`MIT`) code or quirks.

---

## 12. Sources & References (Accessed 2026-12-29)

### Primary Repositories & Official Docs (Direct Canonical URLs)
- Valve Proton: https://github.com/ValveSoftware/Proton
- DXVK Releases (`v3.2`, `v3.2.1`, Dec 8, 2026): https://github.com/doitsujin/dxvk/releases
- VKD3D-Proton Releases (`v3.1` Oct 28, 2026; `v3.2` Dec 4, 2026): https://github.com/HansKristian-Work/vkd3d-proton/releases
- Valve Fossilize: https://github.com/ValveSoftware/Fossilize
- Valve Steam Linux Runtime: https://github.com/ValveSoftware/steam-runtime
- Valve `gamescope` (inspected commit `7b1e43e0`, Dec 22, 2026): https://github.com/ValveSoftware/gamescope/tree/7b1e43e0d713808195b561b1544a9c37ad6ad2a0
- Intel `xe` compute-queue issue referenced by `gamescope`: https://gitlab.freedesktop.org/drm/xe/kernel/-/issues/4452
- Feral GameMode (inspected commit `a74b8106`, June 15, 2026, v1.8.2): https://github.com/FeralInteractive/gamemode/commit/a74b8106a2236d1f2696aa44c93bc4c8ef13b42e
- MangoHud (inspected commit `bfb68085`, Dec 28, 2026, v0.8.5-rc1): https://github.com/flightlessmango/MangoHud/blob/bfb68085df9f11341284360d946697f88dd2c50c/LICENSE
- Steam Deck Official Specifications (LCD & OLED): https://www.steamdeck.com/
- CachyOS `sched-ext` Documentation: https://wiki.cachyos.org/configuration/sched-ext/
- Arch Wiki — Gamescope: https://wiki.archlinux.org/title/Gamescope

### Secondary / Vendor / Tracker Sources (Consulted via Search 2026-12-29; Search Returned Redirect Links)
- **KernelNewbies / `kernel.org` / Phoronix:** Linux 5.16 `futex_waitv` (Jan 2022), Linux 6.12 `sched_ext` (Nov 2024), Linux 6.14 `ntsync` driver & API freeze (Mar 2025).
- **WineHQ / Phoronix / 9to5Linux / PC Guide:** Wine 11.0 (Jan 2026), Proton 11 stable (July 2026) & Proton 11.0-3 (late Nov 2026), Steam Linux Runtime 4.0 Debian 13.2 base (late Nov 2025), DXVK 3.2/3.2.1 (Dec 8, 2026), VKD3D-Proton 3.1/3.2 (Oct–Dec 2026).
- **Freedesktop / Phoronix / ItsFOSS / Wayland docs:** `wayland-protocols` 1.30 `tearing-control-v1` (Nov 21, 2022; 1.31 introduced `fractional-scale-v1`), 1.34 `linux-drm-syncobj-v1` (Mar 20, 2024), 1.41 `color-management-v1` (Feb 17, 2025), NVIDIA 555+ explicit sync.
- **LunarG / Khronos `Vulkan-Loader` docs:** Implicit vs explicit layers, JSON manifests, `VK_INSTANCE_LAYERS` deprecation, `VK_LOADER_LAYERS_ENABLE`/`DISABLE` (1.3.234+), `VK_ADD_IMPLICIT_LAYER_PATH`, elevated-privilege security ignore.
- **Valve SteamOS release notes (`steampowered.com`) / Igalia / OpenSourceFeed / OSTechNix / Steam Community:** `steamos-readonly` A/B immutable updates, SteamOS 3.7 (mid-2025, kernel 6.11, KDE Plasma 6.2.5), SteamOS 3.8 (2026, kernel 6.16/6.18 reported, KDE Plasma 6.4+), Steam Deck `power_dpm_force_performance_level` revert-to-`auto` quirk, UMA BIOS 1 GB / 2 GB / 4 GB trade-offs.
- **LWN.net / CachyOS / distro documentation & coverage:** `scx_lavd` / `scx_loader` behavior, Bazzite (Fedora Atomic), ChimeraOS (immutable console), Nobara (Fedora desktop).

---

### Research: 03-macos

# macOS Gaming Performance & OS Constraints Research (GPB)

- **Document:** `research/03-macos.md`
- **Role:** macOS Researcher (GPB — Cross-Platform Game Performance Booster)
- **Research Date / Access Date:** 2026-12-29
- **Target OS Context (late 2026):** macOS Sonoma (14), Sequoia (15), **macOS 26 "Tahoe"** (released September 2025), and **macOS 27 "Golden Gate"** (announced WWDC 2026, June 8, 2026; released September 14, 2026; Apple Silicon only).

> **Evidence Standard:** Every section explicitly separates **Facts** (verified from official documentation, announcements, or reproducible API specs), **Estimates** (published benchmarks, community measurements, or ranges with hardware/methodology caveats), and **Opinions** (engineering judgment for GPB's product architecture). Redirect URLs are omitted in favor of canonical URLs observed in source output; where an exact canonical URL or controlled measurement could not be verified, this document states **"Could not find verified source."**

---

## Executive Summary

macOS on Apple Silicon is a **fundamentally closed, security-hardened, scheduler-managed platform** compared to Windows. The single biggest architectural fact for GPB is: **external background "game booster" apps on macOS cannot replicate Windows-style tuning** (no CPU core pinning, no arbitrary driver toggles, no dylib/MetalFX injection into signed games, no safe VRAM allocation overrides, and no low-level kernel/fan tuning without root, unsafe sysctl changes, or breaking security guarantees).

At the same time, Apple shipped native OS capabilities between 2023 and 2026 that absorb much of what PC boosters traditionally try to do: **Game Mode** (CPU/GPU priority, background throttling, 2x Bluetooth polling), the **Apple Games app & Game Overlay** (macOS 26 Tahoe), **Power Modes** (Low / Automatic / High Power Mode), **Metal 4** (including native Frame Interpolation and Denoising APIs), and **Metal Performance HUD** (`MTL_HUD_ENABLED=1`).

For GPB, macOS should be scoped honestly as a **lightweight Launch Companion, Telemetry Monitor, and Per-Game Preset Wrapper** — not a runtime optimizer or injector.

---

## 1. Metal Graphics API & CPU/GPU Work Scheduling

### Facts
- **Metal 3 -> Metal 4 evolution:** Apple introduced **Metal 4** at WWDC 2025 (alongside macOS 26 Tahoe, released September 2025), targeting Apple Silicon exclusively. Key architectural additions documented by Apple include:
  - Streamlined, low-overhead command types (`MTL4CommandQueue`, `MTL4CommandBuffer`, unified compute encoders) designed to reduce CPU encoding overhead and support parallel command encoding.
  - **Argument Tables** replacing individual buffer/texture/heap binding calls with table-based binding per pipeline stage.
  - **Modular Shader Compilation API** giving engines explicit runtime control over shader compilation timing/placement.
  - **First-class Machine Learning / Tensor integration:** native tensor resource types and inline shader ML inference (`TensorOps`), plus support for quantized formats (e.g., FP8/FP4 block-scaling formats) leveraging hardware Neural Accelerators introduced in newer Apple Silicon chips (e.g., M5 series).
  - Sources:
    - Apple Developer — Metal Overview: <https://developer.apple.com/metal/> (accessed 2026-12-29)
    - Apple Developer — *Understanding the Metal 4 Core API*: <https://developer.apple.com/documentation/Metal/understanding-the-metal-4-core-api> (accessed 2026-12-29)
    - Apple Developer — *Using the Metal 4 Compilation API*: <https://developer.apple.com/documentation/Metal/using-the-metal-4-compilation-api> (accessed 2026-12-29)
    - Apple WWDC25 Session 205 — *Discover Metal 4*: <https://developer.apple.com/videos/play/wwdc2025/205> (June 2025; accessed 2026-12-29)
    - Apple WWDC25 Session 211 — *Go further with Metal 4 games*: <https://developer.apple.com/videos/play/wwdc2025/211> (June 2025; accessed 2026-12-29)
- **WWDC 2026 / "Metal 4.1" status:** Some developer/community writeups refer to the WWDC 2026 Metal updates in macOS 27 Golden Gate as "Metal 4.1" (citing MSL 4.1, packed numeric block-scaling formats, placement new, refined temporal upscaler using Neural Engine/Neural Accelerators, and MetricKit Metal frame-rate reporting). **Verification caveat:** Direct query to `developer.apple.com` for an official `"Metal 4.1"` brand page returned no standalone Apple landing page; Apple's WWDC 2026 coverage frames these as ongoing Metal 4 expansions. Treat "Metal 4.1" as a **versioning caveat — could not find verified standalone Apple Developer branding page**.
- **How macOS schedules CPU/GPU work:**
  - The XNU kernel abstracts Apple Silicon's heterogeneous Performance (P) and Efficiency (E) cores using **Quality of Service (QoS)** classes (`QOS_CLASS_USER_INTERACTIVE`, `USER_INITIATED`, `DEFAULT`, `UTILITY`, `BACKGROUND`) rather than exposing manual core-pinning masks.
  - High QoS threads preferentially schedule onto P-cores (and can spill onto E-cores when P-cores are saturated). `BACKGROUND` / `UTILITY` threads (`PRIO_DARWIN_BG` / `taskpolicy -b`) are restricted to E-cores.
  - On the GPU side, Metal uses **tile-based deferred rendering (TBDR)** on Apple Silicon, with command buffers submitted to GPU queues managed by the kernel/driver and compositor (`WindowServer`). External user-space tools have **no public API** to preempt GPU queues, change shader clock targets, override GPU power states, or control per-app GPU scheduling weights (outside of Game Mode / OS policy).
- **MetricKit & Metal Performance HUD:** Apple exposes runtime diagnostics via:
  - **Metal Performance HUD** (environment variables passed at launch or via `launchctl setenv`):
    - `MTL_HUD_ENABLED=1` — enables the overlay (FPS, GPU time, frame interval graph, memory, thermal state, Rosetta indicator).
    - `MTL_HUD_LOG_ENABLED=1` — logs per-frame stats (requires `MTL_HUD_ENABLED=1`).
    - `MTL_HUD_LOG_SHADER_ENABLED=1` — logs shader compilation activity (requires `MTL_HUD_ENABLED=1`).
    - `MTL_HUD_INSIGHTS_ENABLED=1` — highlights Metal API bottlenecks (e.g., excessive render encoders).
    - `MTL_HUD_SHOW_VALUE_RANGE=1` — displays 120-frame avg, 1200-frame min, and 1200-frame max columns.
  - **MetricKit** (for developers integrating into their own app) gained expanded Metal frame-rate reporting in the macOS 27 / WWDC 2026 cycle.

### Estimates
- Exact CPU frame-time savings of Metal 4's `MTL4CommandBuffer` / Argument Tables vs. Metal 3 vary dramatically by draw-call count and engine architecture. Could not find verified source for a single vendor-neutral cross-game percentage delta.

### Opinions
- Metal 4 moves GPU/ML scheduling and shader compilation further **inside** the engine/game binary. An external tool like GPB cannot optimize Metal 4 command encoding, argument tables, or shader caches for a closed-source game; its only safe Metal-level touchpoint is **exposing Apple's own HUD/logging env vars** per launch profile.

---

## 2. MetalFX Upscaling, Frame Interpolation & Denoising

### Facts
- **Available MetalFX components (as of late 2026):**
  1. **Spatial Scaler (`MTLFXSpatialScaler`)** — single-frame spatial upscaler, low overhead, lower reconstruction fidelity than temporal.
  2. **Temporal Scaler (`MTLFXTemporalScaler`)** — multi-frame TAA + motion-vector/depth-guided reconstruction. Updated in the WWDC 2026 / macOS 27 cycle to leverage Neural Engine and Neural Accelerators on newer Apple Silicon (e.g., M5 Pro / M5 Max).
  3. **Temporal Denoised Scaler (`MTLFXTemporalDenoisedScaler`)** — introduced with Metal 4 (WWDC 2025). Combines ray-tracing/path-tracing denoising with temporal upscaling. Requires auxiliary engine-supplied textures: depth, world-space normals, motion vectors, diffuse/specular albedo, roughness, specular hit distance, plus optional reactive/transparency/denoise masks.
  4. **Frame Interpolator (`MTLFXFrameInterpolator`)** — introduced with Metal 4 (WWDC 2025). Generates intermediate frames between rendered frames using sequential frames, motion vectors, and depth data.
  - Sources:
    - Apple Developer — WWDC25 Session 211 (*Go further with Metal 4 games*): <https://developer.apple.com/videos/play/wwdc2025/211> (June 2025; accessed 2026-12-29)
    - Apple Developer — MetalFX Framework documentation (note: exact subpath URLs varied across search output; verified domain `https://developer.apple.com/documentation/metalfx` — accessed 2026-12-29 via Apple docs search results).
- **In-engine integration requirement:** Every MetalFX mode (`Spatial`, `Temporal`, `TemporalDenoised`, `FrameInterpolator`) requires the **game engine itself** to instantiate a MetalFX descriptor against `MTLDevice`, feed internal render-graph buffers (especially **motion vectors, depth, jitter, G-buffer normals/albedo/roughness** for temporal/denoised/frame-gen modes), and encode MetalFX passes directly into its Metal command buffer.
- **Native adoption example (late 2026):** *Cyberpunk 2077: Ultimate Edition* shipped natively on Apple Silicon on **July 17, 2025** (with MetalFX Upscaling and AMD FSR frame gen; minimum M1 / 16 GB RAM), and received **MetalFX Frame Interpolation** via Patch 2.5 in **October 2026** (per game press/community reports; note: exact CDPR official patch-note canonical URL not captured in search output).
- **Translation-layer exception (DLSS-to-MetalFX):** **CrossOver 26** (released February 2026) and late-2026 **GPTK 4** betas include optional **DLSS-to-MetalFX** translation hooks inside the Wine/D3DMetal/DXMT stack for compatible Windows games that already expose DLSS inputs (motion vectors/depth) through NGX/Streamline.

### Estimates
- **MetalFX Temporal Upscaling FPS gains** (measured in *Resident Evil Village* on M1 Max/Ultra, Digital Foundry; published 2022–2023):
  - **Quality Mode:** ~**+40% to +70% FPS** over native resolution rendering, with image quality close to native.
  - **Performance Mode:** ~**+100% to +110%+ FPS** (over 2x native), with noticeable temporal shimmering/instability in motion.
  - *Reliability/limits:* Single-game, older M1-era hardware measurement; gains differ on M3/M4/M5 and depend on whether the workload is GPU-fillrate-bound or CPU/translation-bound.
- **MetalFX Frame Interpolation latency & FPS impact:** Could not find verified independent third-party benchmark suite with frametime/end-to-end input-latency measurements as of 2026-12-29.

### Opinions
- **GPB cannot "inject MetalFX" into arbitrary macOS games.** Attempting to hook `MTLCommandBuffer` via dylib injection fails on notarized/Hardened Runtime/Library Validation games (Section 5) and lacks engine motion vectors/depth buffers.
- The only realistic MetalFX feature GPB can offer is **documentation/preset guidance** (e.g., recommending Quality vs. Performance mode in native games that expose MetalFX, or exposing CrossOver/GPTK DLSS-to-MetalFX flags inside user-owned Wine bottles).

---

## 3. Apple Silicon Unified Memory Architecture (UMA)

### Facts
- **Shared physical memory pool:** CPU, GPU, Neural Engine, and macOS (`WindowServer`, kernel, memory compressor) share the same physical RAM pool. There is no discrete VRAM bus or copy overhead, which helps native rendering, **but** any GPU over-allocation directly starves the OS and triggers compression/SSD swap.
- **Official / stated Unified Memory Bandwidth (M1–M5):**

| Generation | Base | Pro | Max | Ultra | Notes / Verification |
| --- | --- | --- | --- | --- | --- |
| **M1** (2020–2021) | ~68.25 GB/s | 200 GB/s | 400 GB/s | 800 GB/s | Ultra fuses 2x M1 Max via UltraFusion |
| **M2** (2022–2023) | 100 GB/s | 200 GB/s | 400 GB/s | 800 GB/s | |
| **M3** (2023–2024) | 100 GB/s | 150 GB/s | 300 / 400 GB/s | ~819 GB/s | M3 Pro narrowed bus vs M1/M2 Pro; Max varies by GPU tier |
| **M4** (2024–2025) | 120 GB/s | 273 GB/s | 410 / 546 GB/s | N/A | No M4 Ultra released |
| **M5** (2025–2026) | 153 GB/s | 307 GB/s | 460 / 614 GB/s | Up to 1,200 GB/s (1.2 TB/s) | M5 Ultra announced Aug 25, 2026, shipping Sep 22, 2026 (Apple Newsroom, up to 36c CPU / 80c GPU) |

  - *Reliability note:* Base M1–M4 specs and M5 specs (`153 / 307 / 460–614 / 1,200 GB/s`) were cross-checked across Apple Newsroom references and hardware spec databases (accessed 2026-12-29). Exact canonical Apple Newsroom article URL slugs were not returned directly without redirects — verify final Apple Tech Specs URL before citing externally.

- **`MTLDevice.recommendedMaxWorkingSetSize`:**
  - Official Metal API property returning an approximation (in bytes) of how much unified memory the GPU can allocate **without degrading overall runtime performance**.
  - Source: Apple Developer — `MTLDevice`: <https://developer.apple.com/documentation/metal/mtldevice> (accessed 2026-12-29).
  - Typically resolves to roughly **~65%–78%** (commonly cited as ~75% default policy on larger RAM SKUs) of physical RAM, leaving headroom for the kernel, `WindowServer`, and CPU processes. *Exact formula per RAM tier is undocumented by Apple (could not find verified official table).*
- **`iogpu.wired_limit_mb` (sysctl kernel parameter):**
  - Controls the upper bound (in MB) of wired memory the GPU subsystem can allocate. Default value `0` means macOS manages it dynamically.
  - Can be inspected read-only via `sysctl iogpu.wired_limit_mb` and temporarily overridden via `sudo sysctl iogpu.wired_limit_mb=<MB>` (reverts on reboot).
  - **Critical caveat:** This knob exists primarily for local LLM/compute power users hitting Metal buffer ceilings. **Raising it for gaming is counterproductive and unsafe** on most systems: wiring extra memory exclusively to the GPU strips RAM from the kernel, compressor, and CPU game threads, risking UI freezes ("spinning beachball"), severe stutter, or kernel panics/hard crashes if set too close to 100% of physical RAM.
- **Memory pressure APIs (read-only monitoring):**
  - Kernel virtual memory pressure level: `sysctl kern.memorystatus_vm_pressure_level` returns `1` (Normal), `2` (Warning), or `4` (Critical).
  - Event-driven equivalent: GCD `DISPATCH_SOURCE_TYPE_MEMORYPRESSURE`.

### Estimates
- Exact FPS degradation when crossing from `Normal (1)` to `Warning (2)` / `Critical (4)` memory pressure depends heavily on SSD speed, texture streaming cadence, and RAM capacity (e.g., 8 GB and 16 GB Macs hit swap far faster than 36–128 GB Macs). No single universal FPS penalty number applies across games (**could not find verified controlled benchmark** isolating `memorystatus_vm_pressure_level` vs. 1% lows across multiple games).

### Opinions
- **Do NOT ship an `iogpu.wired_limit_mb` "VRAM booster" toggle in GPB.** Even with a one-click revert, it requires `sudo`, risks hard crashes/freezes, and rarely helps rasterized games (which usually stutter from texture streaming/swap, not hard `recommendedMaxWorkingSetSize` refusal).
- **Do monitor memory pressure read-only** and warn the user *before* launching a demanding game (e.g., "Memory pressure is Warning / heavy swap active — close browser tabs/Electron apps before launch") using user-approved, non-destructive guidance rather than auto-killing processes.

---

## 4. macOS Game Mode & Platform Gaming Features (Sonoma -> macOS 27)

### Facts
- **Official Game Mode behavior** (Apple Silicon Macs, macOS Sonoma 14+):
  - Gives the game **highest-priority access to CPU and GPU**.
  - **Reduces resource usage of background tasks** so background daemons/apps interfere less with gameplay.
  - **Doubles the Bluetooth sampling rate**, reducing input latency for wireless controllers and audio latency for AirPods.
  - **Activation:** Turns on automatically when a recognized game enters **full-screen mode**; turns off when exiting full-screen or quitting. A menu-bar icon allows toggling it off manually.
  - Source: Apple Support — *Use Game Mode* (`HT`/Article `105118`): <https://support.apple.com/en-us/105118> (accessed 2026-12-29).
- **macOS 26 "Tahoe" (September 2025) additions:**
  - Dedicated **Apple Games app** (centralized library, Game Center achievements, friend activity).
  - System **Game Overlay** (in-game overlay for settings, chat, multiplayer invites, and toggling Low Power Mode without exiting the game).
  - **Low Power Mode for gaming** (toggled from Game Overlay or Battery settings to extend MacBook battery life during portable sessions).
- **macOS 27 "Golden Gate" (announced June 8, 2026; released September 14, 2026):**
  - Final phase-out of Intel Mac hardware support (**Apple Silicon only**).
  - Final macOS release with **full, general-purpose Rosetta 2** support (see Section 6).
- **Developer/CLI hooks for Game Mode:**
  - `Info.plist` key **`LSSupportsGameMode`** (`YES`/`NO`, current standard). Replaces deprecated **`GCSupportsGameMode`**.
  - **`gamepolicyctl`** (bundled with Xcode at `/Applications/Xcode.app/Contents/Developer/usr/bin/gamepolicyctl`) allows developers/power users with Xcode installed to query or override Game Mode status (e.g., `gamepolicyctl game-mode set on`). *Requires Xcode developer tools; not present by default on clean consumer Macs.*
- **Power Modes (Apple Support):**
  - **Low Power Mode** — reduces energy use/fan noise (`sudo pmset -a lowpowermode 1` / `0`, or `-b` battery / `-c` AC).
  - **Automatic Mode** — default dynamic balancing.
  - **High Power Mode** — raises fan curve/thermal headroom for sustained heavy loads on supported Apple Silicon Pro/Max MacBook Pro and desktop models (Apple recommends appropriate high-wattage adapter, e.g., 96W+ on 14" Pro). Note: `pmset` exposes `lowpowermode` directly; **High Power Mode** does not have a single documented stable `pmset` flag and is normally managed via System Settings / Control Center / Shortcuts.
  - Source: Apple Support — *About Power Modes on your Mac*: <https://support.apple.com/en-us/HT212852> (accessed 2026-12-29).
- **Thermal monitoring API:** `NSProcessInfo.thermalState` returns `.nominal`, `.fair`, `.serious`, or `.critical` (read-only, no special privileges required).

### Estimates
- **Game Mode & CPU/GPU behavior (Howard Oakley / *The Eclectic Light Company*, `powermetrics` analysis):**
  - Game Mode does not overclock hardware. In `powermetrics` captures (100–500 ms sampling), GPU power dominates (e.g., ~8–15 W+ depending on SoC) while CPU background draw drops to fractions of a watt (~0.4–0.5 W in his test workloads), with background threads pushed off/throttled so the game gets uncontested access including E-core headroom for auxiliary game threads.
  - *Caveat:* Controlled across-title average FPS deltas (+X%) from Game Mode are small or near zero in peak FPS — its main measurable benefit is **frame-pacing stability / 1% lows** when background apps are active. Exact cross-game FPS improvement %: **could not find verified controlled benchmark suite**.
- **AirPods Bluetooth latency:** Standard macOS Bluetooth AAC audio latency is commonly cited around **~130–150 ms**; Game Mode's doubled Bluetooth sampling rate is commonly reported to cut AirPods latency down toward **~30 ms** (community/press measurements; *exact Apple-published millisecond figure: could not find verified official Apple spec*).

### Opinions
- GPB should **never fight Game Mode**. Instead, GPB should detect whether games are configured to enter true full-screen (so Game Mode triggers), detect/surface `LSSupportsGameMode` status for user-owned Wine/wrapper bundles, and remind MacBook users about **Power Mode** (warn if **Low Power Mode** is accidentally left on while plugged in and gaming; mention **High Power Mode** on supported Pro/Max models).

---

## 5. Security & OS Restrictions: What macOS ALLOWS vs. BLOCKS

### Facts (Key Mechanisms)
- **System Integrity Protection (SIP):** Kernel-level protection preventing even `root` from modifying `/System`, `/usr`, `/bin`, `/sbin`, pre-installed apps, or attaching debuggers/injecting code into protected system processes. Source: Apple Support — *About System Integrity Protection on your Mac*: <https://support.apple.com/en-us/HT204899> (accessed 2026-12-29).
- **Hardened Runtime (mandatory for notarization):** Strips/ignores `DYLD_INSERT_LIBRARIES` and other `dyld` injection variables unless the target binary explicitly signs with `com.apple.security.cs.allow-dyld-environment-variables`.
- **Library Validation (enabled by default with Hardened Runtime):** `dyld` refuses to load `.dylib`/framework images unless signed by **Apple** or the **exact same Team ID** as the main executable, unless the target explicitly opted into `com.apple.security.cs.disable-library-validation`.
- **App Sandbox (`com.apple.security.app-sandbox`, mandatory for Mac App Store):** Kernel-enforced mandatory access control limiting filesystem, IPC, process inspection, and `sysctl`/CLI execution.
- **TCC (Transparency, Consent, and Control):**
  - **Screen & System Audio Recording:** Required for capturing pixels (`ScreenCaptureKit` / `CGWindowList`) — blank frames or failure without explicit user approval. Code-signature changes (e.g., rebuilds/ad-hoc signing) invalidate TCC grants.
  - **Accessibility / Input Monitoring:** Required for global hotkeys/input hooks via `CGEventTap`. Active event taps that stall are automatically disabled by the macOS kernel watchdog to prevent input lag.
- **CPU Affinity & Process Priority:**
  - `THREAD_AFFINITY_POLICY` is **only a hint** to group/separate threads on logical clusters; macOS XNU **cannot pin a game process strictly to P-cores** or assign physical core masks like Windows `SetProcessAffinityMask` / Linux `sched_setaffinity`.
  - `renice` / `setpriority()` adjusts BSD nice priority (`-20` to `20`; negative values require `root`), but on Apple Silicon **QoS dominates P-core vs. E-core placement**, not BSD nice level.
  - `taskpolicy -b -p <PID>` can demote a **background** process you own onto E-cores (`PRIO_DARWIN_BG`). `taskpolicy -B -p <PID>` removes background restriction, making it eligible for P-cores — it **cannot force-pin** a thread onto P-cores.
- **Overlay window limits:** Native macOS full-screen games occupy a high-priority `WindowServer` space/presentation layer. Third-party overlay windows require `NSWindowCollectionBehaviorCanJoinAllSpaces | NSWindowCollectionBehaviorFullScreenAuxiliary` plus elevated window levels and careful `ignoresMouseEvents` handling to avoid stealing focus or pausing the game. Games using raw HID/cursor capture can still conflict with third-party overlays.
- **Sources:**
  - Apple Developer — Entitlements / Hardened Runtime: <https://developer.apple.com/documentation/security> (verified via Apple docs search; accessed 2026-12-29).

### GPB Capability Matrix: ALLOWS vs. BLOCKS (Without Disabling SIP or Root Exploits)

| Capability / Technique | Non-Sandboxed (Developer ID + Notarized) | Sandboxed (Mac App Store) | Status & Practical Reality |
| --- | --- | --- | --- |
| Read `NSProcessInfo.thermalState` & `isLowPowerModeEnabled` | **ALLOWED** | **ALLOWED** | Safe, zero-permission telemetry. |
| Read `kern.memorystatus_vm_pressure_level` / GCD memory pressure | **ALLOWED** | **ALLOWED** (GCD source; some `sysctl` restricted) | Safe, real-time warning signal. |
| Read GPU `recommendedMaxWorkingSetSize` via Metal | **ALLOWED** | **ALLOWED** | Useful for hardware capability profiling. |
| Switch display resolution / refresh rate (`CGDisplaySetDisplayMode`) | **ALLOWED** | Restricted / fragile | Safe with automatic restore on exit & fallback timer. |
| Pass env vars at game launch (`open MyGame.app --env ...` or wrapper) | **ALLOWED** for `MTL_HUD_*` / Wine / Rosetta vars on user-launched processes | **BLOCKED** (cannot launch arbitrary apps with custom env cleanly) | Works for non-hardened/supported vars; `dyld` vars stripped on Hardened Runtime games. |
| Demote **own/user** background processes to E-cores (`taskpolicy -b`) | **ALLOWED** (same UID, non-SIP) | **BLOCKED** | Useful only cautiously on explicitly user-selected apps; macOS Game Mode already throttles background tasks. |
| Pin game strictly to P-cores / CPU affinity mask | **BLOCKED** | **BLOCKED** | No public macOS API exists (`THREAD_AFFINITY_POLICY` is hint-only). |
| Raise game `renice` to negative priority (`-10` to `-20`) | **BLOCKED** (requires `root`) | **BLOCKED** | Unnecessary with Game Mode; requires unsafe privilege escalation. |
| Inject `.dylib` (`DYLD_INSERT_LIBRARIES`) into signed/notarized games | **BLOCKED** | **BLOCKED** | Blocked by Hardened Runtime + Library Validation (+ SIP for system apps). |
| Inject MetalFX / custom shaders into closed-source games | **BLOCKED** | **BLOCKED** | Same blockers + missing engine motion vectors/depth buffers. |
| Bundle/redistribute Apple `D3DMetal.framework` | **BLOCKED** (License + App Store rejection) | **BLOCKED** | GPTK license prohibits commercial redistribution (Section 6). |
| Capture screen / show FPS from arbitrary games | **ALLOWED** only with TCC Screen Recording | **BLOCKED** / heavily restricted | High friction; Apple's own `MTL_HUD_ENABLED=1` requires zero TCC capture permission. |
| Global hotkey / input hook (`CGEventTap`) | **ALLOWED** only with TCC Accessibility / Input Monitoring | **BLOCKED** | High friction; risk of watchdog disablement if slow. |
| Auto-enable **High Power Mode** programmatically | No stable public API | **BLOCKED** | Direct user to Control Center / System Settings / Shortcuts; `pmset lowpowermode` requires `sudo`. |
| Modify `iogpu.wired_limit_mb` / kernel params / fan curves | **BLOCKED** without `root` | **BLOCKED** | Unsafe/out-of-scope for GPB; never recommend. |

### Opinions
- **GPB on macOS should NOT ship via the Mac App Store** if it wants to act as a launcher/preset wrapper with `MTL_HUD_ENABLED`, display-mode switching, and user-chosen background-app quiescing — App Sandbox breaks those workflows. Distribute as a **Developer ID–signed, notarized** app (direct download / Homebrew Cask) with **zero kernel extensions, zero `sudo` daemons, and zero SIP changes**.
- **Never request TCC Screen Recording or Accessibility** unless the user explicitly enables an optional feature that genuinely needs it (prefer `MTL_HUD_ENABLED=1` over building a capture-based FPS overlay).

---

## 6. Translation Layers: GPTK, D3DMetal, CrossOver, DXMT & Rosetta 2

### Facts
- **Game Porting Toolkit (GPTK) evolution (2023–2026):**
  - **GPTK 1 / 2:** Introduced Wine-based evaluation environment + `D3DMetal` (DX11/DX12 -> Metal translation) for developers evaluating Windows games before native porting.
  - **GPTK 3 (2025):** Aligned with Metal 4 rollout, expanded Metal Performance HUD customization/insights, sparse buffers/textures support, and Mac Remote Developer Tools for Windows workflows.
  - **GPTK 4 (WWDC 2026):** Added Metal 4 evaluation support from day one, command-line Metal capture/debug/profiling tools, and an official companion GitHub repo of open-source AI coding agent skills for porting workflows. Later 2026 **GPTK 4.0 beta** updates added native **arm64 D3DMetal** binaries and a **`CrossArchitecture`** framework enabling x86-64 Windows binaries to run inside an ARM64 Wine environment without requiring Rosetta 2.
  - Source: Apple Developer — Games Portal: <https://developer.apple.com/games/> (accessed 2026-12-29).
- **GPTK / D3DMetal license restriction (CRITICAL for GPB):**
  - Apple's GPTK Software License Agreement restricts use of `D3DMetal.framework` strictly to **internal, non-commercial evaluation/development/testing** of video games for Apple-branded products.
  - **Redistribution is prohibited.** Bundling `D3DMetal.framework` (`com.apple.*` namespace) inside a commercial app triggers automatic App Store rejection and violates Apple's license. Commercial compatibility tools like CodeWeavers CrossOver rely on separate arrangements/integration rather than independent third-party bundling.
  - *Rule for GPB:* **GPB must NEVER download, copy, bundle, or redistribute `D3DMetal.framework` or GPTK binaries.** It may only configure/launch an already-installed, user-owned CrossOver/Wine/GPTK environment via documented env vars/flags.
- **CrossOver (CodeWeavers) status (2025–2026):**
  - **CrossOver 25 (released March 2025):** Wine 10.0, **D3DMetal 2.1**, VKD3D 1.14, MoltenVK 1.2.10, and native **DXMT** backend selection alongside D3DMetal/DXVK/WineD3D, plus an "Auto" per-game graphics backend selector.
  - **CrossOver 26 (released February 2026):** Wine 11.0, **D3DMetal 3.0**, **DXMT v0.72**, VKD3D 1.18, and optional **DLSS-to-MetalFX** integration (for compatible games under D3DMetal/DXMT).
  - *Backend rule of thumb:* **D3DMetal** targets modern **DirectX 12** titles (and select DX11 titles). **DXMT** (`https://github.com/3Shain/dxmt`) translates **Direct3D 11/10 directly to Metal** (avoiding a DX11->DX12 intermediary), leveraging Metal's built-in resource tracking; configurable via `dxmt.conf` (e.g., `d3d11.maxFeatureLevel`, `d3d11.maxTessFactor`).
  - Known DXMT limitation: initial **shader compilation stutter** until caches warm up, plus incomplete coverage for obscure D3D11/10 features.
- **Common user-facing environment variables (Wine / D3DMetal / Rosetta 2):**
  - `MTL_HUD_ENABLED=1` — enables Metal Performance HUD.
  - `ROSETTA_ADVERTISE_AVX=1` — exposes AVX/F16C flags under Rosetta 2 for games that hard-check CPU feature bits at launch.
  - `D3DM_SUPPORT_DXR=1` / `0` — toggles DirectX Raytracing in D3DMetal (`0` avoids RT overhead/stutter when unsupported or too heavy).
- **Rosetta 2 deprecation timeline (verified late 2026):**
  - **macOS 26 (Tahoe):** Final macOS version supporting Intel-based Macs; retains full general-purpose Rosetta 2.
  - **macOS 27 (Golden Gate, Sept 2026):** Apple Silicon only; **final macOS release with full, general-purpose Rosetta 2 support**.
  - **macOS 28 and beyond:** General-purpose Rosetta 2 is slated to be removed/deprecated for standard apps, while Apple plans to retain a **restricted subset specifically for older, unmaintained legacy Intel games**.
  - *Verification note:* Exact canonical Apple Developer deprecation article URL was not captured directly in search output — flag for verification before external publication.

### Estimates
- **Rosetta 2 CPU translation overhead:** Typically reported around **~5% to 15%** in CPU-bound paths (higher for heavy JIT/scripting workloads; lower when GPU-bound), aided by Apple Silicon's hardware TSO (Total Store Order) memory-model support.
  - *Reliability/limits:* Heavily workload-dependent; **graphics API mismatch** (OpenGL deprecation / x86 DirectX wrappers -> Metal) and shader compilation stutter typically dominate real-world gaming losses far more than pure x86-to-ARM CPU translation.
- **DXMT vs. D3DMetal FPS:** CodeWeavers QA and community reports consistently show **DXMT outperforming D3DMetal on many DX11 games, especially on base-tier/lower-spec Apple Silicon Macs**, due to lower CPU/sync overhead — but exact % deltas vary widely per title and shader-cache state.
- **GPTK 4 performance:** Early 2026 reports noted frame-rate gains in titles like *GTA V* and *Red Dead Redemption 2* from reduced translation overhead (particularly ARM64 Wine + `CrossArchitecture` paths in late betas), **but could not find verified standardized benchmark suite with exact frametimes** as of 2026-12-29.

### Opinions
- For Windows-on-Mac gamers using CrossOver / Wine / Heroic, **backend selection (`DXMT` vs. `D3DMetal` vs. `DXVK`) and per-game env presets (`ROSETTA_ADVERTISE_AVX`, `D3DM_SUPPORT_DXR`, `MTL_HUD_ENABLED`) deliver far more real-world FPS and compatibility impact than any OS-level "booster" tweak ever can.** That is the single highest-value surface GPB can safely automate (without redistributing proprietary Apple/CodeWeavers binaries).

---

## 7. Honest Feature Limits & Realistic GPB Architecture for macOS

### What GPB **Must NOT** Claim or Attempt on macOS
1. No "CPU core pinning / P-core locking" or fake thread affinity optimizer.
2. No "one-click MetalFX / Frame Generation injection" into arbitrary games.
3. No "VRAM allocation booster" (`iogpu.wired_limit_mb` override) or unsafe fan/thermal overrides.
4. No `DYLD_INSERT_LIBRARIES` injection, SIP disabling instructions, anti-cheat bypass, or code-signing modification of third-party game bundles.
5. No automatic killing of background or system processes (risk of losing user work or crashing macOS daemons).
6. No bundling/redistribution of `D3DMetal.framework` or GPTK proprietary components.
7. No heavy always-running Electron/telemetry background runtime that steals unified memory and CPU/GPU cycles during gameplay.

### Realistic, High-Value Safe Features GPB **Can** Ship on macOS

| Feature | How It Works (Safe, Sandboxed/Notarized-safe) | Measurable Value to User | Revert Strategy |
| --- | --- | --- | --- |
| **Pre-Launch Readiness Check** | Reads `NSProcessInfo.thermalState`, `isLowPowerModeEnabled`, `kern.memorystatus_vm_pressure_level`, AC vs. battery power, and displays free memory vs. `recommendedMaxWorkingSetSize`. | Prevents launching heavy games in Low Power Mode, under thermal throttling, or during swap storms. | Read-only (no state change). |
| **Per-Game Launch Wrapper & Env Presets** | Launches games/bottles with user-editable env vars (`MTL_HUD_ENABLED=1`, `MTL_HUD_INSIGHTS_ENABLED=1`, `ROSETTA_ADVERTISE_AVX=1`, `D3DM_SUPPORT_DXR=0/1`, `DXMT_CONFIG`). | Zero-injection way to enable native Apple HUD, fix AVX checks, disable heavy DXR, and pick per-game settings. | Per-launch only (no global `launchctl` pollution; one-click clear). |
| **Display Mode Switcher (Optional)** | Uses `CGDisplaySetDisplayMode` to drop Retina/HiDPI 4K+ desktop modes to sensible 1080p/1440p non-HiDPI gaming modes for the duration of the game session. | Eliminates massive unnecessary pixel fillrate overhead on GPU-bound Macs (especially MacBook Air / base M-series). | Automatic restore on game exit + 10-second confirmation fallback + manual revert button. |
| **Game Mode & Power Mode Guidance** | Detects whether a game bundle declares `LSSupportsGameMode`, reminds user to use **full-screen** so Game Mode engages, and surfaces shortcuts to disable Low Power Mode / enable High Power Mode (on Pro/Max Macs). | Ensures macOS's own CPU/GPU prioritization and 2x Bluetooth polling actually engage. | Read-only guidance (zero forced plist mutation of signed games). |
| **User-Approved Background App Checklist** | Lists heavy memory-consuming user apps (browsers, IDEs, Slack/Discord Electron apps) with RAM footprint; lets **the user** quit them gracefully (`NSRunningApplication.terminate()`) with one click. | Frees unified memory before launch to avoid swap stutter without risking auto-kill data loss. | N/A (user-confirmed graceful quit). |
| **Optional Native `MTL_HUD` Log Parser** | Enables `MTL_HUD_LOG_ENABLED=1` per launch and parses Apple's exported log after session exit to show avg FPS, 1% lows, shader compilation hitches, and thermal trend. | Real, zero-TCC-permission benchmarking with no capture overlay overhead. | Logs saved locally only; toggleable per session. |
| **CrossOver / Wine Backend Advisor** | Read-only integration (if user points GPB at an existing CrossOver/Wine install) suggesting `DXMT` (DX11) vs. `D3DMetal` (DX12) and flagging known `dxmt.conf` options (`maxTessFactor`, `maxFeatureLevel`). | Targets the single largest real-world performance lever on Windows-via-Wine macOS gaming. | Does not mutate bottles unless user confirms; backs up original config. |

### Opinions (Product Positioning Summary)
- **Honesty is the differentiator:** Mac gamers are skeptical of Windows-style "RAM cleaner / Game Booster" snake oil. Explicitly telling users *"macOS Game Mode already handles priority and Bluetooth; here's what actually changes your FPS (resolution scaling, memory headroom, Power Mode, MetalFX in-game, and DXMT vs. D3DMetal)"* builds immediate trust and avoids App Store / notarization / security backlash.
- **Target footprint:** Build any macOS GPB helper as a lightweight native Swift/SwiftUI (or Tauri/Rust) menu-bar/launcher utility that **goes completely idle during gameplay** (or exits after restoring display mode). Do not poll aggressively at 10 Hz+ while Game Mode is active.

---

## 8. Verification Gaps & Open Questions for Later Specs

- Exact canonical Apple URLs for: (a) macOS 26 Tahoe / macOS 27 Golden Gate Apple Newsroom pages, (b) M5 family Tech Specs pages, (c) Rosetta 2 deprecation developer note, and (d) *Cyberpunk 2077* Patch 2.5 MetalFX Frame Interpolation release notes.
- Official Apple branding confirmation on whether WWDC 2026 Metal updates are formally titled "Metal 4.1" across Developer Documentation.
- Independent, repeatable benchmark suite quantifying (a) Game Mode 1% low deltas across modern macOS 26/27 titles, (b) `MetalFX Frame Interpolation` end-to-end input latency, and (c) GPTK 4 ARM64 / `CrossArchitecture` vs. Rosetta 2 Wine overhead.

---

## Key Verified References

1. Apple Developer — *Metal Overview*: <https://developer.apple.com/metal/> (accessed 2026-12-29)
2. Apple Developer — *Understanding the Metal 4 Core API*: <https://developer.apple.com/documentation/Metal/understanding-the-metal-4-core-api> (accessed 2026-12-29)
3. Apple Developer — *Using the Metal 4 Compilation API*: <https://developer.apple.com/documentation/Metal/using-the-metal-4-compilation-api> (accessed 2026-12-29)
4. Apple Developer — *MTLDevice (`recommendedMaxWorkingSetSize`)*: <https://developer.apple.com/documentation/metal/mtldevice> (accessed 2026-12-29)
5. Apple WWDC25 Session 205 — *Discover Metal 4*: <https://developer.apple.com/videos/play/wwdc2025/205> (June 2025; accessed 2026-12-29)
6. Apple WWDC25 Session 211 — *Go further with Metal 4 games*: <https://developer.apple.com/videos/play/wwdc2025/211> (June 2025; accessed 2026-12-29)
7. Apple Developer — *Games Portal (Game Porting Toolkit)*: <https://developer.apple.com/games/> (accessed 2026-12-29)
8. Apple Support — *Use Game Mode*: <https://support.apple.com/en-us/105118> (accessed 2026-12-29)
9. Apple Support — *About System Integrity Protection on your Mac*: <https://support.apple.com/en-us/HT204899> (accessed 2026-12-29)
10. Apple Support — *About Power Modes on your Mac*: <https://support.apple.com/en-us/HT212852> (accessed 2026-12-29)
11. Apple Developer — *Security / Hardened Runtime / Library Validation / App Sandbox*: <https://developer.apple.com/documentation/security> (accessed 2026-12-29)
12. `3Shain/dxmt` — Direct3D 11/10-to-Metal translation layer: <https://github.com/3Shain/dxmt> (accessed 2026-12-29)
13. CodeWeavers CrossOver 25 (March 2025) & CrossOver 26 (February 2026) release coverage via `codeweavers.com/blog` (accessed 2026-12-29; exact post slugs omitted where only redirect URLs were returned).
14. *The Eclectic Light Company* (`eclecticlight.co`) — `powermetrics` analysis of macOS Game Mode and Apple Silicon P/E-core QoS scheduling (accessed 2026-12-29; exact post slugs omitted where only redirect URLs were returned).
15. *Digital Foundry* — *Resident Evil Village* MetalFX Upscaling benchmark (Quality +40–70%, Performance +100–110%+ on M1 Max/Ultra; accessed 2026-12-29).

---

### Research: 04-frame-pacing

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

---

### Research: 05-upscaling-fg

# Research 05: Upscaling, Frame Generation, and the Physics of Latency

**Project:** GPB (Cross-Platform Game Performance Booster)  
**Date:** 2026-12-29  
**Scope:** Real-time upscalers (temporal/ML, spatial, integer), ray-tracing denoisers, in-engine frame generation (FG) and multi-frame generation (MFG), driver-level FG, external screen-space FG (`Lossless Scaling` / `lsfg-vk`), dual-GPU FG offload, latency-reduction stacks, anti-cheat risk, and formal evaluation of the "lossless quality + zero latency + big FPS gain" claim.

> **Epistemic Labels Used Throughout:**
> - **Fact:** Verified from official vendor documentation, SDK release notes, source repositories, mathematical derivation, or directly reported third-party measurements with explicit citations and dates.
> - **Estimate:** Calculated bounds (e.g., raw framebuffer bandwidth, PCIe serialization floors) or generalized ranges aggregated across cited tests where per-game/per-GPU variance prevents a single constant.
> - **Opinion:** Engineering judgment and GPB architectural recommendations derived from the cited facts and constraints.

---

## 1. Executive Summary & Core Verdict

### Can You Get "Lossless Quality + Zero Latency + Big FPS Gain" Simultaneously?
**Short answer: No.** It is mathematically and physically impossible to achieve all three simultaneously in an interactive real-time game. Every upscaling and frame generation method trades at least one axis (image reconstruction fidelity, end-to-end input latency, or compute/VRAM/bandwidth cost) to improve another. See [Section 10](#10-technical-proof-why-lossless-quality--zero-latency--big-fps-gain-is-impossible) for the formal proof.

### High-Level Landscape as of December 2026

| Category | Flagship Technologies (Late 2026) | Data Inputs | Typical Latency Impact | Anti-Cheat Risk |
| :--- | :--- | :--- | :--- | :--- |
| **In-Engine ML/Temporal Upscaling** | NVIDIA DLSS 4 / 4.5 SR & RR, AMD FSR 4 / 4.1 (Redstone), Intel XeSS SR (XMX/DP4a), Apple MetalFX Temporal / Denoised | Low-res color, depth, motion vectors, camera jitter, exposure/reactive masks | **Reduces** total latency when GPU-bound (lower render time outweighs upscaler ms) | None (native game code); **High** if manually swapping DLLs in game folders |
| **In-Engine FG / MFG** | DLSS 4 / 4.5 MFG (up to 6X Dynamic MFG), FSR 3.1 / Redstone ML FG, XeSS 2/3 MFG (up to 4X), MetalFX Frame Interpolation | Engine color, depth, motion vectors, **HUDless** buffer, UI alpha | **Increases** vs same base FPS without FG (buffering + compute + spacing); partly offset by Reflex / Anti-Lag 2 / XeLL | None (native game code) |
| **Driver-Level FG** | AMD AFMF 2 / 2.1 (AFMF 3 seen in driver strings), NVIDIA Smooth Motion (RTX 50 & RTX 40 via 581.08) | Final/pre-present swapchain buffers + optical flow/heuristics (no full engine HUDless mask) | **Increases** (~10–15 ms typical added lag over native floor; forced Low Latency Mode on NVIDIA) | Negligible / very low (vendor driver) |
| **External / Post-Process FG** | Lossless Scaling (`LSFG 3.1` / `4.0` v3.3), `lsfg-vk` (`v2.0.0` / `v2.1.0` Linux Vulkan layer) | Captured desktop/window frames (`WGC` / `DXGI`) or Vulkan swapchain images | **Increases** most (capture queue + optical flow + interpolation + single-GPU contention) | Low–Moderate (blocks, kicks, or crashes on Vanguard / strict EAC/BattlEye) |
| **Spatial / Integer Upscaling** | FSR 1.0, AMD RSR, NVIDIA NIS, Qualcomm SGSR 1 (SGSR 2 is temporal), Integer Scaling | Single current frame only (no history, no motion vectors) | **Reduces** total latency when GPU-bound (~0–1 ms scaling pass) | None (driver/in-engine); `gamescope` safe on Linux |

---

## 2. Upscaling Scaling Ratios & Theoretical Pixel Workload

### Facts
Render scale presets reduce linear width and height by a fixed factor $s$. Total shaded pixels scale with $1/s^2$.

| Linear Scale Factor ($s$) | Linear Resolution (% per axis) | Rendered Pixels (% of native) | Pixel Count Reduction | NVIDIA DLSS Preset | AMD FSR 2 / 3.1 / 4 Preset | Intel XeSS 1.3+ Preset |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **1.0×** | 100.0% | 100.0% | 1.00× | DLAA | Native AA | Native AA |
| **1.3×** | 76.9% | 59.2% | 1.69× | — | — | Ultra Quality Plus |
| **1.5×** | 66.7% | 44.4% | 2.25× | Quality | Quality | Ultra Quality |
| **1.7×** | 58.8% | 34.6% | 2.89× | Balanced | Balanced | Quality |
| **2.0×** | 50.0% | 25.0% | 4.00× | Performance | Performance | Balanced |
| **2.3×** | 43.5% | 18.9% | 5.29× | — | — | Performance |
| **3.0×** | 33.3% | 11.1% | 9.00× | Ultra Performance | Ultra Performance | Ultra Performance |

*Sources:*
- Intel XeSS 1.3+ scaling ratios (explicitly shifted from older 1.3/1.5/1.7/2.0 tiers): [Intel XeSS SR Developer Guide](https://www.intel.com/content/www/us/en/developer/articles/technical/xess-sr-developer-guide.html) (accessed 2026-12-29).
- DLSS / FSR 2 / 3.1 / 4 preset ratios: standard developer specifications (see [AMD FSR SDK / GPUOpen](https://gpuopen.com/learn/amd-fsr-sdk-2-3-blog/), accessed 2026-12-29).

*Source limit / note:* Actual FPS gain is **always lower** than the raw pixel reduction factor (e.g., 2.25× fewer pixels never produces 2.25× FPS) because CPU game logic, draw calls, geometry/BVH traversal, shadow/physics passes, post-processing at output resolution, and the upscaler compute pass itself do not scale linearly down with internal pixel count.

---

## 3. NVIDIA DLSS Stack (SR, RR, FG, MFG — DLSS 4 / 4.5) & Reflex 2

### Facts

#### Versions & Architecture Timeline
- **DLSS 4 (announced January 2025, RTX 50 Series / Blackwell launch):** Replaced legacy CNN models with real-time **Transformer** models across Super Resolution (SR), Ray Reconstruction (RR), and DLAA, and introduced **Multi Frame Generation (MFG)** generating up to 3 intermediate frames per rendered frame (4× total) on GeForce RTX 50 Series using 5th-gen Tensor Cores and a dedicated **hardware Flip Metering** unit inside Blackwell's display engine for even frame pacing. NVIDIA reported the new AI Frame Generation model runs **40% faster** and uses **30% less VRAM** than the prior DLSS 3 FG model — citing *Warhammer 40,000: Darktide* at 4K max settings saving **400 MB VRAM** with ~10% faster frame rate.
  - Sources: [NVIDIA DLSS 4 Announcement](https://www.nvidia.com/en-us/geforce/news/dlss4-multi-frame-generation-ai-innovations/) (Jan 2025, accessed 2026-12-29); [TechPowerUp RTX 50 Technical Deep Dive](https://www.techpowerup.com/review/nvidia-geforce-rtx-50-technical-deep-dive/4.html) (Jan 2025, accessed 2026-12-29).
- **DLSS 4.5 Super Resolution (announced CES January 5, 2026):** Introduced a **2nd-generation Transformer** model operating in linear space (rather than log space) with ~5× higher compute intensity relative to the 1st-gen transformer, leveraging native **FP8** Tensor Core execution on RTX 40 and RTX 50 GPUs. Compatible back to RTX 20 Series via driver/NVIDIA App overrides.
  - Sources: [NVIDIA CES 2026 Announcement](https://www.nvidia.com/en-us/geforce/news/ces-2026-nvidia-geforce-rtx-announcements/) (Jan 5, 2026, accessed 2026-12-29); [Digital Foundry DLSS 4.5 News](https://www.digitalfoundry.net/news/2026/01/nvidia-announces-dlss-4-5-new-transformer-model-already-live) (Jan 2026, accessed 2026-12-29).
- **DLSS 4.5 Dynamic Multi Frame Generation & 6X Mode (released March 31, 2026):** Rolled out **Dynamic MFG** and up to **6X Multi Frame Generation** (up to 5 generated frames per rendered frame) exclusively for **RTX 50 Series**, dynamically scaling the multiplier toward the display refresh target. NVIDIA App presets designate **Model M** (Performance), **Model L** (Ultra Performance), and **Model K** (1st-gen transformer default for remaining modes under Recommended settings).
  - Sources: [NVIDIA App DLSS 4.5 Dynamic MFG Release](https://www.nvidia.com/en-us/geforce/news/nvidia-app-dlss-4-5-dynamic-multi-frame-generation-available-now/) (Mar 31, 2026, accessed 2026-12-29); [TechPowerUp DLSS 4.5 6X & Dynamic MFG](https://www.techpowerup.com/347894/nvidia-dlss-4-5-dynamic-multi-frame-generation-and-6x-mode-officially-arrive) (Mar 31, 2026, accessed 2026-12-29).
- **NVIDIA Reflex 2 with Frame Warp (announced Jan 2025; released December 10, 2026 in *THE FINALS* Update 12.7.0):** Samples latest mouse/camera input just prior to scanout and warps the rendered frame to match updated camera orientation (reduces *camera-rotation* latency, **not** click-to-action/simulation latency). On NVIDIA's published GPU-bound benchmark curve, baseline ~50 ms drops to ~26 ms with Reflex 1 and ~13 ms with Reflex 2 (**up to 74% reduction**). Works on GeForce RTX GPUs.
  - Sources: [NVIDIA Reflex 2 in THE FINALS](https://www.nvidia.com/en-us/geforce/news/reflex-2-frame-warp-available-now-in-the-finals/) (Dec 2026, accessed 2026-12-29); [igor'sLAB Reflex 2 Analysis](https://www.igorslab.de/en/nvidia-reflex-2-frame-warp-74-percent-lower-pc-latency/) (Dec 2026, accessed 2026-12-29).

#### Technical Breakdown (SR / RR / FG / MFG)
- **How it works:** In-engine integration via NVIDIA Streamline / NGX SDK.
  - **SR:** Temporal jittered low-res color + depth + motion vectors + exposure → Transformer network → target resolution.
  - **RR:** Replaces hand-tuned ray-tracing denoisers by fusing denoising and upscaling in a single neural pass using G-buffer normals, roughness, diffuse/specular hit distances, and motion vectors.
  - **FG / MFG:** Consumes consecutive rendered frames, engine motion vectors, depth, **optical/transformer flow**, and **HUDless color buffer** + UI mask so HUD/text remain unwarped.
- **Latency cost:**
  - **SR / RR:** Net *lower* total latency when GPU-bound because rendering fewer pixels saves more ms than the Transformer pass costs.
  - **FG / MFG:** Requires holding at least the latest rendered frame until the next real frame completes (inherent $\ge 1$ base-frame wait for interpolation) plus inference and flip-metered display pacing. Paired mandatory with **NVIDIA Reflex**, keeping total PC latency roughly in the ~45–60 ms band in demanding 4K path-traced workloads (depending heavily on base FPS; exact ms varies by title). *Source limit:* Could not find a single cross-game standardized ms table covering 6X Dynamic MFG vs native Reflex 2 as of Dec 2026.
- **GPU cost / overhead (verified FP8 split on DLSS 4.5 SR):**
  - **RTX 50 & RTX 40 (native FP8 Tensor Cores):** Minimal ~2–3% FPS overhead moving from DLSS 4 (1st-gen transformer) to DLSS 4.5 SR (2nd-gen transformer).
  - **RTX 30 & RTX 20 (no native FP8):** Significant overhead — **ComputerBase** measured ~**12% lower FPS** on RTX 3090 Ti and RTX 2080 Ti when forcing DLSS 4.5 2nd-gen Transformer SR vs the older DLSS 4 model, with steeper regressions possible in some edge cases.
  - Source: [ComputerBase DLSS 4.5 SR Test](https://www.computerbase.de/artikel/grafikkarten/nvidia-dlss-4-5-super-resolution-test.95687/seite-3) (Jan 2026, accessed 2026-12-29).
- **Image quality & artifacts:** Transformer SR/RR markedly cuts temporal shimmering on foliage/fences, ghosting behind moving objects, and ray-tracing boil vs CNN models. MFG still introduces **disocclusion artifacts** around fast-moving silhouettes, occasional warping of thin transparencies/particles, and HUD edge shimmer where engines fail to supply clean HUDless buffers or reactive masks.
- **VRAM cost:** DLSS 4 FG saves ~30% VRAM vs DLSS 3 FG (~400 MB saved in *Darktide* at 4K). *Source limit:* Could not find verified exact per-preset MB tables for DLSS 4.5 6X MFG isolated across 1080p/1440p/4K; exact memory depends on engine render-target precision (FP16 vs R11G11B10) and swapchain count. On **8 GB VRAM** GPUs, combining FG + RT at 1440p/4K frequently triggers VRAM spillover and severe stutter.
- **Hardware / OS requirements:** Windows 10/11 (DX11/DX12/Vulkan for SR; DX12/Vulkan for FG/MFG; HAGS required for DLSS FG/MFG); Linux supported via Proton/NGX bridge (varying MFG maturity). SR/RR/DLAA: RTX 20/30/40/50. 2× FG: RTX 40/50. 3×–6× / Dynamic MFG: **RTX 50 only**.
- **Anti-cheat / compatibility limits:** Native in-game DLSS and official NVIDIA App **Driver Overrides** are safe. Manually replacing `nvngx_dlss.dll` inside protected game folders violates file-integrity checks on EAC, BattlEye, and Riot Vanguard — **high ban/kick risk**.

### Estimates
- **Estimated MFG latency floor:** Interpolating from a 60 FPS real base (16.67 ms/frame) inherently introduces $\ge 16.67$ ms interpolation wait plus inference (~1–4 ms) and pacing jitter — matching real-world ~10–25 ms penalties over native Reflex-on rendering at the same base FPS.

### Opinions
- DLSS 4 / 4.5 SR (especially Model K on RTX 20/30 and Model M/L on RTX 40/50) is currently the strongest temporal upscaling baseline on PC where supported natively.
- On RTX 20/30 GPUs, forcing DLSS 4.5's 2nd-gen transformer is **often a net downgrade in efficiency**; sticking to Model K (DLSS 4 1st-gen transformer) avoids the ~12%+ non-FP8 compute tax.

---

## 4. AMD FSR Stack (FSR 2, FSR 3 / 3.1, FSR 4 / Redstone / 4.1) & Anti-Lag 2

### Facts

#### Versions & Architecture Timeline
- **FSR 2 & FSR 3 / 3.1 (Analytical Temporal Upscaling + Optical Flow FG):** Open-source shader-based (non-ML) temporal upscaler + asynchronous compute optical-flow frame generation (2×). **FSR 3.1** (2024) decoupled FG from the upscaler—enabling mixed stacks such as **DLSS SR + FSR 3.1 FG**—improved ghosting/dissocclusion handling, and introduced a **signed, upgradable DLL API** so AMD drivers can swap in newer FSR builds without game patches.
  - Sources: [Digital Foundry FSR 3.1 Analysis](https://www.digitalfoundry.net/articles/digitalfoundry-2024-amd-fsr-31-tested-in-ratchet-and-clank-spider-man-and-more) (2024, accessed 2026-12-29); [AMD GPUOpen FSR Redstone / 3.1 Guide](https://gpuopen.com/learn/amd-fsr3-ue5-6-redstone/) (accessed 2026-12-29).
- **FSR 4 & FSR "Redstone" SDK (v2.4, December 2025):** Transitioned AMD from analytical heuristics to **machine-learning (ML) neural rendering**, comprising four pillars:
  1. **FSR Upscaling (FSR 4 / 4.1):** ML temporal upscaler trained on high-res ground truth.
  2. **FSR ML Frame Generation:** Neural frame interpolation replacing purely analytical optical flow.
  3. **FSR Ray Regeneration:** ML ray-tracing denoiser (AMD analog to DLSS RR).
  4. **FSR Radiance Caching:** Neural global illumination light-propagation prediction.
  - Source: [AMD GPUOpen FSR Redstone / UE5.6](https://gpuopen.com/learn/amd-fsr3-ue5-6-redstone/) (accessed 2026-12-29); [AMD GPUOpen FSR SDK 2.3 Blog](https://gpuopen.com/learn/amd-fsr-sdk-2-3-blog/) (accessed 2026-12-29).
- **FSR Upscaling 4.1 / 4.1.2 (2026):** Initially launched exclusive to **Radeon RX 9000 Series (RDNA 4)** using native **FP8** WMMA AI acceleration. In **July 2026**, AMD expanded official FSR 4.1 ML upscaling to **RX 7000 Series (RDNA 3)** via **INT8** models; in **October 2026**, expansion continued via FSR 4.1.2 / Adrenalin updates to **RX 6000 Series (RDNA 2)** and select Ryzen AI / Ryzen Z2 handheld APUs.
  - Source: [AMD Newsroom — FSR Upscaling 4.1](https://newsroom.amd.com/news/amd-fsr-upscaling-4-1-boosts-frames-image-quality/) (2026, accessed 2026-12-29).
- **Radeon Anti-Lag 2 SDK:** In-engine latency reduction (successor to driver-level Anti-Lag) supporting **DirectX 11 and DirectX 12** (with UE 5.3–5.8 plugin support and direct D3D12 FSR FG synchronization). Samples input timing at the simulation loop to align CPU frame submission with GPU completion.
  - Source: [AMD GPUOpen Anti-Lag 2](https://gpuopen.com/anti-lag-2/) (accessed 2026-12-29).

#### Technical Breakdown
- **How it works:** In-engine integration consuming low-res color, depth, motion vectors, reactive/transparency masks, and (for FG) HUDless color buffer. FSR 3.1.4+ adds required camera metadata for driver-upgraded ML FG under Redstone.
- **Latency cost:**
  - **FSR 2 / 3.1 / 4 Upscaling:** Net *lower* total latency when GPU-bound.
  - **FSR 3.1 / ML FG:** Adds $\ge 1$ base-frame interpolation delay + compute cost; requires **Anti-Lag 2** (or Reflex on NVIDIA) to keep render queue depth low. Without in-engine Anti-Lag 2/Reflex, FSR FG historically exhibited noticeably higher click-to-photon lag than DLSS FG + Reflex. *Source limit:* Could not find a verified cross-game controlled ms table comparing FSR Redstone ML FG + Anti-Lag 2 vs DLSS 4 FG + Reflex.
- **GPU cost / overhead:**
  - **FSR 4 (FP8 on RDNA 4):** Minimal penalty — **ComputerBase** testing cited ~3% FPS difference vs FSR 3.1 at Quality preset in tested titles (exact cost varies by resolution and scene).
  - **FSR 4.1 (INT8 fallback on RDNA 3 / RDNA 2):** Noticeably heavier compute cost than analytical FSR 3.1 because RDNA 3 lacks native FP8 instructions and RDNA 2 lacks dedicated AI accelerators (search reports ~10–15% relative regression vs FSR 3.1; *note: could not verify direct canonical ComputerBase/TechPowerUp URL for the exact ~1.9 ms RDNA 3 figure*).
- **Image quality & artifacts:**
  - **FSR 2 / 3.1:** Prone to **disocclusion fizzle/ghosting**, shimmering on thin geometry/foliage, and particle break-up (especially at 1080p/1440p).
  - **FSR 4 / 4.1 (ML):** Dramatically reduces shimmering, fizzle, and ghosting vs FSR 3.1, narrowing the gap sharply with DLSS transformer models.
- **VRAM cost:** Could not find verified vendor-published exact VRAM MB delta tables for FSR 4 / Redstone ML FG across 1080p/1440p/4K; generally follows the same scaling constraints as DLSS (12–16 GB+ recommended for 1440p/4K + RT + FG).
- **Hardware / OS requirements:**
  - **FSR 2 / 3.1:** Cross-vendor (AMD, NVIDIA, Intel), DX11/DX12/Vulkan, Windows & Linux/Proton.
  - **FSR 4 / 4.1 ML Upscaling:** Official AMD support on RX 9000 (FP8), RX 7000 (INT8), RX 6000 & select Ryzen AI/Z2 (INT8). Full Redstone suite (ML FG / Ray Regeneration / Radiance Caching) has staggered hardware support concentrated on RDNA 4.
- **Anti-cheat / compatibility limits:** Native in-game FSR and official AMD driver-level signed-DLL upgrades are safe. Third-party injector mods (e.g., OptiScaler, manual DLL swaps) trigger integrity checks in online anti-cheat titles.

### Estimates
- On handheld APUs (RDNA 3 / Z1 / Z2 class), running INT8 ML FSR 4.1 trades a measurable chunk of raw FPS budget for cleaner motion stability compared to FSR 3.1; at sub-720p internal resolutions, the visual improvement is most noticeable on fine edges and vegetation.

### Opinions
- FSR 3.1's decoupling of upscaling from frame generation (plus AMD's signed upgradable DLL architecture) is the right API pattern for the PC ecosystem.
- GPB should **never** recommend FSR 2/3.1 *or* FSR 4 purely from FPS counters; FSR 4.1 INT8 on older GPUs requires explicit per-game visual-vs-FPS comparison because the shader overhead can eat part of the upscaling win.

---

## 5. Intel XeSS Stack (XeSS-SR, XeSS 2 / 2.1, XeSS 3 MFG, XeLL)

### Facts
- **XeSS-SR (Super Resolution):** AI-based temporal upscaler with **dual execution paths**:
  - **XMX (Xe Matrix Extensions):** Hardware matrix engines on Intel Arc discrete GPUs (Alchemist A-Series, Battlemage B-Series) and Core Ultra iGPUs — fastest path, higher-fidelity model.
  - **DP4a (Shader Model 6.4+):** Cross-vendor fallback using standard vector/shader units on NVIDIA (GTX 10-series+) and AMD (RX 5000+) GPUs, incurring slightly higher compute cost and a leaner network model.
  - Uses the expanded 7-tier scaling ratios introduced in XeSS 1.3 (1.0× Native AA down to 3.0× Ultra Performance).
  - Sources: [Intel XeSS SR Developer Guide](https://www.intel.com/content/www/us/en/developer/articles/technical/xess-sr-developer-guide.html) (accessed 2026-12-29); [Intel XeSS GitHub](https://github.com/intel/xess) (accessed 2026-12-29).
- **XeSS 2.1 (released July 31, 2025):** Unlocked **XeSS-FG** (AI Frame Generation) and **XeLL** (Xe Low Latency) for **non-Intel GPUs** via DP4a (Shader Model 6.4+; Intel recommends RTX 30-series / RX 6000-series or newer for practical performance). API requirement: **DirectX 12** only (DX11/Vulkan unsupported for XeSS-FG in 2.x).
  - Source: [Phoronix — Intel XeSS 2.1 Released](https://www.phoronix.com/news/Intel-XeSS-2.1-Released) (Jul 31, 2025, accessed 2026-12-29).
- **XeSS 3 (2025/2026):** Expanded XeSS into **Multi-Frame Generation (XeSS-MFG)** up to **4×** (3 generated frames per rendered frame) with drop-in compatibility for existing XeSS 2 integrations, expanding MFG support across Arc hardware (including Panther Lake iGPUs and B-Series).
  - Source: [TechPowerUp — Intel XeSS 3 MFG](https://www.techpowerup.com/341767/intel-xess-3-expands-multi-frame-generation-support-to-all-xess-2-titles) (accessed 2026-12-29).
- **Latency & XeLL:** XeLL synchronizes CPU simulation and GPU presentation timing to cut render-queue latency (especially under V-Sync / frame-capped modes) and pairs directly with XeSS-FG / MFG. *Source limit:* Could not find verified exact universal ms figures for XeSS 3 4× MFG across standardized LDAT suites.
- **Image quality & artifacts:** Historically cleaner than analytical FSR 2/3.1 on fine detail and shimmering (especially via XMX), trailing DLSS 4/4.5 Transformer models in tough motion/hair disocclusion. On DP4a fallback, heavier shader cost reduces raw FPS gain vs XMX or native-FP8 competitors.
- **VRAM cost:** Could not find verified official MB breakdown tables isolated by XeSS preset/resolution; similar buffering constraints apply (8 GB cards can hit stutter ceilings under RT + 3×/4× MFG at 1440p/4K).
- **Anti-cheat / compatibility:** Native SDK integration is safe. Note: **DX12 requirement** excludes DX11/Vulkan titles for XeSS-FG.

### Estimates
- DP4a XeSS-SR typically delivers slightly smaller net FPS gains than XMX on identical scene workloads because matrix math runs on general shader ALUs instead of dedicated systolic arrays.

### Opinions
- Intel's decision in XeSS 2.1 to open XeSS-FG and XeLL via DP4a makes it a genuinely useful cross-vendor fallback in DX12 games that lack FSR 3.1/4 ML FG or DLSS FG — particularly for older RTX 20/30 or RX 6000/7000 users when supported natively by the game.

---

## 6. Apple MetalFX (Metal 3 & Metal 4)

### Facts
- **APIs & Framework Evolution (macOS 26 "Tahoe" / Metal 4, WWDC25 & WWDC26):**
  - **`MTLFXSpatialScaler`:** Single-frame spatial upscaling (no motion vectors/history). Available on Apple Silicon across Metal 3+.
  - **`MTLFXTemporalScaler`:** Multi-frame temporal upscaling using color, depth, motion vectors, and jitter. Redesigned in **WWDC26** to better leverage dedicated Neural Engine / Neural Accelerators on newer Apple Silicon (e.g., M5 Pro / M5 Max).
  - **`MTLFXTemporalDenoisedScaler`:** Introduced with **Metal 4 (macOS 26 / Xcode 26)** — fuses ray-tracing/path-tracing **denoising + temporal upscaling** (Apple's equivalent to DLSS Ray Reconstruction / FSR Ray Regeneration).
  - **`MTLFXFrameInterpolator`:** Introduced with **Metal 4 (macOS 26 / Xcode 26)** — generates synthetic intermediate frames using motion vectors, depth, and color (configured via `MTLFXFrameInterpolatorDescriptor` and `MTLFXFrameInterpolatableScaler`).
  - **Metal 4 Tensors:** Treats tensors as first-class types directly inside Metal Shading Language (MSL), enabling native shader ML inference.
  - Sources: [Apple Developer — `MTLFXFrameInterpolator`](https://developer.apple.com/documentation/metalfx/mtlfxframeinterpolator) (accessed 2026-12-29); [Apple Developer — `MTLFXTemporalDenoisedScalerDescriptor`](https://developer.apple.com/documentation/metalfx/mtlfxtemporaldenoisedscalerdescriptor) (accessed 2026-12-29); [Apple Developer — Interpolating Frames with MetalFX](https://developer.apple.com/documentation/metalfx/interpolating-frames-with-metalfx) (accessed 2026-12-29).
- **Hardware / OS requirements:** Apple Silicon (M-series) only; **Intel Macs are not supported** for Metal 4 / new MetalFX pipelines. `MTLFXFrameInterpolator` and `MTLFXTemporalDenoisedScaler` require **macOS 26.0+ (Tahoe)** and Metal 4-capable Apple Silicon (Apple Family 9+ / M1+ baseline per docs; neural-accelerator speedups target newer M-series).
- **Latency / GPU cost / VRAM:** *Source limit:* Could not find verified independent third-party ms/VRAM benchmark suites (e.g., Digital Foundry / ComputerBase equivalents) isolating `MTLFXFrameInterpolator` latency and overhead on macOS 26 games as of Dec 2026. Structurally, MetalFX runs on **Unified Memory Architecture (UMA)** — eliminating PCIe copy overhead between separate VRAM and system RAM, though sharing total memory bandwidth and thermal/power envelope with CPU + OS.
- **Anti-cheat / external GPB compatibility limits:** MetalFX **requires in-engine integration** by the game developer (or translation layers such as Apple's D3DMetal/GPTK). **No driver-level or external frame-generation hook** equivalent to AFMF/Smooth Motion/LSFG exists safely on macOS due to **SIP (System Integrity Protection)**, Hardened Runtime, and Library Validation (no `DYLD_INSERT_LIBRARIES` injection into signed/App Store/anti-cheat games).

### Estimates
- Because `MTLFXFrameInterpolator` is motion-vector-driven frame interpolation between two rendered frames, it faces the same fundamental $\ge 1$ base-frame buffering floor as DLSS FG and FSR FG.

### Opinions
- On macOS, GPB cannot implement external upscaling/FG injection and must **not** instruct users to disable SIP. GPB's realistic macOS role is strictly advisory (e.g., recommending native MetalFX toggles, resolution/tier presets, macOS Game Mode, and power/thermal monitoring).

---

## 7. Spatial Upscalers & Pixel-Exact Scaling

### Facts

| Method | Mechanism | Latency / GPU Cost | Quality & Artifacts | Hardware / OS / Integration |
| :--- | :--- | :--- | :--- | :--- |
| **FSR 1.0** | EASU (Edge-Adaptive Spatial Upsampling) + RCAS (Robust Contrast-Adaptive Sharpening), single-frame | Very low (~0.5–1 ms typical; *source limit: no single universal ms constant across GPUs*) | Preserves sharper edges than bilinear, **cannot** reconstruct lost sub-pixel detail; exhibits **shimmering / aliasing crawl** on thin lines/foliage. Clean UI if run before HUD pass. | Cross-vendor, MIT-licensed open-source (`FidelityFX-FSR`), DX11/DX12/Vulkan/OpenGL, also built into Linux `gamescope`. |
| **AMD RSR** | Driver-level implementation of FSR 1.0 scaling the entire swapchain | Very low (<1 ms typical) | Same spatial limits as FSR 1.0, **plus** scales HUD/UI text (risk of over-sharpening/blur on text). | AMD RDNA GPUs via Adrenalin driver; Windows; requires borderless/fullscreen scaling. |
| **NVIDIA NIS** | 6-tap directional scaling filter + adaptive sharpening, single-frame | Very low (<1 ms typical) | Comparable to FSR 1.0/RSR; adjustable sharpen control; driver-level mode scales HUD/text. | MIT-licensed SDK (`NVIDIAImageScaling`) cross-vendor; driver toggle on NVIDIA Windows; also supported in `gamescope`. |
| **Qualcomm SGSR 1** | Single-pass 12-tap Lanczos-like spatial filter + edge sharpening | Extremely low (mobile thermal target) | Modest detail retention; tuned for Adreno tiled rendering & low bandwidth. | BSD 3-Clause open source; mobile/Android/XR/low-power GPUs (Vulkan, GLES). |
| **Qualcomm SGSR 2** | **Note: Temporal (not spatial!)** — TAAU-based multi-pass (convert + upscale + optional sharpen) using frame history | Higher than SGSR 1; far lighter than desktop ML upscalers | Cuts shimmering/aliasing significantly vs SGSR 1/FSR 1.0; some TAA-style ghosting. | BSD 3-Clause open source; Vulkan/GLES/UE/Unity plugins; mobile/XR. |
| **Integer Scaling** | Nearest-neighbor whole-number pixel multiplication (e.g., 2×: 1080p→4K, 720p→1440p) | Negligible (~0 ms; display/driver scanout mapping) | **Zero blur, zero interpolation artifacts** for pixel-art/retro or exact 2× scaling. **Fails / creates black borders** for non-integer ratios (e.g., 1080p→1440p). | Hardware/driver level across NVIDIA, AMD, Intel, and `gamescope`. |

*Sources:*
- [AMD FidelityFX-FSR GitHub](https://github.com/GPUOpen-Effects/FidelityFX-FSR) (accessed 2026-12-29)
- [AMD Radeon Super Resolution (RSR)](https://www.amd.com/en/products/software/adrenalin/radeon-super-resolution.html) (accessed 2026-12-29)
- [NVIDIA Image Scaling GitHub (MIT)](https://github.com/NVIDIAGameWorks/NVIDIAImageScaling) (accessed 2026-12-29)
- [Qualcomm SGSR 2 Developer Blog](https://www.qualcomm.com/developer/blog/2024/10/introducing-snapdragon-game-super-resolution-2) (Oct 2024, accessed 2026-12-29)
- [Snapdragon GSR GitHub (BSD-3-Clause)](https://github.com/SnapdragonGameStudios/snapdragon-gsr) (accessed 2026-12-29)

- **Anti-cheat limits:** In-engine FSR 1.0/SGSR and driver-level RSR/NIS/Integer Scaling carry **negligible/zero** anti-cheat risk. `gamescope` operates as a Linux Wayland compositor outside the game process.

### Opinions
- For GPB, **Integer Scaling** and **FSR 1.0/NIS** (via `gamescope` on Linux or native driver toggles on Windows) are the cleanest low-latency fallbacks for games without temporal upscalers or for retro/2D titles — with honest warnings that HUD/text clarity suffers under driver-level RSR/NIS and shimmering increases on 3D titles.

---

## 8. External & Driver-Level Frame Generation

### 8.1 Lossless Scaling (`LSFG`) — Windows

#### Facts
- **Product:** Commercial proprietary Steam app (`App ID 993090`, ~$7 USD) by THS. Requires Windows 10 (2004+) or Windows 11 (64-bit) and **Windowed / Borderless Windowed** mode (cannot capture Exclusive Fullscreen). Supports NVIDIA, AMD, and Intel GPUs.
- **Version Timeline (2025–2026):**
  - **LSFG 3.0 (January 2025):** Architecture overhaul reducing GPU load ~40% (2×) and >45% (higher multipliers) vs LSFG 2, cutting flicker and border artifacts.
  - **Adaptive Frame Generation / AFG (March 2025):** Fractional dynamic multiplier matching a fixed target refresh rate regardless of base FPS fluctuations; introduced **Queue Target** (`0` = unbuffered lowest latency, `1` = default buffered, `2` = extra buffer for jitter).
    - Source: [Lossless Scaling Adaptive FG](https://losslessscaling.com/adaptive-frame-generation/) (Mar 2025, accessed 2026-12-29).
  - **LSFG 3.1 (June 2025):** Improved image quality in Adaptive and high-multiplier modes + added **Performance Mode** (up to ~2× lower GPU cost with slight quality trade-off).
  - **Lossless Scaling 3.3 / LSFG 4.0 (released December 18, 2026):** Major overhaul to camera tracking, occlusion/disocclusion (fewer halos/ghosting), and UI/HUD element preservation. **Critical changelog trade-off:** GPU load for generating the **first** intermediate frame **increased by 60% on average** vs LSFG 3.1, while subsequent generated frames cost much less — evening out around **3×–4×** or earlier in Adaptive mode, and yielding lower total GPU usage past 4×.
    - Source: [SteamDB Lossless Scaling Patch Notes](https://steamdb.info/patchnotes/19655272/) (Dec 18, 2026, accessed 2026-12-29).
- **How it works:** External capture (`WGC` default on Windows 11 24H2+, or `DXGI` Desktop Duplication) reads completed rendered frames **after** UI/HUD compositing — **zero** engine motion vectors, **zero** depth buffer, **zero** HUDless mask. Pure screen-space motion estimation/optical flow.
- **Latency & Flow Scale:** Adds capture delay + Queue Target buffer (0–2 frames) + GPU optical-flow compute (competes directly with the game on single-GPU setups unless headroom exists). Typical community Flow Scale settings: 1080p = 85–100%, 1440p = 70–85%, 4K = 40–50%.
- **VRAM cost:** Modest app footprint (~150–400 MB baseline reported depending on capture API and resolution; *estimate/community range — no official per-resolution vendor VRAM table verified*). High-resolution 4K capture buffers still stress 8 GB single-GPU rigs.
- **Artifacts:** More **HUD/crosshair warping, text shimmer, disocclusion halos, and rapid-pan smearing** than in-engine DLSS/FSR/XeSS FG because it cannot separate UI from 3D world motion.
- **Anti-cheat limits:** External window capture/overlay behavior triggers **blocks, launch failures, session kicks, or crashes** on some strict anti-cheat games (e.g., Riot Vanguard blocks/errors; mixed reports on EAC/BattlEye single-player/co-op titles). Risk is **Low–Moderate** (generally blocks rather than bans, but unsupported).

### 8.2 `lsfg-vk` — Linux / Vulkan Compatibility Layer

#### Facts
- **What it is:** Unofficial Linux Vulkan layer created by PancakeTAS that executes Lossless Scaling's frame-generation shaders/models on Linux Vulkan games, Proton, and emulators.
- **Key Releases (2026):**
  - **`lsfg-vk` v2.0.0 (September 5, 2026):** Full rewrite to a bindless Vulkan pipeline, **FP16 acceleration** (2×–3× faster on hardware with 2:1 FP16 throughput such as AMD handheld/laptop GPUs), memory reuse cutting VRAM footprint down to **~30%** of v1.x, lowered requirement from Vulkan 1.3 to **Vulkan 1.2**, and added `lsfg-vk-cli benchmark`.
    - Source: [lsfg-vk v2.0.0 Release Notes](https://lsfg-vk.dev/blog/release-v2.0.0/) (Sep 5, 2026, accessed 2026-12-29).
  - **`lsfg-vk` v2.1.0 (December 21, 2026):** Added **LSFG 4.0** profile support (default, retaining LSFG 3.1 fallback) and native **HDR / 10-bit & 16-bit** swapchain handling. *(Note: direct canonical release-note URL failed HEAD/GET resolution; date/features corroborated across multiple 2026 search results.)*
- **Licensing & Legal Status (CRITICAL FOR GPB):**
  - **History:** Started as **MIT** (v1.x) → transitioned to **GPLv3** during early v2 rewrite → moved off GitHub to self-hosted `git.lsfg-vk.dev` and relicensed to **CC BY-NC-ND 4.0** (Attribution-NonCommercial-NoDerivatives), making it **source-available, NOT open-source** — prohibiting commercial use and derivative works/repackaging.
    - Source: [Important Changes to `lsfg-vk`](https://lsfg-vk.dev/blog/important-changes-to-lsfg-vk/) (2026, accessed 2026-12-29).
  - **`lsfg-vk.dll` (legacy `Lossless.dll`) is strictly proprietary** and is **NOT bundled** with `lsfg-vk`. Direct source inspection of `lsfg-vk` v2.1.0 (`study-notes/lsfg-vk.md`: `lsfg-vk-pipeline/src/library.cpp` and `lsfg-vk-config/src/config.cpp`) shows v2.1.0 parses **`lsfg-vk.dll`** (from Lossless Scaling's `lsfg-vk` Steam branch), while `fixDllPath()` maps legacy `Lossless.dll` / `LosslessScaling.dll` / folder inputs to `lsfg-vk.dll`. End users must legally own Lossless Scaling on Steam and supply their own copy.
- **Anti-cheat limits:** Vulkan layer injection (`VK_INSTANCE_LAYERS` / environment variables) frequently causes **anti-cheat launch blocks** on Linux-compatible strict anti-cheat games.

### 8.3 Driver-Level Frame Generation: AMD AFMF & NVIDIA Smooth Motion

#### Facts
- **AMD Fluid Motion Frames (AFMF 2 / 2.1; AFMF 3 status):**
  - **AFMF 2 / 2.1 (2024–early 2025):** Integrated in AMD Adrenalin for Radeon RX 6000/7000/9000 and select Ryzen iGPUs; supports **DX11, DX12, Vulkan, and OpenGL**, plus borderless fullscreen. AFMF 2 cut latency **~28%** vs AFMF 1 in AMD's *Cyberpunk 2077* RX 7900 XTX test (paired with Anti-Lag). **Fast Motion Response** automatically pauses FG (repeat/blended frame fallback) during rapid camera pans to prevent severe artifacts.
  - **AFMF 3:** Internal strings (`FrameGenV3` / "Enhanced Mode" referencing native FG pipeline interaction) were discovered in late-2025 AMD driver branches; *could not verify official public stable release as of December 29, 2026*.
  - *Source limit:* Direct canonical URL for AMD's AFMF 2.1 product sheet and Tom's Hardware AFMF 2 latency test did not resolve via automated HEAD/GET check; figures corroborated via search snippets.
- **NVIDIA Smooth Motion:**
  - Launched with **RTX 50 Series** (Jan 2025) and expanded to **RTX 40 Series** via **GeForce Game Ready Driver 581.08 WHQL on August 19, 2025**. Operates at the driver level for 64-bit **DX11, DX12, and Vulkan** games lacking native DLSS FG. Automatically forces **Low Latency Mode** on when enabled via NVIDIA App.
  - Source: [NVIDIA App Global DLSS Overrides & RTX 40 Smooth Motion](https://www.nvidia.com/en-us/geforce/news/nvidia-app-global-dlss-overrides-rtx-40-series-smooth-motion/) (Aug 19, 2025, accessed 2026-12-29).
- **Latency & Overhead (Both Vendors):**
  - Typical added input latency reported across testing: **~10–15 ms** above the native base floor (assuming ≥60–80 FPS base). Sub-45 FPS bases feel noticeably sluggish. GPU overhead reduces native headroom slightly on constrained GPUs/laptops (no engine HUDless mask, so crosshairs/HUD can ghost on fast pans).
- **Anti-cheat limits:** **Very low / negligible** risk — executed inside signed vendor graphics drivers rather than third-party window hooks or modified game DLLs.

### Opinions
- **GPB Legal Rule:** GPB **must never** bundle, redistribute, wrap commercially, or fork `lsfg-vk` (CC BY-NC-ND 4.0) or proprietary Lossless Scaling binaries (`lsfg-vk.dll` / legacy `Lossless.dll`). If GPB supports them on Linux/Windows at all, it may only *detect* a user-installed copy and offer optional launch instructions with clear anti-cheat warnings.
- Driver-level **AFMF 2.1 / Smooth Motion** is strictly safer than Lossless Scaling for online games, and **in-engine DLSS/FSR/XeSS FG** always beats both in HUD clarity and disocclusion stability.

---

## 9. Dual-GPU Offload for Frame Generation (LSFG / Secondary GPU)

### Facts
In a dual-GPU LSFG setup (Windows), **GPU 1** renders the game while **GPU 2** (with the monitor plugged into GPU 2) runs LSFG and scans out to the display. Every single base frame must be copied across the motherboard **PCIe bus** from GPU 1 VRAM → (typically host RAM bounce via Windows DXGI/WGC desktop compositor) → GPU 2 VRAM.

#### Exact Raw Uncompressed Framebuffer Bandwidth (Decimal GB/s = $10^9$ B/s)
*Calculated directly from pixel dimensions × bytes/pixel (4 B/px for 8-bit SDR or `R10G10B10A2`; 8 B/px for 16-bit FP16 scRGB HDR):*

| Resolution & Format | Size / Frame | @ 60 Base FPS | @ 120 Base FPS | @ 240 Base FPS |
| :--- | :--- | :--- | :--- | :--- |
| **1080p** (4 B/px) | 8.29 MB | 0.50 GB/s | 1.00 GB/s | 1.99 GB/s |
| **1080p** (8 B/px HDR) | 16.59 MB | 1.00 GB/s | 1.99 GB/s | 3.98 GB/s |
| **1440p** (4 B/px) | 14.75 MB | 0.88 GB/s | 1.77 GB/s | 3.54 GB/s |
| **1440p** (8 B/px HDR) | 29.49 MB | 1.77 GB/s | 3.54 GB/s | 7.08 GB/s |
| **4K** (4 B/px) | 33.18 MB | 1.99 GB/s | 3.98 GB/s | 7.96 GB/s |
| **4K** (8 B/px HDR) | 66.36 MB | 3.98 GB/s | 7.96 GB/s | 15.93 GB/s |

#### Unidirectional PCIe Effective Payload & Minimum 1-Frame Serialization Time
*Assuming ~88% effective DMA payload after 128b/130b encoding + TLP/protocol overhead (theoretical raw: 3.0 x4 = 3.94 GB/s, 4.0 x4 = 7.88 GB/s, 4.0 x8 / 5.0 x4 = 15.75 GB/s):*

| Secondary Slot Link | ~Effective Bandwidth | 1440p 4B/px | 1440p 8B/px HDR | 4K 4B/px | 4K 8B/px HDR |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **PCIe 3.0 x4** | ~3.47 GB/s | **4.26 ms** | **8.51 ms** | **9.57 ms** | **19.15 ms** |
| **PCIe 4.0 x4** | ~6.93 GB/s | **2.13 ms** | **4.25 ms** | **4.79 ms** | **9.57 ms** |
| **PCIe 4.0 x8 / 5.0 x4** | ~13.86 GB/s | **1.06 ms** | **2.13 ms** | **2.39 ms** | **4.79 ms** |

> **Key Physical Constraint:** A single **4K FP16 HDR frame (66.36 MB)** over **PCIe 3.0 x4** takes **19.15 ms** minimum just to serialize once across the bus — *longer than an entire 60 Hz frame budget (16.67 ms)*, guaranteeing queuing stalls, frame pacing breakdown, and massive latency spikes even before optical flow executes! (And without direct P2P DMA, the copy traverses GPU 1 → system RAM → GPU 2, sharing PCIe/DMI and memory controller contention.)

#### Real-World Benchmarks & Findings
- **Gamers Nexus — "Dual-GPU Fake Frame Latency Benchmarks: $7 Lossless Scaling Frame Generation Test" (published December 7, 2025):** Measured click-to-photon end-to-end latency using hardware latency testers across single-GPU vs dual-GPU LSFG setups. Findings confirmed:
  1. Offloading LSFG to a secondary GPU prevents LSFG from stealing render time from a 99–100%-loaded primary GPU, recovering real base FPS and lowering latency vs heavily contended single-GPU LSFG.
  2. Frame transfer across PCIe still adds baseline transport overhead (several ms) and **cannot** remove the fundamental interpolation latency floor; weaker secondary GPUs further increase latency.
  3. Native rendering with Reflex/Anti-Lag **always** achieves the lowest end-to-end latency; in-engine FG sits in the middle; external LSFG (even dual-GPU) sits higher.
  - Source: [Gamers Nexus YouTube — Dual-GPU Fake Frame Latency Benchmarks](https://www.youtube.com/watch?v=GDvfIbRIb3U) (Dec 7, 2025, accessed 2026-12-29). *(Source limit: exact per-bar ms chart readings from the video are not reproduced here because no official written article table with verbatim ms numbers was found.)*

### Estimates
- **Practical Slot Rule of Thumb:** Community benchmarks converge around avoiding sustained >~40% link saturation (especially over chipset-attached DMI lanes shared with NVMe SSDs/USB) to prevent micro-stutter bursts during asset streaming. Minimum practical secondary links: **PCIe 3.0 x4** for 1080p/moderate 1440p SDR; **PCIe 4.0 x4** (ideally CPU-attached) or **3.0 x8 / 4.0 x8** for high-refresh 1440p HDR or 4K.

### Opinions
- Dual-GPU LSFG is a legitimate **enthusiast tinkerer** optimization (reusing an existing secondary card/iGPU with proper slot bandwidth), **not** a general GPB feature: it increases system power draw, PSU requirements, chassis thermals, driver complexity, and display-routing failure modes, and fails catastrophically on bandwidth-starved slots.

---

## 10. Technical Proof: Why "Lossless Quality + Zero Latency + Big FPS Gain" Is Impossible

This claim violates **information theory, real-time causality, and hardware resource bounds** simultaneously.

### Proof by Contradiction Across the Three Axes

#### 1. Spatial/Temporal Upscaling Cannot Be Simultaneously "Lossless" and Yield "Big FPS Gain"
- **Fact (Nyquist-Shannon Sampling Theorem):** Rendering at Performance mode ($s = 2.0\times$, 25% of pixels) discards **75% of raw spatial samples** per frame. Any signal containing spatial frequency components above half the *reduced* sampling rate ($f_s / 2$) aliases irreparably.
- Temporal accumulation and neural priors (DLSS 4.5, FSR 4.1, XeSS) **statistically infer** missing high-frequency detail rather than recovering ground-truth information. When a surface is **newly disoccluded**, changes lighting discontinuously, or moves non-rigidly (particles, water, hair, UI), no prior history exists — the network *must* hallucinate or fall back to blurry/aliased spatial reconstruction.
- *Therefore:* Big FPS gain via lower render resolution **always** sacrifices deterministic ground-truth fidelity (even when perceptually preferable to poor native TAA).

#### 2. Frame Generation Cannot Have "Zero Added Latency"
- **Fact (Causal Interpolation Floor):** True **interpolation** of a synthetic frame $F_{t + 0.5}$ between two real frames $F_t$ and $F_{t+1}$ is strictly **non-causal** — you cannot compute $F_{t+0.5}$ until **$F_{t+1}$ has finished rendering** (or at least until late shading/motion buffers complete).
  - Wait time floor for 2× interpolation at base frame time $T_{\text{base}}$:
    $$\Delta L_{\text{wait}} \ge T_{\text{base}}$$
    At 30 real FPS ($T_{\text{base}} = 33.3\text{ ms}$), holding $F_t$ adds **33.3 ms minimum** before optical flow, display flip metering, or scanout even run. At 60 real FPS, $\Delta L_{\text{wait}} \ge 16.7\text{ ms}$.
  - On top of waiting, running the FG pass consumes finite GPU execution time ($\Delta L_{\text{fg}} > 0$), and even **extrapolation** (predicting $F_{t+0.5}$ from $F_{t-1}, F_t$ without waiting for $F_{t+1}$) still incurs finite inference time *plus* severe disocclusion/unseen-event error (a muzzle flash or enemy appearing at $t+0.5$ cannot exist in past frames).
  - Even **NVIDIA Reflex 2 Frame Warp** only corrects **camera-rotation** perspective using latest mouse orientation — it **cannot** advance game physics, hit registration, enemy positions, animations, or click-to-fire events.
- *Therefore:* Zero added latency + big FPS gain from synthetic frames is physically impossible. Even paired with Reflex/Anti-Lag 2/XeLL, FG latency is measured *against* native **with** low-latency ON, where FG **always** measures slower in click-to-photon ms at the same base FPS.

#### 3. Big FPS Gain Cannot Have "Zero GPU/VRAM/Bandwidth Overhead"
- Every ML upscaler, denoiser, optical-flow pass, and FG swapchain buffer consumes finite **Tensor/ALU cycles, memory bandwidth, and VRAM** (e.g., ~12% FPS non-FP8 cost on RTX 20/30 for DLSS 4.5 SR; +60% first-frame GPU cost on LSFG 4.0 vs 3.1; 66.36 MB/frame at 4K FP16 HDR over PCIe).
- On VRAM-constrained GPUs (e.g., 8 GB at 1440p/4K), buffer overhead can cause **net negative 1% lows** due to PCIe paging to system RAM.

### Summary Trade-Off Triangle
- Pick **low latency + lossless native frames** → accepts lower FPS (or lower resolution/settings).
- Pick **high FPS + near-native perceptual quality** → requires **in-engine ML upscaling** (accepts non-lossless hallucination/disocclusion edge cases + GPU model cost).
- Pick **huge visual smoothness (2×–6×)** → requires **in-engine FG/MFG** on a healthy ≥60 real FPS floor + Reflex/Anti-Lag 2/XeLL (accepts ≥1-frame latency penalty, VRAM cost, and minor warping).

---

## 11. GPB Design Recommendations (Opinions, Grounded in Above Facts)

1. **Honest Framing Only:** GPB must present upscaling and FG as **explicit user-controlled trade-offs** ("Lower render load for FPS", "Smoothness vs Input Lag"), never as "free FPS" or "lossless boost."
2. **Safe Detection & Preset Guidance (Zero Tampering):**
   - Detect hardware capabilities cleanly (GPU vendor/generation → FP8 support for DLSS 4.5 / FSR 4, XMX vs DP4a, Apple Silicon / macOS 26+ Metal 4, PCIe link speed/width if dual-GPU detected).
   - Recommend **in-engine** upscaling/FG first (with vendor-appropriate model guidance, e.g., DLSS Model K on RTX 20/30 to avoid non-FP8 penalty; FSR 3.1 vs 4.1 trade-off note on RDNA 2/3).
   - Recommend **Reflex / Anti-Lag 2 / XeLL** alongside any FG toggle, and warn clearly if base FPS drops below ~60 FPS (or ~70–80 for driver/external FG).
3. **Strict Anti-Cheat & Legal Boundaries:**
   - **Never** perform automated DLL swapping (`nvngx_dlss.dll`, OptiScaler injection) inside game directories.
   - **Never** bundle or redistribute proprietary Lossless Scaling binaries (`lsfg-vk.dll` / legacy `Lossless.dll`) or `lsfg-vk` (CC BY-NC-ND 4.0 — prohibits commercial/derivative bundling).
   - **Never** suggest disabling macOS SIP or bypassing Vanguard/EAC/BattlEye checks.
4. **Cross-Platform Reality Check:**
   - **Windows:** Full visibility into vendor driver toggles (Smooth Motion, AFMF 2.1, RSR, NIS) + optional user-owned Lossless Scaling launcher guidance (with dual-GPU PCIe bandwidth check calculator built in!).
   - **Linux / SteamOS:** Safe built-in `gamescope` scaling (FSR 1.0 / NIS / Integer Scaling) + optional detection/docs for user-installed `lsfg-vk` (respecting CC BY-NC-ND 4.0 and anti-cheat warnings).
   - **macOS:** Advisory-only for native MetalFX / macOS Game Mode / resolution scaling (no injection possible or safe).

---

## 12. Source Index & Verification Status (All Accessed 2026-12-29)

1. NVIDIA — *DLSS 4 Multi Frame Generation & AI Innovations* (Jan 2025): https://www.nvidia.com/en-us/geforce/news/dlss4-multi-frame-generation-ai-innovations/
2. NVIDIA — *CES 2026 GeForce RTX Announcements (DLSS 4.5)* (Jan 5, 2026): https://www.nvidia.com/en-us/geforce/news/ces-2026-nvidia-geforce-rtx-announcements/
3. NVIDIA — *NVIDIA App DLSS 4.5 Dynamic Multi Frame Generation Available Now* (Mar 31, 2026): https://www.nvidia.com/en-us/geforce/news/nvidia-app-dlss-4-5-dynamic-multi-frame-generation-available-now/
4. NVIDIA — *NVIDIA App Global DLSS Overrides & RTX 40 Series Smooth Motion* (Aug 19, 2025, Driver 581.08): https://www.nvidia.com/en-us/geforce/news/nvidia-app-global-dlss-overrides-rtx-40-series-smooth-motion/
5. NVIDIA — *Reflex 2 with Frame Warp Available Now in THE FINALS* (Dec 2026): https://www.nvidia.com/en-us/geforce/news/reflex-2-frame-warp-available-now-in-the-finals/
6. igor'sLAB — *NVIDIA Reflex 2 Frame Warp Analysis* (Dec 2026): https://www.igorslab.de/en/nvidia-reflex-2-frame-warp-74-percent-lower-pc-latency/
7. TechPowerUp — *NVIDIA GeForce RTX 50 Technical Deep Dive (p. 4: DLSS 4 VRAM/Flip Metering)* (Jan 2025): https://www.techpowerup.com/review/nvidia-geforce-rtx-50-technical-deep-dive/4.html
8. TechPowerUp — *NVIDIA DLSS 4.5 Dynamic MFG and 6X Mode Officially Arrive* (Mar 31, 2026): https://www.techpowerup.com/347894/nvidia-dlss-4-5-dynamic-multi-frame-generation-and-6x-mode-officially-arrive
9. Digital Foundry — *NVIDIA Announces DLSS 4.5 New Transformer Model* (Jan 2026): https://www.digitalfoundry.net/news/2026/01/nvidia-announces-dlss-4-5-new-transformer-model-already-live
10. ComputerBase — *NVIDIA DLSS 4.5 Super Resolution Test (RTX 20/30/40/50 FP8 overhead)* (Jan 2026): https://www.computerbase.de/artikel/grafikkarten/nvidia-dlss-4-5-super-resolution-test.95687/seite-3
11. AMD GPUOpen — *AMD FSR 3 / UE 5.6 / Redstone*: https://gpuopen.com/learn/amd-fsr3-ue5-6-redstone/
12. AMD GPUOpen — *AMD FSR SDK 2.3 Blog*: https://gpuopen.com/learn/amd-fsr-sdk-2-3-blog/
13. AMD GPUOpen — *AMD Radeon Anti-Lag 2 SDK*: https://gpuopen.com/anti-lag-2/
14. AMD Newsroom — *AMD FSR Upscaling 4.1 Boosts Frames & Image Quality* (2026): https://newsroom.amd.com/news/amd-fsr-upscaling-4-1-boosts-frames-image-quality/
15. Digital Foundry — *AMD FSR 3.1 Tested in Ratchet & Clank, Spider-Man and More* (2024): https://www.digitalfoundry.net/articles/digitalfoundry-2024-amd-fsr-31-tested-in-ratchet-and-clank-spider-man-and-more
16. AMD — *Radeon Super Resolution (RSR)*: https://www.amd.com/en/products/software/adrenalin/radeon-super-resolution.html
17. AMD GPUOpen — *FidelityFX-FSR GitHub*: https://github.com/GPUOpen-Effects/FidelityFX-FSR
18. Intel — *XeSS SR Developer Guide (1.3+ scaling ratios)*: https://www.intel.com/content/www/us/en/developer/articles/technical/xess-sr-developer-guide.html
19. Intel — *XeSS GitHub Repository*: https://github.com/intel/xess
20. Phoronix — *Intel XeSS 2.1 Released (DP4a cross-vendor FG & XeLL)* (Jul 31, 2025): https://www.phoronix.com/news/Intel-XeSS-2.1-Released
21. TechPowerUp — *Intel XeSS 3 Expands Multi-Frame Generation Support*: https://www.techpowerup.com/341767/intel-xess-3-expands-multi-frame-generation-support-to-all-xess-2-titles
22. Apple Developer — *`MTLFXFrameInterpolator`*: https://developer.apple.com/documentation/metalfx/mtlfxframeinterpolator
23. Apple Developer — *`MTLFXTemporalDenoisedScalerDescriptor`*: https://developer.apple.com/documentation/metalfx/mtlfxtemporaldenoisedscalerdescriptor
24. Apple Developer — *Interpolating Frames with MetalFX*: https://developer.apple.com/documentation/metalfx/interpolating-frames-with-metalfx
25. NVIDIA GameWorks — *NVIDIA Image Scaling (NIS) GitHub (MIT)*: https://github.com/NVIDIAGameWorks/NVIDIAImageScaling
26. Qualcomm — *Introducing Snapdragon Game Super Resolution 2 (SGSR 2)* (Oct 2024): https://www.qualcomm.com/developer/blog/2024/10/introducing-snapdragon-game-super-resolution-2
27. Snapdragon Game Studios — *`snapdragon-gsr` GitHub (BSD-3-Clause)*: https://github.com/SnapdragonGameStudios/snapdragon-gsr
28. SteamDB — *Lossless Scaling 3.3 / LSFG 4.0 Patch Notes* (Dec 18, 2026): https://steamdb.info/patchnotes/19655272/
29. Lossless Scaling — *Adaptive Frame Generation*: https://losslessscaling.com/adaptive-frame-generation/
30. `lsfg-vk` — *Release v2.0.0* (Sep 5, 2026): https://lsfg-vk.dev/blog/release-v2.0.0/
31. `lsfg-vk` — *Important Changes to `lsfg-vk` (GitHub exit & CC BY-NC-ND 4.0)* (2026): https://lsfg-vk.dev/blog/important-changes-to-lsfg-vk/
32. Gamers Nexus — *Dual-GPU Fake Frame Latency Benchmarks: $7 Lossless Scaling Frame Generation Test* (Dec 7, 2025): https://www.youtube.com/watch?v=GDvfIbRIb3U

### Explicit Source Gaps ("Could Not Find Verified Source")
- Standardized cross-game LDAT/OSRTT ms latency table covering **DLSS 4.5 6X Dynamic MFG**, **FSR Redstone ML FG + Anti-Lag 2**, **XeSS 3 4× MFG**, and **Apple `MTLFXFrameInterpolator`** on identical hardware.
- Official per-resolution isolated **VRAM MB tables** for DLSS 4.5 6X MFG, FSR 4/4.1 ML FG, XeSS 3 MFG, and MetalFX Frame Interpolation (only vendor-cited deltas like DLSS 4's −400 MB / −30% in *Darktide* are verified).
- Direct canonical resolved URLs for **AMD AFMF 2.1 release sheet**, **AFMF 3** public stable release (unreleased as of Dec 29, 2026), **TechPowerUp FSR 4.1 RDNA 3 INT8** article, and **`lsfg-vk` v2.1.0** release blog (corroborated via search snippets; omitted as raw links rather than guessed).
- Written verbatim ms latency table from Gamers Nexus' December 7, 2025 dual-GPU LSFG video.

---

### Research: 06-tools-licenses

# 06 — Existing Tools, Maintenance Status & License Reuse Analysis

**Date:** 2026-12-29  
**Project:** GPB (Cross-Platform Game Performance Booster)  
**Author:** `tools-researcher`  
**Scope:** Existing Windows, Linux/SteamOS, and macOS game performance, overlay, upscaling, frame-generation, scheduling, and launcher tools — exact licenses, maintenance status, anti-cheat/injection risks, legal reuse modes, and license compatibility implications for GPB.

> **Disclaimer & Epistemic Hygiene:** This document is technical/engineering license research, **not** formal legal advice. Consult qualified legal counsel before shipping a commercial product or linking copyleft/source-available code. Throughout this document:
> - **Facts** are verified claims tied to cited URLs and dates.
> - **Estimates** are explicitly labeled engineering approximations or qualitative assessments where hard measurements are unavailable.
> - **Opinions** are explicitly labeled design recommendations for GPB.
> - Where a specific version, date, or clause could not be confirmed, it is marked `"Could not find verified source"`. All URLs were verified via web search on **2026-12-29**.

---

## 1. Master Comparison Summary Table

Reuse modes used below:
- **Direct dep:** May be linked/bundled directly if license obligations (e.g., attribution, copyleft if applicable) are satisfied.
- **External CLI/IPC:** Do **not** embed/link/redistribute binaries; invoke a user-installed executable, system service, D-Bus interface, shared-memory IPC, or environment variable out-of-process.
- **Reference only:** Study architecture, design patterns, or public behavior only; clean-room implement independently without copying code.
- **No:** Do not bundle, fork, copy code, or integrate directly (legal, anti-cheat, or architectural incompatibility).

| Tool | OS | License | Injection / Anti-cheat Risk | Strengths | Weaknesses | Legal Reuse Mode for GPB |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **MangoHud** | Linux / SteamOS | **MIT** | **Low** (standard Vulkan/OpenGL layer; widely used with VAC/EAC/BattlEye; avoid LOD-bias tweaks in MP) | Lightweight overlay, frametime logging, FPS limiter, energy metrics (`v0.8.2+`), active maintenance | Linux-only; Vulkan/OpenGL only; extreme anti-cheat configs may block unknown layers or crash | **Direct dep** or **External CLI/IPC** (`mangohud` / env vars / config) |
| **gamescope** | Linux / SteamOS | **BSD-2-Clause** (portions BSD-3-Clause, e.g., OpenColorIO) | **Low** (external Wayland micro-compositor; no game-process code injection) | Nested compositor, FSR/NIS scaling, HDR, VRR/tearing control, FPS cap, per-game isolation | Linux/DRM/Wayland-only; adds compositor overhead/complexity; tags only (no formal GitHub binary releases) | **Direct dep** (BSD) or **External CLI/IPC** (`gamescope -- <game>`) |
| **Feral GameMode** | Linux | **BSD-3-Clause** | **Very Low** (external daemon `gamemoded`; no graphics injection) | Clean D-Bus API, CPU governor, nice/ionice, GPU perf hints, `gamemoderun` launcher | Linux-only; modest gains on well-tuned kernels; requires `gamemoded` service; slower release cadence (last release Aug 2024) | **Direct dep** (BSD) or **External CLI/IPC** (D-Bus / `gamemoderun`) |
| **Special K** (core) / **SKIF** | Windows | Core: **GPL-3.0**; SKIF/SKIFsvc/SKIFdrv: **MIT** | **High** (DLL injection / API hooking; disables injection by default for detected anti-cheat games) | Deep frame pacing, HDR injection, latency tuning, per-game fixes, engine detection in SKIF | Core is GPL-3.0 (incompatible with closed-source/MIT linking); Windows-only; high ban risk if forced on MP games | Core: **No** (if MIT/closed) or **External CLI/IPC** (user-installed, SP only). SKIF: **Direct dep** (MIT) / **Reference only** |
| **RTSS / MSI Afterburner** | Windows | **Proprietary** (Unwinder / MSI EULA) | **Low–Medium** (DLL hooking for OSD/limiter; whitelisted in latest versions, blocked in strict games like *Destiny 2*; Desktop Overlay Host avoids injection) | Gold-standard OSD & frametime limiter; mature shared-memory SDK; low overhead | Closed-source; **cannot redistribute binaries** without written permission; outdated builds get flagged by anti-cheat | **External CLI/IPC** (local shared memory to user-installed RTSS only); **No** bundling |
| **Process Lasso** | Windows | **Proprietary** (Bitsum EULA; free tier / paid Pro; commercial requires paid license after 30 days) | **Low** (external user-mode Win32 priority/affinity/CPU-set rules; no DLL injection) | Mature ProBalance, affinity/CPU-set automation, headless `ProcessGovernor.exe`, `prolasso.ini` | Closed-source; **no redistribution/embedding/OEM** without separate Bitsum agreement; Windows-only | **Reference only** (reimplement via public Win32 APIs) or **External CLI/IPC** (for user-licensed copies) |
| **ParkControl** | Windows | **Proprietary** (Bitsum EULA; ~99% free, paid Pro for Dynamic Boost) | **Very Low** (external Windows power-plan/core-parking config) | Simple core-parking & frequency-scaling UI; minimal overhead | Windows-only; closed-source; overlaps with standard `powercfg` / Windows Power APIs | **Reference only** (use native Windows power APIs directly) |
| **Lossless Scaling** | Windows (Steam) | **Proprietary** (THS; $6.99 USD on Steam) | **Low–Medium** (window capture + overlay, no file/DLL edits; still "use at your own risk" in strict MP anti-cheat) | Universal window upscaling & LSFG frame gen (v3.1/3.2 Performance Mode, Adaptive Mode) | Closed-source; requires Borderless/Windowed; adds latency & artifacts; conflicts with other overlays | **No** bundling/reverse-engineering; **External CLI/IPC** only if user owns & launches independently |
| **`lsfg-vk`** | Linux / SteamOS | v1: **MIT**; briefly GPLv3; v2.0+: **CC BY-NC-ND 4.0** (source-available, *not* OSS) | **Medium** (Vulkan layer; requires user-owned `Lossless.dll` from Windows Steam copy) | Brings LSFG frame gen to Linux/Steam Deck via Vulkan | **Non-commercial & No-Derivatives** on v2+; depends on proprietary `Lossless.dll`; repo moved off GitHub in Aug 2026 | v2+: **No** (commercial/derivative prohibited). v1 MIT commit: **Reference only** (risky legally due to `Lossless.dll` dependency) |
| **OptiScaler** | Windows (and Proton/Linux via DLL wrap) | **GPL-3.0** | **High** (DLL wrapping/injection of `dxgi.dll`/`nvngx.dll`/`version.dll`; official Wiki warns: *do not use in online games*) | Unifies DLSS/FSR/XeSS inputs & outputs; adds OptiFG frame gen; very active through v0.9.5 (Nov 2026) | GPL-3.0 copyleft; high anti-cheat ban risk; v0.9 branch now maintenance mode as v10 develops | **No** (if GPB is MIT/closed or targets MP); **External CLI/IPC** (user-installed, SP-only opt-in) if GPL/compatible |
| **CyberFSR2** (`PotatoOfDoom`) | Windows | **MIT** | **High** (DLSS DLL replacement/wrap) | Historic lightweight DLSS→FSR2 bridge | Superseded by OptiScaler; anti-cheat ban risk in MP | **Reference only** (or **Direct dep** only for SP-only non-anti-cheat code snippets) |
| **`dlssg-to-fsr3`** (`Nukem9`) | Windows | **GPL-3.0** | **High** (DLL hook/wrap replacing DLSS-G) | Enables FSR3 FG in DLSS-G titles | GPL-3.0 copyleft; high anti-cheat ban risk | **No** (if GPB is MIT/closed); **Reference only** |
| **vkBasalt** | Linux | **Zlib** | **Low–Medium** (Vulkan post-processing layer; alters visuals) | Lightweight CAS/SMAA/ReShade-FX shaders; permissive Zlib license | Dormant-leaning (last release v0.3.2.10, July 3, 2023); visual mods can draw heuristic scrutiny in MP | **Direct dep** (Zlib is very permissive) or **External CLI/IPC** (env vars) — beware maintenance lag |
| **Intel PresentMon** (v2 / SDK / Service) | Windows | **MIT** | **Very Low** (ETW tracing & hardware telemetry service; zero game injection) | Industry-standard frametimes, GPU/CPU busy, latency metrics; clean C SDK (`PresentMonAPI2.dll`); active (v2.6.1, Dec 4, 2026) | Windows-only; requires PresentMon Service running | **Direct dep** (MIT — ideal telemetry engine for GPB on Windows) |
| **CapFrameX** | Windows | **MIT** | **Very Low** (uses PresentMon/ETW; optional RTSS OSD hook) | Mature frametime analysis, percentile stats, upscaler/FG detection (v1.9.3, Dec 15, 2026), C#/.NET + C++ interop | Windows-only; heavy .NET WPF desktop stack; RTSS OSD option introduces third-party dependency | **Direct dep** (MIT) or **Reference only** (architecture patterns) |
| **CoreCtrl** | Linux | **GPL-3.0-or-later** | **Very Low** (external daemon controlling sysfs/hwmon/CPU/GPU) | Per-app profiles for AMD GPUs & CPUs | **Maintenance mode** (no major new features/hardware); GPL-3.0-or-later; Linux-only | **External CLI/IPC** or **Reference only** (prefer LACT for modern Linux GPU control) |
| **LACT** | Linux | **MIT** | **Very Low** (external Rust daemon `lactd` controlling vendor APIs/sysfs) | Active Rust architecture; AMD, NVIDIA & Intel support; V/F curves (v0.9.0, Apr 25, 2026); per-app profiles | Linux-only; OC/voltage writes carry hardware risk if exposed without revert/guardrails | **Direct dep** (MIT) or **External CLI/IPC** (`lactd` IPC) |
| **Decky Loader** | SteamOS / Linux (Gamescope Gaming Mode) | **GPL-2.0** | **Low** (Steam CEF/UI plugin host; individual plugins vary) | De facto Steam Deck plugin ecosystem; very active (v3.2.10, Oct 2026) | GPL-2.0 copyleft; SteamOS updates occasionally break UI hooks; root-capable plugin risks | **External CLI/IPC** (ship an optional GPB companion plugin instead of linking Decky) |
| **Razer Cortex** | Windows | **Proprietary** (free, ad/ecosystem-supported) | **Low** (external service/process suspender) | Unified storefront launcher + deals UI | Telemetry, Razer ID account, persistent background daemons; negligible/negative FPS gains in benchmarks | **No** (do not copy model or integrate) |
| **GOverlay** | Linux | **GPL-3.0** | **Low** (configures MangoHud/vkBasalt/OptiScaler) | Clean GUI frontend; active (v2.1.1, Dec 2026); supports Steam Deck shortcuts | GPL-3.0; Linux-only; Free Pascal/Lazarus (Qt6) stack | **Reference only** or **External CLI/IPC** |
| **Heroic Games Launcher** | Linux / Windows / macOS | **GPL-3.0** | **Very Low** (game launcher, no injection) | Cross-platform Epic/GOG/Amazon launcher; Proton/Wine config; active (v2.22.4 Oct 2026; v3.0 Beta 3 Dec 2026) | GPL-3.0; Electron footprint; launcher scope overlaps rather than optimizes | **External CLI/IPC** (launch/env-var integration) or **Reference only** |
| **Lutris** | Linux | Client: **GPL-3.0**; Web backend: **AGPL-3.0** | **Very Low** (game launcher/runner manager) | Flexible Wine/Proton/emulator runner orchestration; active (v0.5.23, Nov 26, 2026) | GPL-3.0 (client) / AGPL-3.0 (web backend); Python desktop stack; Linux-only | **External CLI/IPC** or **Reference only** |
| **`sched-ext` / `scx`** (`scx_lavd`, `scx_bpfland`) | Linux (modern kernels w/ `sched_ext`) | **GPL-2.0** | **Very Low** (kernel BPF scheduler; external user-space loader) | Real latency/frame-pacing gains via BPF schedulers; active (`v1.1.x` series 2025–2026) | Linux-only; requires kernel `sched_ext` support & root/CAP_BPF; GPL-2.0 | **External CLI/IPC** (invoke user/distro-installed `scx_*` binary); **No** code embedding if non-GPL-2.0 |
| **Apple Metal Performance HUD** | macOS | **Proprietary** (Apple macOS EULA / Developer Program License Agreement) | **None** (OS built-in via `MTL_HUD_ENABLED=1`) | Zero third-party injection; built directly into Metal; logging (`MTL_HUD_LOG_ENABLED=1`) | Read-only diagnostic HUD; no FPS cap or tuning; macOS-only; cannot redistribute | **External CLI/IPC** (toggle documented `launchctl`/env var only) |

---

## 2. Detailed Tool-by-Tool Analysis

### 2.1 MangoHud (FlightlessMango)
- **Facts:**
  - **Repository:** https://github.com/flightlessmango/MangoHud (Releases: https://github.com/flightlessmango/MangoHud/releases)
  - **License:** **MIT License**.
  - **Maintenance Status / Latest Verified Release:** Actively maintained. **v0.8.2** released **November 28, 2025** (added `gpu_efficiency`/`cpu_efficiency`, Panfrost/KGSL/AMD APU metrics, dropped GLEW and nlohmann dependencies). **v0.8.4** released **May 27, 2026** (fixed Steam Overlay Vulkan layer procaddr/trampolining and older DX API detection). Pre-release **v0.8.5-rc** series (e.g., `v0.8.5-rc2`) introduces YAML configs, custom fonts, runtime HUD toggle, and improved IPC control. *(Sources: GitHub releases, GamingOnLinux, verified 2026-12-29.)*
  - **OS Support:** Linux and SteamOS (Vulkan and OpenGL; DirectX via DXVK/VKD3D-Proton).
  - **Injection & Anti-cheat Risk:** **Low.** Operates as a standard Vulkan implicit/explicit layer and OpenGL preload library. Valve uses closely related metrics architecture on SteamOS/Steam Deck. Community testing reports widespread use with VAC, EAC, and BattlEye on Linux without bans; strict anti-cheat typically prevents launch rather than banning. **Caveat:** Modifying rendering settings such as texture LOD bias in competitive multiplayer can raise heuristic flags or crashes.
  - **Strengths:** Lightweight overlay, CSV frame-time logging, built-in FPS limiter, wide hardware sensor support, permissive MIT license.
  - **Weaknesses:** Linux-only; no native macOS or native Windows support; layer ordering issues occasionally occur with Steam Overlay or other Vulkan layers.
- **Legal Reuse Mode for GPB:** **Direct dep** (MIT allows embedding/linking/commercial reuse with copyright notice) **or External CLI/IPC** (`mangohud <game>`, `MANGOHUD=1`, config file generation). Prefer External CLI/IPC on Linux distros/SteamOS where the user or package manager already ships updates.

### 2.2 gamescope (ValveSoftware)
- **Facts:**
  - **Repository:** https://github.com/ValveSoftware/gamescope (Tags: https://github.com/ValveSoftware/gamescope/tags)
  - **License:** **BSD 2-Clause "Simplified" License** (with portions under other permissive licenses such as **BSD 3-Clause** for OpenColorIO code).
  - **Maintenance Status / Latest Verified Release:** Actively maintained by Valve. Uses **git tags** rather than standard GitHub binary releases. The **3.16.x** series started with `3.16.1` on **December 16, 2024** (Wikidata) and continued through `3.16.3` (April 2025), `3.16.11` (May/June 2025), `3.16.18` (December 2025), and into 2026 tags such as `3.16.30`. *(Verified 2026-12-29.)*
  - **OS Support:** Linux / SteamOS (Wayland/DRM/KMS).
  - **Injection & Anti-cheat Risk:** **Low.** Acts as an external nested Wayland micro-compositor wrapping the game window; does not inject code into the game process.
  - **Strengths:** Display isolation, integer/FSR/NIS upscaling, HDR output handling, VRR/tearing control, compositor-level FPS limiting, powers Steam Deck Gaming Mode.
  - **Weaknesses:** Linux-only; nested session adds display/GPU compositor integration complexity and depends on up-to-date Mesa/NVIDIA drivers; no official prebuilt GitHub release binaries.
- **Legal Reuse Mode for GPB:** **Direct dep** (BSD-2/3 permits embedding with notices) **or External CLI/IPC** (spawn `gamescope [flags] -- <game>`). External invocation is strongly preferable on SteamOS/Bazzite/ChimeraOS where gamescope is already installed and tuned for the kernel/GPU driver.

### 2.3 Feral GameMode (FeralInteractive)
- **Facts:**
  - **Repository:** https://github.com/FeralInteractive/gamemode
  - **License:** **BSD 3-Clause "New" or "Revised" License**.
  - **Maintenance Status / Latest Verified Release:** **Slow/stable maintenance.** Latest release is **v1.8.2**, released **August 19, 2024** (source: GitHub / Phoronix, verified 2026-12-29).
  - **OS Support:** Linux.
  - **Injection & Anti-cheat Risk:** **Very Low.** Client communicates over D-Bus with the `gamemoded` daemon; no rendering hooks or memory injection. (`LD_PRELOAD=libgamemodeauto.so` is used by `gamemoderun` to register the PID — anti-cheat compatibility with `LD_PRELOAD` is generally fine for GameMode, though D-Bus registration from a launcher avoids `LD_PRELOAD` entirely.)
  - **Strengths:** Clean D-Bus API, temporary CPU governor/power profile switching, `nice`/`ionice` adjustments, GPU performance hints, automatic revert when the game exits.
  - **Weaknesses:** Linux-only; modest or zero FPS gains on modern well-tuned kernels (e.g., schedutil/amd-pstate-epp); requires `gamemoded` installed and configured (some tweaks need Polkit rules).
- **Legal Reuse Mode for GPB:** **Direct dep** (BSD-3-Clause) **or External CLI/IPC** (call `gamemoded` via D-Bus or wrap launch with `gamemoderun`). Calling `gamemoded` via D-Bus avoids unnecessary `LD_PRELOAD` usage.

### 2.4 Special K & SKIF (SpecialKO)
- **Facts:**
  - **Repositories:**
    - Core DLL/framework: https://github.com/SpecialKO/SpecialK
    - Frontend (`SKIF`): https://github.com/SpecialKO/SKIF
    - Releases: https://github.com/SpecialKO/SpecialK-Releases (Latest: https://github.com/SpecialKO/SpecialK-Releases/releases/latest)
    - Site: https://special-k.info/
  - **License (Split!):**
    - **Special K Core (`SpecialKO/SpecialK`):** **GNU General Public License v3.0 (GPL-3.0)** (`SpecialK32.dll` / `SpecialK64.dll`).
    - **SKIF (`SpecialKO/SKIF`, plus `SKIFsvc`, `SKIFdrv`):** **MIT License** (incorporates third-party MIT/BSD-compatible libraries).
  - **Maintenance Status / Latest Verified Release:** Actively maintained via GitHub releases and Discord; **SKIF v2.0.0** introduced Local Install Manager, built-in INI editors, and automated anti-cheat detection flags. Exact latest `25.x`/`26.x` Special K core tag date: **Could not find verified source** (search returned releases URL only without version/date snippet, verified 2026-12-29).
  - **OS Support:** Windows (some single-player users run it under Proton with manual setup).
  - **Injection & Anti-cheat Risk:** **High.** Special K injects DLLs and deeply hooks DirectX/DXGI/windowing APIs. Acknowledging this risk, SKIF automatically detects anti-cheat technologies in game files, **disables Special K injection by default** on anti-cheat titles, and displays a launch warning.
  - **Strengths:** Unmatched frame-pacing limiter, HDR retrofit/tone-mapping, per-game engine bug fixes, latency tweaking, rich diagnostics.
  - **Weaknesses:** Strong GPL-3.0 copyleft on core DLL; Windows-centric; high anti-cheat ban risk if manually forced on multiplayer games; steeper configuration complexity.
- **Legal Reuse Mode for GPB:**
  - **Special K core:** **No** direct linking/embedding unless GPB is also GPL-3.0-compatible. Even as an **External CLI/IPC** helper, restrict to **user-installed, single-player opt-in only** with hard anti-cheat refusal.
  - **SKIF:** **Direct dep** (MIT) or **Reference only** (e.g., anti-cheat signature detection UX patterns).

### 2.5 RivaTuner Statistics Server (RTSS) & MSI Afterburner (Unwinder / MSI)
- **Facts:**
  - **Vendor / Distribution:** Proprietary software developed by Alexey Nicolaychuk (Unwinder); Afterburner co-branded/distributed with Micro-Star International (MSI) and Guru3D. No official open-source repository.
  - **License:** **Proprietary EULA** (closed-source freeware). The official SDK provides headers/samples (shared memory layouts, named pipe samples for frametimes, OSD wrappers) for local interoperability, **not** redistribution of RTSS/Afterburner binaries. Third-party Rust/Python wrappers may be MIT/GPL for *wrapper code only*.
  - **Maintenance Status / Latest Verified Release:** Actively maintained. **MSI Afterburner 4.6.5 / RTSS 7.3.6** stable released **April 2023** (Afterburner 4.6.5 on April 19, 2023). **MSI Afterburner 4.6.6 / RTSS 7.3.7** stable released **September 30 / October 1, 2025**. *(Verified 2026-12-29.)*
  - **OS Support:** Windows.
  - **Injection & Anti-cheat Risk:** **Low–Medium.** RTSS injects graphics API hooks for OSD rendering and frame-rate limiting. Outdated builds are routinely blacklisted by kernel anti-cheat systems due to older signatures/hook methods; current stable builds maintain updated certificates and whitelisting, though strict titles (e.g., *Destiny 2*) still block direct injection. RTSS offers **Desktop Overlay Host** as a non-injecting fallback.
  - **Strengths:** Industry-standard low-overhead OSD and CPU-level frame limiter, broad GPU compatibility (Afterburner), documented shared-memory IPC, massive install base.
  - **Weaknesses:** Closed-source; **cannot bundle or redistribute** executables/hook DLLs without explicit written authorization from Unwinder and/or MSI; Windows-only.
- **Legal Reuse Mode for GPB:** **External CLI/IPC** only — read/write local shared memory if the user independently installs and runs RTSS. **No** binary bundling, cloning, or installer redistribution. Verify exact header comments in the official SDK package before copying any SDK header files directly.

### 2.6 Process Lasso & ParkControl (Bitsum)
- **Facts:**
  - **Vendor:** Bitsum LLC (Support/enterprise inquiries: https://bitsum.com/contact-us/).
  - **License:** **Proprietary EULA.**
    - **Process Lasso:** Free tier indefinitely for personal use with limitations; **commercial, corporate, or government use requires a paid license within 30 days**. Verified pricing (USD): Single PC lifetime **$39.95 list** (frequently **~$23.97** promo); Entire Home (up to 5 PCs, non-commercial) **$59.95 list** (~**$35.97** promo); Single PC monthly **$4.95/mo** (~$2.97 promo).
    - **ParkControl:** Free version includes ~99% of core tweaking features (core parking, min unparked cores, frequency scaling); paid Pro unlocks *Bitsum Dynamic Boost* and advanced graphs (also included in Process Lasso Pro).
    - **Redistribution:** Bitsum EULA explicitly prohibits bundling, embedding, or redistributing binaries (including headless `ProcessGovernor.exe` or installers) without a **separate written OEM/embedding/volume agreement**.
  - **CLI / Architecture:** `ProcessGovernor.exe` enforces rules (`prolasso.ini`) independently of GUI (`ProcessLasso.exe`). Supports silent install (`/S`), `/importconfigfrom="path\to\prolasso.ini"`, and `/ConfigFolder=xxx`.
  - **OS Support:** Windows.
  - **Injection & Anti-cheat Risk:** **Low / Very Low.** Operates via standard external Windows APIs (priority classes, CPU affinity, CPU sets, power plans); no DLL injection into games. *(Some aggressive anti-cheats may disallow modifying the game process's own affinity/priority handle, returning Access Denied rather than banning — handled cleanly by failing gracefully.)*
  - **Strengths:** Mature rule engine, ProBalance responsiveness heuristic, clean headless engine separation, zero rendering overhead.
  - **Weaknesses:** Closed-source; Windows-only; no redistribution without OEM contract; exact latest version numbers/dates for 2025/2026: **Could not find verified source**.
- **Legal Reuse Mode for GPB:** **Reference only** (implement equivalent safe rules natively using documented Windows Win32 APIs: `SetPriorityClass`, `SetProcessDefaultCpuSets`, Power APIs). **External CLI/IPC** only for enterprises/users who already hold valid Bitsum licenses. **No** bundling or embedding.

### 2.7 Lossless Scaling (THS / Steam) & `lsfg-vk` (PancakeTAS)
- **Facts — Lossless Scaling:**
  - **Vendor / Store:** THS on Steam. Regular base price **$6.99 USD** (historically discounted 30%–50% to **$3.49–$4.89 USD** during Steam sales, verified via SteamDB / IsThereAnyDeal, 2026-12-29). Exact Steam Store app ID URL: not directly echoed in search results, omitted here to avoid guessing.
  - **License:** **Proprietary** commercial application. Core binary `Lossless.dll` is closed-source THS intellectual property.
  - **Maintenance Status / Latest Verified Release:** Major **v3.1 / v3.2** updates released **June 11, 2025** on Steam (added *Performance Mode* claiming up to 2× GPU load reduction, Adaptive Mode improvements, reduced ghosting/flickering).
  - **OS Support:** Windows.
  - **Injection & Anti-cheat Risk:** **Low–Medium.** Does not edit game files or inject DLLs; captures a Windowed/Borderless game surface and outputs scaled/interpolated frames. Still carries "use at your own risk" caveats for strict kernel anti-cheat systems and frequently conflicts with other overlays (Steam, Discord, RTSS).
- **Facts — `lsfg-vk`:**
  - **Site / Infrastructure:** https://lsfg-vk.dev (self-hosted Git at `git.lsfg-vk.dev` plus Codeberg mirror). Moved off GitHub around **late August 2026** citing frustration with low-effort AI-generated forks.
  - **License History (Major Legal Trap!):**
    1. `v1.x`: Originally **MIT License**.
    2. Interim v2 development: Briefly **GPLv3**.
    3. **v2.0+ (announced late August 2026):** Re-licensed to **Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International (CC BY-NC-ND 4.0)** — **source-available, NOT open-source**. Prohibits commercial use and derivative works/forks without author permission. *(Note: Community also criticized hosting a CC BY-NC-ND project on Codeberg, whose ToS target OSI-compliant OSS.)*
  - **Proprietary Dependency:** `lsfg-vk` requires the user to legally own Lossless Scaling on Steam and supply THS's closed-source **`Lossless.dll`** at runtime.
  - **OS Support:** Linux / SteamOS (Vulkan layer; often managed via community Decky plugin).
  - **Injection & Anti-cheat Risk:** **Medium.** Operates as a Vulkan layer intercepting presentation frames; multiplayer anti-cheat compatibility is unverified and risky.
- **Legal Reuse Mode for GPB:**
  - **Lossless Scaling:** **No** bundling, redistribution, or reverse-engineering. **External CLI/IPC** only if an end-user independently owns and launches it.
  - **`lsfg-vk` (v2+):** **No.** CC BY-NC-ND 4.0 blocks commercial use and derivative distribution, and bundling `Lossless.dll` would violate THS copyright.

### 2.8 OptiScaler (plus CyberFSR2, `dlssg-to-fsr3`, and FSR2FSR3 History)
- **Facts:**
  - **Repository:** https://github.com/optiscaler/OptiScaler (plus nightly companion repo `OptiScaler-nightly` and manager `OptiScaler Client`).
  - **License:** **GNU General Public License v3.0 (GPL-3.0)**.
  - **Maintenance Status / Latest Verified Release:** Very active. Latest/final stable **v0.9.5** released **November 17, 2026** (with asset-packing updates through **December 20, 2026**). The `0.9.x` branch is now in **Maintenance Mode** as development shifts to **Opti v10** master branch. *(Verified 2026-12-29.)*
  - **Historical Context:**
    - **`PotatoOfDoom/CyberFSR2`:** https://github.com/PotatoOfDoom/CyberFSR2 — **MIT License**; early mod backporting FSR 2.x into DLSS games (notably *Cyberpunk 2077*). Superseded by OptiScaler.
    - **`Nukem9/dlssg-to-fsr3`:** https://github.com/Nukem9/dlssg-to-fsr3 — **GPL-3.0 License**; wraps DLSS Frame Generation calls to FSR 3 FG.
    - **LukeFZ `FSR2FSR3`:** Historically closed-source/Patreon-distributed before broader OSS alternatives (OptiScaler, `dlssg-to-fsr3`) took over.
  - **OS Support:** Windows (also widely used under Proton on Linux by dropping DLLs into game folders).
  - **Injection & Anti-cheat Risk:** **High.** Replaces/wraps game DLLs (`dxgi.dll`, `nvngx.dll`, `version.dll`). Official OptiScaler GitHub Wiki explicitly warns: *"Do not use this mod with online games. It may trigger anti-cheat software and cause bans!"*
  - **Strengths:** Flexible cross-vendor translation between DLSS 2+, FSR 2+/3/4, and XeSS inputs/outputs, plus OptiFG frame generation for non-FG titles.
  - **Weaknesses:** GPL-3.0 copyleft; high anti-cheat ban risk; per-game tinkering/instability; does not fix CPU-bound games.
- **Legal Reuse Mode for GPB:** **No** embedding/linking if GPB is permissive or closed-source. Even if GPB is GPL-3.0, **do not auto-install** into online/anti-cheat games — treat strictly as optional **External CLI/IPC** (user-installed) for verified single-player titles only. `CyberFSR2` (MIT) is legally reusable as **Reference only** (or Direct dep) for non-anti-cheat education, though technically superseded.

### 2.9 vkBasalt (DadSchoorse)
- **Facts:**
  - **Repository:** https://github.com/DadSchoorse/vkBasalt
  - **License:** **Zlib License** (permissive; check any bundled submodules if vendoring).
  - **Maintenance Status / Latest Verified Release:** **Low-frequency / dormant-leaning.** Latest release **v0.3.2.10** on **July 3, 2023**. Issues/PRs continue to accumulate (Wayland quirks, newer games like CS2), though rolling distros (Arch/Fedora) still package it. *(Verified 2026-12-29.)*
  - **OS Support:** Linux (Vulkan post-processing layer).
  - **Injection & Anti-cheat Risk:** **Low–Medium.** Standard Vulkan layer, but applies visual post-processing shaders (sharpening, color, ReShade FX), which some competitive multiplayer anti-cheats treat cautiously.
  - **Strengths:** Very permissive Zlib license, tiny footprint, CAS sharpening/SMAA/FXAA/LUT/ReShade FX support.
  - **Weaknesses:** Effectively stalled since mid-2023; Linux Vulkan-only; post-processing does not improve FPS (small GPU cost).
- **Legal Reuse Mode for GPB:** **Direct dep** (Zlib is compatible with MIT, Apache-2.0, GPL, and closed-source commercial software) **or External CLI/IPC** (`ENABLE_VKBASALT=1` + config). Note the maintenance risk if vendoring.

### 2.10 Intel PresentMon (v2 / SDK / Service)
- **Facts:**
  - **Repository:** https://github.com/GameTechDev/PresentMon
  - **License:** **MIT License** (covers service, capture app, console tool, and SDK).
  - **Maintenance Status / Latest Verified Release:** Very actively maintained by Intel. **v2.6.1** released **December 4, 2026** (event-driven background processing to reduce idle CPU overhead, multi-GPU PCI bus ID attribution, cleaner IPC boundaries). Prior **v2.6.0** added "Game Experience" preset and major overhead cuts. *(Verified 2026-12-29.)*
  - **Architecture / SDK:** PresentMon Service collects ETW frame-presentation events + GPU telemetry (temp/power/utilization) and exposes them via **PresentMon API v2** (`PresentMonAPI2.dll`, `PresentMonAPI.h`, `PresentMonAPI2Loader.dll`, typically under `Program Files\Intel\PresentMon\SDK`).
  - **OS Support:** Windows.
  - **Injection & Anti-cheat Risk:** **Very Low.** Pure external ETW event tracing and vendor telemetry; **zero** game-process injection or DLL hooking.
  - **Strengths:** MIT license, best-in-class Windows frametime + CPU/GPU-busy + latency telemetry across NVIDIA/AMD/Intel, actively supported by a major GPU vendor.
  - **Weaknesses:** Windows-only; requires PresentMon Service installed/running (elevation needed for ETW kernel sessions); overlay app is separate from headless SDK.
- **Legal Reuse Mode for GPB:** **Direct dep** (MIT) — top recommended telemetry backend for GPB on Windows.

### 2.11 CapFrameX (CXWorld)
- **Facts:**
  - **Repository:** https://github.com/CXWorld/CapFrameX
  - **License:** **MIT License**.
  - **Maintenance Status / Latest Verified Release:** Actively maintained. **v1.9.3** released **December 15, 2026** (upscaler and frame-generation detection in overlay, run history tiles, editor improvements). *(Verified 2026-12-29.)*
  - **Architecture / Key Dependencies:** Hybrid **C# .NET WPF** frontend (MVVM / DryIoc) + native C++ interop DLLs: customized PresentMon (`CX-PresentMon` via `CapFrameX.PresentMonInterface`), optional RTSS overlay bridge (`CapFrameX.RTSSInterface`), plus `CapFrameX.Hwinfo` (HWiNFO64), `CapFrameX.IGCL` (Intel), and `CapFrameX.ADLX` (AMD).
  - **OS Support:** Windows.
  - **Injection & Anti-cheat Risk:** **Very Low** for capture (ETW via PresentMon). **Low–Medium** only if user enables the optional RTSS OSD hook.
  - **Strengths:** Rich frametime statistics, percentile/stutter math, JSON/CSV capture format, MIT license, clean separation of native vendor interop.
  - **Weaknesses:** Windows-only; .NET WPF desktop footprint too heavy as an always-on booster runtime; HWiNFO64/RTSS are separate proprietary optional integrations.
- **Legal Reuse Mode for GPB:** **Direct dep** (MIT — e.g., statistical formulas or vendor interop patterns, excluding proprietary third-party binaries) **or Reference only**.

### 2.12 CoreCtrl & LACT (Linux GPU Control)
- **Facts — CoreCtrl:**
  - **Repository:** https://gitlab.com/corectrl/corectrl (Releases: https://gitlab.com/corectrl/corectrl/-/releases)
  - **License:** **GPL-3.0-or-later**.
  - **Maintenance Status / Latest Verified Release:** Shifting into **maintenance mode** (no major new feature rollouts or extensive new hardware support). **v1.5.0** released ~**April 26, 2025**; **v1.5.2** released **September 2025**. *(Verified 2026-12-29.)*
  - **OS Support:** Linux (primarily AMD GPUs + basic CPU controls).
  - **Injection & Anti-cheat Risk:** **Very Low** (external daemon touching sysfs/hwmon/power interfaces).
  - **Weaknesses:** GPL-3.0-or-later; maintenance mode; weak NVIDIA/Intel coverage compared to LACT.
- **Facts — LACT (Linux GPU Configuration and Monitoring Tool):**
  - **Repository:** https://github.com/ilya-zlobintsev/LACT (Releases: https://github.com/ilya-zlobintsev/LACT/releases)
  - **License:** **MIT License**.
  - **Maintenance Status / Latest Verified Release:** Very actively maintained. **v0.7.0** (Jan 14, 2025, initial Intel support), **v0.8.0** (June 28, 2025, profiles & process monitor), **v0.8.3** (Nov 20, 2025), **v0.9.0** (**April 25, 2026**, libadwaita UI rework + NVIDIA Voltage-Frequency curve editor). *(Verified 2026-12-29.)*
  - **OS Support:** Linux (**AMD, NVIDIA, and Intel GPUs**).
  - **Injection & Anti-cheat Risk:** **Very Low** (external Rust daemon `lactd`).
  - **Strengths:** Permissive MIT license, modern Rust daemon architecture, multi-vendor GPU support, per-app profiles, active development.
  - **Weaknesses:** Linux-only; overclocking/undervolting/voltage curves carry stability/hardware risk if exposed carelessly without explicit opt-in and one-click revert.
- **Legal Reuse Mode for GPB:**
  - **CoreCtrl:** **External CLI/IPC** or **Reference only**. Do not embed into a non-GPL-3.0 project.
  - **LACT:** **Direct dep** (MIT) **or External CLI/IPC** (talk to user-installed `lactd`). LACT is clearly the stronger Linux GPU-control foundation over CoreCtrl going into 2027.

### 2.13 Decky Loader (SteamDeckHomebrew)
- **Facts:**
  - **Repository:** https://github.com/SteamDeckHomebrew/decky-loader (Releases: https://github.com/SteamDeckHomebrew/decky-loader/releases)
  - **License:** **GNU General Public License v2.0 (GPL-2.0)**. *(Verify exact `-only` vs `-or-later` wording in repository LICENSE before any linking — search confirmed GPL-2.0.)*
  - **Maintenance Status / Latest Verified Release:** Actively maintained. **v3.1.6** released ~**July 2025**; **v3.2.x** rolled out through mid-2025 and 2026 up to **v3.2.10** in **October 2026**. *(Verified 2026-12-29.)*
  - **OS Support:** SteamOS / Gamescope Gaming Mode (Steam Deck & SteamOS-like handheld distros such as Bazzite).
  - **Injection & Anti-cheat Risk:** **Low** for the loader itself (hooks Steam's UI/CEF via remote debugging port, not game processes). Risk depends on what individual plugins do.
  - **Strengths:** De facto handheld Quick Access Menu plugin ecosystem; survives SteamOS updates via user-space/installer scripts.
  - **Weaknesses:** GPL-2.0 copyleft; Steam client UI updates periodically break hooks until Decky patches; plugins run with elevated privileges if they write TDP/sysfs controls (security review needed).
- **Legal Reuse Mode for GPB:** **External CLI/IPC** — distribute an optional, thin Decky plugin that talks to GPB (or reads GPB profiles) over local IPC/config rather than linking or embedding Decky Loader itself.

### 2.14 Additional Commercial & OSS Tools Worth Honest Comparison

#### Razer Cortex
- **Facts:** Official page: https://www.razer.com/cortex. **Proprietary** freeware (ad/ecosystem-supported: Razer ID account, Razer Silver rewards, deals store, hardware promotion). **OS:** Windows. **Injection/Anti-cheat Risk:** Low (external process/service suspender).
- **Honest Assessment:** Requires Razer ID, installs multiple persistent background services (e.g., Razer Central / telemetry daemons), and independent community/tech benchmarks generally show **negligible or within-margin-of-error FPS gains** on modern mid-to-high-end PCs — occasionally hurting performance or causing micro-stutter on lower-end laptops due to its own overhead. Useful mainly as a multi-store launcher/deals hub, **not** a credible technical model for GPB.
- **Legal Reuse Mode for GPB:** **No.**

#### GOverlay
- **Facts:** Repository: https://github.com/benjamimgois/goverlay. **License:** **GPL-3.0**. Written in Free Pascal/Lazarus with Qt6 GUI enhancements. **Latest Verified Releases:** **v1.8.0** (Apr/May 2026), **v1.8.7/1.8.8** (July 2026 — OptiScaler, low-latency layers, Steam Deck shortcuts), **v2.1.1** (**December 16, 2026**). **OS:** Linux. **Risk:** Low (frontend config generator for MangoHud, vkBasalt/vksumi, OptiScaler, etc.).
- **Legal Reuse Mode for GPB:** **Reference only** (UX patterns for configuring Linux layers) or **External CLI/IPC**. GPL-3.0 precludes embedding in MIT/Apache/closed-source GPB builds.

#### Heroic Games Launcher & Lutris
- **Facts:**
  - **Heroic Games Launcher:** https://github.com/Heroic-Games-Launcher/HeroicGamesLauncher — **GPL-3.0** (TypeScript/React/Electron). **OS:** Linux, Windows, macOS. **Latest Verified Releases:** Stable **v2.22.4** (**October 15, 2026**); **v3.0.0 Beta 3** (**December 11, 2026**).
  - **Lutris:** https://github.com/lutris/lutris — Client: **GPL-3.0** (Python); Website backend: **AGPL-3.0**; some helper plugins/dashboards: MIT. **OS:** Linux. **Latest Verified Release:** **v0.5.23** (**November 26, 2026**; earlier `v0.5.20` on Feb 16, 2026).
  - **Risk:** Very Low (orchestration launchers managing Wine/Proton/env vars, not game injectors).
- **Legal Reuse Mode for GPB:** **External CLI/IPC** (emit/integrate wrapper commands, per-game environment variables like `MANGOHUD=1 gamemoderun %command%`, or launch shortcuts). Do not duplicate their full storefront/library management scope.

#### `sched-ext` / `scx` (`scx_lavd`, `scx_bpfland`)
- **Facts:** Repository: https://github.com/sched-ext/scx (Releases: https://github.com/sched-ext/scx/releases). **License:** **GPL-2.0** (matching Linux kernel ecosystem). **Key Schedulers:** `scx_lavd` (Latency-criticality Aware Virtual Deadline — strong for gaming/handheld responsiveness) and `scx_bpfland` (low-latency EEVDF-like BPF scheduler). **Latest Verified Releases:** Continuous incremental **`v1.1.x`** track (e.g., `v1.1.0`–`v1.1.6`) through 2025/2026. **OS:** Linux (requires kernel with `sched_ext` enabled + elevated privileges/`CAP_BPF`). **Risk:** Very Low (anti-cheat safe kernel scheduler policy; not game-process injection).
- **Legal Reuse Mode for GPB:** **External CLI/IPC** (detect and optionally switch distro-installed `scx_*` daemon with clear revert to default kernel EEVDF/CFS). **No** embedding/linking of GPL-2.0 scheduler code into non-GPL-2.0 GPB binaries.

#### Apple Metal Performance HUD
- **Facts:** Official Apple Developer documentation (*Monitoring your Metal app's graphics performance* and *Customizing the Metal Performance HUD*). Built into macOS (since macOS Ventura). **License:** **Proprietary Apple OS component** (governed by macOS EULA / Apple Developer Program License Agreement). **Enablement:** `/bin/launchctl setenv MTL_HUD_ENABLED 1` (disable with `0`); supports `MTL_HUD_LOG_ENABLED=1` and `MTL_HUD_LOG_SHADER_ENABLED=1`. **OS:** macOS (Apple Silicon / Intel Metal). **Risk:** **None** (native OS feature).
- **Legal Reuse Mode for GPB:** **External CLI/IPC** — document/toggle the official environment variables (with one-click revert to `0`). Cannot extract, reverse-engineer, or redistribute the HUD binary.

---

## 3. License Compatibility Matrix & Implications for GPB

Sources: Free Software Foundation GNU GPL FAQ (https://www.gnu.org/licenses/gpl-faq.html) and Apache Software Foundation GPL Compatibility Matrix (https://www.apache.org/licenses/GPL-compatibility.html), verified 2026-12-29.

### 3.1 Static/Dynamic Linking or Code Embedding Compatibility

| Third-Party Tool License | If GPB = **MIT / BSD** | If GPB = **Apache-2.0** | If GPB = **GPL-3.0** | If GPB = **Commercial Closed-Source** |
| :--- | :--- | :--- | :--- | :--- |
| **MIT** (MangoHud, PresentMon, CapFrameX, LACT, SKIF, CyberFSR2) | **Yes** (keep notice) | **Yes** (keep notice) | **Yes** (one-way; combined work → GPL-3.0) | **Yes** (keep notice; no source disclosure) |
| **BSD-2-Clause** (gamescope) | **Yes** (keep notice) | **Yes** (keep notice) | **Yes** (combined → GPL-3.0) | **Yes** (keep notice) |
| **BSD-3-Clause** (Feral GameMode) | **Yes** (keep notice + no-endorsement) | **Yes** (keep notice + no-endorsement) | **Yes** (combined → GPL-3.0) | **Yes** (keep notice + no-endorsement) |
| **Zlib** (vkBasalt) | **Yes** (keep notice, mark modifications) | **Yes** (keep notice, mark modifications) | **Yes** (combined → GPL-3.0) | **Yes** (keep notice, mark modifications) |
| **Apache-2.0** (reference row) | **Yes** (must carry NOTICE + patent clauses) | **Yes** | **Yes** (one-way; combined → GPL-3.0 via Sec. 7) | **Yes** (keep NOTICE/license) |
| **LGPL-2.1 / LGPL-3.0** (reference row) | Static: **No** (forces LGPL/GPL obligations). Dynamic: **Yes** (must allow user to swap lib + provide lib source) | Same as MIT (note LGPL-2.1+→3 compatibility when combined) | **Yes** (compatible with GPL-3.0) | Dynamic: **Yes** (with relinkability/LGPL source). Static: **No** (object files required) |
| **GPL-2.0-only** (`scx`, Decky Loader if `-only`) | **No** | **NO** (Apache-2.0 patent/indemnity clauses conflict w/ GPLv2) | **NO** (unless `-or-later` clause applies) | **No** |
| **GPL-2.0-or-later** (verify per repo!) | **No** | **Yes only if upgraded to GPL-3.0** (combined → GPL-3.0) | **Yes** (via "or later" → GPL-3.0) | **No** |
| **GPL-3.0 / GPL-3.0-or-later** (Special K core, OptiScaler, `dlssg-to-fsr3`, CoreCtrl, GOverlay, Heroic, Lutris) | **No** (forces GPB → GPL-3.0) | **No** (ASF bars GPL-3.0 inside Apache projects; combined → GPL-3.0) | **Yes** (combined → GPL-3.0; must disclose full source & allow mod/redist) | **No** (unless separate commercial dual-license obtained from copyright holder) |
| **AGPL-3.0** (Lutris web backend) | **No** | **No** | Only if combined work is AGPL-3.0 (compatible w/ GPL-3.0 via Sec. 13 linking, adds network-use disclosure) | **No** |
| **CC BY-NC-ND 4.0** (`lsfg-vk` v2.0+) | **No** (No-Derivatives blocks forks/mods) | **No** | **No** (fails OSD/FSF freedoms) | **No** (Non-Commercial + No-Derivatives) |
| **Proprietary / EULA** (RTSS, Afterburner, Process Lasso, ParkControl, Lossless Scaling, Razer Cortex, Metal HUD) | **No** | **No** | **No** | **No** (unless separate OEM/redistribution license signed) |

### 3.2 Practical Boundary: Linking vs. External Process ("Mere Aggregation")

- **Strong Rule of Thumb:** Invoking a separate, **user-installed** program over a standard OS boundary (CLI spawn, environment variable, D-Bus, local socket/named pipe, shared memory layout) is widely treated as **"mere aggregation" / arm's-length interoperation** rather than creating a single derivative work — **provided** you do not bundle modified copyleft binaries without complying with their license, do not share private internal structs/linked code across the boundary, and do not violate a proprietary EULA.
- **Concrete Implication for GPB:**
  - **If GPB chooses MIT or Apache-2.0 (Recommended Core):** GPB can freely **embed/link** Intel PresentMon SDK (MIT), LACT logic/client (MIT), MangoHud (MIT), gamescope (BSD-2), GameMode (BSD-3), CapFrameX math (MIT), and vkBasalt (Zlib). GPB can **only invoke out-of-process** (never link/bundle code from) GPL tools like `scx`, Decky Loader, CoreCtrl, OptiScaler, Special K core, Heroic, Lutris, and GOverlay. For RTSS, Process Lasso, and Lossless Scaling, GPB must **never redistribute binaries** and should only interoperate if the user already installed/licensed them.
  - **If GPB chooses GPL-3.0:** GPB unlocks direct code reuse from Special K core, OptiScaler, CoreCtrl, GOverlay, Heroic, and Lutris — **but** note the **GPL-2.0-only trap**: GPL-3.0 code cannot be combined directly with GPL-2.0-only code (e.g., `scx` or strictly GPL-2.0-only components). GPL-3.0 also prevents selling closed-source proprietary builds unless GPB owns 100% of contributor copyrights (via CLA) for dual licensing.
  - **If GPB chooses Commercial Closed-Source:** Permissive tools (**MIT / BSD-2 / BSD-3 / Zlib / Apache-2.0**) remain legally usable in linked form with proper attribution notices. All **GPL / AGPL / CC BY-NC-ND 4.0** code is strictly prohibited from linking/embedding, and **proprietary** tools (RTSS, Process Lasso, Lossless Scaling) require written OEM agreements before bundling. *(Note: Even closed-source GPB **cannot** legally reuse `lsfg-vk` v2.0+ or bundle `Lossless.dll`.)*

### 3.3 Key Legal Traps to Avoid
1. **Split-License Repos:** Special K (`GPL-3.0` core vs `MIT` SKIF) and Lutris (`GPL-3.0` client vs `AGPL-3.0` web backend vs `MIT` helpers) require checking per-directory/per-repo LICENSE files before copying anything.
2. **Retroactive / Multi-Version License Shifts:** `lsfg-vk` shifted **MIT → GPLv3 → CC BY-NC-ND 4.0**. Never assume an older blog post or GitHub mirror reflects the current license.
3. **Apache-2.0 vs GPL-2.0-only:** Incompatible per both FSF and ASF due to Apache-2.0's patent termination and indemnification clauses.
4. **SDK Headers ≠ Redistribution Rights:** Having public RTSS shared-memory headers or Process Lasso CLI flags does **not** grant permission to bundle `RTSS.exe`, `RTSSHooks.dll`, or `ProcessGovernor.exe`.
5. **Anti-Cheat / ToS Liability:** Shipping or auto-injecting OptiScaler, `dlssg-to-fsr3`, or Special K into multiplayer games exposes users to permanent account bans and reputational/legal fallout even if the code license allows redistribution.

---

## 4. Estimates & Opinions (Separated from Facts)

### 4.1 Estimates (Not Verified Hard Benchmarks)
- *Anti-cheat ban probability (Estimate):* Exact ban-rate statistics are not publicly published by anti-cheat vendors. Based on official tool warnings and community reports, **non-injecting external tools** (PresentMon, GameMode, gamescope, LACT, `scx`, Metal Performance HUD) carry near-zero ban risk; **standard whitelisted layers/overlays** (MangoHud without LOD tweaks, current RTSS) carry low risk (typically blocked from launching rather than banned in edge cases); **DLL-wrapping/injection mods** (Special K, OptiScaler, `dlssg-to-fsr3`) carry **high** ban risk in protected multiplayer titles.
- *Maintenance longevity (Estimate):* MIT-backed tools tied to vendor or strong community ecosystems (**Intel PresentMon**, **MangoHud**, **gamescope**, **LACT**, **CapFrameX**) appear lowest-risk over a 2–5 year horizon. **CoreCtrl** and **vkBasalt** show clear slowdown/maintenance-mode signals and should not be primary long-term dependencies.

### 4.2 Opinions / Strategic Recommendations for GPB
1. **License GPB Core under MIT or Apache-2.0** (not GPL-3.0, unless GPB explicitly wants strong copyleft to block closed-source forks). Why: MIT/Apache-2.0 allows clean direct integration with **PresentMon SDK (MIT)**, **MangoHud (MIT)**, **LACT (MIT)**, **gamescope (BSD-2)**, **GameMode (BSD-3)**, and **CapFrameX math (MIT)**, while keeping commercial/dual-distribution options open and avoiding `GPL-2.0-only` conflicts (`scx`, Decky).
2. **Use a Strict Non-Injecting Default Architecture:**
   - **Windows:** Pair **Intel PresentMon API v2 (MIT)** for zero-injection telemetry with native Win32 APIs (clean-room Process Lasso–style priority/CPU-sets/power-plan rules with one-click revert). Support **user-installed RTSS** only as an optional shared-memory OSD target. Never auto-kill unknown processes (avoid the Razer Cortex trap).
   - **Linux / SteamOS:** Orchestrate existing **user/distro-installed** tools cleanly via CLI/D-Bus/env vars: `gamescope` + `MangoHud` + `gamemoded` (D-Bus) + optional `LACT` (`lactd`) + optional `scx_*` (kernel `sched_ext` check). Ship an optional lightweight **Decky Loader plugin** speaking local IPC rather than embedding Decky. Integrate cleanly with Steam launch options, Heroic, and Lutris via generated wrapper flags.
   - **macOS:** Be honest about OS limits — expose **Metal Performance HUD** (`MTL_HUD_ENABLED=1` / `MTL_HUD_LOG_ENABLED=1` with revert to `0`) alongside safe user-space launch guidance rather than pretending to match Windows/Linux hooking features.
3. **Hard-Block High-Risk Injection Tools from Automatic Profiles:** Do not bundle or auto-inject Special K, OptiScaler, `dlssg-to-fsr3`, or `lsfg-vk`. If power users want single-player-only opt-in launchers for *user-installed* Special K or OptiScaler, enforce an explicit anti-cheat warning gate and never trigger them automatically.
4. **Stay Away from `lsfg-vk` v2+ and Proprietary Binary Bundling:** Both the `CC BY-NC-ND 4.0` license and the proprietary `Lossless.dll` dependency make `lsfg-vk` legally unusable inside GPB.

---

## 5. Verification Gaps & Source Limits

- **Special K Core Exact Latest Version/Date:** Could not find verified source (search returned `https://github.com/SpecialKO/SpecialK-Releases` URL without printing the latest `25.x`/`26.x` tag string or release date).
- **Process Lasso / ParkControl Exact Latest Version/Date:** Could not find verified source for the exact 2025/2026 build number and release date.
- **Decky Loader `GPL-2.0` `-only` vs `-or-later`:** Web search confirmed `GPL-2.0`; exact SPDX `-only` vs `-or-later` phrasing in the repo's `LICENSE` file should be inspected directly before any code reuse ( moot if GPB only builds an external plugin over IPC).
- **CoreCtrl `1.5.2` Exact Day:** Verified month as **September 2025**; exact calendar day could not be confirmed from snippet.
- **Verbatim Proprietary EULAs:** Exact clauses of RTSS/Afterburner EULA, SDK header license comments, Bitsum EULA, and Lossless Scaling Steam EULA were summarized from official/secondary search results rather than full raw PDF/TXT text — review verbatim texts prior to commercial release.
- **Lossless Scaling Steam URL ID:** Not directly returned in search output, so intentionally omitted rather than guessed.
- **Benchmark Numbers for Razer Cortex:** Independent consensus is qualitative ("within margin of error" / slight regression on low-end laptops); controlled, standardized 2026 FPS benchmark table: **Could not find verified source**.

---

### Research: 07-safety-anticheat

# 07 — Safety, Anti-Cheat Compatibility & Privacy Architecture

**Project:** GPB (Cross-Platform Game Performance Booster)  
**Author:** `@safety-researcher`  
**Document Date:** 2026-12-29  
**Epistemic Legend:** Throughout this document, claims are explicitly separated into:
- **Fact:** Directly supported by official vendor documentation, primary statements, or verified reputable reporting cited with URLs and dates.
- **Estimate:** Bounded engineering judgment, risk rating, or planning range derived from verified facts (not a measured guarantee).
- **Opinion:** Architectural recommendation or design principle for GPB.

> **Hard Safety Boundary:** GPB must **never** bypass, hide from, spoof, probe, or disable any anti-cheat system; never inject code into anti-cheat-protected processes; never modify game memory; never auto-kill unknown or system processes; never install hidden persistence or silent telemetry; and never make unrevertible OS/hardware changes.

---

## 1. Executive Summary

- **Opinion:** Anti-cheat compatibility and user trust are existential requirements for GPB. One false-positive ban wave—even caused unintentionally by a well-meaning optimization—would destroy the project's credibility.
- **Fact:** Modern anti-cheat systems (Riot Vanguard, Easy Anti-Cheat, BattlEye, Call of Duty Ricochet, EA Javelin Anticheat, Tencent Anti-Cheat Expert) operate primarily at kernel privilege (Ring 0) on Windows and treat unauthorized DLL injection, graphics API detouring, memory access, and modified game files identically to cheat behavior. The October 2023 AMD Anti-Lag+ / *Counter-Strike 2* VAC ban incident demonstrated that even a major GPU vendor's signed driver will trigger automated bans if it detours engine DLL functions.
- **Opinion:** GPB should adopt a **4-tier fail-closed capability architecture** (Tier 0 read-only → Tier 1 OS/scheduler/power → Tier 2 external compositor / signed non-detouring APIs → Tier 3 opt-in game-layer features hard-blocked whenever anti-cheat is detected or unknown), paired with **zero-network local-only defaults**, **atomic transactional revert snapshots**, and **strictly user-mode code-signed binaries** (no custom GPB kernel driver).

---

## 2. Major Anti-Cheat Systems Overview

### Facts

| Anti-Cheat | Primary Operator / Notable Games | Privilege Model (Windows) | Notable Platform / Policy Facts | Linux / Proton Status |
|---|---|---|---|---|
| **Riot Vanguard** | Riot Games (*VALORANT*, *League of Legends*) | Kernel-mode driver (`vgk.sys`) traditionally initialized at boot time | Added to *League of Legends* in Patch 14.9 (May 1, 2024). Enforces UEFI, TPM 2.0, and Secure Boot requirements on supported Windows configs (e.g., `VAN9001` error when TPM 2.0 is disabled). | **Blocked / Denied.** Riot states Linux lacks standardized boot attestation and trusted kernel-module verification across fragmented distributions (`vgk.sys` cannot run under Wine/Proton). |
| **Easy Anti-Cheat (EAC / EOS)** | Epic Games / Epic Online Services (multiple publishers; note *Apex Legends* migrated off EAC on Sept 29, 2026) | Kernel-mode Windows driver; native Linux userspace library on Proton | Supports opt-in Linux/Proton via the *Steam Proton EasyAntiCheat Runtime* once enabled in the EOS Developer Portal. Blocks unauthorized hooks/tools and verifies game file integrity; exact allowlists vary by game developer configuration. | **Opt-in by developer.** Supported when publisher toggles Linux client modules (e.g., *ELDEN RING*, *Halo: MCC*). Refused for *Fortnite* (Epic CEO Tim Sweeney, Feb 7, 2022, citing custom-kernel cheating-at-scale risk). |
| **BattlEye (BE)** | BattlEye Innovations (*Destiny 2*, *GTA Online*, *PUBG*, *ARK*, etc.) | Kernel-mode Windows driver; userspace Proton runtime (`Proton BattlEye Runtime`, Steam App ID `1161040`) | Official FAQ states BattlEye bans only for actual cheats/bypasses, not benign visual tools like ReShade—*however*, individual game developers may block or disallow overlays/DLLs, causing kicks or launch blocks. | **Opt-in by developer.** Works when publisher enables Proton support. *GTA Online* integrated BattlEye on Sept 17, 2024 **without** enabling Steam Deck/Linux support (Story Mode remained playable; Online blocked). |
| **Call of Duty Ricochet** | Activision (*Call of Duty* / *Warzone*) | Windows kernel-mode driver (`.sys`) + server-side mitigations | Uses hardware-ID (HWID) bans for serious/tampering violations and enforces Windows security prerequisites (TPM 2.0 / Secure Boot on current titles). | **Blocked / Denied.** Does not support Linux/Proton; Windows kernel driver cannot run under Wine/Proton. |
| **EA Javelin Anticheat** (formerly EA Anticheat / EAAC) | Electronic Arts (*Battlefield*, *EA SPORTS FC*, *Madden NFL*, *F1*, *WRC*, and *Apex Legends*) | Windows kernel-mode driver | Rebranded from *EA Anticheat* to **EA Javelin Anticheat** in April 2025. EA confirmed mandatory **Secure Boot** for *Battlefield 6* on PC (policy update Aug 4, 2025). *Apex Legends* migrated from EAC to EA Javelin on **Sept 29, 2026** (announced Sept 24, 2026; Secure Boot was **not** required for the initial *Apex* rollout). | **Blocked / Denied currently.** Prior EA Linux stance dropped *Apex Legends* Linux support in October 2024 citing cheating vectors and disproportionate maintenance cost. EA job postings/engineering exploration of Linux/ARM64 have been reported, but no production Linux/Proton release was verified as of 2026-12-29. |
| **Valve Anti-Cheat (VAC)** | Valve (*Counter-Strike 2*, *Dota 2*, *TF2*, etc.) | User-mode / OS-verified signature & behavioral checks + Trust Factor (CS2) | **CS2 Trusted Mode** blocks all third-party software injection by default. Launch option `-allow_third_party_software` disables Trusted Mode so *signed* DLLs (e.g., OBS Game Capture) can load, though Trust Factor may evaluate injection patterns over time. Unsigned DLL injection forces insecure mode (no VAC servers). | **Native Linux supported; Proton unsupported.** Native Linux CS2 supports VAC fully. Forcing Windows CS2 through Proton causes VAC verification errors on secured servers. |
| **Tencent Anti-Cheat Expert (ACE)** | Tencent (*Delta Force*, *Arena Breakout: Infinite*, *Wuthering Waves*, etc.) | Windows kernel-mode (Ring 0) driver | Hardware-anchored bans (HWID) reported across major titles; strict environment integrity checks. | **Largely Blocked.** Generally incompatible with desktop Linux/Proton; rare developer-configured handheld exceptions tracked per-title on AreWeAntiCheatYet. |
| **PunkBuster** | Even Balance (legacy titles e.g. *Battlefield 4*, *Battlefield 3*, *CoD: Ghosts*) | Service-based / legacy user-mode architecture | Still active on older multiplayer servers; requires up-to-date client binaries via `pbsetup` to avoid kicks. | **Playable with caveats.** Auto-updater typically fails inside Proton prefixes; players often report needing manual `pbsetup` updates via Protontricks/Lutris. |

**Note on Official Allowlists:** Exact internal overlay/driver allowlists for Riot Vanguard, Ricochet, EA Javelin, ACE, and per-game EAC/BattlEye deployments are not publicly published as complete machine-readable lists. *Could not find verified source* for any exhaustive vendor-published overlay allowlist.

### Estimates
- **Risk ranking for external non-injecting tools** (assuming zero hooks, zero game-memory reads, zero file edits): Lowest across VAC and BattlEye/EAC; still warrants strict fail-closed handling on Vanguard, Ricochet, EA Javelin, and ACE because vendor detection heuristics are closed-source and can change without notice.

### Opinions
- GPB must treat **all** kernel-level and proprietary anti-cheats (plus *any* unrecognized online multiplayer title) with the same conservative policy: **no injection, no hooking, no game-file mutation, no memory access.** Never assume a game is "probably fine" just because another game using the same anti-cheat vendor tolerated a tool.

---

## 3. Interaction Analysis: Techniques vs. Anti-Cheat Systems

### 3.1 Overlays: Graphics API Hooks vs. External Windows vs. Signed Overlays

**Facts:**
- **In-process DXGI/Vulkan/OpenGL hooks** (used by RTSS, Special K, ReShade, older capture hooks): Inject DLLs (e.g., `dxgi.dll`, `RTSSHooks64.dll`) or graphics layers directly into the game process to intercept `Present` / swapchain calls.
  - **Special K:** Maintainers warn never to use Special K in multiplayer games with active, non-disablable anti-cheat suites (EAC, BattlEye, Ricochet, Vanguard), noting injection resembles cheat mechanics and risks blocks or ban waves.
  - **RTSS (RivaTuner Statistics Server):** Relies on signed stable builds (`RTSSHooks*.dll`) for compatibility with EAC/BattlEye; unsigned beta builds frequently trigger launch blocks. RTSS exposes an application-profile "Stealth Mode" to reduce hook footprint—however, attempting to disguise hooks against Vanguard or strict anti-cheats is high-risk and outside GPB's safety policy.
  - **CS2 Trusted Mode (VAC):** Blocks injected overlays by default unless `-allow_third_party_software` is set *and* the DLL is digitally signed.
- **Passive OS telemetry / external composited overlays:** Intel's open-source **PresentMon** consumes public **Event Tracing for Windows (ETW)** graphics events from an independent background service without injecting DLLs into the game process.
- **SteamOS / Gamescope:** On SteamOS, `mangoapp` integrates directly with the `gamescope` micro-compositor (`gamescope --mangoapp -- %command%`) rather than injecting via `LD_PRELOAD` or standard Vulkan layer wrappers into the game process.

**Estimates:**
- External OS-composited transparent click-through windows (`WS_EX_TOPMOST | WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE` on Windows; AppKit/Metal overlay panels on macOS; Wayland layer-shell or Gamescope compositor surfaces on Linux) add minor compositor overhead (~0.1–0.5 ms depending on hardware and composition path; unverified exact number for GPB until benchmarked) and generally work only in **borderless windowed / windowed** modes—not legacy Exclusive Fullscreen (FSE).

**Opinions:**
- **GPB must NOT use DLL injection or swapchain hooking for its default HUD/overlay.** Use ETW/PresentMon-style passive metrics + external OS-composited click-through window (Tier 2), or `mangoapp`/Gamescope on SteamOS, or Apple's native Metal Performance HUD on macOS.
- **Never set `SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE)`** or similar anti-capture/evasion flags on GPB overlays: anti-cheat and proctoring heuristics can view capture-exclusion overlays as deceptive/ESP-like behavior.

### 3.2 DLL / Dylib Injection & Dynamic Linker Overrides

**Facts:**
- **Windows:** Classic injection (`CreateRemoteThread`, `NtCreateThreadEx`, `SetWindowsHookEx`, proxy DLLs such as `dxgi.dll`/`d3d11.dll`/`version.dll`) is blocked or flagged by Vanguard, Ricochet, EA Javelin, ACE, EAC, BattlEye, and CS2 Trusted Mode (VAC).
- **Linux / Proton:** `LD_PRELOAD` and `WINEDLLOVERRIDES` modify process libraries at load time. Even on Proton games with opt-in EAC/BattlEye, forcing unauthorized Windows hooks into the Wine prefix risks crashes, kicks, or flags.
- **macOS:** **System Integrity Protection (SIP)** protects Apple system paths and processes. **Hardened Runtime** (mandatory for notarization) enforces **Library Validation**, blocking unsigned or differently-signed Team ID `.dylib` loads and stripping environment variables like `DYLD_INSERT_LIBRARIES` unless the *target app itself* explicitly ships opt-out entitlements (`com.apple.security.cs.disable-library-validation` or `com.apple.security.cs.allow-dyld-environment-variables`).

**Opinions:**
- GPB must **never** perform DLL injection, proxy-DLL placement, `CreateRemoteThread`, `LD_PRELOAD` injection, or `DYLD_INSERT_LIBRARIES` injection on any game process. On macOS, GPB itself must keep Hardened Runtime and Library Validation enabled.

### 3.3 Vulkan Implicit vs. Explicit Layers

**Facts:**
- The Vulkan loader supports **implicit layers** (registered system-wide via Windows Registry or Linux JSON paths and loaded *automatically* into every Vulkan application) and **explicit layers** (loaded only when explicitly requested by the application or user environment variable).
- Common tools use Vulkan layers: **MangoHud** (`VK_LAYER_MANGOHUD_overlay`) and **OBS Studio** (`VK_LAYER_OBS_HOOK` / `obs-vkcapture`).
- Anti-cheat systems monitor Vulkan swapchain/API layers because unauthorized layers can intercept rendering state. Global implicit layers (from overlays, capture tools, or leftover utilities) are a frequent source of crashes or blocks in anti-cheat-protected Vulkan titles.

**Opinions:**
- **Never register a global implicit Vulkan layer** during GPB installation. Doing so silently inserts GPB into every Vulkan game on the system—including anti-cheat-protected titles and unrelated apps—violating both anti-cheat safety and GPB's clean-uninstall guarantees.
- Any Vulkan layer usage (e.g., MangoHud on Linux) must be **strictly explicit, per-game, opt-in**, and **disabled automatically** when anti-cheat is detected unless the platform provides a compositor-native path (`mangoapp` in Gamescope).

### 3.4 GPU Driver Overrides — Case Study: AMD Anti-Lag+ / CS2 VAC Ban Incident (October 2023)

**Facts:**
1. **Trigger:** In October 2023, AMD released **Adrenalin Edition 23.10.1**, enabling **Anti-Lag+** (a low-latency feature for RX 7000-series GPUs) in *Counter-Strike 2*.
2. **Root Cause:** Unlike developer-integrated SDKs, Anti-Lag+ reduced latency by **detouring (intercepting and redirecting) game engine DLL functions directly inside the game's execution memory**.
3. **Outcome:** Valve Anti-Cheat (VAC) detected engine DLL tampering and issued automated VAC bans to legitimate AMD players (reports also noted anti-cheat triggers in *Apex Legends*).
4. **Valve's Public Warning:** Via the official Counter-Strike X account, Valve stated:
   > *"AMD's latest driver has made their 'Anti-Lag/+' feature available for CS2, which is implemented by detouring engine dll functions. If you are an AMD customer and play CS2, DO NOT ENABLE ANTI-LAG/+; any tampering with CS code will result in a VAC ban. Once AMD ships an update we can do the work of identifying affected users and reversing their ban."*
5. **Remediation:** AMD pulled `23.10.1` and released hotfix **`23.10.2`**, completely disabling Anti-Lag+ across supported games. Valve subsequently identified affected accounts and reversed the bans.
6. **Architectural Lesson — Anti-Lag 2:** AMD replaced the detouring approach with **Anti-Lag 2**, debuting in *Counter-Strike 2* as a technical preview on **May 23, 2024** (Adrenalin `24.5.1` preview), entering production with Adrenalin **`24.6.1`** (late June 2024), and releasing the **Anti-Lag 2 SDK** on GitHub/GPUOpen later in 2024 for native, developer-cooperated integration.

**Opinions:**
- **Core lesson for GPB:** *Code signing and vendor reputation do not make in-process code detouring safe.* Even AMD's own signed GPU driver triggered VAC bans when it detoured game code without engine cooperation. GPB must **never** enable undocumented driver override flags, detour engine functions, or encourage driver-level injection features in multiplayer games. Low-latency modes should only be toggled when they are **in-game/native SDK features** (NVIDIA Reflex, AMD Anti-Lag 2, Intel XeLL) or documented, non-detouring OS/driver frame-queue settings.

### 3.5 Memory Reading and Writing

**Facts:**
- Windows API `PROCESS_VM_READ` (`0x0010`) grants permission for `ReadProcessMemory`; `PROCESS_VM_WRITE` / `PROCESS_VM_OPERATION` grant modification rights.
- Kernel anti-cheat drivers aggressively strip these rights via `ObRegisterCallbacks` and flag external memory scanners, debuggers, or trainers running alongside protected games.

**Opinions:**
- **Absolute ban:** GPB must never read or write any game process's virtual memory—not even "read-only" for FPS/position/FOV tweaks or telemetry.

### 3.6 Shader, Texture, and Upscaler DLL Replacement

**Facts:**
- **ReShade / shader injection:** Depth-buffer access and shader injection resemble wallhack/visibility cheats; ReShade and multiple publishers warn against using shader injection in online multiplayer games with anti-cheat.
- **Texture / asset mods:** Violate file-integrity checks in EAC, BattlEye, Vanguard, Ricochet, and EA Javelin; typically cause kicks, launch blocks, or bans.
- **DLSS / upscaler DLL swapping (e.g., replacing `nvngx_dlss.dll`):** Although official NVIDIA DLSS DLLs are digitally signed by NVIDIA, swapping files inside a game directory changes the game's file hashes. No anti-cheat vendor publishes a blanket guarantee allowing third-party file replacement in multiplayer titles:
  - *EAC / BattlEye:* Community reports show mixed behavior—often allowed or blocked by checksum error, but **non-zero risk** depending on publisher policy (e.g., strict competitive shooters).
  - *Riot Vanguard / strict competitive anti-cheats:* High risk; do not modify any files in the installation directory.

**Opinions:**
- GPB must classify **all** game-directory file replacements (upscaler DLL swaps, config-file edits outside official user-settings paths, texture packs, shader installers) as **Tier 3 only**, hard-blocked whenever anti-cheat is detected or game status is unknown. Where allowed (verified offline/single-player games), GPB must take a SHA-256-verified backup of the original file before swapping and support one-click restore.

### 3.7 External Process Priority & Affinity Calls (`OpenProcess` Flags)

**Facts:**
- Modifying a game process's CPU priority (`SetPriorityClass`) or CPU affinity mask (`SetProcessAffinityMask`) on Windows requires opening a handle with **`PROCESS_SET_INFORMATION` (`0x0200`)**—*not* `PROCESS_VM_READ` (`0x0010`) or `PROCESS_ALL_ACCESS`.
- Kernel-mode anti-cheats register **`ObRegisterCallbacks`** pre-operation hooks on process/thread handle creation and duplication. On protected games, they routinely strip `PROCESS_SET_INFORMATION`, `PROCESS_VM_READ`, and other rights—causing `SetPriorityClass` / `SetProcessAffinityMask` calls from external tools (including Process Lasso or Task Manager) to fail with **`ERROR_ACCESS_DENIED` (code 5)**.
- Windows **Protected Processes** also disallow both `PROCESS_SET_INFORMATION` and `PROCESS_VM_READ` from ordinary user processes by OS design.

**Opinions:**
- When GPB applies opt-in priority/affinity tuning (Tier 1) to unprotected or cooperative titles:
  1. Request the **minimum possible access mask** (`PROCESS_SET_INFORMATION | PROCESS_QUERY_LIMITED_INFORMATION`), **never** `PROCESS_ALL_ACCESS` and **never** `PROCESS_VM_READ`.
  2. Treat `ERROR_ACCESS_DENIED` as a **normal, expected, non-error boundary**: log it once ("Priority/affinity restricted by process protection"), never retry in a tight loop, never attempt elevated bypasses, never use a kernel driver to override handle stripping, and fall back cleanly to Tier 0/1 OS-level scheduling (e.g., power plan, *non-game* background app throttling—strictly on user-allowlisted apps, never system/unknown processes).

### 3.8 Linux / Proton Anti-Cheat Compatibility & Windows Kernel Policy Shift

**Facts:**
- **Linux / Proton split:** Community tracker **Are We Anti-Cheat Yet?** (MIT-licensed repository at `AreWeAntiCheatYet/AreWeAntiCheatYet`) categorizes anti-cheat titles into *Supported*, *Running*, *Broken*, *Denied*, and *Planned*. Roughly **40%–45%** of tracked multiplayer titles are categorized as working/running on Linux/Proton, while the majority remain Broken or Denied.
- **High-profile 2024–2026 changes:**
  - *GTA Online* (Sept 17, 2024): Added BattlEye **without** enabling Steam Deck/Linux support.
  - *Apex Legends* (Oct 2024): EA/Respawn dropped Linux/Proton access citing cheating vectors and disproportionate maintenance cost; later migrated from EAC to EA Javelin on Sept 29, 2026.
  - *Fortnite* (Feb 7, 2022): Excluded from Steam Deck despite Epic owning EAC.
  - *Steam Linux market share:* Passed **4%** in Steam Hardware Surveys (exact monthly figure varies; verify at survey time).
- **Windows Kernel Security Context (2024–2026):** Following the July 2024 CrowdStrike outage, Microsoft held the September 2024 Windows Endpoint Security Ecosystem Summit and developed the **Windows Endpoint Security Platform (WESP)**—entering private preview at **Ignite 2025 (Nov 18, 2025)** and reaching general availability at **Ignite 2026 (Nov 16–17, 2026)**. **Crucial distinction:** WESP targets **endpoint security/antivirus (AV/EDR)** vendors to move them out of kernel mode; Microsoft has **not** banned or migrated game anti-cheat drivers to user mode as of 2026-12-29.

**Estimates:**
- **Outlook:** Over the next 1–3 years (2027–2029), Windows kernel driver signing/HVCI scrutiny will likely keep tightening, making a custom GPB kernel driver increasingly costly, risky, and fragile—reinforcing the advantage of a purely user-mode GPB design.

**Opinions:**
- On Linux/SteamOS, GPB should never attempt to "fix," spoof, or wrap anti-cheat runtimes. If a game is marked `Denied` or `Broken` in AreWeAntiCheatYet, GPB should simply display that factual status with a link to the tracker and stay strictly in Tier 0 (advisory).

---

## 4. Safe Non-Invasive Design Architecture (Capability Tiers)

### Opinions (Recommended GPB Architecture)

GPB enforces **fail-closed capability tiers**. Every game profile starts at the lowest safe tier and unlocks higher tiers **only** when platform, anti-cheat status, and explicit user consent allow it.

| Tier | Name | Allowed Mechanisms | Anti-Cheat Protected Games? | Unknown Multiplayer Games? | Verified Single-Player / Offline Games? |
|---|---|---|---|---|---|
| **Tier 0** | **Read-Only & Advisory** | Passive OS/hardware telemetry (Windows ETW/PresentMon-style, Linux `/proc` & `sysfs`, macOS `powermetrics`/Instruments-style APIs), game-compatibility status lookup, in-game graphics setting recommendations, config-health checks. Zero writes, zero target-process handles. | **ALLOWED** (default) | **ALLOWED** (default) | **ALLOWED** |
| **Tier 1** | **OS, Scheduler & Power** | Transactional OS power plan / EPP tuning, OS Game Mode toggle, Linux `gamemode`/power-profile switching, optional GPU power-limit profile via official signed vendor API (with revert), pausing *explicitly user-allowlisted* non-system background apps (e.g., browsers/sync clients—never unknown/system processes), optional `PROCESS_SET_INFORMATION` priority/affinity *only* where permitted (graceful skip on `ERROR_ACCESS_DENIED`). | **ALLOWED (subset)** — OS-level only; skip `OpenProcess` calls on protected titles if denied or flagged strict. | **ALLOWED (subset)** — OS-level only. | **ALLOWED** |
| **Tier 2** | **External Compositor & Signed Non-Detouring APIs** | External OS-composited click-through overlay window (no DXGI/Vulkan hook, no `WDA_EXCLUDEFROMCAPTURE`), SteamOS `gamescope --mangoapp`, macOS native Metal Performance HUD, official documented vendor API readouts (NVAPI/ADL/IGCL read-only telemetry). | **CONDITIONAL** — External OS window & native compositor HUDs only; no graphics API hooks, no driver detours. | **CONDITIONAL** — Same as protected. | **ALLOWED** |
| **Tier 3** | **Opt-In Game-Layer Features** | Game-directory changes or explicit rendering layers *only* with per-game user acknowledgement + SHA-256 backup: e.g., explicit Vulkan layer (MangoHud on Linux), official-signed upscaler DLL update (DLSS/FSR/XeSS), user-config `.ini`/`.json` optimization edits. **Still excludes** memory patching, arbitrary DLL injection, and anti-cheat-bypass hooks. | **HARD-BLOCKED** | **HARD-BLOCKED** | **ALLOWED** (explicit per-game opt-in + backup + one-click revert) |

### Explicit Non-Features (Forbidden at ALL Tiers)
1. Custom GPB kernel driver (`.sys`, `.ko`, kext).
2. In-process DLL / `.so` / `.dylib` injection (`CreateRemoteThread`, proxy DLLs, `LD_PRELOAD`, `DYLD_INSERT_LIBRARIES`).
3. Graphics API detouring or global implicit Vulkan layers.
4. Reading or writing game virtual memory (`ReadProcessMemory`, `WriteProcessMemory`, `ptrace`, `task_for_pid`).
5. Modifying anti-cheat binaries, drivers, services, registry keys, or network traffic.
6. Auto-killing unknown, system, launcher, or security processes.
7. Overclocking/voltage/BIOS/fan edits without explicit hardware-safe bounds and revert (better left out of core GPB altogether or strictly advisory).

---

## 5. Anti-Cheat Detection Without Probing or Evading

### Opinions (Allowed vs. Forbidden Detection Signals)

**Principle:** GPB detects whether a game *likely uses anti-cheat* solely to **protect the player by turning features OFF** (fail-safe downgrade)—never to hide from or manipulate the anti-cheat.

#### Allowed Passive Signals (Static & Non-Invasive)
1. **Static local compatibility database:** A bundled snapshot of **AreWeAntiCheatYet** (`games.json`, MIT license) and optional publisher-confirmed tags (with *optional, opt-in* manual refresh—never forced background polling). Cross-referenced by Steam App ID / executable metadata only.
2. **Static game-directory / install-manifest metadata:** Read-only check for shipped launcher metadata or companion installer directories inside the game's own folder (e.g., standard presence of `EasyAntiCheat/`, `BattlEye/`, `PunkBuster/` manifest/config entries or store-declared anti-cheat tags). **Read-only filesystem `stat()` only—do not hash/parse/open driver internals or attach to running anti-cheat binaries.**
3. **Read-only OS service/install metadata (optional):** Checking installed-program registry metadata (e.g., uninstall entries indicating Vanguard/EA Javelin presence) without opening handles to active anti-cheat services or drivers.
4. **Explicit user profile toggle:** Per-game dropdown allowing the user to mark any game as **Protected (Tier 0/1)**, **Online/Unknown (Tier 0/1)**, or **Offline Single-Player (up to Tier 3 eligible)**.

#### Forbidden Active Probing (Never Implement)
- Opening process handles to `vgk.sys`, `vgc.exe`, `BEService`, `EasyAntiCheat*`, `EAAntiCheat*`, or other anti-cheat processes.
- Enumerating loaded kernel drivers/modules or scanning driver signatures in memory.
- Injecting probes, testing whether `ObRegisterCallbacks` strips handles on a live protected game, or checking debugger/VM flags.
- Attempting to mask GPB's process name, window title, certificate, or command line.

#### Fail-Safe Automatic Downgrade Rule
```text
IF (game matches static anti-cheat DB == true)
   OR (static install-manifest indicates anti-cheat == true)
   OR (user marked game == "Protected / Online")
   OR (game status == "Unknown" AND executable is not explicitly user-marked "Offline Single-Player")
THEN
   cap capability_tier = min(requested_tier, Tier 1)
   block Tier 3 game-layer features completely
   disable any explicit Vulkan layer injection
   use Tier 2 external/compositor overlay ONLY if user enabled it
   display clear UI badge explaining why features were auto-disabled
```

*Note:* If the user manually selects "Offline Single-Player" for a game that **also** matches a known anti-cheat database entry, GPB should still **hard-block** Tier 3 by default and show a plain-English warning explaining the ban risk—never silently override a known anti-cheat match.

---

## 6. Transactional Revert & Snapshot System

### Opinions (Required Engineering Design)

Every state-changing operation GPB performs (Tier 1 OS settings, optional vendor GPU power limit, Tier 3 single-player file backups) must pass through a **transactional snapshot-and-revert engine**:

1. **Atomic Pre-Change Snapshot**
   - Before modifying *any* setting or file, capture the exact prior value (e.g., active Windows Power Plan GUID, specific registry key value + type, Linux `sysctl`/power-profile state, GPU power limit in Watts via official vendor API, original file copy + SHA-256 hash).
   - Write snapshots to local storage using **write-to-temp-file → `fsync`/flush → atomic rename** so a power loss never corrupts the backup.
2. **Append-Only Intent / Rollback Journal**
   - Maintain a local SQLite (WAL mode) or line-delimited JSON transaction log with states: `PENDING` → `APPLIED` → `REVERTED` (plus `FAILED_SKIPPED` when, e.g., `ERROR_ACCESS_DENIED` occurs).
   - Record timestamp, setting key, platform, prior value, new value, owning session/game ID, and checksum.
   - **Idempotency:** Applying or reverting the same transaction twice must leave the system in the exact prior state.
3. **Crash Recovery & Watchdog Auto-Revert**
   - **Prefer ephemeral session-scoped changes** over persistent OS edits whenever possible (e.g., OS power-request APIs or in-session `gamemode` requests that the OS automatically releases if the process exits unexpectedly).
   - For persistent settings (power plan GUID, optional registry/sysctl tweaks, file backups), run a **minimal session-exit hook** plus a **next-launch dirty-journal detector**: if GPB starts and finds any transaction stuck in `PENDING` or `APPLIED` with no active game session, immediately prompt (or auto-revert per user preference) back to the snapshot before applying anything new.
   - **No hidden watchdog daemons:** Any optional exit-helper runs *only* for the duration of an active game session and terminates immediately after reverting changes.
4. **Visible One-Click Revert UI & CLI**
   - Expose a persistent, prominent **"Revert All Changes"** button in the main GPB window (plus per-setting undo and `gpb revert --all` CLI command).
   - Display a transparent diff view showing *every* currently modified OS/game setting, its original value, its active value, and whether revert requires elevation.
5. **No Silent Persistence**
   - Zero auto-start Run keys, scheduled tasks, launchd agents, or systemd user units unless the user **explicitly opts in** ("Start GPB with OS").
   - Default behavior: GPB runs only while open (or for the active game session) and leaves the OS in its exact pre-GPB state upon closing.

### Estimates
- Snapshot + journal disk footprint for typical user profiles (dozens of games, a handful of config backups): **< 5 MB** excluding optional upscaler DLL backups (which vary ~20–100 MB per backed-up DLL version if enabled in Tier 3).

---

## 7. Privacy, Zero-Telemetry & Code Signing Requirements

### 7.1 Privacy & Zero-Telemetry Design (Opinions)
- **Local-only storage:** Store config, compatibility DB cache, and rollback journals strictly inside standard per-user directories:
  - Windows: `%LOCALAPPDATA%\GPB\`
  - Linux: `$XDG_STATE_HOME/gpb/` and `$XDG_CONFIG_HOME/gpb/`
  - macOS: `~/Library/Application Support/GPB/`
- **Zero network calls by default:** No analytics, no telemetry, no usage beacons, no automatic crash uploads, no IP/HWID fingerprinting, and no phone-home licensing checks.
- **Explicit opt-in for updates / DB refresh:** If GPB ever adds update checking or AreWeAntiCheatYet `games.json` refreshes, gate them behind an explicit off-by-default toggle (or manual "Check Now" button), perform plain HTTPS downloads verified with SHA-256 checksums/signatures, and transmit zero user/system identifiers.
- **No hidden daemons:** No background services left running after exit.
- **Clean Uninstall Contract:** Running the uninstaller must:
  1. Execute `gpb revert --all` to restore every snapshotted OS and game setting to its original state.
  2. Remove GPB binaries, shortcuts, and any user-enabled auto-start entry.
  3. Confirm zero orphaned drivers, services, scheduled tasks, registry hooks, or implicit Vulkan layers remain.
  4. Prompt whether to remove or retain exported user profiles/logs.

### 7.2 Code Signing & Distribution Trust Requirements (Facts + Opinions)

**Facts:**
- **Windows — Authenticode & SmartScreen:**
  - Microsoft's **Trusted Root Program** policy update removed EV Code Signing OIDs from existing roots starting in **August 2024**; EV certificates **no longer grant instant SmartScreen reputation bypass**. Both OV and EV signed binaries must build download reputation organically over time.
  - **Azure Artifact Signing** (formerly *Trusted Signing*, previously *Azure Code Signing*) provides managed cloud HSM-backed code signing (FIPS 140-3 Level 3) with CI/CD integration (GitHub Actions / Azure DevOps) and no physical USB dongle requirement (availability depends on regional/identity eligibility).
  - Exact public announcement date of Microsoft's rename from *Trusted Signing* to *Artifact Signing*: *Could not find verified source*.
- **macOS — Developer ID, Hardened Runtime & Notarization:**
  - Software distributed outside the Mac App Store must be signed with an Apple **Developer ID Application** (or **Developer ID Installer**) certificate, built with **Hardened Runtime** enabled, submitted to Apple's notary service (`xcrun notarytool`), and **stapled** (`xcrun stapler`) so Gatekeeper allows execution offline and online.
  - Disabling Library Validation (`com.apple.security.cs.disable-library-validation`) invites extra Gatekeeper scrutiny and widens injection attack surface.

**Opinions:**
- **Windows:** Sign every `.exe`, `.dll`, and installer with **Authenticode + RFC 3161 timestamping** via Azure Artifact Signing (or a reputable CA). Staying strictly user-mode avoids expensive WHQL/EV kernel driver attestation signing entirely. Expect initial SmartScreen warnings until organic download reputation builds; publish SHA-256 hashes and reproducible build instructions alongside releases.
- **macOS:** Sign with Developer ID, keep **Hardened Runtime + Library Validation ON** (no `disable-library-validation`, no `allow-dyld-environment-variables`), notarize, and staple every release build.
- **Linux:** Publish signed distro packages / Flatpak / AppImage with GPG or Sigstore signatures and SHA-256 manifests.

---

## 8. Verified Sources & References

All sources below were verified via web search on **2026-12-29**.

### Official Anti-Cheat & Platform Vendor Documentation
1. **BattlEye Support FAQ** (overlays, ReShade, bans vs. developer blocks): https://www.battleye.com/support/faq/ (accessed 2026-12-29)
2. **Valve Steam Support — Counter-Strike Trusted Mode & `-allow_third_party_software`**: https://help.steampowered.com/en/faqs/view/09A0-4879-4353-EF95 (accessed 2026-12-29)
3. **Valve Steamworks — Proton / Steam Deck Documentation**: https://partner.steamgames.com/doc/steamhardware/proton (accessed 2026-12-29)
4. **Epic Online Services — Anti-Cheat Documentation & Interfaces**: https://dev.epicgames.com/docs/game-services/anti-cheat and https://dev.epicgames.com/docs/game-services/anti-cheat/anti-cheat-interfaces (accessed 2026-12-29)
5. **Riot Games — Dev Blog: Vanguard x LoL** (boot-time kernel architecture, Linux/TPM/Secure Boot rationale): https://www.leagueoflegends.com/en-us/news/dev/dev-vanguard-x-lol/ (accessed 2026-12-29)
6. **Activision Support — RICOCHET Anti-Cheat Initiative**: https://support.activision.com/articles/ricochet-anti-cheat-initiative (accessed 2026-12-29)
7. **EA — Apex Legends Migration to EA Javelin Anticheat** (announced Sept 24, 2026; effective Sept 29, 2026): https://www.ea.com/games/apex-legends/news/ea-javelin-anticheat-apex-legends (accessed 2026-12-29)
8. **EA — Battlefield 6 Secure Boot Information** (policy update Aug 4, 2025): https://www.ea.com/en/games/battlefield/battlefield-6/news/secure-boot-information (accessed 2026-12-29)
9. **EA Help — EA Javelin Anticheat Troubleshooting**: https://help.ea.com/help/pc/ea-javelin-anticheat-troubleshooting/ (accessed 2026-12-29)
10. **Rockstar Games Support — Grand Theft Auto Online BattlEye FAQ** (Sept 2024; Steam Deck not supported for GTA Online): https://support.rockstargames.com/articles/33490543992467/Grand-Theft-Auto-Online-BattlEye-FAQ (accessed 2026-12-29)
11. **Even Balance — PunkBuster Official Site**: https://www.evenbalance.com (accessed 2026-12-29)

### Graphics, Monitoring & OS Security APIs
12. **Intel PresentMon (GitHub — ETW-based, no DLL injection)**: https://github.com/GameTechDev/PresentMon (accessed 2026-12-29)
13. **AMD GPUOpen — Anti-Lag 2 SDK (GitHub)**: https://github.com/GPUOpen-LibrariesAndSDKs/AntiLag2-SDK (accessed 2026-12-29)
14. **MangoHud (GitHub — Vulkan/OpenGL layer & Gamescope `mangoapp`)**: https://github.com/flightlessmango/MangoHud (accessed 2026-12-29)
15. **Microsoft Learn — Process Security and Access Rights** (`PROCESS_SET_INFORMATION`, `PROCESS_VM_READ`, Protected Processes): https://learn.microsoft.com/en-us/windows/win32/procthread/process-security-and-access-rights (accessed 2026-12-29)
16. **Microsoft Learn — `ObRegisterCallbacks` WDM DDI**: https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/wdm/nf-wdm-obregistercallbacks (accessed 2026-12-29)
17. **Microsoft Learn — Trusted Root Program Requirements** (Aug 2024 EV Code Signing OID removal): https://learn.microsoft.com/en-us/security/trusted-root/program-requirements (accessed 2026-12-29)
18. **Microsoft Learn — Azure Artifact Signing**: https://learn.microsoft.com/en-us/azure/artifact-signing/ (accessed 2026-12-29)
19. **Apple Developer — Notarizing macOS Software Before Distribution**: https://developer.apple.com/documentation/security/notarizing_macos_software_before_distribution (accessed 2026-12-29)
20. **Apple Developer — Hardened Runtime**: https://developer.apple.com/documentation/security/hardened_runtime (accessed 2026-12-29)
21. **Apple Developer — Configuring the Hardened Runtime**: https://developer.apple.com/documentation/security/hardened_runtime/configuring_the_hardened_runtime (accessed 2026-12-29)
22. **Apple Developer — Resolving Common Notarization Issues**: https://developer.apple.com/documentation/security/notarizing_macos_software_before_distribution/resolving_common_notarization_issues (accessed 2026-12-29)

### Compatibility Trackers & Reputable Journalism
23. **Are We Anti-Cheat Yet? (Site & MIT-licensed GitHub Repository)**: https://areweanticheatyet.com and https://github.com/AreWeAntiCheatYet/AreWeAntiCheatYet (accessed 2026-12-29)
24. **GamingOnLinux — Anti-Cheat Tracker**: https://www.gamingonlinux.com/anticheat/ (accessed 2026-12-29)
25. **PC Gamer — Valve warns Counter-Strike 2 players AMD Anti-Lag+ triggers VAC bans** (Oct 2023): https://www.pcgamer.com/valve-warns-counter-strike-2-players-use-amds-anti-lag-feature-get-banned/ (accessed 2026-12-29)

### Verified Events Without Direct Canonical URL Recorded Here
*(Exact facts verified across multiple search results; specific canonical URL slugs were not copied without direct anchor verification to prevent broken links.)*
- **League of Legends Patch 14.9** (Vanguard deployed May 1, 2024; DirectX 9 deprecated) — reported via Riot Patch 14.9 Notes (`leagueoflegends.com`).
- **Epic Games CEO Tim Sweeney on *Fortnite* & Steam Deck** (Feb 7, 2022, X/Twitter; cited by PC Gamer & PCMag).
- **EA *Apex Legends* Linux Support Drop** (Oct 2024, EA developer update).
- **EA Anticheat → EA Javelin Anticheat Rename** (April 2025; covered by GamingOnLinux).
- **AMD Anti-Lag 2 Timeline** (May 23, 2024 CS2 preview with Adrenalin `24.5.1`; late June 2024 production `24.6.1`).
- **Microsoft Windows Endpoint Security Platform (WESP)** (Ignite 2025 Nov 18, 2025 private preview; Ignite 2026 Nov 16–17, 2026 GA — targets AV/EDR, not game anti-cheat).
- **Tencent Anti-Cheat Expert (ACE)** (Ring 0 driver, HWID bans, largely blocked on desktop Linux; per-title entries tracked on AreWeAntiCheatYet).

---

### Research: 08-rt-hardware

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

---

### Research: 09-measurement

# 09 — Measurement & Benchmarking Methodology

**Project:** GPB (Cross-Platform Game Performance Booster)  
**Author:** `bench-researcher`  
**Date / Access Date for all URLs:** `2026-12-29`  
**Status:** Draft for verification (`@verifier-2`)

> **Epistemic Hygiene:** Every section separates **Facts** (verified from primary documentation, source code, or cited technical outlets), **Estimates** (engineering budgets or approximate ranges without universal vendor guarantees), and **Opinions** (design recommendations for GPB). Where no verified primary measurement exists, this document explicitly states **Could not find verified source**. No synthetic benchmark results are included.

---

## 1. Executive Summary & Realistic Overhead Budgets

The user's ceiling is **"<10% of system capacity"** and **"small fixed RAM"**. For a game performance booster whose purpose is to *recover* frame time and headroom, 10% overhead is far too loose — on a 16.67 ms (60 FPS) frame budget, 10% would consume 1.67 ms or an entire CPU core's worth of capacity.

### Estimates (Proposed Engineering Budgets — Not Vendor Benchmarks)

| Metric | User Ceiling | Proposed GPB Budget (Steady-State Daemon) | Rationale (Estimate) |
| :--- | :--- | :--- | :--- |
| CPU usage (system-wide) | <10% | **<0.5% avg, <1.0% peak** (on ≥4C/8T host) | Avoid stealing scheduler time from main game thread |
| Private Resident RAM (fixed) | "small fixed" | **<30 MiB target, <50 MiB hard cap** | Bounded ring buffers; zero unbounded history growth |
| Frametime delta (1% low / avg) | — | **<0.1 ms** (≤0.5% at 60 FPS, ≤1% at 120 FPS) | Indistinguishable from run-to-run noise (±1–2%) |
| Disk I/O (during gameplay) | — | **0 B/s steady-state** (flush only on stop/session end) | Prevent NVMe/SATA contention & paging stalls |
| GPU / VRAM footprint (no overlay) | — | **0 MiB VRAM, 0% GPU** | Avoid injecting draw calls or waking sleeping dGPUs |
| GPU / VRAM footprint (optional HUD) | — | **Could not find verified source** for GPB-specific HUD | Must be measured directly A/B per OS (see §2) |

### Opinions

- Treat **measurement as a first-class gate**: GPB must not ship an optimization or telemetry loop without A/B evidence showing (a) its own resource cost fits the tight budget above, and (b) any claimed game gain exceeds run-to-run noise.
- Never bundle continuous heavy telemetry (high-frequency NVML/SMBus/power-rail polling) with the default "boost" path. Default polling should be event-driven or ≥2–5 s, and paused entirely when a target dGPU is asleep.

---

## 2. Measuring GPB's Own Overhead (Per-Platform)

### 2.1 Windows

#### Facts
- **Working Set vs. Private Working Set vs. Commit Charge / Private Bytes:**
  - Microsoft defines a process **Working Set** as the set of pages in its virtual address space currently **resident in physical RAM**, which includes both private pages and shared pages such as DLLs ([Microsoft Learn — Working Set](https://learn.microsoft.com/en-us/windows/win32/memory/working-set), accessed `2026-12-29`; [Microsoft Learn — Process Working Set](https://learn.microsoft.com/en-us/windows/win32/procthread/process-working-set), accessed `2026-12-29`).
  - **Private Working Set** (`Working Set - Private` in Performance Counters / Process Explorer) isolates the resident physical RAM exclusive to the process (excluding shared DLLs).
  - **Private Bytes** (process commit charge) counts all committed, non-shareable virtual memory (`MEM_COMMIT`), whether currently in RAM or paged to disk. Because Windows can trim a process's Working Set under memory pressure without freeing allocations, **Private Bytes** is the metric required to detect slow memory leaks, while **Private Working Set** measures instant exclusive RAM residency.
- **ETW / WPR / WPA overhead & buffer mechanics:**
  - Event Tracing for Windows (ETW) writes events into kernel-managed non-paged pool buffers in a lock-free path ([Microsoft Learn — About Event Tracing](https://learn.microsoft.com/en-us/windows/win32/etw/about-event-tracing), accessed `2026-12-29`).
  - WPR supports **Memory Mode (circular buffers)** for bounded long-running captures and **File Mode** for finite captures; Microsoft notes buffer sizing is configurable via `<Buffers>` (fixed count or percentage of RAM, optionally capped by `MaximumBufferSpace`) and recommends monitoring for dropped events ([Microsoft Learn — Introduction to WPR](https://learn.microsoft.com/en-us/windows-hardware/test/wpt/introduction-to-wpr), accessed `2026-12-29`; [Microsoft Learn — Buffers](https://learn.microsoft.com/en-us/windows-hardware/test/wpt/buffers), accessed `2026-12-29`).
  - Note: *Could not find verified source* for a single universal ETW CPU% overhead figure because cost scales directly with enabled providers, stack-walk flags, and event rate.
- **Intel PresentMon (latest verified release: `v2.6.1`, published `2026-12-04`):**
  - PresentMon captures DXGI/D3D/Win32k/DWM presentation events over ETW ([GameTechDev/PresentMon releases](https://github.com/GameTechDev/PresentMon/releases), accessed `2026-12-29`).
  - Release `v2.6.1` specifically reduced service idle overhead by making threads wait on events rather than polling, and improved telemetry device matching (PCI bus ID first, then device/subsystem IDs) ([PresentMon v2.6.1 release](https://github.com/GameTechDev/PresentMon/releases/tag/v2.6.1), published `2026-12-04`, accessed `2026-12-29`).
  - PresentMon documents optional overhead-reduction flags including `--no_track_gpu` (drops `GPULatency`, `GPUBusy`, `GPUWait`, `VideoBusy`) and `--no_track_input` (drops `ClickToPhotonLatency`), and emits lost-event warnings when ETW buffers cannot keep pace with event bursts ([PresentMon README-ConsoleApplication.md](https://github.com/GameTechDev/PresentMon/blob/main/README-ConsoleApplication.md), accessed `2026-12-29`).
  - *Note on default ETW buffer pool:* Community/source references frequently cite 256 × 64 KiB (16 MiB non-paged pool) for real-time ETW sessions in PresentMon; exact buffer count in `v2.6.1` was **not independently re-verified** line-by-line in the release source in this pass.

#### Estimates
- When measuring GPB's own Windows daemon, collecting **1 Hz Performance Counters** (`% Processor Time`, `Working Set - Private`, `Private Bytes`, `Thread Count`, `IO Data Bytes/sec`) adds negligible CPU overhead (<0.1% on modern multi-core CPUs) compared to continuous ETW stack walking.

#### Opinions
- **Verification recipe for GPB on Windows:**
  1. Run a 30-minute idle + 30-minute active-game soak test. Record `Private Bytes` and `Working Set - Private` at 1 Hz (leak check: slope of `Private Bytes` after warm-up must be ~0 B/min).
  2. Capture a short (30–60 s) WPR circular trace using **CPU Usage (Sampled)** only while validating GPB hot paths; inspect GPB's process row in WPA and verify **0 lost events**.
  3. Always compare game frametimes with **GPB fully uninstalled/stopped** vs. **GPB running** via PresentMon console CLI (headless CSV, `--no_track_gpu` / `--no_track_input` when isolating presentation overhead only, no on-screen overlay).

---

### 2.2 Linux & SteamOS

#### Facts
- **`/proc/<pid>/status` (`VmRSS`) vs. `/proc/<pid>/smaps_rollup` (`PSS`):**
  - `VmRSS` in `/proc/<pid>/status` sums resident anonymous, file-backed, and shared-memory pages in full for each process, inflating apparent memory usage whenever shared libraries are mapped by multiple processes ([Linux Kernel Docs — The /proc Filesystem](https://docs.kernel.org/filesystems/proc.html), accessed `2026-12-29`).
  - `/proc/<pid>/smaps_rollup` aggregates `/proc/<pid>/smaps` into a single pre-summed `[rollup]` entry and reports **PSS (Proportional Set Size)**, which divides shared pages by the number of sharing processes — avoiding both double-counting and the high per-VMA traversal cost of parsing full `smaps` ([Linux Kernel Docs — The /proc Filesystem](https://docs.kernel.org/filesystems/proc.html), accessed `2026-12-29`).
- **systemd cgroup v2 accounting:**
  - Setting `CPUAccounting=true` and `MemoryAccounting=true` on a systemd service/scope enables the cgroup v2 `cpu` and `memory` controllers ([systemd.resource-control(5)](https://www.freedesktop.org/software/systemd/man/systemd.resource-control.html), accessed `2026-12-29`).
  - The kernel exposes hierarchical consumption via `memory.current` (total memory of the cgroup + descendants) and `cpu.stat` (`usage_usec`, `user_usec`, `system_usec`) under `/sys/fs/cgroup/...` ([Linux Kernel Docs — Control Group v2](https://docs.kernel.org/admin-guide/cgroup-v2.html), accessed `2026-12-29`).
- **`perf`, eBPF, and `bpftrace` overhead:**
  - Brendan Gregg frames tracing overhead as `Overhead = Per-event cost × Event frequency`: low-frequency events (<10,000 events/s) are generally safe for continuous production use, whereas high-frequency tracing (>100k events/s) or raw `perf.data` recording can impose measurable CPU/I/O overhead ([Brendan Gregg — eBPF](https://www.brendangregg.com/ebpf.html), accessed `2026-12-29`; [BPF Performance Tools](https://www.brendangregg.com/bpf-performance-tools-book.html), accessed `2026-12-29`).
  - Linux exposes exact per-BPF-program runtime (`run_time_ns`, `run_cnt`) via `kernel.bpf_stats_enabled=1` (`BPF_ENABLE_STATS`), inspectable with `bpftool prog show` ([eBPF Docs — BPF_ENABLE_STATS](https://docs.ebpf.io/linux/syscall/BPF_ENABLE_STATS/), accessed `2026-12-29`; [Red Hat Developer — Measuring BPF performance](https://developers.redhat.com/articles/2022/06/22/measuring-bpf-performance-tips-tricks-and-best-practices), published `2022-06-22`, accessed `2026-12-29`).
- **MangoHud overhead & `mangoapp`:**
  - MangoHud injects as a Vulkan/OpenGL layer (`LD_PRELOAD` / implicit Vulkan layer) and supports headless CSV logging (`output_folder`, `log_duration`, `autostart_log`) ([MangoHud repo](https://github.com/flightlessmango/MangoHud), accessed `2026-12-29`; [MangoHud.conf reference](https://github.com/flightlessmango/MangoHud/blob/master/data/MangoHud.conf), accessed `2026-12-29`).
  - Inside `gamescope`, MangoHud runs via the `mangoapp` companion process (`gamescope --mangoapp -- %command%`) and provides a `debug` option to visualize gamescope latency/frametime graphs ([MangoHud.conf reference](https://github.com/flightlessmango/MangoHud/blob/master/data/MangoHud.conf), accessed `2026-12-29`).
  - **Could not find verified source** for an authoritative, controlled cross-hardware benchmark publishing exact MangoHud FPS% or frametime delta numbers.
- **`gamescope` compositor overhead:**
  - `gamescope` acts as a nested Wayland/DRM micro-compositor. Issue discussions in Valve's repository document presentation/compositing overhead considerations and extra buffering/input-latency trade-offs when using Gamescope's built-in frame limiter vs. external/in-game limiters ([gamescope #464](https://github.com/ValveSoftware/gamescope/issues/464), accessed `2026-12-29`; [gamescope #1672](https://github.com/ValveSoftware/gamescope/issues/1672), accessed `2026-12-29`).
  - **Could not find verified source** for a controlled Phoronix-grade benchmark quantifying exact gamescope compositor overhead (ms/frame) across modern Mesa/NVIDIA drivers.

#### Estimates
- Reading `cpu.stat` and `memory.current` once per second from cgroup v2 is sub-millisecond and far cheaper than running `perf record` during a game benchmark.
- When measuring game FPS/frametimes on Linux, MangoHud's headless CSV logging with display overlay disabled is commonly assumed to stay around **<1–2%** overhead on modern dGPUs, though heavy sensor polling or tight handheld APUs (e.g., Steam Deck) can show larger 1% low variance.

#### Opinions
- **Never stack frame limiters** (in-game + MangoHud `fps_limit` + Gamescope/SteamOS limiter) during benchmarking — each adds pacing/queuing distortion.
- Run GPB inside its own **systemd slice/service** with `CPUAccounting=true` and `MemoryAccounting=true` so GPB's exact CPU microseconds and RAM (plus any child helper processes) are isolated from the game process tree.
- If GPB ships any eBPF helpers, benchmark them with `kernel.bpf_stats_enabled=1` and compute `delta(run_time_ns) / (delta(wall_ns) × num_cpus)` before enabling them by default.

---

### 2.3 macOS

#### Facts
- **`phys_footprint` vs. RSS / `vm_stat`:**
  - On macOS, Mach's `task_info(TASK_VM_INFO)` exposes `phys_footprint`, which Apple's Activity Monitor and Xcode gauges report as an app's true physical memory cost (accounting for dirty, compressed, and charged graphics/IOSurface memory while avoiding shared-framework double-counting inherent in RSS). `vm_stat` reports *system-wide* Mach VM page counters (free, active, inactive, wired, compressed, page-ins/page-outs), not per-process footprint.
- **Xcode Instruments (`Time Profiler`, `Metal System Trace`, Processor Trace):**
  - Apple documents Metal System Trace and Metal graphics performance tools in [Monitoring your Metal app's graphics performance](https://developer.apple.com/documentation/xcode/monitoring-your-metal-apps-graphics-performance) (accessed `2026-12-29`).
  - Hardware-assisted **Processor Trace** on supported Apple Silicon captures detailed execution traces with low runtime overhead (Apple notes ~1% class overhead for hardware tracing vs. higher overhead for heavy software instrumentation) ([Analyzing CPU usage with Processor Trace](https://developer.apple.com/documentation/xcode/analyzing-cpu-usage-with-processor-trace), accessed `2026-12-29`).
- **Metal Performance HUD:**
  - Enabled system-wide on macOS via `/bin/launchctl setenv MTL_HUD_ENABLED 1`; displays FPS, frame interval, GPU time, app/GPU memory footprint, and automated **Performance Insights** ([Gaining performance insights with Metal Performance HUD](https://developer.apple.com/documentation/xcode/gaining-performance-insights-with-metal-performance-hud), accessed `2026-12-29`).
  - Apple positions it for interactive diagnostics rather than micro-benchmarking because rendering the overlay and gathering insights adds small CPU/GPU overhead.
- **`powermetrics`:**
  - Built-in CLI (`/usr/bin/powermetrics`, requires `sudo`) reading CPU/GPU/ANE power, cluster frequencies, idle wakeups, and per-process energy impact. *Could not find verified source* from Apple documentation specifying an exact CPU overhead percentage as a function of `-i` sampling interval; community guidance warns against polling aggressively below ~200–500 ms.

#### Opinions
- On Apple Silicon unified memory, **always track `phys_footprint` (and GPU allocation metrics in Metal)** rather than POSIX RSS when checking GPB's RAM cap.
- Keep `MTL_HUD_ENABLED=1` **off** during final A/B benchmark runs; use it only for qualitative sanity checks and rely on offline traces or headless frame-interval logging for numbers.

---

### 2.4 GPU, VRAM & Telemetry Polling Overhead

#### Facts
- **PCIe Runtime Power Management (`D3cold` / `RTD3`) wakeup loops:**
  - NVIDIA's Linux README documents how RTD3 transitions idle discrete GPUs (especially on hybrid laptops) into **D3cold** to cut power, and how accessing/polling the GPU wakes the device back to **D0** ([NVIDIA Driver README — Dynamic Power Management (570.133.07)](https://download.nvidia.com/XFree86/Linux-x86_64/570.133.07/README/dynamicpowermanagement.html), accessed `2026-12-29`).
  - Continuous NVML / `nvidia-smi` polling from monitoring agents prevents a dGPU from remaining suspended in `D3cold`, causing repeated `D3cold ↔ D0` wakeups that burn battery power and can introduce periodic desktop/audio/input micro-stutter matching the polling interval.
- **Sensor polling & frametime / DPC spikes:**
  - Polling hardware sensors (especially GPU board power draw, rail voltages, SMBus, ACPI/EC) at short intervals interrupts driver/hardware paths and is a widely documented cause of periodic frametime spikes and DPC latency hitches in Windows monitoring tools (e.g., HWiNFO / Afterburner). *Could not find verified source* for a controlled vendor-published table quantifying exact ms/spike across GPUs, because impact varies heavily by driver version, motherboard EC firmware, and polling frequency.

#### Opinions
- **GPB polling hygiene rules:**
  1. **Check runtime PM state *before* querying NVML** (e.g., `/sys/bus/pci/devices/<bdf>/power/runtime_status == "active"` on Linux); never invoke NVML on a `suspended` dGPU.
  2. **Never poll GPU power/voltage/EC sensors by default during gameplay** unless the user explicitly enables a diagnostic graph.
  3. **Verify GPB's own GPU/VRAM impact is zero** when its overlay is disabled (inspect dedicated VRAM usage via driver/DXGI/Metal before and after launching GPB).
  4. **Check for periodic spikes** in frametime FFT / autocorrelation aligned to GPB's internal tick rate (e.g., a spike every 1000 ms or 5000 ms is a dead giveaway of a blocking poll or log flush).

---

## 3. Before / After Game Benchmarking Methodology

### 3.1 Test Environment Controls

#### Facts
- Professional outlets (e.g., Gamers Nexus) maintain explicit living test-methodology documentation covering hardware configuration, driver/OS stability, baseline re-testing against silent drift, and controlled runs ([Gamers Nexus — Current Test Bench & Methodologies](https://gamersnexus.net/features/living-doc-current-test-bench-hardware-list-methodologies), accessed `2026-12-29`).
- **Required controls checklist (every GPB A/B test):**
  1. **Background apps:** Close browsers, launchers with animated stores, RGB controllers, chat overlays, screen recorders, and other telemetry suites. Pause Windows Update / cloud sync / scheduled scans before the session.
  2. **Thermal & ambient state:** Keep ambient temperature within a tight window (e.g., ±1–2 °C). Log CPU/GPU temperatures and clock speeds during every run to verify thermal throttling did not differ between A and B.
  3. **Shader cache warm-up:** Modern DX12/Vulkan titles compile shaders/PSOs at runtime on first visit; Run 1 suffers severe stutter and lower 1%/0.1% lows compared to Run 2+ ([Digital Foundry — Shader Compilation Stutter](https://www.digitalfoundry.net/reviews/scskiller-the-beginning-of-the-end-for-shader-compilation-stutter), accessed `2026-12-29`). Always run a full pre-pass (or wait for in-game shader pre-compilation to finish) so **both** baseline and GPB runs start with warm, identical shader caches.
  4. **Identical software stack:** Pin game patch, GPU driver version, OS build, HAGS/Game Mode/VRR state, and GPB build hash. Never update drivers or OS mid-comparison.
  5. **Power state:** Desktop on fixed power plan; laptops **plugged into AC** (100% charged or bypassed), fixed OEM performance mode, identical fan curve if controllable.
  6. **Fixed render load:** Fixed resolution, preset, field-of-view, and **disable Dynamic Resolution Scaling (DRS)**, V-Sync, frame caps (unless explicitly testing cap behavior), and adaptive-sync-triggered frame drops during throughput tests.

---

### 3.2 Reproducible Runs & Experimental Design

#### Facts / Industry Practice
- **Built-in benchmarks vs. scripted/manual fixed camera paths:**
  - Built-in benchmarks offer high repeatability for regression checks, though they sometimes under-represent CPU/streaming stutters seen in actual gameplay.
  - Manual/scripted fixed runs (identical save point, camera path, time-of-day, weather, zero AI randomness) better represent live gameplay, provided runs are captured consistently over 30–60 s (or full loop duration).
- **Run count & warm-up:** Standard rigorous hardware testing performs **at least N = 3 consecutive passes** (prefer **N = 5** when testing small deltas like 2–5% from a software booster), **discarding Run 1** (warm-up pass for shader cache + GPU/CPU thermal steady-state + clock stabilization).
- **Interleaved A/B order (ABABAB or randomized pairs):** Running `A, A, A, A, A` then `B, B, B, B, B` confounds GPB's effect with room heating, boost-clock drift, or background OS activity over time. Interleaving (`Warmup → A1 → B1 → A2 → B2 → A3 → B3`) cancels monotonic drift.

#### Summary Statistics & Outlier Detection
- Report **per-run values** alongside:
  - **Median** (robust to single-run background hitches)
  - **Mean** and **Sample Standard Deviation (`s`)** / **Coefficient of Variation (`CV = s / mean`)**
  - **95% Confidence Interval** for the mean difference (note: with `N=3`, Student's `t` multiplier `t_{0.975,2} = 4.303` makes CIs very wide — another strong reason to prefer `N ≥ 5` where `t_{0.975,4} = 2.776`)
- **Outlier handling:** Never silently delete a bad run. Log the cause (e.g., Windows Defender spike, dropped ETW events, background update). CapFrameX exposes explicit outlier-removal modes (e.g., `DeciPercentile` in `FrametimeStatisticProvider.cs`) for multi-run aggregation ([CapFrameX — FrametimeStatisticProvider.cs](https://github.com/CXWorld/CapFrameX/blob/master/source/CapFrameX.Statistics.NetStandard/FrametimeStatisticProvider.cs), accessed `2026-12-29`). Always report **both** raw and outlier-filtered results if filtering is used.

---

### 3.3 Core Metrics & Exact Formulas

#### Facts (Verified Against PresentMon & CapFrameX Source Code)

Let `F = [f_1, f_2, ..., f_n]` be the captured sequence of frametimes in milliseconds (`ms`), where `T = sum(F)` is total run duration in `ms`.

| Metric | Exact Formula / Definition | Source & Caveats |
| :--- | :--- | :--- |
| **Average FPS** | `n × 1000 / sum(F)` = `1000 / mean(F)` *(harmonic mean of instantaneous FPS values)* | [CapFrameX Metrics Explanation](https://www.capframex.com/blog/post/Explanation%20of%20different%20performance%20metrics), accessed `2026-12-29`. **Never** take the arithmetic mean of `1000 / f_i` — that underweights stutters and inflates reported FPS. |
| **Frame Time Series** | Raw `MsBetweenDisplayChange` (presented spacing) & `MsBetweenPresents` (app submit spacing) | [PresentMon README](https://github.com/GameTechDev/PresentMon/blob/main/README-ConsoleApplication.md), accessed `2026-12-29`. Keep raw CSVs for plotting and FFT spike checks. |
| **P1 / P0.1 (Percentile)** | Convert each `f_i` to `fps_i = 1000 / f_i`, sort ascending, take the 1st / 0.1th **frame-count** percentile threshold | [CapFrameX Metrics Explanation](https://www.capframex.com/blog/post/Explanation%20of%20different%20performance%20metrics). Robust boundary metric; *not* an average of the worst frames. |
| **1% / 0.1% Low Average** *(Gamers Nexus style)* | `quantile = P_99(F)` (or `P_99.9(F)`); `avg_ms = mean({f in F : f >= quantile})`; report `1000 / avg_ms` | Verified directly in [FrametimeStatisticProvider.cs](https://github.com/CXWorld/CapFrameX/blob/master/source/CapFrameX.Statistics.NetStandard/FrametimeStatisticProvider.cs) (`GetPercentageHighAverageSequence`). Harshly penalizes severe outliers (one 500 ms shader hitch tanks 0.1% low). |
| **1% / 0.1% Low Integral** *(RTSS / time-based)* | Sort `F` descending; accumulate `f` until cumulative sum reaches `0.01 × T` (or `0.001 × T`); report `1000 / f_boundary` | Verified directly in [FrametimeStatisticProvider.cs](https://github.com/CXWorld/CapFrameX/blob/master/source/CapFrameX.Statistics.NetStandard/FrametimeStatisticProvider.cs) (`GetPercentageHighIntegralSequence`). Answers: *"For 99% (or 99.9%) of total **time**, FPS was ≥ X."* |
| **Stutter Count / Time %** *(adaptive)* | Flag frame `i` if `f_i > k × movingAvg(F)[i]` (CapFrameX default `k = 2.5`; window `round(sqrt(mean(F)) × 10)`) | Verified in [FrametimeStatisticProvider.cs](https://github.com/CXWorld/CapFrameX/blob/master/source/CapFrameX.Statistics.NetStandard/FrametimeStatisticProvider.cs); [CapFrameX v1.6.8 release](https://www.capframex.com/news/detail/New%20version%201.6.8), accessed `2026-12-29`. Also report fixed thresholds for absolute perceptibility: `>16.67 ms` (<60 FPS), `>33.3 ms` (<30 FPS), `>50 ms` (major hitch). |
| **CPU Busy / GPU Busy** | `MsCPUBusy` (CPU time spent preparing frame before present); `MsGPUBusy` (time ≥1 GPU engine actively executed app work for that frame) | [PresentMon README](https://github.com/GameTechDev/PresentMon/blob/main/README-ConsoleApplication.md). If `MsGPUBusy ≈ FrameTime` → **GPU-bound**. If `MsGPUBusy ≪ FrameTime` → **CPU/engine/sync-bound**. |
| **Power & Efficiency (W, FPS/W)** | Average power `P_avg = ΔE / Δt` (Watts); `FPS/W = AvgFPS / P_avg` | Specify *scope* explicitly: **hardware inline PMD** vs. **chip-level telemetry** (NVML / RAPL / `amdgpu hwmon`). |

- **Power measurement accuracy limits (Facts):**
  - Inline hardware analyzers like **Powenetics** (Cybenetics) sample voltage and current on PCIe/EPS/12VHPWR rails at up to **1 kHz** and capture millisecond transient spikes missed by onboard software sensors ([Cybenetics Powenetics](https://www.cybenetics.com/index.php?option=powenetics), accessed `2026-12-29`).
  - Software counters on Linux expose cumulative microjoules via powercap/RAPL (`energy_uj`) and instantaneous microwatts on AMD GPUs via `amdgpu` `hwmon` (`power1_input`), whereas legacy CPU `amd_energy` faced side-channel permission restrictions ([Linux Kernel Docs — amdgpu thermal/power](https://docs.kernel.org/gpu/amdgpu/thermal.html), accessed `2026-12-29`; [Linux Kernel Docs — amd_energy (v5.9)](https://www.kernel.org/doc/html/v5.9/hwmon/amd_energy.html), accessed `2026-12-29`). Software telemetry is suitable for **relative A/B deltas** but excludes PSU/VRM conversion losses and smooths sub-ms transients.

#### Opinions
- **Always label which 1%/0.1% low definition you used** (`P1`, `1% Low Avg`, or `1% Low Integral`). Comparing one tool's `P1` against another tool's `1% Low Average` produces misleading 5–30% discrepancies.
- For **0.1% low**, require long enough captures so the worst 0.1% contains **meaningful sample count** (e.g., ≥60 s at 60 FPS = 3,600 frames → only ~3–4 frames in the 0.1% tail; at 120 FPS = 7,200 frames → ~7 frames).

---

### 3.4 End-to-End Latency & Why Frame Generation Breaks Naive FPS Comparisons

#### Facts
- **Software latency telemetry (PresentMon):**
  - `MsClickToPhotonLatency`: earliest mouse click contributing to a frame → frame displayed ([PresentMon README](https://github.com/GameTechDev/PresentMon/blob/main/README-ConsoleApplication.md)).
  - `MsAllInputToPhotonLatency`: earliest keyboard or mouse interaction contributing to a frame → frame displayed ([PresentMon README](https://github.com/GameTechDev/PresentMon/blob/main/README-ConsoleApplication.md)).
  - Requires `--track_pc_latency` (when game emits PC Latency markers) or supported input tracking; does not measure physical display pixel-response time or external mouse debounce latency.
- **Hardware end-to-end latency (Reflex Analyzer / LDAT):**
  - **NVIDIA Reflex Analyzer** (integrated into supported G-SYNC displays) and standalone photodiode tools (**LDAT** / high-speed camera) measure true **click-to-photon** time including mouse hardware, PC pipeline, and monitor scan-out/pixel transition ([NVIDIA — Reflex Latency Analyzer Guide](https://www.nvidia.com/en-us/geforce/news/reflex-latency-analyzer-360hz-g-sync-monitors/), accessed `2026-12-29`).
- **Frame Generation (DLSS FG / MFG, FSR FG, XeSS FG) breaks naive FPS comparisons:**
  - Interpolated frame generation requires pairs of rendered frames (holding the earlier frame while generating intermediate frames via motion vectors/optical flow). Generated frames contain **no new CPU simulation or user input** ([Blur Busters — Frame Generation Essentials](https://blurbusters.com/frame-generation-essentials-interpolation-extrapolation-and-reprojection/), accessed `2026-12-29`).
  - Therefore, **Displayed FPS ≠ Rendered (Base) FPS**. Doubling or quadrupling displayed FPS via interpolation **never** delivers the input latency of native rendering at that same FPS — latency remains anchored to (or slightly above) the base rendered framerate unless offset by queue-reduction tech like NVIDIA Reflex ([Gamers Nexus — Fake Frames Tested / DLSS 4 MFG](https://gamersnexus.net/gpus/fake-frames-tested-dlss-40-mfg-4x-nvidias-misleading-review-guide), accessed `2026-12-29`).
  - PresentMon tracks this explicitly via `--track_frame_type` and the `FrameType` column (*"Whether the frame was rendered by the application or generated by a driver/SDK"*) ([PresentMon README](https://github.com/GameTechDev/PresentMon/blob/main/README-ConsoleApplication.md)).

#### Opinions
- **Mandatory GPB reporting rule for Frame Generation:** Never merge generated frames and native rendered frames into a single "FPS" chart. Always report three separate numbers side-by-side:
  1. **Base / Rendered FPS** (application frames only, excludes generated/repeated frames)
  2. **Displayed FPS** (effective visual smoothness on screen)
  3. **End-to-End Input Latency (ms)** (explicitly noting whether measurement is software PCL/PresentMon or hardware photodiode/Reflex Analyzer)
- If GPB recommends enabling Frame Generation as a "boost", label it clearly as **Motion Smoothing (Trade-off: +latency, +VRAM, potential artifacts)** — never as a raw performance speedup.

---

### 3.5 Confounding Traps Checklist

| Trap | Failure Mode | Mitigation |
| :--- | :--- | :--- |
| **GPU Boost / CPU Turbo clock drift** | Cold Run 1 boosts higher than thermally soaked Run 3+ | Run thermal warm-up pass until clocks/temps stabilize; log core/mem clocks per run; interleave A/B |
| **Dynamic Resolution Scaling (DRS)** | A faster or hitch-free run renders at *higher* internal pixels than a stuttering run, hiding true FPS delta | Explicitly disable DRS/VRS; verify identical render resolution |
| **Shader / PSO cache asymmetry** | Run 1 compiles shaders (heavy stutter); Run 2 reads from cache (smooth) — falsely credits GPB if GPB is Run 2 | Pre-compile & discard Run 1; confirm zero new shader stalls before logging A/B |
| **Windows background updates / Defender / indexing** | Spontaneous CPU/disk spikes mid-run tank 1%/0.1% lows | Check Event Viewer / CPU activity before runs; disable scheduled tasks/sync during test window |
| **Laptop AC vs. battery / thermal modes** | Battery mode caps TGP/TDP and alters fan/boost curves; hybrid dGPU toggles between sleep/active | Test plugged in at steady battery level, identical OEM mode; document AC vs. battery separately |
| **Overlay / telemetry self-interference** | Polling power rails or rendering HUD introduces stutter attributed to the game or GPB | Capture baseline & GPB runs headlessly; measure overlay overhead in an isolated step |
| **Frame caps & V-Sync / VRR ceiling** | Capping at monitor Hz clips GPB gains to 0 FPS (hiding GPU headroom gain) | Uncap for throughput tests; *or* measure `MsGPUBusy` / power draw / latency when testing capped scenarios |

---

### 3.6 Statistical Significance & Noise Floor

#### Facts
- Major hardware testing outlets (Gamers Nexus, Hardware Unboxed) typically observe **±1–2% run-to-run variance** on average FPS in controlled tests and treat deltas smaller than ~2% as **within margin of error / functional tie**. Low metrics (1% and 0.1% lows) carry noticeably higher variance than average FPS.
- For small sample sizes (`N = 3–5` runs per condition), standard parametric assumptions are fragile; Welch's two-sample `t`-test or paired differences across interleaved `(A_i, B_i)` pairs can quantify uncertainty, but the **minimum detectable effect (MDE)** scales inversely with `√N`.
- Using a quick two-sided paired calculation (`df = N - 1`, `α = 0.05`, assuming run-to-run SD `σ_d` of paired % differences):
  - At `N = 3`, `t_{crit} = 4.303` → if `σ_d = 1.5%`, half-width of the 95% CI is `4.303 × 1.5% / √3 = ±3.7%` (a +3% gain is **not** distinguishable from noise!).
  - At `N = 5`, `t_{crit} = 2.776` → if `σ_d = 1.5%`, 95% CI half-width drops to `2.776 × 1.5% / √5 = ±1.9%`.
  - *(Arithmetic check verified from standard Student-t critical values; **Estimate** of `σ_d = 1.5%` is representative of clean avg-FPS runs, while 1%/0.1% lows often exhibit `σ_d = 3–10%`.)*

#### Opinions (Decision Thresholds for GPB Claims)

| Measured Delta (Average FPS or `MsGPUBusy`) | Interpretation | Allowed Claim |
| :--- | :--- | :--- |
| `< ±2%` (or 95% CI crosses 0) | Within noise floor | **No measurable difference (Tie)** |
| `+2% to +5%` (consistent across `N ≥ 5`, CI > 0) | Small, real improvement | **Minor gain** (publish exact CI, N, and hardware) |
| `≥ +5%` (consistent across `N ≥ 5`, CI > 0, no 1% low regression) | Meaningful, user-perceptible gain | **Verified improvement** |
| Any gain in Avg FPS paired with `>5%` regression in `1% low` or `>2 ms` added latency | Trade-off, not pure win | **Mixed / Trade-off** (disclose prominently) |

---

## 4. Recommended GPB Benchmarking Protocol (Summary SOP)

1. **Overhead Gate (run per GPB release):**
   - Measure GPB standalone (idle + active game) on Windows (`Private Bytes`, `Working Set - Private`, `% Processor Time`, optional WPR 30 s sample), Linux/SteamOS (systemd cgroup v2 `cpu.stat`, `memory.current`, `smaps_rollup` `Pss`, `bpftool prog show` if eBPF enabled), and macOS (`phys_footprint`, `Time Profiler`, `powermetrics`).
   - Verify no GPU wakeup loop (`D3cold ↔ D0`) and no periodic frametime spike tied to GPB's tick rate.
2. **A/B Game Test (run per optimization feature):**
   - Pin OS, driver, game version, settings (DRS/V-Sync off), AC power, ambient temp.
   - Run **1 warm-up pass (discarded)** for shader cache & thermal steady state.
   - Run **`N = 5` interleaved pairs** (`A1, B1, A2, B2, ...`) using headless capture (PresentMon CSV on Windows; MangoHud CSV log with overlay hidden on Linux).
   - Compute harmonic Average FPS, `P1`, `1% Low Avg`, `1% Low Integral`, `0.1% Low Avg`, adaptive stutter % (`2.5× moving avg`), fixed stutter counts (`>16.67 / >33.3 / >50 ms`), `MsCPUBusy`, `MsGPUBusy`, and power (`W`, `FPS/W`).
   - Separate **Rendered FPS**, **Displayed FPS**, and **Input Latency (ms)** whenever Frame Generation is involved.
   - Accept claims only when 95% paired CI excludes zero and practical gain exceeds noise floor (`≥2%` minor, `≥5%` meaningful).

---

## 5. Gaps & Unverified Areas

- **Could not find verified source** for controlled, reproducible vendor-level benchmarks isolating exact frame-time overhead (ms) of:
  - MangoHud across multiple GPUs/APUs with overlay visible vs. CSV-only vs. off.
  - `gamescope` nested compositor vs. native Wayland/X11 across Mesa and NVIDIA drivers.
  - Apple `powermetrics` CPU/power distortion as a function of sampling interval (`-i`).
  - Specific SMBus/NVML/HWiNFO polling spike magnitudes in milliseconds across motherboard/GPU vendors.
- Exact default non-paged ETW buffer count inside **PresentMon `v2.6.1`** was not directly read from its C++ source in this pass; verify in `PresentMonService` / `PresentData` before hard-coding assumptions.
- All GPB-specific budgets in §1 are **Estimates** pending an actual GPB prototype measurement on target hardware.

---

## 6. Verified Sources

All 33 URLs were resolved from search results on `2026-12-29`. On direct HTTP HEAD/GET check, 31 returned `200 OK` and 2 (`#14` Red Hat Developer, `#33` Blur Busters) returned `403` to automated HEAD requests (valid canonical URLs indexed by search). Zero `404`s.

1. Microsoft Learn — *Working Set* — https://learn.microsoft.com/en-us/windows/win32/memory/working-set
2. Microsoft Learn — *Process Working Set* — https://learn.microsoft.com/en-us/windows/win32/procthread/process-working-set
3. Microsoft Learn — *About Event Tracing* — https://learn.microsoft.com/en-us/windows/win32/etw/about-event-tracing
4. Microsoft Learn — *Introduction to WPR* — https://learn.microsoft.com/en-us/windows-hardware/test/wpt/introduction-to-wpr
5. Microsoft Learn — *Buffers (WPR)* — https://learn.microsoft.com/en-us/windows-hardware/test/wpt/buffers
6. Intel PresentMon — *Releases (`v2.6.1`, published `2026-12-04`)* — https://github.com/GameTechDev/PresentMon/releases/tag/v2.6.1
7. Intel PresentMon — *README-ConsoleApplication.md* — https://github.com/GameTechDev/PresentMon/blob/main/README-ConsoleApplication.md
8. Linux Kernel Docs — *The `/proc` Filesystem (`VmRSS`, `smaps_rollup`, `PSS`)* — https://docs.kernel.org/filesystems/proc.html
9. Linux Kernel Docs — *Control Group v2 (`memory.current`, `cpu.stat`)* — https://docs.kernel.org/admin-guide/cgroup-v2.html
10. systemd — *`systemd.resource-control(5)`* — https://www.freedesktop.org/software/systemd/man/systemd.resource-control.html
11. Linux Kernel Docs — *`amdgpu` thermal & power (`hwmon`)* — https://docs.kernel.org/gpu/amdgpu/thermal.html
12. Linux Kernel Docs — *`amd_energy` (v5.9 historical reference)* — https://www.kernel.org/doc/html/v5.9/hwmon/amd_energy.html
13. eBPF Docs — *`BPF_ENABLE_STATS`* — https://docs.ebpf.io/linux/syscall/BPF_ENABLE_STATS/
14. Red Hat Developer — *Measuring BPF performance: tips, tricks, and best practices* (`2022-06-22`) — https://developers.redhat.com/articles/2022/06/22/measuring-bpf-performance-tips-tricks-and-best-practices
15. Brendan Gregg — *Linux eBPF* — https://www.brendangregg.com/ebpf.html
16. Brendan Gregg — *BPF Performance Tools* — https://www.brendangregg.com/bpf-performance-tools-book.html
17. MangoHud — *Repository* — https://github.com/flightlessmango/MangoHud
18. MangoHud — *`MangoHud.conf` reference* — https://github.com/flightlessmango/MangoHud/blob/master/data/MangoHud.conf
19. ValveSoftware/gamescope — *Issue #464 (compositor overhead discussion)* — https://github.com/ValveSoftware/gamescope/issues/464
20. ValveSoftware/gamescope — *Issue #1672 (frame limiter latency discussion)* — https://github.com/ValveSoftware/gamescope/issues/1672
21. Apple Developer — *Monitoring your Metal app's graphics performance* — https://developer.apple.com/documentation/xcode/monitoring-your-metal-apps-graphics-performance
22. Apple Developer — *Analyzing CPU usage with Processor Trace* — https://developer.apple.com/documentation/xcode/analyzing-cpu-usage-with-processor-trace
23. Apple Developer — *Gaining performance insights with Metal Performance HUD* — https://developer.apple.com/documentation/xcode/gaining-performance-insights-with-metal-performance-hud
24. NVIDIA — *Dynamic Power Management (Driver 570.133.07 Linux README)* — https://download.nvidia.com/XFree86/Linux-x86_64/570.133.07/README/dynamicpowermanagement.html
25. NVIDIA — *How to use the NVIDIA Reflex Latency Analyzer* — https://www.nvidia.com/en-us/geforce/news/reflex-latency-analyzer-360hz-g-sync-monitors/
26. Cybenetics — *Powenetics* — https://www.cybenetics.com/index.php?option=powenetics
27. CapFrameX — *Explanation of different performance metrics* — https://www.capframex.com/blog/post/Explanation%20of%20different%20performance%20metrics
28. CapFrameX — *`FrametimeStatisticProvider.cs`* — https://github.com/CXWorld/CapFrameX/blob/master/source/CapFrameX.Statistics.NetStandard/FrametimeStatisticProvider.cs
29. CapFrameX — *Release 1.6.8 news* — https://www.capframex.com/news/detail/New%20version%201.6.8
30. Gamers Nexus — *Current Test Bench & Methodologies* — https://gamersnexus.net/features/living-doc-current-test-bench-hardware-list-methodologies
31. Gamers Nexus — *Fake Frames Tested: DLSS 4.0 MFG 4x & Review Guide* — https://gamersnexus.net/gpus/fake-frames-tested-dlss-40-mfg-4x-nvidias-misleading-review-guide
32. Digital Foundry — *Shader Compilation Stutter* — https://www.digitalfoundry.net/reviews/scskiller-the-beginning-of-the-end-for-shader-compilation-stutter
33. Blur Busters — *Frame Generation Essentials: Interpolation, Extrapolation, and Reprojection* — https://blurbusters.com/frame-generation-essentials-interpolation-extrapolation-and-reprojection/

---

## 2. Feasibility Report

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

---

## 3. Architecture & Design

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

---

## 4. Execution Plan

# Frameline — Phase D Execution Plan

- **Project:** Frameline *(formerly GPB — Cross-Platform Game Performance & Frame-Pacing Optimizer)*
- **Author:** `@plan-writer`
- **Document Date:** `2026-12-29`
- **Prerequisites:** [`feasibility.md`](feasibility.md) and [`design.md`](design.md) (cross-checked against `research/01-windows.md`–`09-measurement.md` and `study-notes/*.md`)
- **License Target:** `Apache-2.0` *(Opinion, grounded in `research/06-tools-licenses.md` §3; `MIT` viable second choice)*

> **Epistemic Standard:** Every claim, duration, threshold, and budget in this plan is explicitly tagged as **Fact** (verified from official docs, source code, CVEs, or published measurements cited in `feasibility.md` / `design.md`), **Estimate** (engineering target, unmeasured budget, or indicative schedule), or **Opinion** (architectural or product judgment). Unmeasured values are labeled **Unmeasured**; zero numbers, benchmarks, or URLs are invented.

---

## 1. Execution Summary & Scope Posture

- **Opinion:** Build **Frameline** as a tiny, native Rust (`edition = "2024"`), non-invasive, fail-closed game performance orchestrator, bottleneck diagnostician, and WAL-backed reversible launcher — strictly refusing kernel drivers, DLL injection, RAM cleaners, silent background suites, and "free FPS" marketing claims.
- **Fact:** Operating systems cannot deliver "lossless upscaling + zero interpolation lag + zero GPU/VRAM cost" simultaneously (Nyquist-Shannon sampling, causal floor $\Delta L_{\text{wait}} \ge T_{\text{base}}$, finite compute/VRAM/PCIe budgets; [`feasibility.md`](feasibility.md) §3), nor can any third-party tool mathematically guarantee 0% anti-cheat ban risk across closed, evolving vendor heuristics (`research/07-safety-anticheat.md` §2–§3).
- **Fact:** Frameline's realistic high-value gains come from diagnosing pipeline limiters and fixing real misconfigurations (e.g., hybrid laptop iGPU misrouting ~9% avg / higher in esports per Jarrod's Tech `2021-09-05`, ReBAR off ~3% avg / >26% loss on Intel Arc, single-channel DDR5 −12% avg / −16% 1% lows, uncapped GPU saturation adding 10–30+ ms queue lag, NVIDIA App `11.0.0` Game Filters up to 15% hit), plus safe session-scoped Tier 1 tuning and honest upscaling/FG trade-off guidance.

---

## 2. Tech Stack & Rationale

| Layer | Choice | Rationale (**Fact** / **Opinion**) | Rejected Alternatives |
| :--- | :--- | :--- | :--- |
| **Language & Workspace** | **Rust** (`edition = "2024"`, 8 crates under `app/crates/frameline-*`, `Apache-2.0`) | **Opinion:** Memory safety, static dispatch, zero GC stalls, deterministic zero-allocation hot path, small native binaries with no external runtime. **Fact:** Matches `LACT` (`v0.9.0`, MIT) daemon ethos and cleanly separates `frameline-core` from OS/FFI crates. | C# / `.NET 11` (CapFrameX WPF/.NET ~150–300+ MB community Estimate, `requireAdministrator` monolith); Python/Node (runtime bloat & GC latency). |
| **Background Daemon** | **Event-driven `frameline-daemon`** (separate binary from UI) | **Fact:** Adopts `PresentMon v2.6.1` (`2026-12-04`) event-wait dormancy (`WaitForMultipleObjects` / `epoll` / `kqueue`, `SetWinEventHook(EVENT_SYSTEM_FOREGROUND)`, `pidfd`, `EVFILT_PROC`, `DISPATCH_SOURCE_TYPE_MEMORYPRESSURE`). Eliminates idle polling loops and `D3cold` wakeups. | Always-on polling loops (100–250 ms timers); monolithic elevated GUI + daemon process. |
| **Local IPC** | **Authenticated OS-native sockets/pipes** (`[u32_le len][UTF-8 JSON]`, `"v": 1`, `MAX_FRAME_BYTES = 1 MiB`) | **Fact/Opinion:** Windows Named Pipe `\\.\pipe\frameline-v1-<user-sid>` (owner DACL, `PIPE_REJECT_REMOTE_CLIENTS`); Linux `$XDG_RUNTIME_DIR/frameline/v1.sock` (`0600`, `SO_PEERCRED`); macOS `~/Library/Application Support/Frameline/v1.sock` (`0600`, `LOCAL_PEERCRED`). Eliminates `gamescope` SysV `ftok` splits and MangoHud IPC fragmentation. | HTTP/REST localhost servers (`EmbedIO`/MCP server attack surface); SysV IPC; unauthenticated sockets. |
| **Per-Game Profiles** | **TOML v1** (`schema_version = 1`) via `toml_edit` + temp/fsync/rename | **Fact/Opinion:** Human-readable, diffable, comment- and unknown-field-preserving edits (`Steamtimizer` lesson), atomic writes preventing power-loss corruption. Machine-local storage (`%LOCALAPPDATA%\Frameline\profiles\`, `$XDG_CONFIG_HOME/frameline/profiles/`, `~/Library/Application Support/Frameline/profiles/`). | Opaque binary blobs; non-atomic in-place writes; blind `localconfig.vdf` edits while Steam runs. |
| **Revert Journal** | **SQLite in WAL mode** (`PRAGMA journal_mode = WAL; PRAGMA synchronous = FULL;`) + SHA-256 file backups | **Fact:** Fixes `Feral GameMode` (`a74b8106`) RAM-only journal loss on `SIGKILL` and `Steamtimizer` (`81a79ef9`) partial `conf.toml`-only undo. Single `tx_journal` table with typed `SettingTarget` enums guarantees write-ahead `PENDING` commit *before* mutation. | In-memory-only rollback maps; ad-hoc JSON logs without fsync/atomic transitions; unverified overwrites. |
| **On-Demand UI** | **Native Rust GUI (`frameline-ui`)** — `iced`/`wgpu` *or* `egui` *(spike finalized at M0)* | **Opinion:** Launched only when configuring; closing releases 100% of GUI + GPU memory (**0 B idle**). Avoids `NVIDIA App` (~300–800 MB) and `Adrenalin` (~500–900 MB) CEF/container community-estimated footprints. Depends **only** on `frameline-core` (IPC client). | Electron, Tauri/WebView2/WKWebView, CEF, WPF, Qt container daemons, hidden tray WebViews. |
| **CLI** | **`clap`-based `frameline-cli`** | **Opinion:** First-class control plane for scripts, headless ChimeraOS, SteamOS Gaming Mode, `healthcheck`, and automated CI self-tests. Depends **only** on `frameline-core`. | GUI-only configuration. |
| **Telemetry & Metrics** | **Fixed-capacity ring buffers** + `MetricsBackend` trait (`PresentMonEtw`, `LinuxProcSysfs`, `MacosReadOnly`, `ReplayFixture`) | **Fact:** PresentMon `v2.6.1` (MIT) uses ETW without injection (`CX-PresentMon-2.6.1` held `7.7–7.9 MB RAM` & `0.1% CPU` in an 86-min live session; `study-notes/capframex.md` §6). Ring buffers fix MangoHud's `std::vector::erase(begin())` `O(n)` shifting. | Custom kernel drivers (`RTCore64.sys` CVEs), `LD_PRELOAD` 40 Hz polling threads, unbounded Vecs. |
| **Anti-Cheat DB & Hygiene** | **Static bundled MIT `AreWeAntiCheatYet` `games.json`** + `cargo-deny` + `cargo-about` | **Fact:** Passive static lookup (manual opt-in HTTPS refresh only, SHA-256 verified) avoids active handle/driver probing. `cargo-deny` + `cargo-about` enforce `Apache-2.0` license compliance automatically (fixing `CapFrameX`'s stale `WinRing0` `LICENSE` text). | Active process-handle probing, kernel driver enumeration, manual THIRD_PARTY maintenance. |
| **Privilege Model** | **Unprivileged daemon + single minimal typed elevated broker** | **Opinion:** On-demand UAC (Windows) / single Polkit action (Linux) executing an allowlisted typed batch atomically — replacing `GameMode`'s 6 sequential `pkexec` forks and `CapFrameX`'s always-elevated GUI. | Always-elevated GUI/daemon (`requireAdministrator`), shell/`PATH` `execvp` wrappers. |

---

## 3. Phased Timeline & Milestones (M0–M7)

> **Estimate Notice:** Week durations below are **indicative engineering Estimates** assuming a focused 1–2 developer cadence (or parallel AI-assisted crate execution); actual calendar time depends on hardware lab access, vendor SDK EULA review, and Apple/Microsoft signing lead times. No milestone closes until its **Exit Gate** passes.

```mermaid
flowchart LR
    M0["M0: Scaffold & CI (Wk 1)"] --> M1["M1: Core, Profiles, WAL (Wk 2-3)"]
    M1 --> M2["M2: Platform Backends (Wk 4-6)"]
    M1 --> M3["M3: Metrics & Bench (Wk 5-7)"]
    M2 --> M4["M4: Daemon, IPC & CLI (Wk 8-9)"]
    M3 --> M4
    M4 --> M5["M5: UI, Power Button & Overlay (Wk 10-12)"]
    M4 --> M6["M6: Upscaling, FG & Dual-GPU (Wk 12-13)"]
    M5 --> M7["M7: Real-Game QA, Sign & Ship (Wk 14-16)"]
    M6 --> M7
```

| Milestone | Indicative Window *(Estimate)* | Crates / Deliverables | Concrete Exit Gate (Pass/Fail) |
| :--- | :---: | :--- | :--- |
| **M0 — Workspace Scaffolding, License & CI Gates** | Week 1 | `app/Cargo.toml` (`edition = "2024"`, `Apache-2.0`), `deny.toml`, `third-party-notices.hbs`, empty crate skeletons for all 8 `app/crates/frameline-*` crates, SPDX headers, GUI toolkit spike (`iced`/`wgpu` vs `egui` idle/close VRAM check), GitHub Actions/CI matrix (Windows, Linux, macOS). | `cargo check --workspace` passes on Win/Linux/macOS; `cargo deny check licenses advisories bans sources` passes; `cargo-about` generates clean notices; DAG enforces `cli`/`ui` depend **only** on `frameline-core`; zero `GPL`/`AGPL`/`CC BY-NC-ND` crates in lockfile. |
| **M1 — Core Domain, TOML Profiles & WAL Revert** | Weeks 2–3 | `frameline-core` (all domain types, `PlatformAdapter` & `ProcessExitWaiter` traits, 4-tier fail-closed gate, `plan_session`, `classify_bottleneck`, `audit_conflicts`, `evaluate_dual_gpu_link`, R-8 stats & outlier filters, IPC v1 structs), `frameline-profiles` (TOML v1 parser/validator, `toml_edit` atomic writes, Steam VDF/ACF reader + Proton compatdata scoping), `frameline-revert` (SQLite-WAL `tx_journal`, SHA-256 backups, drift check, crash replay), plus `FakePlatformAdapter`. | Deterministic unit + property tests pass on all OSes without elevation: fail-closed anti-cheat matrix (`Unknown` & known AC hard-block Tier 3), `GameMode` bug regressions (`LinuxSplitLockMitigate(true)` → `"0"`, `LinuxIoPriority(None)` untouched, exact baseline restore, `(pid, start_time_ns)` mismatch skip, `DRIFT_SKIPPED`), simulated `SIGKILL` crash-recovery replay restores 100% of `PENDING`/`APPLIED` rows, `localconfig.vdf` edit refused when Steam mock-running, PCIe `19.15 ms` @ 4K FP16 HDR PCIe 3.0 x4 verified. |
| **M2 — Platform Backends & Single Elevated Broker** | Weeks 4–6 | `frameline-platform`: `WindowsAdapter` (Win10/11 + handhelds, power scheme, EcoQoS on allowlisted apps, minimum-mask `PROCESS_SET_INFORMATION` / CPU Sets, `UserGpuPreferences`, `D3DKMTGetMultiPlaneOverlayCaps`, Xbox FSE detection, optional NVML/ADLX v2.0/IGCL dynamic load after verifying verbatim `LICENSE`/EULA), `LinuxAdapter` (mutable distros + SteamOS/Bazzite/ChimeraOS 4-axis fingerprint, `/sys` `platform_profile`/cpufreq/DRM `fdinfo`, `amdgpu` `power1_cap` hang guard, `xe`/`i915`, `D3cold` `runtime_status` check, `sched_ext`/`scx_loader` & `gamemoded`/`hhd`/QAM coexistence, `gamescope` preflight), `MacosAdapter` (honest read-only + `CGDisplaySetDisplayMode` + `thermalState` + `memorystatus_vm_pressure_level` + `recommendedMaxWorkingSetSize` + CrossOver/DXMT/D3DMetal env check), passive static anti-cheat detector (`AreWeAntiCheatYet` MIT `games.json` + folder `stat()` + uninstall metadata), single minimal typed elevated broker. | Integration tests on real Win11, mutable Linux, immutable SteamOS/mocked read-only `/`, and Apple Silicon macOS pass: `ERROR_ACCESS_DENIED`/`EPERM` maps to `SkippedProtected` (zero retry loop); `D3cold` suspended dGPU skips NVML; zero writes to `/usr` on immutable OSes; zero handles opened to anti-cheat services; broker rejects unallowlisted actions & shell strings; `NVIDIA/nvapi` & `ADLX v2.0` tag/license check logged prior to optional FFI pin. |
| **M3 — Metrics, Bottleneck Finder & Benchmark Mode** | Weeks 5–7 | `frameline-metrics`: pre-allocated fixed ring buffers (zero hot-path allocations), `PresentMonEtw` (v2.6.1 MIT, event-driven dormancy, `--no_track_gpu` option, `FrameType` & `LayerIndex` & `MsGPUBusy`/`MsCPUBusy`/`MsPCLatency`, lost-event counter), `LinuxProcSysfs` (persistent `gpu_metrics` FD, `smaps_rollup` `PSS`, cgroup v2 `cpu.stat`/`memory.current`), `MacosReadOnly` (`TASK_VM_INFO` `phys_footprint`, `MTL_HUD_LOG_ENABLED=1` post-session parse), `ReplayFixture` (synthetic & real CSV replay), benchmark orchestrator (pre-flight gate, 1 warm-up, `N>=3/5` interleaved, Student-t 95% CI, FG 3-column split, FFT periodic-spike detector). | Zero allocations in `drain_batch` verified via counting allocator; fixture replay tests match exact reference math (`Harmonic Avg`, R-8 `P1`/`P0.1`, `1%/0.1% Low Avg`, `1%/0.1% Low Integral`, adaptive stutter % `k=2.5`, `DeciPercentile`/`IQR`/`ThreeSigma` raw+filtered); FPS-cap guard tested so capped game is classified `fps-capped` (never `cpu-bound`); Windows lost-event reporting works; Linux `D3cold` stays asleep during dormant capture. |
| **M4 — Tiny Daemon, Authenticated IPC & CLI** | Weeks 8–9 | `frameline-daemon` (event-driven idle loop, IPC v1 server w/ DACL / `0600` + peer-cred UID checks & `1 MiB` frame cap, active-session FSM, `ChildProcessJob`/`pidfd`/`EVFILT_PROC` tracking, bounded crash watchdog w/ async-signal-safe self-pipe wakeup, `subscribe_metrics` TTL/cancel, zero-write idle enforcement, **Apply & Exit** launcher mode blocking session-scoped Tier 1 mutations), `frameline-cli` (`status`, `start [--dry-run] [--apply-and-exit]`, `stop`, `revert --all`, `diff`, `profile`, `bench run|self-test`, `audit`, `dual-gpu`, `healthcheck`, `daemon`). | Automated tests prove: wrong-UID/remote IPC client rejected; >1 MiB frame rejected cleanly; zero disk writes over idle soak (`0 B/s`); `kill -9` daemon mid-session followed by `frameline status`/`start` triggers dirty-journal replay & full revert; `Apply & Exit` refuses Tier 1 OS power/governor/TDP changes and exits to `0 B` RAM on launch-env handoff; `SIGINT`/`SIGTERM` cleanly reverts without deadlocks; `healthcheck` reports stale installs, driver drift, `Performance Log Users`, `/dev/ntsync`, `gamescope`, `lsfg-vk` notice. |
| **M5 — On-Demand Native UI, Power Button & Overlay** | Weeks 10–12 | `frameline-ui` (big power button `Boost / Launch` ↔ `Stop / Revert`, effective-tier anti-cheat badge, persistent **`Revert All Changes`** button + diff drawer, honest trade-off chips, full TOML customization drawers, conflict auditor pane, benchmark results view w/ 3-column FG split, lazy LRU-capped Steam cover cache, optional native tray opt-in) + Tier 2 overlays (**default OFF**): Windows click-through BGRA8 DirectComposition (`WS_EX_TOPMOST \| WS_EX_LAYERED \| WS_EX_TRANSPARENT \| WS_EX_NOACTIVATE`, partial-repaint `Present1`, MPO empty-frame hide, **no** `WDA_EXCLUDEFROMCAPTURE`), Linux `gamescope --mangoapp` / Wayland `layer-shell`, macOS `MTL_HUD_ENABLED=1` toggle, SP-only opt-in explicit `VK_LOADER_LAYERS_ENABLE` MangoHud (`Hud::Output`). | Closing `frameline-ui` terminates the process (`0 B` idle RAM, `0 MiB` VRAM); no WebView/Chromium child processes spawned; UI never accesses OS/vendor APIs directly; opening/hiding Windows overlay in borderless MPO test avoids 1–2 s blackout and never sets `WDA_EXCLUDEFROMCAPTURE`; Tier 3 explicit MangoHud option is visually disabled & hard-blocked by daemon on anti-cheat/unknown titles; cover cache stays capped under LRU limit on 500-game fixture. |
| **M6 — Upscaling, Frame Gen & Dual-GPU Adapters** | Weeks 12–13 | Pure advisory + launch/env adapters (zero bundling): in-engine priority advisor (RTX 40/50 DLSS 4.5 FP8 vs RTX 20/30 Model K; RX 9000 FSR 4/4.1 vs older INT8/3.1; Intel XeSS XMX/DP4a + XeLL; Apple MetalFX + CrossOver 26/DXMT/D3DMetal env presets), read-only driver-FG detection (`Smooth Motion` / `AFMF 2.1`) labeling PresentMon FPS honestly as *"Base/Native Present FPS"*, `gamescope` spatial scaling wrapper (`FSR1`/`NIS`/`SGSR1`/`Integer`, mapping canonical `sharpness_pct 0..100` → `gamescope 20..0`), read-only detection/docs for user-owned Lossless Scaling (`App ID 993090`, v3.3.0 / LSFG 4) and user-installed `lsfg-vk` (`v2.1.0`, CC BY-NC-ND 4.0) / `OpenFG` (MIT) / `FrameFlux` (LGPL-2.1), UI/CLI **PCIe Dual-GPU Bandwidth Calculator** (`warn_ratio = 0.4` configurable Estimate). | Unit + integration tests confirm: zero proprietary DLLs or CC BY-NC-ND/GPL files bundled anywhere in build artifacts; RTX 20/30 triggers Model K warning; Reflex 2 + DLSS FG triggers incompatibility warning; Smooth Motion / AFMF 2.1 + native FG triggers double-FG conflict finding; `lsfg-vk` / `OpenFG` / `FrameFlux` never auto-downloaded or run on AC/unknown titles; `dual-gpu --gen 3 --width 4 --res 3840x2160 --bpp 8 --base-fps 60` reports `19.15 ms` overflow (`>16.67 ms`). |
| **M7 — Real-Game QA, Code Signing, Packaging & Docs** | Weeks 14–16 | Full §5 hardware test matrix (4 rig classes, `bench self-test` 30+30 min soak, `N=5` interleaved A/B runs), Authenticode + RFC 3161 signing (Azure Artifact Signing), macOS Developer ID + Hardened Runtime + Library Validation ON + `notarytool` + `stapler` (non-sandboxed), Linux/SteamOS `~/.local/` AppImage/static tarball + GPG/Sigstore + SHA-256 manifests, clean-uninstall auto-revert contract test, optional thin external Decky IPC plugin spec/doc (deferred or separate GPL-2.0-isolated repo), honest user docs & README trade-off matrix, legal EULA review checklist. | All §6 numeric overhead budgets met (or regressions documented & fixed); clean uninstall restores 100% of settings with zero orphaned services/layers/tasks/registry hooks; signed binaries pass `signtool verify` / `codesign --verify --deep --strict` + `spctl --assess` / GPG verify; zero unverified marketing claims in docs; reproducible build + SHA-256 manifest published. |

---

## 4. Per-Platform Backends (Honest Scoped Architecture)

No platform is skipped; each backend declares explicit `HostCapabilities` flags so `frameline-core::plan_session()` fails closed on unavailable levers ([`feasibility.md`](feasibility.md) §4.1, [`design.md`](design.md) §4).

| Platform Target | Backend Posture | Included Capabilities (**Fact**-grounded surfaces) | Hard Walls / Excluded Actions |
| :--- | :--- | :--- | :--- |
| **Windows 10 (v1809+/2004+) & Windows 11 (24H2/25H2/26H2)** + **Windows Handhelds** (ROG Ally / Ally X, Legion Go, Z1/Z2) | **Primary Full Backend** (Tier 0–2, opt-in Tier 3 SP) | PresentMon `v2.6.1` ETW telemetry (MIT), DXGI VRAM budget, Power Schemes (blocked on battery & dual-CCD X3D), EcoQoS / `BELOW_NORMAL` on user-allowlisted non-game apps, minimum-mask `PROCESS_SET_INFORMATION` / CPU Sets, `UserGpuPreferences`, `D3DKMTGetMultiPlaneOverlayCaps`, DirectComposition external overlay (MPO empty-frame hide), Xbox FSE coexistence, dynamic `NVML` / `ADLX v2.0` (MIT) / `IGCL` (post-EULA check), UMA pool warning (warn on ≥6–8 GB pinning on 16 GB handhelds), ASD awareness. | No custom kernel driver (`RTCore64.sys`/`WinRing0`/`PawnIO`); no HAGS auto-toggle (needs reboot); no `WDA_EXCLUDEFROMCAPTURE`; no BIOS UMA edits; no consumer NVAPI hidden OC/fan ordinals; no `GPU power %` NVAPI polling by default. |
| **Linux Mutable Desktops** (Arch/**CachyOS**, Fedora/**Nobara**, Ubuntu) | **Primary Linux Backend** (Tier 0–2, opt-in Tier 3 SP) | `/proc`, `/sys`, DRM `fdinfo`, persistent `amdgpu` `gpu_metrics` FD + `power1_cap` hang guard, `xe`/`i915` `hwmon`, NVML w/ `D3cold` `runtime_status` guard, `cpufreq`/`amd-pstate`, `platform_profile` (applied *before* governor), typed `split_lock_mitigate` & `Option<IoPrio>`, `/dev/ntsync` (6.14+) detection, `sched_ext`/`scx_loader` (6.12+) conflict detect / external opt-in, `gamescope` wrapper (kernel `>= 6.8` explicit sync, Intel `0x8086` `drm/xe/kernel#4452` quirk, Wayland tearing `1.30` / syncobj `1.34` / HDR `1.41`), `gamemoded` D-Bus / `power-profiles-daemon` / `tuned` coexistence, optional `lactd` IPC, single Polkit typed broker, Wayland `layer-shell` / `gamescope --mangoapp`. | No `LD_PRELOAD` defaults; no global implicit Vulkan layers; no automated GRUB / `amdgpu.ppfeaturemask` edits; no X11 HDR claims; warn when nested `gamescope` disables tearing/HDR/hw cursor; never copy GPL-3.0 (`CoreCtrl`, `Steamtimizer`, `GOverlay`) or GPL-2.0-only (`scx`) code into `Apache-2.0` crates. |
| **Immutable Linux / SteamOS** (**SteamOS 3.7/3.8**, **Bazzite**, **ChimeraOS**) | **Coexist / Advisory User-Space** (Tier 0–2 subset) | Installs strictly under `~/.local/` (AppImage / static tarball) surviving atomic A/B & `rpm-ostree` updates; 4-axis Linux fingerprint (`immutability`, `session`, `host_daemons`, `sandbox/kernel_caps`); read-only telemetry, conflict/profile advisory, launch-option generation, `frameline-cli` for headless ChimeraOS/Gaming Mode; yields TDP/clocks/`gamescope` to SteamOS QAM (tracks 4–15 W / 1600 MHz / 16 GB LPDDR5 Deck baseline & flags DPM `auto` drift) and `hhd` on non-Deck Bazzite. Optional separate thin **Decky Loader** IPC plugin (GPL-2.0 isolated from core). | Never runs `steamos-readonly disable`; never edits `/usr`, Polkit, or PAM (wiped on OS updates); never fights SteamOS QAM or `hhd` TDP locks. |
| **macOS 14–27 (Apple Silicon M1–M5)** | **Honest Launch Companion & Advisory** (Tier 0–2 subset) | Native Game Mode awareness (Sonoma 14+), Apple Games app / Game Overlay / Low Power Mode detection (macOS 26 Tahoe, Sep 2025), macOS 27 Golden Gate (`2026-09-14`, Apple Silicon only), `MTL_HUD_ENABLED=1` / `MTL_HUD_LOG_ENABLED=1` / `MTL_HUD_INSIGHTS_ENABLED=1` (revert to `0`), `NSProcessInfo.thermalState`, `kern.memorystatus_vm_pressure_level`, `recommendedMaxWorkingSetSize`, `TASK_VM_INFO` `phys_footprint`, `CGDisplaySetDisplayMode` (with WAL restore), `DISPATCH_SOURCE_TYPE_MEMORYPRESSURE`, MetalFX advisory & CrossOver 26 / DXMT / D3DMetal env-var presets (`D3DM_SUPPORT_DXR=0/1`, `ROSETTA_ADVERTISE_AVX=1`), Developer ID + notarized + stapled, **non-sandboxed** with Hardened Runtime + Library Validation ON. | **Zero fake boosters.** No `.dylib` injection (`SIP` / Hardened Runtime / Library Validation); zero P-core pinning (`THREAD_AFFINITY_POLICY` hint-only); zero clock/voltage/TDP controls (`pmgr` locked); no `iogpu.wired_limit_mb` edits; no `sudo` daemons; no `D3DMetal.framework` redistribution; no TCC screen-recording capture by default. **Intel Macs:** dropped in macOS 27 (`Out of Scope`, untested read-only on 14–26 if universal built). |

---

## 5. Real-Game Testing & Verification Plan

### 5.1 Hardware Test Bench Matrix (4 Required Target Classes)

| Bench # | Hardware Class | OS & Key Config | Frameline-Specific Scenarios Verified |
| :---: | :--- | :--- | :--- |
| **1** | **Desktop Windows 11** *(dGPU, ≥6C/12T; multi-vendor matrix as hardware available)* | Win 11 24H2/25H2/26H2, AC wall power, pinned driver hash | Full ETW/PresentMon `v2.6.1` capture, MPO empty-frame hide vs exclusive fullscreen, Tier 2 DirectComposition overhead, NVAPI/ADLX/IGCL bounded TDP clamp + revert, Reflex/Anti-Lag 2/XeLL cap & Reflex 2 + DLSS FG conflict check, dual-CCD X3D guard (if tested), NVIDIA `11.0.x` Game Filters / `UGCTracker.json` audit, optional dual-GPU PCIe calc test (if 2nd GPU available). |
| **2** | **Hybrid Laptop GPU** *(target class: **i5-12500H + RTX 3050 4 GB + Iris Xe**, AC + battery)* | Win 11 + optional dual-boot Linux | **iGPU misrouting detection & `UserGpuPreferences=2` (`discrete`)** *(Fact reference: Jarrod's Tech ~9% avg MUX benchmark)*; **`D3cold` RTD3 wakeup guard** (zero NVML wakeups when idle on Iris Xe); **4 GB VRAM overcommit/PCIe paging warning**; **RTX 30 non-FP8 DLSS 4.5 warning** (recommends Model K, avoiding ~12% non-FP8 cost measured on RTX 3090 Ti/2080 Ti); battery vs AC power-plan guardrail; hybrid thermal soak drift check. *(Exact FPS deltas on this specific laptop are **Unmeasured** until M7 runs.)* |
| **3** | **Steam Deck / SteamOS + Mutable Desktop Linux** | SteamOS 3.7/3.8 (Gaming Mode + Desktop) + CachyOS/Nobara (Wayland) | Immutable `~/.local/` install surviving simulated update check; SteamOS QAM & DPM `auto` drift coexistence; Deck 4–15 W TDP/UMA advisory; Desktop `gamescope --mangoapp`, Wayland tearing/HDR/`ntsync`/`scx_lavd` conflict detection, `amdgpu` `power1_cap` hang guard, `split_lock_mitigate` & `Option<IoPrio>` revert, `cgroup v2` + `smaps_rollup` `PSS` soak, single Polkit broker prompt. |
| **4** | **Apple Silicon macOS** (M1–M5) | macOS 14–27 (incl. Tahoe 26 / Golden Gate 27) | `MTL_HUD_ENABLED=1` toggle/revert to `0`, `MTL_HUD_LOG_ENABLED=1` post-session parse (HUD **OFF** during A/B), `phys_footprint` soak, `Low Power Mode` on AC warning, `thermalState` & VM pressure alerts, `CGDisplaySetDisplayMode` WAL restore, CrossOver 26 / DXMT / D3DMetal env-hint check, Gatekeeper / Hardened Runtime / Library Validation verification. |

### 5.2 Anti-Cheat Tier 0/1 Safety Checks (Every Release Candidate)
- **Passive Detection Verification:** Test static lookup against bundled `AreWeAntiCheatYet` `games.json` and fixture folders containing `EasyAntiCheat/`, `BattlEye/`, `PunkBuster/` markers plus read-only registry mocks for Vanguard / EA Javelin / Ricochet / ACE — confirm Tier 3 is **hard-blocked** even if user forces `offline_single_player`.
- **Zero-Probing Audit:** Run syscall/API trace (Win `Process Monitor`, Linux `strace`, macOS `dtruss`/Instruments) confirming **0** `OpenProcess`/`ptrace`/`task_for_pid` calls on anti-cheat services (`vgk.sys`, `vgc.exe`, `BEService`, `EasyAntiCheat*`, `EAAntiCheat*`), **0** `PROCESS_VM_READ`/`PROCESS_ALL_ACCESS` flags, **0** `WDA_EXCLUDEFROMCAPTURE` calls, **0** global implicit Vulkan layers installed.
- **Graceful `ERROR_ACCESS_DENIED`:** Confirm a protected title (and a synthetic DACL-locked test process) yields `ApplyOutcome::SkippedProtected` once, with zero retry loops and clean OS-only Tier 1 fallback.
- **CS2 Trusted Mode (VAC):** Verify zero DLL injection and normal Trusted Mode launch (no `-allow_third_party_software` required) with Frameline Tier 0/1/2 external overlay.

### 5.3 Controlled A/B Game Benchmark Protocol (`research/09-measurement.md` §3–§4)
1. **Controls:** Pin OS build, GPU driver hash, game patch, Frameline commit, AC power, ambient temp (±1–2 °C), closed background apps/updates, fixed res/preset/FOV, **DRS OFF**, V-Sync & caps OFF for throughput runs (or explicitly measure `MsGPUBusy` / latency / W when testing capped scenarios).
2. **Shader Warm-Up:** Run **1 discarded warm-up pass** (pre-compile PSOs + reach GPU/CPU thermal steady state) before recording Baseline or Frameline runs.
3. **Interleaved Runs:** Execute **`N ≥ 3` minimum / `N ≥ 5` recommended interleaved pairs** (`Warmup → A1 → B1 → A2 → B2 → A3 → B3 ...`) to cancel monotonic GPU Boost / turbo thermal drift. Capture **≥30–60 s** per run (≥3,600 frames @ 60 FPS for usable 0.1% tails).
4. **Headless Capture:** Overlay **OFF** during A/B runs (PresentMon CSV on Win; headless MangoHud CSV on Linux where supported; post-session `MTL_HUD_LOG_ENABLED=1` parse on macOS).
5. **Exact Reported Metrics (Always Labeled):** Harmonic Average FPS (`n * 1000 / sum(F)`), R-8 `P1`/`P0.1`, `1% / 0.1% Low Avg`, `1% / 0.1% Low Integral`, adaptive stutter % (`k = 2.5`, clamped MA sum), fixed counts (`>16.67 / >33.3 / >50 ms`), `MsCPUBusy`, `MsGPUBusy`, power (`W`, `FPS/W`, labeled chip-telemetry vs inline PMD), raw **plus** outlier-filtered stats (never silently dropping bad runs).
6. **FG-vs-Native Latency Separation (Mandatory):** Whenever DLSS FG/MFG, FSR FG, XeSS FG, Smooth Motion, AFMF 2.1, `MetalFX` FI, or LSFG is active, display **three separate columns side-by-side**:
   1. **Base / Rendered FPS** (application frames only)
   2. **Displayed FPS** (visual smoothness on screen)
   3. **End-to-End Input Latency (ms)** — explicitly labeled *software PCL/PresentMon* vs *hardware LDAT/Reflex Analyzer* (never merged into a single FPS chart).
7. **Statistical Claim Gating (paired two-sided 95% Student-t CI):**
   - `N = 3` ($t_{0.975,2} = 4.303$, illustrative $\sigma_d = 1.5\%$ Estimate) → half-width **`±3.7%`** *(cannot distinguish a +3% gain from noise)*.
   - `N = 5` ($t_{0.975,4} = 2.776$, illustrative $\sigma_d = 1.5\%$ Estimate) → half-width **`±1.9%`**.
   - Labels: `<±2%` or CI crosses 0 → **Tie**; `+2%..+5%` (CI > 0, `N ≥ 5`) → **Minor gain**; `≥+5%` (CI > 0, `N ≥ 5`, no >5% 1% low drop) → **Verified improvement**; avg up + `>5%` 1% low drop or `>2 ms` added latency → **Mixed / Trade-off**.

---

## 6. Numeric Success Metrics & Budgets

| Metric | Measurement Method | Target / Gate | Epistemic Status |
| :--- | :--- | :--- | :--- |
| **Daemon CPU (system-wide, ≥4C/8T)** | Win `% Processor Time` + 30–60 s WPR; Linux cgroup v2 `cpu.stat`; macOS Time Profiler | **`<0.5%` avg, `<1.0%` peak** | **Estimate** (design target — **Unmeasured** until M4/M7) |
| **Daemon Fixed Private RAM** | Win `Private Bytes` + `Working Set - Private`; Linux `smaps_rollup` `PSS` + `memory.current`; macOS `TASK_VM_INFO` `phys_footprint` | **`<30 MiB` target, `<50 MiB` hard cap**; leak slope `≈ 0 B/min` over 30 min idle + 30 min active soak | **Estimate** (design target; cf. **Fact** `CX-PresentMon-2.6.1` 86-min `7.7–7.9 MB`, `0.1%` CPU) |
| **UI Idle RAM (closed)** | Process list / cgroup verification | **`0 B`** (process exited) | **Fact by design** (enforced architecturally; verified in M5/M7) |
| **Idle Disk I/O** | Win `IO Data Bytes/sec`; Linux `io.stat`/`strace`; macOS `fs_usage` | **`0 B/s` steady-state** (no active mutation/bench log) | **Estimate / CI Hard Gate** (prevents `UGCTracker.json` / AMD `26.11.1` / `log_interval=0` bugs) |
| **GPU / VRAM (overlay OFF)** | DXGI / NVML / `drm` / Metal before-vs-after + Linux `runtime_status` | **`0 MiB` VRAM, `0%` GPU**, **0** `D3cold → D0` wakeups | **Estimate / Hard Gate** |
| **Frametime Delta (overhead)** | Headless A/B (stopped vs running), PresentMon/MangoHud CSV | **`<0.1 ms`** on avg & 1% low; **0** periodic FFT spikes aligned to tick cadence; **0** lost ETW events | **Estimate** (target — **Unmeasured** until M7) |
| **ETW Kernel Non-Paged Pool** | Windows Poolmon / WPR | Track & disclose (`PresentMon` `main` Dec 2026 #746: **2 MB initial → up to 64 MB** under load) | **Fact** (upstream reference) |
| **Revert Completeness** | Automated crash/kill/stop/uninstall suite + `tx_journal` audit | **`100%`** of Frameline-owned non-drifted rows restored to exact `original_json`; **`100%`** of externally changed rows flagged `DRIFT_SKIPPED` (never clobbered) | **CI Hard Gate** |
| **Benchmark MDE / Noise Floor** | Paired 95% Student-t CI across interleaved runs | Typical controlled variance **`±1–2%`** (**Fact**, GN/HUB); `±3.7%` @ `N=3` vs **`±1.9%` @ `N=5`** for illustrative `σ_d = 1.5%` | **Fact** (`±1–2%`, $t$-crit) + **Estimate** (`σ_d = 1.5%`; 1%/0.1% lows often `3–10%`) |
| **Clean Uninstall Residual** | Post-uninstall scan (services, drivers, tasks, registry, Vulkan implicit layers) | **`0`** orphaned artifacts; `frameline revert --all` executed prior to removal | **CI Hard Gate** |

*Community Comparison Reference (**Estimates**, unmeasured in standardized lab; `feasibility.md` §4.3):* NVIDIA App ~300–800 MB RAM, Adrenalin `RadeonSoftware.exe` ~500–900 MB RAM, CapFrameX WPF/.NET ~150–300+ MB RAM, RTSS ~20–40 MB RAM.

---

## 7. Risks & Mitigations Table

| # | Risk | Likelihood / Severity *(Estimate)* | Verified Root Context (**Fact**) | Concrete Mitigation |
| :-: | :--- | :---: | :--- | :--- |
| **1** | **Anti-cheat false-positive bans** | Low (w/ design) / **Catastrophic** | Oct 2023 AMD `23.10.1` Anti-Lag+ detoured *CS2* DLLs → VAC bans; closed allowlists for Vanguard/Ricochet/Javelin/ACE; zero-ban guarantee impossible (`research/07` §2–§3). | Pure user-mode, zero injection/detours/memory R/W/global implicit VK layers/`WDA_EXCLUDEFROMCAPTURE`, passive fail-closed Tier 0–2 defaults, hard-block Tier 3 on protected/unknown, honest UI disclaimer. |
| **2** | **`GameMode`-style revert bugs & lost state** | High if naive / **High** | `GameMode` `a74b8106`: RAM-only journal lost on `SIGKILL`, `split_lock` writes initial instead of `0`, `-2` clamped to `0`, hardcoded `0`/`4`, `auto_expire` loop. `Steamtimizer`: Undo only restores `conf.toml` (`study-notes/gamemode.md`, `steamtimizer.md`). | Persistent SQLite-WAL `tx_journal` (`PENDING` fsynced *before* mutate), typed `SettingTarget` enums, exact baseline capture, `(pid, start_time_ns)`/`pidfd`, drift-safe rollback, bounded self-pipe watchdog, next-launch replay, uninstall `revert --all`. |
| **3** | **Windows SmartScreen / signing friction** | High (initial launch) / **Medium** | Microsoft removed EV Code Signing OIDs in **Aug 2024** — EV certs **no longer** bypass SmartScreen reputation instantly (`research/07` §7.2). | Sign every binary/installer via Authenticode + RFC 3161 timestamping (Azure Artifact Signing); stay user-mode (no WHQL/EV kernel attestation); publish SHA-256 hashes + reproducible builds; build download reputation organically. |
| **4** | **SteamOS / immutable root updates wiping edits** | High if writing `/usr` / **Medium** | `steamos-readonly` / `rpm-ostree` atomic updates wipe `/usr`, Polkit, and PAM edits; SteamOS QAM owns TDP/clocks with known DPM `auto` drift (`feasibility.md` §4.1). | Install strictly under `~/.local/`; Coexist/Advisory mode in Gaming Mode; zero root edits; detect DPM `auto` drift cleanly; optional separate Decky IPC plugin outside core. |
| **5** | **macOS SIP, Hardened Runtime, notarization & `pmgr` lockouts** | High if ignored / **Medium** | SIP/Library Validation block `.dylib` injection; `pmgr` locks clocks/voltage/TDP; App Sandbox breaks launcher workflows; macOS 27 dropped Intel Macs (`research/03`). | Developer ID + Hardened Runtime + **Library Validation ON** + `notarytool` + `stapler`; non-sandboxed direct download/Homebrew Cask; honest advisory + `MTL_HUD_ENABLED=1` companion; declare Intel Macs unsupported in macOS 27+. |
| **6** | **License contamination (`lsfg-vk` / GPL / vendor SDK EULAs)** | Medium / **High (legal)** | `lsfg-vk` `v2.1.0` (`c75507c6`) is **CC BY-NC-ND 4.0** + proprietary `lsfg-vk.dll` (legacy `Lossless.dll`); `Apache-2.0` conflicts with `GPL-2.0-only` (`scx`, verify Decky) & `GPL-3.0` (`Steamtimizer`, `OptiScaler`, `Special K`, `CoreCtrl`); `NVIDIA/nvapi` & `IGCL` license flags need verbatim check (`feasibility.md` §5, `design.md` §13). | `cargo-deny` + `cargo-about` hard CI gates; external CLI/IPC only ("mere aggregation") for GPL/proprietary tools; **zero bundling** of `lsfg-vk`, `lsfg-vk.dll`, `D3DMetal.framework`, `nvngx_dlss.dll`, `RTSS`; verify verbatim `LICENSE`/EULA before vendoring `nvapi`/`ADLX`/`IGCL` headers; legal review prior to commercial release. |
| **7** | **GPU Boost / turbo thermal drift & noisy A/B claims** | High / **Medium** | `N=3` @ `σ_d=1.5%` yields `±3.7%` CI; cold Run 1 shader stutter & DRS mask deltas (`research/09` §3.5–§3.6). | Mandatory 1 discarded warm-up pass, `N≥5` recommended interleaved A/B pairs, DRS/V-Sync/cap pre-flight check, log clocks/temps, report raw + filtered stats & 95% paired CI, ban claiming `<±2%` as wins. |
| **8** | **Idle SSD writes, `D3cold` wakeups & SMBus stutter** | Medium / **Medium** | NVIDIA `11.0.9.603` `UGCTracker.json` CRC loop; AMD `26.11.1`/`26.12.1` idle SSD-write fixes; MangoHud `log_interval=0` sync `flush()`; NVML wakes `D3cold` dGPU; NVAPI `GPU power %` stutter (`feasibility.md` §4.3, `design.md` §5.1). | CI `0 B/s` idle write test; buffered async log flush only during opt-in bench; check `runtime_status != suspended` before NVML; disable `GPU power %` polling by default; Conflict Auditor warns on competing SMBus pollers. |
| **9** | **Driver update invalidating cached GPU/tuning profiles** | Medium / **Low–Medium** | `581.xx` / `26.12.x` / `32.0.101.9261` driver shifts alter Smooth Motion/AFMF/IGS behavior (`design.md` §8.2). | Store `(pci_bdf, device_id, subsystem_id, driver_hash)` in `tx_journal` & profile pin; prompt re-verification after driver version drift. |
| **10** | **Elevated broker privilege-escalation surface** | Low / **High** | Accepting raw shell commands/paths across IPC creates local privilege escalation risk. | Allowlist **only** typed `SettingTarget` enums inside broker, verify peer UID/SID, zero `sh -c` / `PATH` `execvp`, refuse unverified file paths, audit broker code separately in M2/M7. |
| **11** | **Unverified vendor telemetry gaps** | High / **Low–Medium** | Controlled OSLTT/LDAT latency & isolated VRAM tables for DLSS 4.5 6X MFG, FSR 4/4.1 ML FG, XeSS 3 MFG, AFMF 2.1, Smooth Motion, `lsfg-vk` v2.1.0, `MTLFXFrameInterpolator` remain unverified (`feasibility.md` §5). | Never hardcode unverified ms/MB figures in UI copy; show *"Measured on your rig"* or cite verified ranges only, labeling Estimates clearly. |

---

## 8. Summary Matrix: Facts vs. Estimates vs. Opinions

| Category | Claims in This Plan |
| :--- | :--- |
| **Facts** | `PresentMon v2.6.1` (`2026-12-04`, MIT) event-driven dormancy & `CX-PresentMon-2.6.1` 86-min `7.7–7.9 MB`/`0.1%` CPU & `main` #746 2→64 MB pool; `GameMode` `a74b8106`, `Steamtimizer` `81a79ef9`, `MangoHud` `bfb68085`, `gamescope` `7b1e43e0`, `CapFrameX` `46f76326`, `lsfg-vk` `c75507c6` (`v2.1.0`, CC BY-NC-ND 4.0, `lsfg-vk.dll`), `Lossless Scaling` App ID `993090` / LSFG 4 (`2026-12-18`), `OpenFG` (`MIT`, `2026-10-30`), `FrameFlux` (`LGPL-2.1`, `2026-09-06`), `LACT` `v0.9.0` (MIT), `AreWeAntiCheatYet` (MIT); Anti-Lag+ Oct 2023 CS2 VAC bans; `RTCore64.sys` CVEs (`CVE-2019-16098`, `CVE-2024-1443/1460/3745`); NVIDIA `UGCTracker.json` & Game Filters 15% hit & DLSS 4.5 ~12% non-FP8 RTX 20/30 tax & Smooth Motion `581.08`/`590.26` & Reflex 2 (`2026-12-10`); AMD `26.11.1`/`26.12.1` idle SSD-write fixes; Windows EV OID Aug 2024 removal & Azure Artifact Signing; WESP GA Nov 2026 (AV/EDR only); macOS 27 Golden Gate (`2026-09-14`, Apple Silicon only); `wayland-protocols` `1.30`/`1.34`/`1.41`, `sched_ext` `6.12+`, `ntsync` `6.14+`, `gamescope` kernel `>=6.8`, `drm/xe/kernel#4452`; Jarrod's Tech ~9% MUX, ReBAR ~3% / Arc >26%, TechSpot −12%/−16% single-channel DDR5; PCIe 3.0 x4 4K FP16 HDR `19.15 ms`; Student-t `4.303`/`2.776` & GN/HUB `±1–2%` noise floor; `Apache-2.0` vs `GPL-2.0-only`/`GPL-3.0`/`CC BY-NC-ND` compatibility. |
| **Estimates** | 16-week M0–M7 indicative timeline; Frameline daemon budgets (`<0.5%`/`<1.0%` CPU, `<30`/`<50 MiB` RAM, `0 B/s` idle disk, `0 MiB` VRAM, `<0.1 ms` delta); community RAM estimates (NVIDIA App ~300–800 MB, Adrenalin ~500–900 MB, CapFrameX ~150–300+ MB, RTSS ~20–40 MB); `σ_d = 1.5%` illustrative CI spread (`±3.7%` @ `N=3`, `±1.9%` @ `N=5`); configurable `warn_ratio = 0.4` dual-GPU PCIe threshold; risk likelihood/severity ratings. |
| **Opinions** | Rust 8-crate layout, `Apache-2.0` licensing, `iced`/`egui` native on-demand UI spike (no WebView/Electron), single typed elevated broker, SteamOS Coexist/Advisory posture, macOS non-sandboxed companion scope, default-OFF overlay, zero-LLM deterministic bottleneck finder, clean-room/external-only interop boundaries, and refusal of fake boosters / kernel drivers / DLL injection. |

---

## 9. Key Verified References (All Accessed `2026-12-29`)

- Internal docs: [`feasibility.md`](feasibility.md), [`design.md`](design.md), `research/01-windows.md`–`09-measurement.md`, `study-notes/*.md`.
- Intel PresentMon `v2.6.1`: https://github.com/GameTechDev/PresentMon/releases/tag/v2.6.1
- CapFrameX (`46f76326`): https://github.com/CXWorld/CapFrameX
- Feral GameMode (`a74b8106`): https://github.com/FeralInteractive/gamemode/commit/a74b8106a2236d1f2696aa44c93bc4c8ef13b42e
- Valve `gamescope` (`7b1e43e0`): https://github.com/ValveSoftware/gamescope/tree/7b1e43e0d713808195b561b1544a9c37ad6ad2a0
- MangoHud (`bfb68085`): https://github.com/flightlessmango/MangoHud
- `lsfg-vk` v2.1.0 (`CC BY-NC-ND 4.0`): https://lsfg-vk.dev/blog/important-changes-to-lsfg-vk/
- Lossless Scaling LSFG 4 (`App ID 993090`): https://store.steampowered.com/news/app/993090/view/364392227660628556
- `OpenFG` (MIT) / `FrameFlux` (LGPL-2.1): https://github.com/sky-is-green/openfg | https://github.com/Project-BIG-official/FrameFlux
- `LACT` (MIT) / `AreWeAntiCheatYet` (MIT): https://github.com/ilya-zlobintsev/LACT | https://github.com/AreWeAntiCheatYet/AreWeAntiCheatYet
- `ADLX v2.0` / `XeSS v3.0.2`: https://github.com/GPUOpen-LibrariesAndSDKs/ADLX | https://github.com/intel/xess/releases/tag/v3.0.2
- Microsoft Trusted Root Program & Azure Artifact Signing: https://learn.microsoft.com/en-us/security/trusted-root/program-requirements | https://learn.microsoft.com/en-us/azure/artifact-signing/
- Apple Notarization & Hardened Runtime: https://developer.apple.com/documentation/security/notarizing_macos_software_before_distribution | https://developer.apple.com/documentation/security/hardened_runtime
- FSF GPL FAQ & ASF GPL Compatibility: https://www.gnu.org/licenses/gpl-faq.html | https://www.apache.org/licenses/GPL-compatibility.html

---

## 5. Final Build Prompt, Negative Prompt & Swarm Split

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

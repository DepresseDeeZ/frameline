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

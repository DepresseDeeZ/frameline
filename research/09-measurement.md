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

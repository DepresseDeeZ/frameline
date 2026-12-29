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

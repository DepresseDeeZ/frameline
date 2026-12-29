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

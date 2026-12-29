# Frameline

> Cross-platform game performance & frame-pacing optimizer — research, tool studies, feasibility analysis, architecture, and implementation plan.

Frameline (formerly codenamed GPB) is designed around a tiny native Rust background daemon, an on-demand UI (zero idle WebView/Chromium overhead when closed), passive anti-cheat-safe telemetry, and a transactional revert journal. It targets **Windows**, **Linux & SteamOS** (plus Bazzite, ChimeraOS, CachyOS, Nobara), and **macOS** (with honest OS-boundary limits).

## Project Status

- **Phase A — Existing Tool Studies:** **Complete & Verified** (8/8 reports in [`study-notes/`](study-notes/))
- **Phase B — Platform & Domain Research:** **Complete & Verified** (9/9 reports in [`research/`](research/))
- **Phase C — Feasibility & Architecture Design:** **Complete & Verified** ([`feasibility.md`](feasibility.md), [`design.md`](design.md))
- **Phase D — Execution Plan & Build Prompt:** **Complete & Verified** ([`plan.md`](plan.md), [`build-prompt.md`](build-prompt.md))
- **Phase E — Build (Rust Workspace + Tests):** **Complete & Verified** (8-crate workspace in [`app/`](app/), `70/70` tests passing, `0` clippy warnings, 3 native Windows debug binaries compiled; release/Linux/macOS/hardware QA pending — see [`BUILD.md`](BUILD.md))
- **Phase F — Final Plan Bundle & Docs:** [`GPB-Full-Plan.md`](GPB-Full-Plan.md), [`BUILD.md`](BUILD.md), and [`USER_GUIDE.md`](USER_GUIDE.md) ready

## Phase A — Existing Tool Studies (`study-notes/`)

Open-source tools analyzed from cloned primary source code (excluded from git via `.gitignore`) and closed tools analyzed from official docs, developer posts, and measured benchmarks:

| File | Scope | License / Access |
| :--- | :--- | :--- |
| [`study-notes/lsfg-vk.md`](study-notes/lsfg-vk.md) | `lsfg-vk` v2.1.0 (`git.lsfg-vk.dev/lsfg-vk.git`) | CC BY-NC-ND 4.0 (`api.h` MIT exception) |
| [`study-notes/steamtimizer.md`](study-notes/steamtimizer.md) | `Steamtimizer` (`CyrixJD115/Steamtimizer`) | GPL-3.0-only |
| [`study-notes/gamescope.md`](study-notes/gamescope.md) | `ValveSoftware/gamescope` | BSD-2 / BSD-3 / MIT |
| [`study-notes/mangohud.md`](study-notes/mangohud.md) | `flightlessmango/MangoHud` v0.8.5-rc1 | MIT |
| [`study-notes/gamemode.md`](study-notes/gamemode.md) | `FeralInteractive/gamemode` v1.8.2 | BSD-3-Clause |
| [`study-notes/capframex.md`](study-notes/capframex.md) | `CXWorld/CapFrameX` v1.9.3.3 | MIT (note: `CapFrameX.OSD` private binaries) |
| [`study-notes/closed-gpu-suites.md`](study-notes/closed-gpu-suites.md) | NVIDIA App, AMD Adrenalin, Intel Arc Control / Graphics Software | Proprietary (outside study) |
| [`study-notes/closed-thirdparty.md`](study-notes/closed-thirdparty.md) | Lossless Scaling, RTSS, MSI Afterburner | Proprietary (outside study) |

## Phase B — Platform & Domain Research (`research/`)

| File | Topic |
| :--- | :--- |
| [`research/01-windows.md`](research/01-windows.md) | Windows scheduling, power plans, Game Mode, HAGS, DX11/12, Vulkan, NVAPI/ADLX/IGCL, handhelds |
| [`research/02-linux-steamos.md`](research/02-linux-steamos.md) | Proton/Wine, eSync/Fsync/NTSYNC, GameMode, gamescope, MangoHud, Wayland vs X11, SteamOS, distros |
| [`research/03-macos.md`](research/03-macos.md) | Metal / MetalFX, Apple Silicon UMA, Game Mode, SIP/Hardened Runtime/TCC limits, GPTK/CrossOver |
| [`research/04-frame-pacing.md`](research/04-frame-pacing.md) | Bottleneck detection, 1%/0.1% lows, shader stutter, caches, ReBAR/SAM, VRAM/RAM paging, FPS caps |
| [`research/05-upscaling-fg.md`](research/05-upscaling-fg.md) | DLSS, FSR, XeSS, MetalFX, spatial upscalers, LSFG/`lsfg-vk`, AFMF/Smooth Motion, dual-GPU FG |
| [`research/06-tools-licenses.md`](research/06-tools-licenses.md) | Ecosystem comparison table and license compatibility matrix |
| [`research/07-safety-anticheat.md`](research/07-safety-anticheat.md) | Anti-cheat interactions, 4-tier fail-closed architecture, revert journal, zero-telemetry & signing |
| [`research/08-rt-hardware.md`](research/08-rt-hardware.md) | Ray tracing external control boundaries, vendor hardware APIs, iGPUs/APUs, hybrid laptop GPUs |
| [`research/09-measurement.md`](research/09-measurement.md) | Measuring Frameline's own overhead & rigorous before/after benchmarking methodology |

## Quality & Safety Principles

- Every verified report separates **Facts**, **Estimates**, and **Opinions** and cites dated primary sources.
- No anti-cheat bypass, evasion, or hiding; no hidden daemons or default telemetry; no permanent OS changes without a visible one-click revert.
- No hype claims of simultaneous lossless quality, zero latency, zero extra RAM, and universal FPS gains.

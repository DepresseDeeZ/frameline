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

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

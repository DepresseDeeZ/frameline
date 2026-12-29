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

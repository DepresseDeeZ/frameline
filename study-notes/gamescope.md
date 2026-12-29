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

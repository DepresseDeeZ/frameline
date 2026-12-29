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

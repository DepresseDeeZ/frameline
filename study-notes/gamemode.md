# Feral GameMode — Primary-Source Code Study

- **Study date:** 2026-12-29
- **Upstream repository:** https://github.com/FeralInteractive/gamemode
- **Cloned commit (HEAD):** `a74b8106a2236d1f2696aa44c93bc4c8ef13b42e` (`2026-06-15T13:02:24+01:00`, `"Use apt rather than apt-get"`)
- **Declared version:** `1.8.2` (`meson.build:5`)
- **Local clone path:** `C:\Users\UMANG\.gemini\antigravity\scratch\gpb-plan\study\GameMode`

> **Evidence tags used throughout:**
> - **[FACT]** Directly verified in the cloned source tree at commit `a74b8106a2236d1f2696aa44c93bc4c8ef13b42e`, official repo metadata, or an identified secondary source.
> - **[ESTIMATE]** Engineering range or qualitative order-of-magnitude not directly benchmarked in this study.
> - **[OPINION]** Architectural judgment or design recommendation for GPB.

---

## 1. What It Does & Exact License

### Purpose [FACT]
Feral GameMode is a Linux user-space daemon and client-library pair that lets games (or launchers/supervisors) request temporary OS- and process-level tuning while a game runs (`README.md:2-16`). Optimizations implemented in this commit include:
- CPU scaling governor switching (plus Intel RAPL-based iGPU power-balance fallback)
- ACPI platform profile switching (`/sys/firmware/acpi/platform_profile`)
- Process nice/renice across all threads in `/proc/<pid>/task`
- I/O priority adjustment (`SYS_ioprio_set`, best-effort class `IOPRIO_CLASS_BE`)
- Soft real-time scheduler policy (`SCHED_ISO | SCHED_RESET_ON_FORK`, non-upstream kernels only)
- Screensaver inhibiting via `org.freedesktop.ScreenSaver.Inhibit`
- Split-lock mitigation toggle (`/proc/sys/kernel/split_lock_mitigate`, currently buggy — see §8)
- GPU performance mode (AMD `power_dpm_force_performance_level`, NVIDIA `GPUPowerMizerMode`) and NVIDIA core/memory clock offsets via `nvidia-settings`
- CPU core pinning (`sched_setaffinity`) or parking (`/sys/devices/system/cpu/cpuN/online`) with hybrid P/E-core and multi-CCD X3D L3-cache autodetection
- AMD dual-CCD 3D V-Cache mode switching (`amd_x3d_mode`: `frequency` / `cache`)
- Custom `start` / `end` shell scripts with timeout

### Exact License [FACT]
**BSD 3-Clause License (Revised)** (`README.md:169`; full text from `LICENSE.txt:1-26`):

> Copyright (c) 2017-2025, Feral Interactive and the GameMode contributors
> All rights reserved.
>
> Redistribution and use in source and binary forms, with or without
> modification, are permitted provided that the following conditions are met:
>
>  * Redistributions of source code must retain the above copyright notice,
>    this list of conditions and the following disclaimer.
>  * Redistributions in binary form must reproduce the above copyright
>    notice, this list of conditions and the following disclaimer in the
>    documentation and/or other materials provided with the distribution.
>  * Neither the name of Feral Interactive nor the names of its contributors
>    may be used to endorse or promote products derived from this software
>    without specific prior written permission.
>
> THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
> AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
> IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
> ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR CONTRIBUTORS BE
> LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR
> CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF
> SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS
> INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN
> CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE)
> ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
> POSSIBILITY OF SUCH DAMAGE.

- **Third-party dependency note [FACT]:** `inih` (used only by `daemon/` via `subprojects/inih.wrap` fallback) is licensed under the New BSD license (`README.md:171`, `meson.build:177-182`).
- **GPB licensing takeaway [OPINION]:** BSD-3-Clause permits reference, reuse, or porting of ideas/code with copyright notice retention and no endorsement implication.

---

## 2. Internal Architecture & Real Modules/Files

Built with **Meson >= 1.3.1** (`meson.build:7`), C11, depending on `libsystemd` (or `libelogind`, or `no-daemon` for multilib client-only builds), `dbus-1`, `threads`, `dl`, and `inih` (`meson.build:82-186`).

```
Game Process (with gamemoderun / libgamemodeauto.so.0 OR direct gamemode_client.h)
    │  __attribute__((constructor)) / __attribute__((destructor))
    │  dlopen("libgamemode.so.0")
    ▼
libgamemode.so.0 (lib/client_impl.c)
    │  D-Bus session bus (libdbus-1)
    │  - Unsandboxed: com.feralinteractive.GameMode
    │  - Flatpak/Snap: org.freedesktop.portal.Desktop / org.freedesktop.portal.GameMode
    │  - Prefers *ByPIDFd (unix fd), falls back to *ByPID / direct methods
    ▼
gamemoded (daemon/, sd-bus session-bus service, systemd user unit)
    ├── gamemode-dbus.c      (D-Bus vtable, Game objects, signals, ScreenSaver inhibitor)
    ├── gamemode-context.c   (refcount, linked list of clients, reaper thread, enter/leave)
    ├── gamemode-config.c    (inih parser, 4-tier merge, inotify watcher, safety flag)
    ├── gamemode-sched.c     (renice across /proc/pid/task, SCHED_ISO)
    ├── gamemode-ioprio.c    (SYS_ioprio_set IOPRIO_CLASS_BE across /proc/pid/task)
    ├── gamemode-cpu.c       (P/E & X3D topology, sched_setaffinity pinning, core parking)
    ├── gamemode-gpu.c       (NVIDIA/AMD config validation + gpuclockctl invocation)
    ├── gamemode-wine.c      (wine-preloader cmdline + WINEPREFIX dosdevices resolution)
    └── gamemode-tests.c     (self-test suite invoked by `gamemoded -t`)
           │
           │  pkexec (Polkit auth, passwordless for members of `gamemode` group)
           ▼
Privileged helpers installed in LIBEXECDIR (util/)
    ├── cpugovctl            (/sys/devices/system/cpu/cpu*/cpufreq/scaling_governor)
    ├── gpuclockctl          (nvidia-settings / sysfs power_dpm_force_performance_level)
    ├── cpucorectl           (/sys/devices/system/cpu/cpu*/online)
    ├── procsysctl           (/proc/sys/kernel/split_lock_mitigate)
    ├── platprofctl          (/sys/firmware/acpi/platform_profile)
    └── x3dmodectl           (/sys/bus/platform/drivers/amd_x3d_vcache/*/amd_x3d_mode)
```

### Key File Map [FACT]

| Component | Repository Path | Role |
|---|---|---|
| Build root & options | `meson.build`, `meson_options.txt` | Targets, compiler hardening flags, `with-privileged-group` (`gamemode`), `with-sd-bus-provider` |
| Wrapper launcher | `data/gamemoderun` | Prepends `libgamemodeauto.so.0` to `LD_PRELOAD` and `exec`s `$GAMEMODERUNEXEC "$@"` |
| Running-game inspector | `data/gamemodelist` | Shell script scanning `/proc/*/maps` for `libgamemodeauto.so.0` (misses direct API clients) |
| Auto-load shim | `lib/client_loader.c` | Defines `GAMEMODE_AUTO` and includes `gamemode_client.h` |
| Header-only loader | `lib/gamemode_client.h` | `dlopen`s `libgamemode.so.0` (fallback `libgamemode.so`), binds symbols; constructor/destructor hooks when `GAMEMODE_AUTO` is set |
| D-Bus client lib | `lib/client_impl.c` | Session-bus client (`libdbus-1`), sandbox detection (`/.flatpak-info` or `$SNAP`), `pidfd` → PID fallback |
| Daemon entry | `daemon/gamemoded.c` | CLI (`-d`, `-l`, `-r[PID]`, `-s[PID]`, `-R`, `-t`, `-h`, `-v`), double-fork `daemonize()`, signal handlers |
| D-Bus server | `daemon/gamemode-dbus.c` | `sd-bus` vtable on `/com/feralinteractive/GameMode`, per-game fallback objects `/com/feralinteractive/GameMode/Games/<pid>`, `org.freedesktop.ScreenSaver` inhibitor |
| Orchestrator | `daemon/gamemode-context.c` | Singleton `GameModeContext`, atomic refcount, client singly-linked list, `pthread_rwlock_t`, reaper thread, enter/leave/reload |
| Config manager | `daemon/gamemode-config.c`, `daemon/gamemode-config.h` | Loads `SYSCONFDIR`, `/etc`, `$XDG_CONFIG_HOME` / `$HOME/.config`, `$PWD`; `inotify` watches; blocks `[gpu]` in unsafe dirs |
| Scheduling | `daemon/gamemode-sched.c` | Per-thread `setpriority(PRIO_PROCESS, tid, -renice)`, `sched_setscheduler(..., SCHED_ISO \| SCHED_RESET_ON_FORK, ...)` |
| I/O priority | `daemon/gamemode-ioprio.c` | Raw `syscall(SYS_ioprio_set, IOPRIO_WHO_PROCESS, tid, ...)` for `IOPRIO_CLASS_BE` only |
| CPU topology/pinning | `daemon/gamemode-cpu.c` | Reads `/sys/devices/cpu_core/cpus`, L3 cache sizes, `cpuinfo_max_freq`; pins via `sched_setaffinity` or parks via `cpucorectl` |
| GPU control | `daemon/gamemode-gpu.c` | Requires `apply_gpu_optimisations=accept-responsibility`; caps NVIDIA offsets (`+200`/`+2000` MHz); blocks AMD `manual` |
| Wine resolver | `daemon/gamemode-wine.c` | Detects `/wine(-preloader)` and `/wine64(-preloader)`, reads `/proc/<pid>/cmdline` + `WINEPREFIX` env, resolves Windows exe via `dosdevices/` |
| Shared helpers | `common/common-pidfds.c`, `common-governors.c`, `common-power.c`, `common-profile.c`, `common-splitlock.c`, `common-gpu.c`, `common-external.c` | `pidfd_open`/`/proc/self/fdinfo` translation, cpufreq globbing, Intel RAPL energy reads, sysfs readers, `fork`/`execvp`/`select` timeout runner |
| Privileged helpers | `util/cpugovctl.c`, `util/gpuclockctl.c`, `util/cpucorectl.c`, `util/procsysctl.c`, `util/platprofctl.c`, `util/x3dmodectl.c` | Root-executed binaries invoked via `pkexec` |
| Policy / PAM / systemd | `data/polkit/actions/com.feralinteractive.GameMode.policy.in`, `data/polkit/rules.d/gamemode.rules.in`, `data/pam_limits/10-gamemode.conf.in`, `data/systemd/sysusers.d/gamemode.conf.in`, `data/systemd/user/gamemoded.service.in`, `data/dbus/com.feralinteractive.GameMode.service.in` | Auth policy (`allow_*=no`, group override `YES`), PAM `nice -10`, `g gamemode - -`, D-Bus activation |

---

## 3. How It Hooks Into Games [FACT]

1. **`LD_PRELOAD` wrapper (`gamemoderun` + `libgamemodeauto.so.0`):**
   - `data/gamemoderun:4-9` prepends `libgamemodeauto.so.0` to `LD_PRELOAD` and executes `env LD_PRELOAD="${LD_PRELOAD}" $GAMEMODERUNEXEC "$@"`.
   - Note: `README.md:53` notes GameMode is **not** injected into the wrapper? Actually `data/gamemoderun:9` runs `exec env LD_PRELOAD=... $GAMEMODERUNEXEC "$@"`, so any child command spawned by `GAMEMODERUNEXEC` (and `GAMEMODERUNEXEC` itself if dynamically linked) inherits `LD_PRELOAD`.
   - `lib/client_loader.c:34-35` defines `GAMEMODE_AUTO`, which marks `gamemode_request_start()` with `__attribute__((constructor))` and `gamemode_request_end()` with `__attribute__((destructor))` in `lib/gamemode_client.h:250-291`. Every dynamically linked process launched under `gamemoderun` automatically registers on load and unregisters on clean exit.
2. **Opt-in C header API (`lib/gamemode_client.h`):**
   - Games or launchers include `gamemode_client.h` without link-time dependency on `libgamemode`. On first call it `dlopen("libgamemode.so.0", RTLD_NOW)` (falling back to `"libgamemode.so"`).
   - Exposed functions: `gamemode_request_start`, `gamemode_request_end`, `gamemode_query_status`, `gamemode_request_restart`, `gamemode_request_start_for(pid)`, `gamemode_request_end_for(pid)`, `gamemode_query_status_for(pid)`, `gamemode_error_string`.
3. **D-Bus API (`daemon/gamemode-dbus.c:395-431`):**
   - Bus name: `com.feralinteractive.GameMode`, object path: `/com/feralinteractive/GameMode`, interface: `com.feralinteractive.GameMode`.
   - All methods are marked `SD_BUS_VTABLE_UNPRIVILEGED`:
     - Direct: `RegisterGame(i)->i`, `UnregisterGame(i)->i`, `QueryStatus(i)->i`, `RestartGamemode(i)->i`
     - Supervisor: `RegisterGameByPID(ii)->i`, `UnregisterGameByPID(ii)->i`, `QueryStatusByPID(ii)->i`
     - `pidfd` variants: `RegisterGameByPIDFd(hh)->i`, `UnregisterGameByPIDFd(hh)->i`, `QueryStatusByPIDFd(hh)->i`
     - Management/introspection: `RefreshConfig()->i`, `ListGames()->a(io)`, property `ClientCount(i)`, signals `GameRegistered(io)` and `GameUnregistered(io)`.
   - Per-client fallback objects at `/com/feralinteractive/GameMode/Games/<pid>` (`com.feralinteractive.GameMode.Game`) expose `ProcessId`, `Executable`, `Requester`, `Timestamp`.
4. **Sandbox / Portal routing (`lib/client_impl.c:111-128, 224-226`):**
   - Checks `lstat("/.flatpak-info")` (`st_size > 0`) or `getenv("SNAP") != NULL`. If sandboxed, routes D-Bus calls to `org.freedesktop.portal.Desktop` / `/org/freedesktop/portal/desktop` / `org.freedesktop.portal.GameMode`.
5. **`pidfd` translation with fallback (`lib/client_impl.c:202-216, 309-316`; `common/common-pidfds.c`):**
   - Client opens `pidfd`s via `pidfd_open()` and sends them as `DBUS_TYPE_UNIX_FD` (`"hh"`). The daemon reads `/proc/self/fdinfo/<fd>` for the `Pid:` field to avoid PID spoofing across PID namespaces. On error, the client permanently flips `static int use_pidfs = 0` for that process and retries using raw integer PIDs.
   - Note: `common/common-pidfds.c` does **not** keep the `pidfd` open after resolving it to `pid_t`! Once registered, the daemon tracks only `pid_t`.
6. **Executable resolution & filtering (`daemon/gamemode-context.c:1270-1311`; `daemon/gamemode-wine.c`):**
   - Resolves `/proc/<pid>/exe` via `readlinkat`. If tail matches `/wine`, `/wine64`, `/wine-preloader`, or `/wine64-preloader`, parses `/proc/<pid>/cmdline` + `WINEPREFIX` env and maps `<drive>:\...` through `<prefix>/dosdevices/` + `realpath`.
   - Applies substring (`strstr`) whitelist/blacklist checks (`daemon/gamemode-config.c:225-234`) for both client and supervisor executables.
7. **PID tracking & reaping (`daemon/gamemode-context.c:662-685, 1217-1259`):**
   - Single background reaper thread wakes every `reaper_freq` seconds (default `5`), runs: (1) Intel RAPL iGPU energy ratio check, (2) `kill(client->pid, 0) != 0` expiration loop, (3) silent re-application of `sched_setaffinity` pinning (for newly spawned threads), and (4) `inotify` config-change check.
   - Note: There is **no** continuous process scanner or automatic game detection; games must opt in via `gamemoderun`/`LD_PRELOAD`, native `gamemode_client.h`, or a supervisor calling `*ByPID[Fd]`.

---

## 4. How It Captures / Presents Frames

**N/A.** [FACT] GameMode does **not** capture, intercept, inject into, or present frames. It contains no Vulkan/OpenGL/DirectX/DRM/Wayland/X11 swapchain or compositor code (`daemon/meson.build`, `lib/meson.build`, `util/meson.build`). All frame production and presentation remain untouched inside the game and display stack.

---

## 5. How It Measures Performance

**N/A (status & energy ratio only).** [FACT] GameMode does **not** measure FPS, frame times, 1% lows, GPU utilization, or VRAM usage.
- Its runtime telemetry is limited to:
  1. **Active state / client list:** `QueryStatus` / `QueryStatusByPID[Fd]` returning `0` (inactive), `1` (active, client not registered), `2` (active, client registered), `-1` (error), `-2` (rejected) (`lib/gamemode_client.h:47-63`, `daemon/gamemode-context.c:971-1025`). `ClientCount`, `ListGames`, and `/Games/<pid>` expose PID, executable path, requester PID, and registration Unix timestamp.
  2. **Intel RAPL power ratio (for governor switching only):** `common/common-power.c:83-165` reads `/sys/class/powercap/intel-rapl/intel-rapl:0/intel-rapl:0:*/{name,energy_uj}` for `"core"` and `"uncore"` (iGPU), computes `igpu_energy_delta_uj / cpu_energy_delta_uj` every `reaper_freq` seconds (`daemon/gamemode-context.c:526-539`), and compares against `igpu_power_threshold` (default `0.3`). It does not expose this ratio via D-Bus or log it as a benchmark.
  3. **Self-test suite:** `gamemoded -t` (`daemon/gamemode-tests.c`) checks install/activation/governor/renice/GPU/config behavior — not game performance.

---

## 6. CPU, GPU, VRAM, and RAM Cost

No live measurement was executed in this study (host OS is Windows 11, and GameMode is Linux-only).

| Resource | Status | Value / Evidence |
|---|---|---|
| **CPU (idle)** | [ESTIMATE] / secondary consensus | Near-zero (~0%): main loop blocks in `sd_bus_wait(bus, (uint64_t)-1)` (`daemon/gamemode-dbus.c:716`); reaper thread blocks in `pthread_cond_timedwait` waking every `reaper_freq=5` s (`daemon/gamemode-context.c:1232`). Consistent with secondary reporting (Phoronix / community summaries). |
| **CPU (active, per 5 s tick)** | [UNMEASURED] | Every 5 s reaper tick runs `kill(pid, 0)` per client, opens `/proc/<pid>/task` to re-apply `sched_setaffinity` on every thread when pinning is active (`daemon/gamemode-cpu.c:479-504`), optionally reads two RAPL sysfs files, and polls non-blocking `inotify` (`daemon/gamemode-context.c:1241-1255`). Transition cost on enter/leave spawns up to 6 sequential `fork`+`execvp("pkexec", ...)` helpers (default 5 s timeout each, `common/common-external.c:40`). |
| **CPU (edge-case bug)** | [FACT] | If `require_supervisor=1` and a client dies without supervisor unregistering it, `auto_expire` spins in an infinite `while (removing)` loop logging errors (see §8). |
| **RAM** | [ESTIMATE] / unmeasured directly | Small C binary with fixed-size structs (`GameModeContext`, linked list of `GameModeClient` ~`PATH_MAX` bytes each, `GameModeConfig` ~16 KB for 4×32×256-byte script/filter arrays). Typical secondary claims cite "a few megabytes" RSS, **unmeasured directly here**. |
| **GPU** | [FACT] | 0% compute/graphics overhead — no GPU commands submitted. (Optional `gpuclockctl` changes clocks/power mode only.) |
| **VRAM** | [FACT] | 0 bytes — no GPU allocations or surfaces. |

**FPS / real-world gain caveat [FACT, secondary]:** Phoronix coverage of GameMode (accessible via search results on `phoronix.com`, dates spanning early releases through 1.8.x) consistently notes that GameMode provides **0% gain** when a system already runs the `performance` governor; its primary historical uplift came from switching distros defaulting to `powersave`/`ondemand` to `performance` on demand. On **integrated GPUs**, Phoronix also documented cases where forcing the CPU `performance` governor *hurt* FPS by starving the shared CPU+iGPU power/thermal envelope — directly motivating GameMode's Intel RAPL `igpu_desiredgov=powersave` heuristic (`common/common-power.c`). Exact per-game FPS percentages were **not** verified from a primary benchmark table in this session and are intentionally omitted rather than invented.

---

## 7. Latency Cost / Scheduling Benefits

### Latency Cost [FACT / ESTIMATE]
- **Client startup latency:** `libgamemodeauto.so.0` constructor runs `dlopen("libgamemode.so.0")` and a **blocking** synchronous D-Bus round-trip (`dbus_pending_call_block`, `lib/client_impl.c:258`), during which the daemon may synchronously execute `pkexec` helpers (`cpugovctl`, `platprofctl`, `procsysctl`, `x3dmodectl`, `gpuclockctl`, `cpucorectl`) and custom `start` scripts (up to `script_timeout=10` s each) while holding `pthread_rwlock_wrlock(&self->rwlock)` (`daemon/gamemode-context.c:854-869`). `lib/gamemode_client.h:76-77` explicitly warns: *"dbus requests can and will block while the daemon handles the request."*
- **In-game per-frame latency cost:** [FACT] 0 µs directly from IPC (once registered, the game never calls GameMode during rendering). Minor OS jitter is possible every `reaper_freq=5` s if `pin_cores` walks `/proc/<pid>/task` and calls `sched_setaffinity` on every thread (`daemon/gamemode-cpu.c:479-504`).

### Scheduling & Tuning Benefits [FACT]
1. **CPU Governor (`cpugovctl`, `common/common-governors.c`):** Switches all `scaling_governor` sysfs nodes to `desiredgov` (default `performance`), reducing DVFS ramp-up latency. On Intel systems with RAPL `core`+`uncore`, switches to `igpu_desiredgov` (default `powersave`) when `iGPU_W / CPU_W > 0.3`.
2. **Platform Profile (`platprofctl`, `common/common-profile.c`):** Writes `/sys/firmware/acpi/platform_profile` (default `performance`) *before* governor so firmware TDP/fan limits don't cap clocks (`daemon/gamemode-context.c:579-582`).
3. **Nice / Renice (`daemon/gamemode-sched.c:71-149`):** Iterates every TID in `/proc/<pid>/task` and calls `setpriority(PRIO_PROCESS, tid, -renice)` (default `renice=0`, i.e., disabled; range 1–20 maps to nice -1..-20). Requires PAM limits (`data/pam_limits/10-gamemode.conf.in`: `@gamemode - nice -10` — note `renice > 10` exceeds the shipped PAM cap!).
4. **`SCHED_ISO` (`daemon/gamemode-sched.c:152-203`):** Attempts `sched_setscheduler(client, SCHED_ISO | SCHED_RESET_ON_FORK, {0})`. Upstream Linux does **not** implement `SCHED_ISO` (returns `EINVAL`); only patched kernels (e.g., MuQSS/PDS) support it. Default is `off`; `auto` requires `get_nprocs() > 3` to avoid priority inversion on dual-core systems (`daemon/README.md:30-31`).
5. **I/O Priority (`daemon/gamemode-ioprio.c`):** Sets `IOPRIO_CLASS_BE` (default `0`, highest best-effort) across all TIDs via `SYS_ioprio_set`. `IOPRIO_CLASS_RT` is not supported (requires `CAP_SYS_ADMIN`).
6. **`split_lock_mitigate` (`common/common-splitlock.c`, `util/procsysctl.c`):** Intended to write `0` to `/proc/sys/kernel/split_lock_mitigate` while active (default `disable_splitlock=1`) to prevent severe kernel slowdowns from unaligned atomic ops common in Wine/Proton games. **Bug in HEAD:** currently writes `initial_split_lock_mitigate` back instead of `0` (see §8).
7. **Core Pinning / Parking & X3D (`daemon/gamemode-cpu.c`, `util/x3dmodectl.c`):**
   - `pin_cores=yes` is **enabled by default** (`daemon/gamemode-cpu.c:270-272`). Autodetection checks `/sys/devices/cpu_core/cpus` (Intel P-cores) first, then largest L3 cache per core (AMD dual-CCD X3D), then within 10% of max `cpuinfo_max_freq` (big.LITTLE). Refuses to apply if `< 4` cores remain (`daemon/gamemode-cpu.c:333`).
   - `park_cores` (default off) offlines non-target cores via `cpucorectl` (`online=0`).
   - `amd_x3d_mode_desired` (`frequency` / `cache`) toggles `/sys/bus/platform/drivers/amd_x3d_vcache/*/amd_x3d_mode` via `x3dmodectl`.

---

## 8. Revert & Safety Model in Real Code

### How Revert Works [FACT]
GameMode holds all saved baseline state **strictly in daemon RAM** inside `struct GameModeContext` (`daemon/gamemode-context.c:77-115`):
- `initial_cpu_mode[64]`, `initial_profile[64]`, `initial_split_lock_mitigate`, `initial_x3d_mode[64]`, `stored_gpu` (`GameModeGPUInfo*`), `cpu->online` mask, and `idle_inhibitor`.
- **On enter (refcount `0 -> 1`, `daemon/gamemode-context.c:569-612`):** Snapshots profile, governor, split-lock, and x3d mode; applies profile → governor → screensaver inhibit → split-lock → x3d → GPU (reads `stored_gpu` first, then applies `target_gpu`) → core parking → `start` scripts.
- **On client unregister (`daemon/gamemode-context.c:962-966`):** When refcount hits `1 -> 0`, calls `game_mode_context_leave(self)` which reverses: profile → GPU (`stored_gpu`) → unpark CPU → uninhibit screensaver → split-lock → x3d → governor → disable iGPU opt → `end` scripts. Then calls `game_mode_remove_client_optimisations()` (`ioprio` → `IOPRIO_DEFAULT=4`, `renice` → `0`, `sched_setaffinity` → all `online` cores).
- **If a game crashes (`SIGKILL` / abort without running destructor):** The reaper thread detects `kill(pid, 0) != 0` within `reaper_freq` (default 5 s) and calls `game_mode_context_unregister(self, pid, pid)` (`daemon/gamemode-context.c:672-676`).
- **If `gamemoded` receives `SIGINT`/`SIGTERM`:** `sigint_handler` (`daemon/gamemoded.c:84-93`) calls `game_mode_context_destroy()` and `_Exit(EXIT_SUCCESS)`.
- **If `gamemode.ini` changes:** `inotify` triggers `game_mode_reload_config_internal()` which removes all optimizations, leaves GameMode, reloads config, re-enters, and re-applies (`daemon/gamemode-context.c:1185-1212`).

### Safety Guards [FACT]
- **Config privilege separation (`daemon/gamemode-config.c:309-317, 425-431`):** `[gpu]` options are ignored unless loaded from `/usr/share/gamemode` or `/etc` (`load_protected=true`); `$HOME/.config` and `$PWD` are marked unsafe.
- **GPU opt-in & caps (`daemon/gamemode-gpu.c:61-67, 104-128`):** Requires literal `apply_gpu_optimisations=accept-responsibility`; hard-caps NVIDIA offsets at `+200` MHz core and `+2000` MHz memory; rejects AMD `manual` mode.
- **Polkit default-deny (`data/polkit/actions/com.feralinteractive.GameMode.policy.in`):** All 6 helper actions set `<allow_any>no</allow_any>`, `<allow_inactive>no</allow_inactive>`, `<allow_active>no</allow_active>`. Passwordless execution is granted only to members of the `gamemode` group (`data/polkit/rules.d/gamemode.rules.in`).
- **Renice/ioprio drift guard (`daemon/gamemode-sched.c:129-137`, `daemon/gamemode-ioprio.c:163-170`):** Refuses to overwrite a thread's nice or ioprio if its current value does not match `expected` (prevents clobbering changes made by another tool).
- **Script timeout (`common/common-external.c:151-153`):** Kills timed-out external processes with `SIGKILL` after `script_timeout` (default 10 s; helpers default 5 s).
- **Core-count floor (`daemon/gamemode-cpu.c:333`):** Refuses pinning/parking that would leave `< 4` cores active.

### Real Revert / Correctness / Safety Bugs Found at HEAD (`a74b8106`) [FACT]
These were discovered directly by reading the cloned source:

1. **No persistent revert journal (crash recovery missing):** Because all saved values live only in `GameModeContext` memory, if `gamemoded` itself is `SIGKILL`ed, OOM-killed, crashes, or the session dies before `leave()` completes, global OS state (`scaling_governor`, `platform_profile`, parked offline CPUs, GPU clocks/power mode, `amd_x3d_mode`) remains stuck until reboot or manual reset.
2. **`game_mode_disable_splitlock()` never passes `0` (`daemon/gamemode-context.c:234-262`):**
   ```c
   long value_num = self->initial_split_lock_mitigate;
   ...
   if (disable && value_num == 0)
       return 0;
   if (value_num == -1)
       return 0;
   sprintf(value_str, "%ld", value_num);
   ```
   When `disable == true` and `initial_split_lock_mitigate` is `1`, it calls `procsysctl split_lock_mitigate 1` instead of `0`! It effectively no-ops disabling split-lock mitigation (and also triggers an unnecessary `pkexec` call).
3. **`config_get_ioprio_value()` breaks `ioprio=off` and `"reset"` (`daemon/gamemode-config.c:810-839`):**
   - Checks `"default"` instead of `"reset"` (documented in `example/gamemode.ini:40`).
   - Runs `value = CLAMP(0, 7, value)` **even when `value == IOPRIO_DONT_SET` (`-2`)**, silently turning `ioprio=off` into `ioprio=0` (highest best-effort priority)!
4. **`auto_expire` + `require_supervisor=1` infinite loop (`daemon/gamemode-context.c:672-676, 921-924`):** If `require_supervisor=1` and a game exits without the supervisor unregistering it, `auto_expire` calls `game_mode_context_unregister(self, pid, pid)`, which is rejected with `-2` because `requester == client`. `removing` stays `true`, causing the reaper thread to spin indefinitely.
5. **Nested `pthread_rwlock_rdlock` (`daemon/gamemode-context.c:818-829`):** `game_mode_context_register()` takes a read lock and calls `game_mode_context_has_client()`, which acquires a second read lock on the same `rwlock` (POSIX undefined/deadlock risk under writer-preferring policies).
6. **Governor deduplication bug (`common/common-governors.c:81-91`):** Checks `strncmp(fullpath, governors[i], PATH_MAX)` (wrong index `i`, always empty slot) and uses `continue` on the inner loop — so shared cpufreq policy symlinks are never actually deduplicated.
7. **Non-async-signal-safe shutdown handler (`daemon/gamemoded.c:84-93`):** `sigint_handler` invokes `game_mode_context_destroy()`, which calls `LOG_MSG`, `pthread_join`, `pkexec`/`fork`, `free`, and `pthread_rwlock_destroy` directly inside signal context.
8. **Blind `execvp("pkexec", ...)` & `renice`/`ioprio` restore mismatch:**
   - Restoring `renice` always resets to `0` (`daemon/gamemode-sched.c:94-95`) and `ioprio` always resets to `IOPRIO_DEFAULT` (`4`) (`daemon/gamemode-ioprio.c:133-134`), ignoring whatever non-default value a process originally had.
   - `gpuclockctl` relies on `DISPLAY`/`XAUTHORITY` inherited from the daemon (`util/gpuclockctl.c:150-181, 297-299`) and calls `nvidia-settings` via `PATH` — problematic on Wayland-only sessions and inside privileged helper execution.
   - `config_get_gamemode_end_scripts` copies `sizeof(self->values.startscripts)` (`daemon/gamemode-config.c:709-712`, benign today because array sizes match).
   - `common-governors.c` and `common-profile.c` read sysfs files with `ftell` (`contents[length]` VLA) without checking `length > 0` or null-terminating cleanly in `get_gov_state()` (`common/common-governors.c:127-145`).

---

## 9. Strengths & Weaknesses

### Strengths [FACT / OPINION]
- **Tiny, dependency-light C architecture [FACT]:** Zero runtime bloat, BSD-3-Clause license, clean header-only `dlopen` client ABI (`gamemode_client.h`) so games never break if `gamemoded` isn't installed.
- **Sandbox-aware [FACT]:** Automatic Flatpak/Snap portal routing (`org.freedesktop.portal.GameMode`) and `pidfd` support to resist PID-namespace spoofing.
- **Thoughtful hardware heuristics [FACT]:** Intel RAPL iGPU power-ratio guard, ACPI platform profile ordering before CPU governor, hybrid P/E-core and AMD X3D L3-cache autodetection, Wine/Proton `dosdevices` executable resolution.
- **Layered safety intent [FACT]:** Unsafe-dir `[gpu]` lockout, explicit `accept-responsibility` keyphrase, default-deny Polkit actions, NVIDIA hard caps, drift checks on renice/ioprio.

### Weaknesses [FACT / OPINION]
- **Linux-only [FACT]:** Hardwired to `/proc`, `/sys`, `systemd`/`elogind` `sd-bus`, D-Bus, Polkit, `pkexec`, and Linux syscalls (`pidfd_open`, `SYS_ioprio_set`, `sched_setaffinity`). No Windows or macOS story.
- **Polkit helper privilege boundary friction [FACT, secondary-confirmed on Arch Wiki / NixOS / GitHub issues]:**
  - Users not in the `gamemode` group hit silent failures or graphical Polkit password prompts (`pkexec` on every transition — up to 6 separate helper invocations!). In constrained/fullscreen game sessions (e.g., SteamOS Gaming Mode), prompts can fail silently or hang.
  - Because `gamemoded` is a *user* session daemon calling `pkexec` helpers rather than a single minimal root broker with a typed protocol, every enter/leave pays fork/exec + Polkit overhead and lacks atomic transactions.
  - `data/pam_limits/10-gamemode.conf.in` hardcodes `nice -10`, silently blocking `renice=11..20`.
- **SteamOS / immutable-root caveats [FACT, secondary-confirmed on `igalia.com` / SteamOS discussions]:**
  - SteamOS ships a read-only root filesystem (`/`, `/usr`). Dropping custom Polkit rules, PAM limits, or sysusers entries requires `steamos-readonly disable` and gets wiped on OS updates.
  - Valve's Steam Deck Gaming Mode already manages power profiles/governors natively via `gamescope` + system daemons, so `gamemoded` conflicts with or duplicates host policy unless carefully configured.
- **Opt-in hooking gap [FACT]:** Requires `gamemoderun` (`LD_PRELOAD`), native API integration, or an external supervisor. No automatic process watcher, and `LD_PRELOAD` does not work cleanly with static binaries, setuid launchers, or certain anti-cheat systems.
- **No crash-persistent revert journal & multiple verified bugs [FACT]:** See §8 (split-lock no-op bug, `ioprio=off` clamp bug, `auto_expire` infinite loop with `require_supervisor=1`, non-async-signal-safe `SIGTERM` handler).
- **NVIDIA GPU tuning tied to X11 [FACT]:** `gpuclockctl` uses `nvidia-settings` requiring `DISPLAY` and `XAUTHORITY` (`util/gpuclockctl.c:297-299`).

---

## 10. Concrete Ways GPB Can Improve on GameMode [OPINION]

1. **Persistent, transactional revert journal (WAL on disk):**
   - Before mutating *any* OS/process setting, fsync a JSON/TOML journal entry (`{key, original_value, target_value, owner_pid, start_time, applied_at}`) to disk. On GPB startup *and* on session teardown, replay unclosed journal entries in reverse order if the value still matches what GPB wrote (drift-safe rollback). Survives `SIGKILL`, BSOD/kernel panic, power loss, and daemon crashes — fixing GameMode's biggest reliability gap.
2. **Process matching without `LD_PRELOAD`:**
   - Use OS-native process lifecycle events (ETW / WMI / Toolhelp on Windows; `netlink` proc connector or `pidfd` + cgroup watchers on Linux) paired with verified executable path/signature/window heuristics — avoiding `LD_PRELOAD` fragility, static-binary blind spots, and anti-cheat friction. Retain an explicit opt-in CLI/IPC API as a secondary path.
3. **True cross-platform policy abstraction:**
   - Define a uniform capability interface (`PowerPlan`, `ProcessPriority`, `IoPriority`, `Affinity`, `GpuPowerMode`, `SleepInhibit`, `TimerResolution`) backed by native platform adapters:
     - **Windows:** Power Schemes / `PowerSetActiveScheme`, `SetPriorityClass`, `SetProcessAffinityMask` / `SetProcessDefaultCpuSets` (hybrid P/E cores), `PROCESS_POWER_THROTTLING_EXECUTION_SPEED`, NVAPI/ADL/IGCL (where permitted), `SetThreadExecutionState`.
     - **Linux:** `cpufreq`/`amd-pstate`/`intel_pstate`, `platform_profile`, `power-profiles-daemon` / `tuned` D-Bus (instead of fighting them!), `sched_setaffinity`, `setpriority`, `ioprio_set`, `systemd-inhibit`.
4. **Clean, single-broker privilege boundary:**
   - Instead of spawning up to 6 `pkexec` processes per game launch, use a minimal, single privileged helper/service accepting **typed, allowlisted, revertible transactions** over IPC with explicit peer-credential checks (and no `PATH`-resolved `execvp` calls). Batch enter/leave into one round-trip, never block the game's main thread or startup path, and degrade gracefully with clear diagnostics on immutable OSes (SteamOS/Bazzite) or unprivileged accounts.
5. **Save exact per-process & per-thread baselines:**
   - Record each process's actual original nice/priority class, I/O priority, and CPU affinity mask (instead of assuming `0` / `4` / all cores like GameMode does), and key identity by `(pid, process_start_time)` or `pidfd` (never bare `pid_t`).
6. **Built-in observability & honest A/B testing:**
   - Expose structured before/after diffs of applied tweaks, revert confirmation status, and optional telemetry (frame-time/CPU/power metrics via separate observer adapters) so GPB can *prove* whether each tweak actually helped — avoiding GameMode's blind defaults (like forcing `performance` on iGPU systems without RAPL).
7. **Rigorous automated tests for every config flag & revert path:**
   - Unit + integration tests verifying edge values (`ioprio=off`, `disable_splitlock=1` actually writes `0`, `require_supervisor=1` + dead child, concurrent config reload, crash-recovery replay) so silent no-ops and infinite loops cannot ship.
8. **Respect host-managed gaming stacks:**
   - Detect SteamOS/gamescope, `power-profiles-daemon`, Windows Game Mode, and third-party tuning daemons before applying conflicting changes; report conflicts transparently rather than overwriting them.

---

## 11. Summary: Facts vs. Estimates vs. Opinions

- **Facts (primary-source verified):**
  - Repository: `FeralInteractive/gamemode` @ `a74b8106a2236d1f2696aa44c93bc4c8ef13b42e` (`2026-06-15`), version `1.8.2`, BSD-3-Clause license (`LICENSE.txt`).
  - No frame capture/presentation; no FPS/frame-time/VRAM measurement (status API + Intel RAPL energy ratio only).
  - Real bugs confirmed in HEAD: `game_mode_disable_splitlock()` writes initial value instead of `0`; `config_get_ioprio_value()` clamps `IOPRIO_DONT_SET` (`-2`) to `0` and checks `"default"` instead of `"reset"`; `auto_expire` loops infinitely when `require_supervisor=1`; nested `pthread_rwlock_rdlock` in `game_mode_context_register()`; broken deduplication in `common/common-governors.c`; non-async-signal-safe `sigint_handler`; RAM-only revert state.
  - Secondary-source confirmations (`phoronix.com`, `archlinux.org`, `nixos.org`, `igalia.com`, `github.com/FeralInteractive/gamemode` issues/PRs) consulted 2026-12-29 for Polkit/group friction, SteamOS read-only root caveats, and powersave-vs-performance/iGPU benchmark context.
- **Estimates:**
  - Idle CPU (~0%) and RAM footprint ("a few MB" RSS) inferred from architecture + secondary consensus; **not** directly measured on Linux in this session.
  - Per-tick reaper cost and `pkexec` transition latency depend on host Polkit/kernel/hardware; **unmeasured** directly.
- **Opinions:**
  - §10 recommendations for GPB (on-disk transactional revert journal, non-`LD_PRELOAD` process detection, single typed privilege broker, per-process baseline capture, built-in A/B verification, host-stack conflict detection).

## 12. References
- Primary source tree (cloned 2026-12-29): https://github.com/FeralInteractive/gamemode/commit/a74b8106a2236d1f2696aa44c93bc4c8ef13b42e
  - `LICENSE.txt`, `README.md`, `meson.build`, `meson_options.txt`, `example/gamemode.ini`
  - `lib/client_loader.c`, `lib/client_impl.c`, `lib/gamemode_client.h`, `lib/meson.build`
  - `daemon/gamemoded.c`, `daemon/gamemode-dbus.c`, `daemon/gamemode-context.c`, `daemon/gamemode-config.c`, `daemon/gamemode-config.h`, `daemon/gamemode-sched.c`, `daemon/gamemode-ioprio.c`, `daemon/gamemode-cpu.c`, `daemon/gamemode-gpu.c`, `daemon/gamemode-wine.c`, `daemon/gamemode-tests.c`, `daemon/README.md`, `daemon/meson.build`
  - `common/common-pidfds.c`, `common/common-governors.c`, `common/common-power.c`, `common/common-profile.c`, `common/common-splitlock.c`, `common/common-gpu.c`, `common/common-external.c`, `common/common-helpers.h`
  - `util/cpugovctl.c`, `util/gpuclockctl.c`, `util/cpucorectl.c`, `util/procsysctl.c`, `util/platprofctl.c`, `util/x3dmodectl.c`, `util/meson.build`
  - `data/gamemoderun`, `data/gamemodelist`, `data/dbus/com.feralinteractive.GameMode.service.in`, `data/polkit/actions/com.feralinteractive.GameMode.policy.in`, `data/polkit/rules.d/gamemode.rules.in`, `data/pam_limits/10-gamemode.conf.in`, `data/systemd/sysusers.d/gamemode.conf.in`, `data/systemd/user/gamemoded.service.in`
- Secondary context (searched 2026-12-29; full article URLs behind search redirects, exact benchmark percentages omitted):
  - Phoronix (`phoronix.com`): GameMode governor (`powersave` vs `performance`) and iGPU power-budget findings.
  - Arch Wiki (`archlinux.org`), NixOS Discourse (`nixos.org`): `gamemode` group / Polkit authentication prompts for `cpugovctl`.
  - Igalia (`igalia.com`) & Steam Community (`steamcommunity.com`): SteamOS read-only root filesystem caveats.
  - GitHub Issues/PRs (`github.com/FeralInteractive/gamemode`): `split_lock_mitigate` feature discussion (Issue #425 / PR #446, Dec 2023; shipped in 1.8.1/1.8.2).

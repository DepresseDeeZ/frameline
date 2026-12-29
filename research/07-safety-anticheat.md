# 07 — Safety, Anti-Cheat Compatibility & Privacy Architecture

**Project:** GPB (Cross-Platform Game Performance Booster)  
**Author:** `@safety-researcher`  
**Document Date:** 2026-12-29  
**Epistemic Legend:** Throughout this document, claims are explicitly separated into:
- **Fact:** Directly supported by official vendor documentation, primary statements, or verified reputable reporting cited with URLs and dates.
- **Estimate:** Bounded engineering judgment, risk rating, or planning range derived from verified facts (not a measured guarantee).
- **Opinion:** Architectural recommendation or design principle for GPB.

> **Hard Safety Boundary:** GPB must **never** bypass, hide from, spoof, probe, or disable any anti-cheat system; never inject code into anti-cheat-protected processes; never modify game memory; never auto-kill unknown or system processes; never install hidden persistence or silent telemetry; and never make unrevertible OS/hardware changes.

---

## 1. Executive Summary

- **Opinion:** Anti-cheat compatibility and user trust are existential requirements for GPB. One false-positive ban wave—even caused unintentionally by a well-meaning optimization—would destroy the project's credibility.
- **Fact:** Modern anti-cheat systems (Riot Vanguard, Easy Anti-Cheat, BattlEye, Call of Duty Ricochet, EA Javelin Anticheat, Tencent Anti-Cheat Expert) operate primarily at kernel privilege (Ring 0) on Windows and treat unauthorized DLL injection, graphics API detouring, memory access, and modified game files identically to cheat behavior. The October 2023 AMD Anti-Lag+ / *Counter-Strike 2* VAC ban incident demonstrated that even a major GPU vendor's signed driver will trigger automated bans if it detours engine DLL functions.
- **Opinion:** GPB should adopt a **4-tier fail-closed capability architecture** (Tier 0 read-only → Tier 1 OS/scheduler/power → Tier 2 external compositor / signed non-detouring APIs → Tier 3 opt-in game-layer features hard-blocked whenever anti-cheat is detected or unknown), paired with **zero-network local-only defaults**, **atomic transactional revert snapshots**, and **strictly user-mode code-signed binaries** (no custom GPB kernel driver).

---

## 2. Major Anti-Cheat Systems Overview

### Facts

| Anti-Cheat | Primary Operator / Notable Games | Privilege Model (Windows) | Notable Platform / Policy Facts | Linux / Proton Status |
|---|---|---|---|---|
| **Riot Vanguard** | Riot Games (*VALORANT*, *League of Legends*) | Kernel-mode driver (`vgk.sys`) traditionally initialized at boot time | Added to *League of Legends* in Patch 14.9 (May 1, 2024). Enforces UEFI, TPM 2.0, and Secure Boot requirements on supported Windows configs (e.g., `VAN9001` error when TPM 2.0 is disabled). | **Blocked / Denied.** Riot states Linux lacks standardized boot attestation and trusted kernel-module verification across fragmented distributions (`vgk.sys` cannot run under Wine/Proton). |
| **Easy Anti-Cheat (EAC / EOS)** | Epic Games / Epic Online Services (multiple publishers; note *Apex Legends* migrated off EAC on Sept 29, 2026) | Kernel-mode Windows driver; native Linux userspace library on Proton | Supports opt-in Linux/Proton via the *Steam Proton EasyAntiCheat Runtime* once enabled in the EOS Developer Portal. Blocks unauthorized hooks/tools and verifies game file integrity; exact allowlists vary by game developer configuration. | **Opt-in by developer.** Supported when publisher toggles Linux client modules (e.g., *ELDEN RING*, *Halo: MCC*). Refused for *Fortnite* (Epic CEO Tim Sweeney, Feb 7, 2022, citing custom-kernel cheating-at-scale risk). |
| **BattlEye (BE)** | BattlEye Innovations (*Destiny 2*, *GTA Online*, *PUBG*, *ARK*, etc.) | Kernel-mode Windows driver; userspace Proton runtime (`Proton BattlEye Runtime`, Steam App ID `1161040`) | Official FAQ states BattlEye bans only for actual cheats/bypasses, not benign visual tools like ReShade—*however*, individual game developers may block or disallow overlays/DLLs, causing kicks or launch blocks. | **Opt-in by developer.** Works when publisher enables Proton support. *GTA Online* integrated BattlEye on Sept 17, 2024 **without** enabling Steam Deck/Linux support (Story Mode remained playable; Online blocked). |
| **Call of Duty Ricochet** | Activision (*Call of Duty* / *Warzone*) | Windows kernel-mode driver (`.sys`) + server-side mitigations | Uses hardware-ID (HWID) bans for serious/tampering violations and enforces Windows security prerequisites (TPM 2.0 / Secure Boot on current titles). | **Blocked / Denied.** Does not support Linux/Proton; Windows kernel driver cannot run under Wine/Proton. |
| **EA Javelin Anticheat** (formerly EA Anticheat / EAAC) | Electronic Arts (*Battlefield*, *EA SPORTS FC*, *Madden NFL*, *F1*, *WRC*, and *Apex Legends*) | Windows kernel-mode driver | Rebranded from *EA Anticheat* to **EA Javelin Anticheat** in April 2025. EA confirmed mandatory **Secure Boot** for *Battlefield 6* on PC (policy update Aug 4, 2025). *Apex Legends* migrated from EAC to EA Javelin on **Sept 29, 2026** (announced Sept 24, 2026; Secure Boot was **not** required for the initial *Apex* rollout). | **Blocked / Denied currently.** Prior EA Linux stance dropped *Apex Legends* Linux support in October 2024 citing cheating vectors and disproportionate maintenance cost. EA job postings/engineering exploration of Linux/ARM64 have been reported, but no production Linux/Proton release was verified as of 2026-12-29. |
| **Valve Anti-Cheat (VAC)** | Valve (*Counter-Strike 2*, *Dota 2*, *TF2*, etc.) | User-mode / OS-verified signature & behavioral checks + Trust Factor (CS2) | **CS2 Trusted Mode** blocks all third-party software injection by default. Launch option `-allow_third_party_software` disables Trusted Mode so *signed* DLLs (e.g., OBS Game Capture) can load, though Trust Factor may evaluate injection patterns over time. Unsigned DLL injection forces insecure mode (no VAC servers). | **Native Linux supported; Proton unsupported.** Native Linux CS2 supports VAC fully. Forcing Windows CS2 through Proton causes VAC verification errors on secured servers. |
| **Tencent Anti-Cheat Expert (ACE)** | Tencent (*Delta Force*, *Arena Breakout: Infinite*, *Wuthering Waves*, etc.) | Windows kernel-mode (Ring 0) driver | Hardware-anchored bans (HWID) reported across major titles; strict environment integrity checks. | **Largely Blocked.** Generally incompatible with desktop Linux/Proton; rare developer-configured handheld exceptions tracked per-title on AreWeAntiCheatYet. |
| **PunkBuster** | Even Balance (legacy titles e.g. *Battlefield 4*, *Battlefield 3*, *CoD: Ghosts*) | Service-based / legacy user-mode architecture | Still active on older multiplayer servers; requires up-to-date client binaries via `pbsetup` to avoid kicks. | **Playable with caveats.** Auto-updater typically fails inside Proton prefixes; players often report needing manual `pbsetup` updates via Protontricks/Lutris. |

**Note on Official Allowlists:** Exact internal overlay/driver allowlists for Riot Vanguard, Ricochet, EA Javelin, ACE, and per-game EAC/BattlEye deployments are not publicly published as complete machine-readable lists. *Could not find verified source* for any exhaustive vendor-published overlay allowlist.

### Estimates
- **Risk ranking for external non-injecting tools** (assuming zero hooks, zero game-memory reads, zero file edits): Lowest across VAC and BattlEye/EAC; still warrants strict fail-closed handling on Vanguard, Ricochet, EA Javelin, and ACE because vendor detection heuristics are closed-source and can change without notice.

### Opinions
- GPB must treat **all** kernel-level and proprietary anti-cheats (plus *any* unrecognized online multiplayer title) with the same conservative policy: **no injection, no hooking, no game-file mutation, no memory access.** Never assume a game is "probably fine" just because another game using the same anti-cheat vendor tolerated a tool.

---

## 3. Interaction Analysis: Techniques vs. Anti-Cheat Systems

### 3.1 Overlays: Graphics API Hooks vs. External Windows vs. Signed Overlays

**Facts:**
- **In-process DXGI/Vulkan/OpenGL hooks** (used by RTSS, Special K, ReShade, older capture hooks): Inject DLLs (e.g., `dxgi.dll`, `RTSSHooks64.dll`) or graphics layers directly into the game process to intercept `Present` / swapchain calls.
  - **Special K:** Maintainers warn never to use Special K in multiplayer games with active, non-disablable anti-cheat suites (EAC, BattlEye, Ricochet, Vanguard), noting injection resembles cheat mechanics and risks blocks or ban waves.
  - **RTSS (RivaTuner Statistics Server):** Relies on signed stable builds (`RTSSHooks*.dll`) for compatibility with EAC/BattlEye; unsigned beta builds frequently trigger launch blocks. RTSS exposes an application-profile "Stealth Mode" to reduce hook footprint—however, attempting to disguise hooks against Vanguard or strict anti-cheats is high-risk and outside GPB's safety policy.
  - **CS2 Trusted Mode (VAC):** Blocks injected overlays by default unless `-allow_third_party_software` is set *and* the DLL is digitally signed.
- **Passive OS telemetry / external composited overlays:** Intel's open-source **PresentMon** consumes public **Event Tracing for Windows (ETW)** graphics events from an independent background service without injecting DLLs into the game process.
- **SteamOS / Gamescope:** On SteamOS, `mangoapp` integrates directly with the `gamescope` micro-compositor (`gamescope --mangoapp -- %command%`) rather than injecting via `LD_PRELOAD` or standard Vulkan layer wrappers into the game process.

**Estimates:**
- External OS-composited transparent click-through windows (`WS_EX_TOPMOST | WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE` on Windows; AppKit/Metal overlay panels on macOS; Wayland layer-shell or Gamescope compositor surfaces on Linux) add minor compositor overhead (~0.1–0.5 ms depending on hardware and composition path; unverified exact number for GPB until benchmarked) and generally work only in **borderless windowed / windowed** modes—not legacy Exclusive Fullscreen (FSE).

**Opinions:**
- **GPB must NOT use DLL injection or swapchain hooking for its default HUD/overlay.** Use ETW/PresentMon-style passive metrics + external OS-composited click-through window (Tier 2), or `mangoapp`/Gamescope on SteamOS, or Apple's native Metal Performance HUD on macOS.
- **Never set `SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE)`** or similar anti-capture/evasion flags on GPB overlays: anti-cheat and proctoring heuristics can view capture-exclusion overlays as deceptive/ESP-like behavior.

### 3.2 DLL / Dylib Injection & Dynamic Linker Overrides

**Facts:**
- **Windows:** Classic injection (`CreateRemoteThread`, `NtCreateThreadEx`, `SetWindowsHookEx`, proxy DLLs such as `dxgi.dll`/`d3d11.dll`/`version.dll`) is blocked or flagged by Vanguard, Ricochet, EA Javelin, ACE, EAC, BattlEye, and CS2 Trusted Mode (VAC).
- **Linux / Proton:** `LD_PRELOAD` and `WINEDLLOVERRIDES` modify process libraries at load time. Even on Proton games with opt-in EAC/BattlEye, forcing unauthorized Windows hooks into the Wine prefix risks crashes, kicks, or flags.
- **macOS:** **System Integrity Protection (SIP)** protects Apple system paths and processes. **Hardened Runtime** (mandatory for notarization) enforces **Library Validation**, blocking unsigned or differently-signed Team ID `.dylib` loads and stripping environment variables like `DYLD_INSERT_LIBRARIES` unless the *target app itself* explicitly ships opt-out entitlements (`com.apple.security.cs.disable-library-validation` or `com.apple.security.cs.allow-dyld-environment-variables`).

**Opinions:**
- GPB must **never** perform DLL injection, proxy-DLL placement, `CreateRemoteThread`, `LD_PRELOAD` injection, or `DYLD_INSERT_LIBRARIES` injection on any game process. On macOS, GPB itself must keep Hardened Runtime and Library Validation enabled.

### 3.3 Vulkan Implicit vs. Explicit Layers

**Facts:**
- The Vulkan loader supports **implicit layers** (registered system-wide via Windows Registry or Linux JSON paths and loaded *automatically* into every Vulkan application) and **explicit layers** (loaded only when explicitly requested by the application or user environment variable).
- Common tools use Vulkan layers: **MangoHud** (`VK_LAYER_MANGOHUD_overlay`) and **OBS Studio** (`VK_LAYER_OBS_HOOK` / `obs-vkcapture`).
- Anti-cheat systems monitor Vulkan swapchain/API layers because unauthorized layers can intercept rendering state. Global implicit layers (from overlays, capture tools, or leftover utilities) are a frequent source of crashes or blocks in anti-cheat-protected Vulkan titles.

**Opinions:**
- **Never register a global implicit Vulkan layer** during GPB installation. Doing so silently inserts GPB into every Vulkan game on the system—including anti-cheat-protected titles and unrelated apps—violating both anti-cheat safety and GPB's clean-uninstall guarantees.
- Any Vulkan layer usage (e.g., MangoHud on Linux) must be **strictly explicit, per-game, opt-in**, and **disabled automatically** when anti-cheat is detected unless the platform provides a compositor-native path (`mangoapp` in Gamescope).

### 3.4 GPU Driver Overrides — Case Study: AMD Anti-Lag+ / CS2 VAC Ban Incident (October 2023)

**Facts:**
1. **Trigger:** In October 2023, AMD released **Adrenalin Edition 23.10.1**, enabling **Anti-Lag+** (a low-latency feature for RX 7000-series GPUs) in *Counter-Strike 2*.
2. **Root Cause:** Unlike developer-integrated SDKs, Anti-Lag+ reduced latency by **detouring (intercepting and redirecting) game engine DLL functions directly inside the game's execution memory**.
3. **Outcome:** Valve Anti-Cheat (VAC) detected engine DLL tampering and issued automated VAC bans to legitimate AMD players (reports also noted anti-cheat triggers in *Apex Legends*).
4. **Valve's Public Warning:** Via the official Counter-Strike X account, Valve stated:
   > *"AMD's latest driver has made their 'Anti-Lag/+' feature available for CS2, which is implemented by detouring engine dll functions. If you are an AMD customer and play CS2, DO NOT ENABLE ANTI-LAG/+; any tampering with CS code will result in a VAC ban. Once AMD ships an update we can do the work of identifying affected users and reversing their ban."*
5. **Remediation:** AMD pulled `23.10.1` and released hotfix **`23.10.2`**, completely disabling Anti-Lag+ across supported games. Valve subsequently identified affected accounts and reversed the bans.
6. **Architectural Lesson — Anti-Lag 2:** AMD replaced the detouring approach with **Anti-Lag 2**, debuting in *Counter-Strike 2* as a technical preview on **May 23, 2024** (Adrenalin `24.5.1` preview), entering production with Adrenalin **`24.6.1`** (late June 2024), and releasing the **Anti-Lag 2 SDK** on GitHub/GPUOpen later in 2024 for native, developer-cooperated integration.

**Opinions:**
- **Core lesson for GPB:** *Code signing and vendor reputation do not make in-process code detouring safe.* Even AMD's own signed GPU driver triggered VAC bans when it detoured game code without engine cooperation. GPB must **never** enable undocumented driver override flags, detour engine functions, or encourage driver-level injection features in multiplayer games. Low-latency modes should only be toggled when they are **in-game/native SDK features** (NVIDIA Reflex, AMD Anti-Lag 2, Intel XeLL) or documented, non-detouring OS/driver frame-queue settings.

### 3.5 Memory Reading and Writing

**Facts:**
- Windows API `PROCESS_VM_READ` (`0x0010`) grants permission for `ReadProcessMemory`; `PROCESS_VM_WRITE` / `PROCESS_VM_OPERATION` grant modification rights.
- Kernel anti-cheat drivers aggressively strip these rights via `ObRegisterCallbacks` and flag external memory scanners, debuggers, or trainers running alongside protected games.

**Opinions:**
- **Absolute ban:** GPB must never read or write any game process's virtual memory—not even "read-only" for FPS/position/FOV tweaks or telemetry.

### 3.6 Shader, Texture, and Upscaler DLL Replacement

**Facts:**
- **ReShade / shader injection:** Depth-buffer access and shader injection resemble wallhack/visibility cheats; ReShade and multiple publishers warn against using shader injection in online multiplayer games with anti-cheat.
- **Texture / asset mods:** Violate file-integrity checks in EAC, BattlEye, Vanguard, Ricochet, and EA Javelin; typically cause kicks, launch blocks, or bans.
- **DLSS / upscaler DLL swapping (e.g., replacing `nvngx_dlss.dll`):** Although official NVIDIA DLSS DLLs are digitally signed by NVIDIA, swapping files inside a game directory changes the game's file hashes. No anti-cheat vendor publishes a blanket guarantee allowing third-party file replacement in multiplayer titles:
  - *EAC / BattlEye:* Community reports show mixed behavior—often allowed or blocked by checksum error, but **non-zero risk** depending on publisher policy (e.g., strict competitive shooters).
  - *Riot Vanguard / strict competitive anti-cheats:* High risk; do not modify any files in the installation directory.

**Opinions:**
- GPB must classify **all** game-directory file replacements (upscaler DLL swaps, config-file edits outside official user-settings paths, texture packs, shader installers) as **Tier 3 only**, hard-blocked whenever anti-cheat is detected or game status is unknown. Where allowed (verified offline/single-player games), GPB must take a SHA-256-verified backup of the original file before swapping and support one-click restore.

### 3.7 External Process Priority & Affinity Calls (`OpenProcess` Flags)

**Facts:**
- Modifying a game process's CPU priority (`SetPriorityClass`) or CPU affinity mask (`SetProcessAffinityMask`) on Windows requires opening a handle with **`PROCESS_SET_INFORMATION` (`0x0200`)**—*not* `PROCESS_VM_READ` (`0x0010`) or `PROCESS_ALL_ACCESS`.
- Kernel-mode anti-cheats register **`ObRegisterCallbacks`** pre-operation hooks on process/thread handle creation and duplication. On protected games, they routinely strip `PROCESS_SET_INFORMATION`, `PROCESS_VM_READ`, and other rights—causing `SetPriorityClass` / `SetProcessAffinityMask` calls from external tools (including Process Lasso or Task Manager) to fail with **`ERROR_ACCESS_DENIED` (code 5)**.
- Windows **Protected Processes** also disallow both `PROCESS_SET_INFORMATION` and `PROCESS_VM_READ` from ordinary user processes by OS design.

**Opinions:**
- When GPB applies opt-in priority/affinity tuning (Tier 1) to unprotected or cooperative titles:
  1. Request the **minimum possible access mask** (`PROCESS_SET_INFORMATION | PROCESS_QUERY_LIMITED_INFORMATION`), **never** `PROCESS_ALL_ACCESS` and **never** `PROCESS_VM_READ`.
  2. Treat `ERROR_ACCESS_DENIED` as a **normal, expected, non-error boundary**: log it once ("Priority/affinity restricted by process protection"), never retry in a tight loop, never attempt elevated bypasses, never use a kernel driver to override handle stripping, and fall back cleanly to Tier 0/1 OS-level scheduling (e.g., power plan, *non-game* background app throttling—strictly on user-allowlisted apps, never system/unknown processes).

### 3.8 Linux / Proton Anti-Cheat Compatibility & Windows Kernel Policy Shift

**Facts:**
- **Linux / Proton split:** Community tracker **Are We Anti-Cheat Yet?** (MIT-licensed repository at `AreWeAntiCheatYet/AreWeAntiCheatYet`) categorizes anti-cheat titles into *Supported*, *Running*, *Broken*, *Denied*, and *Planned*. Roughly **40%–45%** of tracked multiplayer titles are categorized as working/running on Linux/Proton, while the majority remain Broken or Denied.
- **High-profile 2024–2026 changes:**
  - *GTA Online* (Sept 17, 2024): Added BattlEye **without** enabling Steam Deck/Linux support.
  - *Apex Legends* (Oct 2024): EA/Respawn dropped Linux/Proton access citing cheating vectors and disproportionate maintenance cost; later migrated from EAC to EA Javelin on Sept 29, 2026.
  - *Fortnite* (Feb 7, 2022): Excluded from Steam Deck despite Epic owning EAC.
  - *Steam Linux market share:* Passed **4%** in Steam Hardware Surveys (exact monthly figure varies; verify at survey time).
- **Windows Kernel Security Context (2024–2026):** Following the July 2024 CrowdStrike outage, Microsoft held the September 2024 Windows Endpoint Security Ecosystem Summit and developed the **Windows Endpoint Security Platform (WESP)**—entering private preview at **Ignite 2025 (Nov 18, 2025)** and reaching general availability at **Ignite 2026 (Nov 16–17, 2026)**. **Crucial distinction:** WESP targets **endpoint security/antivirus (AV/EDR)** vendors to move them out of kernel mode; Microsoft has **not** banned or migrated game anti-cheat drivers to user mode as of 2026-12-29.

**Estimates:**
- **Outlook:** Over the next 1–3 years (2027–2029), Windows kernel driver signing/HVCI scrutiny will likely keep tightening, making a custom GPB kernel driver increasingly costly, risky, and fragile—reinforcing the advantage of a purely user-mode GPB design.

**Opinions:**
- On Linux/SteamOS, GPB should never attempt to "fix," spoof, or wrap anti-cheat runtimes. If a game is marked `Denied` or `Broken` in AreWeAntiCheatYet, GPB should simply display that factual status with a link to the tracker and stay strictly in Tier 0 (advisory).

---

## 4. Safe Non-Invasive Design Architecture (Capability Tiers)

### Opinions (Recommended GPB Architecture)

GPB enforces **fail-closed capability tiers**. Every game profile starts at the lowest safe tier and unlocks higher tiers **only** when platform, anti-cheat status, and explicit user consent allow it.

| Tier | Name | Allowed Mechanisms | Anti-Cheat Protected Games? | Unknown Multiplayer Games? | Verified Single-Player / Offline Games? |
|---|---|---|---|---|---|
| **Tier 0** | **Read-Only & Advisory** | Passive OS/hardware telemetry (Windows ETW/PresentMon-style, Linux `/proc` & `sysfs`, macOS `powermetrics`/Instruments-style APIs), game-compatibility status lookup, in-game graphics setting recommendations, config-health checks. Zero writes, zero target-process handles. | **ALLOWED** (default) | **ALLOWED** (default) | **ALLOWED** |
| **Tier 1** | **OS, Scheduler & Power** | Transactional OS power plan / EPP tuning, OS Game Mode toggle, Linux `gamemode`/power-profile switching, optional GPU power-limit profile via official signed vendor API (with revert), pausing *explicitly user-allowlisted* non-system background apps (e.g., browsers/sync clients—never unknown/system processes), optional `PROCESS_SET_INFORMATION` priority/affinity *only* where permitted (graceful skip on `ERROR_ACCESS_DENIED`). | **ALLOWED (subset)** — OS-level only; skip `OpenProcess` calls on protected titles if denied or flagged strict. | **ALLOWED (subset)** — OS-level only. | **ALLOWED** |
| **Tier 2** | **External Compositor & Signed Non-Detouring APIs** | External OS-composited click-through overlay window (no DXGI/Vulkan hook, no `WDA_EXCLUDEFROMCAPTURE`), SteamOS `gamescope --mangoapp`, macOS native Metal Performance HUD, official documented vendor API readouts (NVAPI/ADL/IGCL read-only telemetry). | **CONDITIONAL** — External OS window & native compositor HUDs only; no graphics API hooks, no driver detours. | **CONDITIONAL** — Same as protected. | **ALLOWED** |
| **Tier 3** | **Opt-In Game-Layer Features** | Game-directory changes or explicit rendering layers *only* with per-game user acknowledgement + SHA-256 backup: e.g., explicit Vulkan layer (MangoHud on Linux), official-signed upscaler DLL update (DLSS/FSR/XeSS), user-config `.ini`/`.json` optimization edits. **Still excludes** memory patching, arbitrary DLL injection, and anti-cheat-bypass hooks. | **HARD-BLOCKED** | **HARD-BLOCKED** | **ALLOWED** (explicit per-game opt-in + backup + one-click revert) |

### Explicit Non-Features (Forbidden at ALL Tiers)
1. Custom GPB kernel driver (`.sys`, `.ko`, kext).
2. In-process DLL / `.so` / `.dylib` injection (`CreateRemoteThread`, proxy DLLs, `LD_PRELOAD`, `DYLD_INSERT_LIBRARIES`).
3. Graphics API detouring or global implicit Vulkan layers.
4. Reading or writing game virtual memory (`ReadProcessMemory`, `WriteProcessMemory`, `ptrace`, `task_for_pid`).
5. Modifying anti-cheat binaries, drivers, services, registry keys, or network traffic.
6. Auto-killing unknown, system, launcher, or security processes.
7. Overclocking/voltage/BIOS/fan edits without explicit hardware-safe bounds and revert (better left out of core GPB altogether or strictly advisory).

---

## 5. Anti-Cheat Detection Without Probing or Evading

### Opinions (Allowed vs. Forbidden Detection Signals)

**Principle:** GPB detects whether a game *likely uses anti-cheat* solely to **protect the player by turning features OFF** (fail-safe downgrade)—never to hide from or manipulate the anti-cheat.

#### Allowed Passive Signals (Static & Non-Invasive)
1. **Static local compatibility database:** A bundled snapshot of **AreWeAntiCheatYet** (`games.json`, MIT license) and optional publisher-confirmed tags (with *optional, opt-in* manual refresh—never forced background polling). Cross-referenced by Steam App ID / executable metadata only.
2. **Static game-directory / install-manifest metadata:** Read-only check for shipped launcher metadata or companion installer directories inside the game's own folder (e.g., standard presence of `EasyAntiCheat/`, `BattlEye/`, `PunkBuster/` manifest/config entries or store-declared anti-cheat tags). **Read-only filesystem `stat()` only—do not hash/parse/open driver internals or attach to running anti-cheat binaries.**
3. **Read-only OS service/install metadata (optional):** Checking installed-program registry metadata (e.g., uninstall entries indicating Vanguard/EA Javelin presence) without opening handles to active anti-cheat services or drivers.
4. **Explicit user profile toggle:** Per-game dropdown allowing the user to mark any game as **Protected (Tier 0/1)**, **Online/Unknown (Tier 0/1)**, or **Offline Single-Player (up to Tier 3 eligible)**.

#### Forbidden Active Probing (Never Implement)
- Opening process handles to `vgk.sys`, `vgc.exe`, `BEService`, `EasyAntiCheat*`, `EAAntiCheat*`, or other anti-cheat processes.
- Enumerating loaded kernel drivers/modules or scanning driver signatures in memory.
- Injecting probes, testing whether `ObRegisterCallbacks` strips handles on a live protected game, or checking debugger/VM flags.
- Attempting to mask GPB's process name, window title, certificate, or command line.

#### Fail-Safe Automatic Downgrade Rule
```text
IF (game matches static anti-cheat DB == true)
   OR (static install-manifest indicates anti-cheat == true)
   OR (user marked game == "Protected / Online")
   OR (game status == "Unknown" AND executable is not explicitly user-marked "Offline Single-Player")
THEN
   cap capability_tier = min(requested_tier, Tier 1)
   block Tier 3 game-layer features completely
   disable any explicit Vulkan layer injection
   use Tier 2 external/compositor overlay ONLY if user enabled it
   display clear UI badge explaining why features were auto-disabled
```

*Note:* If the user manually selects "Offline Single-Player" for a game that **also** matches a known anti-cheat database entry, GPB should still **hard-block** Tier 3 by default and show a plain-English warning explaining the ban risk—never silently override a known anti-cheat match.

---

## 6. Transactional Revert & Snapshot System

### Opinions (Required Engineering Design)

Every state-changing operation GPB performs (Tier 1 OS settings, optional vendor GPU power limit, Tier 3 single-player file backups) must pass through a **transactional snapshot-and-revert engine**:

1. **Atomic Pre-Change Snapshot**
   - Before modifying *any* setting or file, capture the exact prior value (e.g., active Windows Power Plan GUID, specific registry key value + type, Linux `sysctl`/power-profile state, GPU power limit in Watts via official vendor API, original file copy + SHA-256 hash).
   - Write snapshots to local storage using **write-to-temp-file → `fsync`/flush → atomic rename** so a power loss never corrupts the backup.
2. **Append-Only Intent / Rollback Journal**
   - Maintain a local SQLite (WAL mode) or line-delimited JSON transaction log with states: `PENDING` → `APPLIED` → `REVERTED` (plus `FAILED_SKIPPED` when, e.g., `ERROR_ACCESS_DENIED` occurs).
   - Record timestamp, setting key, platform, prior value, new value, owning session/game ID, and checksum.
   - **Idempotency:** Applying or reverting the same transaction twice must leave the system in the exact prior state.
3. **Crash Recovery & Watchdog Auto-Revert**
   - **Prefer ephemeral session-scoped changes** over persistent OS edits whenever possible (e.g., OS power-request APIs or in-session `gamemode` requests that the OS automatically releases if the process exits unexpectedly).
   - For persistent settings (power plan GUID, optional registry/sysctl tweaks, file backups), run a **minimal session-exit hook** plus a **next-launch dirty-journal detector**: if GPB starts and finds any transaction stuck in `PENDING` or `APPLIED` with no active game session, immediately prompt (or auto-revert per user preference) back to the snapshot before applying anything new.
   - **No hidden watchdog daemons:** Any optional exit-helper runs *only* for the duration of an active game session and terminates immediately after reverting changes.
4. **Visible One-Click Revert UI & CLI**
   - Expose a persistent, prominent **"Revert All Changes"** button in the main GPB window (plus per-setting undo and `gpb revert --all` CLI command).
   - Display a transparent diff view showing *every* currently modified OS/game setting, its original value, its active value, and whether revert requires elevation.
5. **No Silent Persistence**
   - Zero auto-start Run keys, scheduled tasks, launchd agents, or systemd user units unless the user **explicitly opts in** ("Start GPB with OS").
   - Default behavior: GPB runs only while open (or for the active game session) and leaves the OS in its exact pre-GPB state upon closing.

### Estimates
- Snapshot + journal disk footprint for typical user profiles (dozens of games, a handful of config backups): **< 5 MB** excluding optional upscaler DLL backups (which vary ~20–100 MB per backed-up DLL version if enabled in Tier 3).

---

## 7. Privacy, Zero-Telemetry & Code Signing Requirements

### 7.1 Privacy & Zero-Telemetry Design (Opinions)
- **Local-only storage:** Store config, compatibility DB cache, and rollback journals strictly inside standard per-user directories:
  - Windows: `%LOCALAPPDATA%\GPB\`
  - Linux: `$XDG_STATE_HOME/gpb/` and `$XDG_CONFIG_HOME/gpb/`
  - macOS: `~/Library/Application Support/GPB/`
- **Zero network calls by default:** No analytics, no telemetry, no usage beacons, no automatic crash uploads, no IP/HWID fingerprinting, and no phone-home licensing checks.
- **Explicit opt-in for updates / DB refresh:** If GPB ever adds update checking or AreWeAntiCheatYet `games.json` refreshes, gate them behind an explicit off-by-default toggle (or manual "Check Now" button), perform plain HTTPS downloads verified with SHA-256 checksums/signatures, and transmit zero user/system identifiers.
- **No hidden daemons:** No background services left running after exit.
- **Clean Uninstall Contract:** Running the uninstaller must:
  1. Execute `gpb revert --all` to restore every snapshotted OS and game setting to its original state.
  2. Remove GPB binaries, shortcuts, and any user-enabled auto-start entry.
  3. Confirm zero orphaned drivers, services, scheduled tasks, registry hooks, or implicit Vulkan layers remain.
  4. Prompt whether to remove or retain exported user profiles/logs.

### 7.2 Code Signing & Distribution Trust Requirements (Facts + Opinions)

**Facts:**
- **Windows — Authenticode & SmartScreen:**
  - Microsoft's **Trusted Root Program** policy update removed EV Code Signing OIDs from existing roots starting in **August 2024**; EV certificates **no longer grant instant SmartScreen reputation bypass**. Both OV and EV signed binaries must build download reputation organically over time.
  - **Azure Artifact Signing** (formerly *Trusted Signing*, previously *Azure Code Signing*) provides managed cloud HSM-backed code signing (FIPS 140-3 Level 3) with CI/CD integration (GitHub Actions / Azure DevOps) and no physical USB dongle requirement (availability depends on regional/identity eligibility).
  - Exact public announcement date of Microsoft's rename from *Trusted Signing* to *Artifact Signing*: *Could not find verified source*.
- **macOS — Developer ID, Hardened Runtime & Notarization:**
  - Software distributed outside the Mac App Store must be signed with an Apple **Developer ID Application** (or **Developer ID Installer**) certificate, built with **Hardened Runtime** enabled, submitted to Apple's notary service (`xcrun notarytool`), and **stapled** (`xcrun stapler`) so Gatekeeper allows execution offline and online.
  - Disabling Library Validation (`com.apple.security.cs.disable-library-validation`) invites extra Gatekeeper scrutiny and widens injection attack surface.

**Opinions:**
- **Windows:** Sign every `.exe`, `.dll`, and installer with **Authenticode + RFC 3161 timestamping** via Azure Artifact Signing (or a reputable CA). Staying strictly user-mode avoids expensive WHQL/EV kernel driver attestation signing entirely. Expect initial SmartScreen warnings until organic download reputation builds; publish SHA-256 hashes and reproducible build instructions alongside releases.
- **macOS:** Sign with Developer ID, keep **Hardened Runtime + Library Validation ON** (no `disable-library-validation`, no `allow-dyld-environment-variables`), notarize, and staple every release build.
- **Linux:** Publish signed distro packages / Flatpak / AppImage with GPG or Sigstore signatures and SHA-256 manifests.

---

## 8. Verified Sources & References

All sources below were verified via web search on **2026-12-29**.

### Official Anti-Cheat & Platform Vendor Documentation
1. **BattlEye Support FAQ** (overlays, ReShade, bans vs. developer blocks): https://www.battleye.com/support/faq/ (accessed 2026-12-29)
2. **Valve Steam Support — Counter-Strike Trusted Mode & `-allow_third_party_software`**: https://help.steampowered.com/en/faqs/view/09A0-4879-4353-EF95 (accessed 2026-12-29)
3. **Valve Steamworks — Proton / Steam Deck Documentation**: https://partner.steamgames.com/doc/steamhardware/proton (accessed 2026-12-29)
4. **Epic Online Services — Anti-Cheat Documentation & Interfaces**: https://dev.epicgames.com/docs/game-services/anti-cheat and https://dev.epicgames.com/docs/game-services/anti-cheat/anti-cheat-interfaces (accessed 2026-12-29)
5. **Riot Games — Dev Blog: Vanguard x LoL** (boot-time kernel architecture, Linux/TPM/Secure Boot rationale): https://www.leagueoflegends.com/en-us/news/dev/dev-vanguard-x-lol/ (accessed 2026-12-29)
6. **Activision Support — RICOCHET Anti-Cheat Initiative**: https://support.activision.com/articles/ricochet-anti-cheat-initiative (accessed 2026-12-29)
7. **EA — Apex Legends Migration to EA Javelin Anticheat** (announced Sept 24, 2026; effective Sept 29, 2026): https://www.ea.com/games/apex-legends/news/ea-javelin-anticheat-apex-legends (accessed 2026-12-29)
8. **EA — Battlefield 6 Secure Boot Information** (policy update Aug 4, 2025): https://www.ea.com/en/games/battlefield/battlefield-6/news/secure-boot-information (accessed 2026-12-29)
9. **EA Help — EA Javelin Anticheat Troubleshooting**: https://help.ea.com/help/pc/ea-javelin-anticheat-troubleshooting/ (accessed 2026-12-29)
10. **Rockstar Games Support — Grand Theft Auto Online BattlEye FAQ** (Sept 2024; Steam Deck not supported for GTA Online): https://support.rockstargames.com/articles/33490543992467/Grand-Theft-Auto-Online-BattlEye-FAQ (accessed 2026-12-29)
11. **Even Balance — PunkBuster Official Site**: https://www.evenbalance.com (accessed 2026-12-29)

### Graphics, Monitoring & OS Security APIs
12. **Intel PresentMon (GitHub — ETW-based, no DLL injection)**: https://github.com/GameTechDev/PresentMon (accessed 2026-12-29)
13. **AMD GPUOpen — Anti-Lag 2 SDK (GitHub)**: https://github.com/GPUOpen-LibrariesAndSDKs/AntiLag2-SDK (accessed 2026-12-29)
14. **MangoHud (GitHub — Vulkan/OpenGL layer & Gamescope `mangoapp`)**: https://github.com/flightlessmango/MangoHud (accessed 2026-12-29)
15. **Microsoft Learn — Process Security and Access Rights** (`PROCESS_SET_INFORMATION`, `PROCESS_VM_READ`, Protected Processes): https://learn.microsoft.com/en-us/windows/win32/procthread/process-security-and-access-rights (accessed 2026-12-29)
16. **Microsoft Learn — `ObRegisterCallbacks` WDM DDI**: https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/wdm/nf-wdm-obregistercallbacks (accessed 2026-12-29)
17. **Microsoft Learn — Trusted Root Program Requirements** (Aug 2024 EV Code Signing OID removal): https://learn.microsoft.com/en-us/security/trusted-root/program-requirements (accessed 2026-12-29)
18. **Microsoft Learn — Azure Artifact Signing**: https://learn.microsoft.com/en-us/azure/artifact-signing/ (accessed 2026-12-29)
19. **Apple Developer — Notarizing macOS Software Before Distribution**: https://developer.apple.com/documentation/security/notarizing_macos_software_before_distribution (accessed 2026-12-29)
20. **Apple Developer — Hardened Runtime**: https://developer.apple.com/documentation/security/hardened_runtime (accessed 2026-12-29)
21. **Apple Developer — Configuring the Hardened Runtime**: https://developer.apple.com/documentation/security/hardened_runtime/configuring_the_hardened_runtime (accessed 2026-12-29)
22. **Apple Developer — Resolving Common Notarization Issues**: https://developer.apple.com/documentation/security/notarizing_macos_software_before_distribution/resolving_common_notarization_issues (accessed 2026-12-29)

### Compatibility Trackers & Reputable Journalism
23. **Are We Anti-Cheat Yet? (Site & MIT-licensed GitHub Repository)**: https://areweanticheatyet.com and https://github.com/AreWeAntiCheatYet/AreWeAntiCheatYet (accessed 2026-12-29)
24. **GamingOnLinux — Anti-Cheat Tracker**: https://www.gamingonlinux.com/anticheat/ (accessed 2026-12-29)
25. **PC Gamer — Valve warns Counter-Strike 2 players AMD Anti-Lag+ triggers VAC bans** (Oct 2023): https://www.pcgamer.com/valve-warns-counter-strike-2-players-use-amds-anti-lag-feature-get-banned/ (accessed 2026-12-29)

### Verified Events Without Direct Canonical URL Recorded Here
*(Exact facts verified across multiple search results; specific canonical URL slugs were not copied without direct anchor verification to prevent broken links.)*
- **League of Legends Patch 14.9** (Vanguard deployed May 1, 2024; DirectX 9 deprecated) — reported via Riot Patch 14.9 Notes (`leagueoflegends.com`).
- **Epic Games CEO Tim Sweeney on *Fortnite* & Steam Deck** (Feb 7, 2022, X/Twitter; cited by PC Gamer & PCMag).
- **EA *Apex Legends* Linux Support Drop** (Oct 2024, EA developer update).
- **EA Anticheat → EA Javelin Anticheat Rename** (April 2025; covered by GamingOnLinux).
- **AMD Anti-Lag 2 Timeline** (May 23, 2024 CS2 preview with Adrenalin `24.5.1`; late June 2024 production `24.6.1`).
- **Microsoft Windows Endpoint Security Platform (WESP)** (Ignite 2025 Nov 18, 2025 private preview; Ignite 2026 Nov 16–17, 2026 GA — targets AV/EDR, not game anti-cheat).
- **Tencent Anti-Cheat Expert (ACE)** (Ring 0 driver, HWID bans, largely blocked on desktop Linux; per-title entries tracked on AreWeAntiCheatYet).

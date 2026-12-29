// SPDX-License-Identifier: Apache-2.0

//! Pure domain types for Frameline.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Fail-closed capability ceiling. Higher tiers strictly require explicit gates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum CapabilityTier {
    /// Telemetry, compatibility lookup, and read-only conflict advice only.
    #[serde(alias = "tier0_read_only", alias = "tier0")]
    Tier0ReadOnly = 0,
    /// Transactional OS power plan, governor, EcoQoS (non-game), CPU Sets, bounded TDP clamp.
    #[serde(alias = "tier1_os_scheduler_power", alias = "tier1")]
    Tier1OsSchedulerPower = 1,
    /// External OS click-through window, `gamescope --mangoapp`, or Apple Metal HUD.
    #[serde(alias = "tier2_external_overlay", alias = "tier2")]
    Tier2ExternalOverlay = 2,
    /// Single-player-only opt-in explicit Vulkan layer and backed-up `.ini` edits.
    #[serde(alias = "tier3_opt_in_game_layer", alias = "tier3")]
    Tier3OptInGameLayer = 3,
}

impl CapabilityTier {
    /// Human-readable tier label.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Tier0ReadOnly => "Tier 0 (Read-Only)",
            Self::Tier1OsSchedulerPower => "Tier 1 (OS Scheduler & Power)",
            Self::Tier2ExternalOverlay => "Tier 2 (External Overlay)",
            Self::Tier3OptInGameLayer => "Tier 3 (Opt-In Game Layer)",
        }
    }
}

/// Process priority classes allowed by Frameline.
///
/// `REALTIME_PRIORITY_CLASS` is intentionally absent to prevent OS starvation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PriorityClass {
    Idle,
    BelowNormal,
    Normal,
    AboveNormal,
    High,
}

/// Typed Linux `ioprio` level.
///
/// Wrapping this in `Option<IoPrioLevel>` inside [`SettingTarget::LinuxIoPriority`] prevents
/// clamping `IOPRIO_DONT_SET` (`-2`) to `0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "class", content = "level", rename_all = "snake_case")]
pub enum IoPrioLevel {
    Idle,
    BestEffort(u8),
}

impl IoPrioLevel {
    /// Validates a `best_effort` priority in the Linux range `0..=7`.
    pub const fn best_effort(level: u8) -> Option<Self> {
        if level <= 7 {
            Some(Self::BestEffort(level))
        } else {
            None
        }
    }
}

/// Per-executable GPU preference (`UserGpuPreferences` on Windows, `PRIME` on Linux).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GpuPref {
    #[serde(alias = "system")]
    SystemDefault,
    #[serde(alias = "igpu")]
    PowerSaving,
    #[serde(alias = "discrete")]
    HighPerformance,
}

/// Process identity pairing PID with OS process start timestamp to defeat PID recycling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ProcessIdentity {
    pub pid: u32,
    pub start_time_ns: u64,
}

/// Opaque session identifier (e.g., UUIDv7 string).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SessionId(pub String);

impl SessionId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Stable identifier for reading/comparing an OS setting or managed file without a target value.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SettingKey {
    PowerSchemeGuid,
    LinuxPlatformProfile,
    LinuxCpuGovernor,
    LinuxSplitLockMitigate,
    LinuxIoPriority { pid: u32, start_time_ns: u64 },
    ProcessPriority { pid: u32, start_time_ns: u64 },
    ProcessCpuSets { pid: u32, start_time_ns: u64 },
    BackgroundEcoQos { pid: u32, start_time_ns: u64 },
    GpuPowerLimitMw { pci_bdf: String, driver_hash: String },
    WindowsGpuPreference { exe_path: PathBuf },
    MacDisplayMode { display_id: u32 },
    ManagedFile { path: PathBuf },
}

/// Normalized value returned by `PlatformAdapter::read_setting` and recorded in `tx_journal`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum SettingValue {
    PowerSchemeGuid(String),
    LinuxPlatformProfile(String),
    LinuxCpuGovernor(String),
    /// `true` means split-lock mitigation is disabled (sysctl value `"0"`).
    /// `false` means split-lock mitigation is enabled (sysctl value `"1"`).
    LinuxSplitLockMitigateDisabled(bool),
    LinuxIoPriority(Option<IoPrioLevel>),
    ProcessPriority(PriorityClass),
    ProcessCpuSets(Vec<u32>),
    BackgroundEcoQos(bool),
    GpuPowerLimitMw(u32),
    WindowsGpuPreference(GpuPref),
    MacDisplayMode(String),
    FileSha256([u8; 32]),
}

/// Typed, unambiguous setting mutation target.
///
/// Prevents compile-time bugs such as echoing the initial `split_lock_mitigate` value or
/// clamping `IOPRIO_DONT_SET` (`-2`) to `0`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum SettingTarget {
    PowerSchemeGuid(String),
    LinuxPlatformProfile(String),
    LinuxCpuGovernor(String),
    /// `true` writes `"0"` (disable split-lock mitigation); `false` writes `"1"`.
    LinuxSplitLockMitigate(bool),
    /// `None` leaves the process's I/O priority completely untouched.
    /// Note: kept verbatim per `design.md` §4; `key()` uses `(pid: 0, start_time_ns: 0)` for the
    /// active game slot.
    LinuxIoPriority(Option<IoPrioLevel>),
    ProcessPriority {
        pid: u32,
        start_time_ns: u64,
        class: PriorityClass,
    },
    ProcessCpuSets {
        pid: u32,
        start_time_ns: u64,
        set_ids: Vec<u32>,
    },
    BackgroundEcoQos {
        pid: u32,
        start_time_ns: u64,
        enabled: bool,
    },
    GpuPowerLimitMw {
        pci_bdf: String,
        driver_hash: String,
        limit_mw: u32,
    },
    WindowsGpuPreference {
        exe_path: PathBuf,
        pref: GpuPref,
    },
    MacDisplayMode {
        display_id: u32,
        mode_token: String,
    },
    ManagedFileReplace {
        path: PathBuf,
        original_sha256: [u8; 32],
        new_bytes_ref: PathBuf,
    },
}

impl SettingTarget {
    /// Derives the lookup key for baseline capture and drift verification.
    pub fn key(&self) -> SettingKey {
        match self {
            Self::PowerSchemeGuid(_) => SettingKey::PowerSchemeGuid,
            Self::LinuxPlatformProfile(_) => SettingKey::LinuxPlatformProfile,
            Self::LinuxCpuGovernor(_) => SettingKey::LinuxCpuGovernor,
            Self::LinuxSplitLockMitigate(_) => SettingKey::LinuxSplitLockMitigate,
            Self::LinuxIoPriority(_) => SettingKey::LinuxIoPriority {
                pid: 0,
                start_time_ns: 0,
            },
            Self::ProcessPriority {
                pid, start_time_ns, ..
            } => SettingKey::ProcessPriority {
                pid: *pid,
                start_time_ns: *start_time_ns,
            },
            Self::ProcessCpuSets {
                pid, start_time_ns, ..
            } => SettingKey::ProcessCpuSets {
                pid: *pid,
                start_time_ns: *start_time_ns,
            },
            Self::BackgroundEcoQos {
                pid, start_time_ns, ..
            } => SettingKey::BackgroundEcoQos {
                pid: *pid,
                start_time_ns: *start_time_ns,
            },
            Self::GpuPowerLimitMw {
                pci_bdf,
                driver_hash,
                ..
            } => SettingKey::GpuPowerLimitMw {
                pci_bdf: pci_bdf.clone(),
                driver_hash: driver_hash.clone(),
            },
            Self::WindowsGpuPreference { exe_path, .. } => SettingKey::WindowsGpuPreference {
                exe_path: exe_path.clone(),
            },
            Self::MacDisplayMode { display_id, .. } => SettingKey::MacDisplayMode {
                display_id: *display_id,
            },
            Self::ManagedFileReplace { path, .. } => SettingKey::ManagedFile { path: path.clone() },
        }
    }

    /// Returns the minimum capability tier required to execute this mutation.
    pub const fn tier(&self) -> CapabilityTier {
        match self {
            Self::ManagedFileReplace { .. } => CapabilityTier::Tier3OptInGameLayer,
            _ => CapabilityTier::Tier1OsSchedulerPower,
        }
    }

    /// Returns `true` for session-scoped Tier 1 OS mutations disallowed in Apply & Exit mode.
    pub const fn is_session_scoped(&self) -> bool {
        matches!(
            self,
            Self::PowerSchemeGuid(_)
                | Self::LinuxPlatformProfile(_)
                | Self::LinuxCpuGovernor(_)
                | Self::LinuxSplitLockMitigate(_)
                | Self::LinuxIoPriority(_)
                | Self::ProcessPriority { .. }
                | Self::ProcessCpuSets { .. }
                | Self::BackgroundEcoQos { .. }
                | Self::GpuPowerLimitMw { .. }
                | Self::MacDisplayMode { .. }
        )
    }

    /// Converts this target into its expected post-apply [`SettingValue`] (except file bytes hash).
    pub fn as_value(&self) -> Option<SettingValue> {
        match self {
            Self::PowerSchemeGuid(g) => Some(SettingValue::PowerSchemeGuid(g.clone())),
            Self::LinuxPlatformProfile(p) => Some(SettingValue::LinuxPlatformProfile(p.clone())),
            Self::LinuxCpuGovernor(g) => Some(SettingValue::LinuxCpuGovernor(g.clone())),
            Self::LinuxSplitLockMitigate(disable) => {
                Some(SettingValue::LinuxSplitLockMitigateDisabled(*disable))
            }
            Self::LinuxIoPriority(level) => Some(SettingValue::LinuxIoPriority(*level)),
            Self::ProcessPriority { class, .. } => Some(SettingValue::ProcessPriority(*class)),
            Self::ProcessCpuSets { set_ids, .. } => {
                Some(SettingValue::ProcessCpuSets(set_ids.clone()))
            }
            Self::BackgroundEcoQos { enabled, .. } => Some(SettingValue::BackgroundEcoQos(*enabled)),
            Self::GpuPowerLimitMw { limit_mw, .. } => {
                Some(SettingValue::GpuPowerLimitMw(*limit_mw))
            }
            Self::WindowsGpuPreference { pref, .. } => {
                Some(SettingValue::WindowsGpuPreference(*pref))
            }
            Self::MacDisplayMode { mode_token, .. } => {
                Some(SettingValue::MacDisplayMode(mode_token.clone()))
            }
            Self::ManagedFileReplace { .. } => None,
        }
    }
}

/// Passive source of a static anti-cheat match (zero runtime probing).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AntiCheatSignalSource {
    AreWeAntiCheatYetDb,
    FolderMarkerStat,
    UninstallMetadata,
    ProfileClassification,
}

/// Result of passive static anti-cheat detection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AntiCheatStatus {
    NoneDetected,
    Detected {
        name: String,
        source: AntiCheatSignalSource,
    },
    Unknown,
}

/// Complete passive anti-cheat assessment fed into `plan_session`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AntiCheatAssessment {
    pub status: AntiCheatStatus,
    #[serde(default)]
    pub signals: Vec<String>,
    /// Manual user assertion that the game is being played strictly offline single-player.
    /// Does NOT override a known `AntiCheatStatus::Detected` match for Tier 3.
    #[serde(default)]
    pub offline_sp_user_override: bool,
}

impl AntiCheatAssessment {
    pub fn unknown() -> Self {
        Self {
            status: AntiCheatStatus::Unknown,
            signals: Vec::new(),
            offline_sp_user_override: false,
        }
    }

    pub fn detected(name: impl Into<String>, source: AntiCheatSignalSource) -> Self {
        Self {
            status: AntiCheatStatus::Detected {
                name: name.into(),
                source,
            },
            signals: Vec::new(),
            offline_sp_user_override: false,
        }
    }

    pub fn none_detected_offline_sp() -> Self {
        Self {
            status: AntiCheatStatus::NoneDetected,
            signals: Vec::new(),
            offline_sp_user_override: true,
        }
    }
}

/// Operating system class detected at runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OsKind {
    Windows,
    LinuxMutable,
    LinuxImmutable,
    MacOs,
}

/// CPU topology characteristics relevant to scheduling and X3D guards.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CpuTopology {
    pub logical_cores: u32,
    pub physical_cores: u32,
    pub is_hybrid_pe: bool,
    pub is_dual_ccd_x3d: bool,
}

/// GPU vendor identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GpuVendor {
    Nvidia,
    Amd,
    Intel,
    Apple,
    Other,
}

/// Normalized GPU identity (PresentMon v2.6.1 matching order: PCI BDF -> device/subsystem -> name).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GpuInfo {
    pub pci_bdf: String,
    pub vendor: GpuVendor,
    pub device_id: String,
    pub subsystem_id: String,
    pub driver_hash: String,
    pub driver_version: String,
    pub name: String,
    pub vram_mb: u64,
    pub is_discrete: bool,
    pub is_rtx_20_or_30: bool,
    pub supports_fp8_upscaling: bool,
}

/// Static + dynamic host capabilities returned by `PlatformAdapter::probe_capabilities`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostCapabilities {
    pub os: OsKind,
    pub is_immutable_root: bool,
    pub on_battery: bool,
    pub is_handheld: bool,
    pub cpu: CpuTopology,
    pub gpus: Vec<GpuInfo>,
    pub kernel_version: Option<(u32, u32)>,
    pub has_ntsync: bool,
    pub has_gamescope: bool,
    pub has_mangohud: bool,
    pub has_etw_access: bool,
    pub elevated_broker_available: bool,
    pub max_os_tier: CapabilityTier,
}

/// Presence of host power/game daemons that Frameline must coexist with.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct HostDaemonState {
    pub steamos_qam_active: bool,
    pub power_profiles_daemon: bool,
    pub tuned_active: bool,
    pub gamemoded_active: bool,
    pub scx_loader_active: bool,
    pub hhd_active: bool,
    pub lactd_active: bool,
}

/// Graphics driver state relevant to planning, FG detection, and profile invalidation.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DriverState {
    pub active_gpu_pci_bdf: Option<String>,
    pub driver_hash: Option<String>,
    pub driver_version: Option<String>,
    pub pinned_hash_mismatch: bool,
    pub smooth_motion_active: bool,
    pub afmf_active: bool,
    pub hags_enabled: Option<bool>,
    pub rebar_enabled: Option<bool>,
}

/// PCIe runtime power-management state used as a `D3cold` guard before NVML queries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuntimePmState {
    Active,
    Suspended,
    Unknown,
}

/// Result of attempting a single `PlatformAdapter::apply_setting` call.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum ApplyOutcome {
    Applied {
        previous: Option<SettingValue>,
        applied: SettingValue,
    },
    Unchanged,
    /// `ERROR_ACCESS_DENIED` / `EPERM` mapped cleanly — never retried in a loop.
    SkippedProtected { reason: String },
    SkippedUnavailable { reason: String },
}

/// Error type for `PlatformAdapter` and `ProcessExitWaiter` operations.
#[derive(Debug, Clone, PartialEq, Eq, Error, Serialize, Deserialize)]
pub enum PlatformError {
    #[error("access denied: {0}")]
    AccessDenied(String),
    #[error("process {0:?} already exited")]
    ProcessExited(ProcessIdentity),
    #[error("device suspended in D3cold: {0}")]
    DeviceSuspended(String),
    #[error("immutable root filesystem refuses write: {0}")]
    ImmutableRoot(String),
    #[error("invalid setting target: {0}")]
    InvalidTarget(String),
    #[error("platform I/O error: {0}")]
    Io(String),
    #[error("unsupported operation: {0}")]
    Unsupported(String),
}

/// Safety classification in TOML v1 profile schema.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SafetyClassification {
    #[default]
    Auto,
    Protected,
    OnlineUnknown,
    OfflineSinglePlayer,
}

/// Driver pin stored inside a profile to detect GPU swaps or driver upgrades.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DriverProfilePin {
    pub vendor: String,
    pub device_id: String,
    pub driver_version: String,
}

/// `[match]` section of TOML v1 profile.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ProfileMatch {
    pub steam_app_id: Option<u64>,
    #[serde(default)]
    pub exe_names: Vec<String>,
    #[serde(default)]
    pub exe_path_suffixes: Vec<String>,
}

/// `[safety]` section of TOML v1 profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileSafety {
    #[serde(default)]
    pub classification: SafetyClassification,
    #[serde(default = "default_max_tier")]
    pub max_tier: CapabilityTier,
    #[serde(default)]
    pub allow_tier3_ini_edits: bool,
    pub driver_profile_pin: Option<DriverProfilePin>,
}

impl Default for ProfileSafety {
    fn default() -> Self {
        Self {
            classification: SafetyClassification::Auto,
            max_tier: default_max_tier(),
            allow_tier3_ini_edits: false,
            driver_profile_pin: None,
        }
    }
}

const fn default_max_tier() -> CapabilityTier {
    CapabilityTier::Tier2ExternalOverlay
}

/// Display scaling mode in TOML v1 profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DisplayMode {
    #[default]
    Unchanged,
    GamescopeFsr,
    GamescopeNis,
    GamescopeInteger,
    MacosMode,
}

/// `[display]` section of TOML v1 profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileDisplay {
    #[serde(default)]
    pub mode: DisplayMode,
    pub render_resolution: Option<String>,
    pub output_resolution: Option<String>,
    /// Frameline canonical sharpness `0..=100` (mapped internally to `gamescope` `20..=0`).
    #[serde(default = "default_sharpness_pct")]
    pub sharpness_pct: u8,
    #[serde(default = "default_true")]
    pub prefer_vrr: bool,
    #[serde(default)]
    pub prefer_hdr: bool,
}

impl Default for ProfileDisplay {
    fn default() -> Self {
        Self {
            mode: DisplayMode::Unchanged,
            render_resolution: None,
            output_resolution: None,
            sharpness_pct: default_sharpness_pct(),
            prefer_vrr: true,
            prefer_hdr: false,
        }
    }
}

const fn default_sharpness_pct() -> u8 {
    50
}

const fn default_true() -> bool {
    true
}

/// Frame-rate limiter strategy priority order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FrameCapStrategy {
    #[default]
    ReflexOrAntilag2,
    InGame,
    Driver,
    Dxvk,
    GamescopeFifo,
    RtssExternal,
    Off,
}

/// `[frame_cap]` section of TOML v1 profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileFrameCap {
    #[serde(default)]
    pub strategy: FrameCapStrategy,
    pub target_fps: Option<u32>,
    #[serde(default = "default_true")]
    pub warn_on_stacked_limiters: bool,
}

impl Default for ProfileFrameCap {
    fn default() -> Self {
        Self {
            strategy: FrameCapStrategy::ReflexOrAntilag2,
            target_fps: None,
            warn_on_stacked_limiters: true,
        }
    }
}

/// `[upscaling_and_fg]` section of TOML v1 profile (advisory only; never injects/swaps DLLs).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ProfileUpscalingAndFg {
    pub recommended_upscaler: Option<String>,
    pub recommended_model_hint: Option<String>,
    pub recommended_fg: Option<String>,
    pub low_latency_stack: Option<String>,
    pub rt_preset_advice: Option<String>,
}

/// `[power_and_scheduler]` section of TOML v1 profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfilePowerAndScheduler {
    #[serde(default = "default_gpu_pref")]
    pub gpu_preference: GpuPref,
    #[serde(default = "default_keep")]
    pub windows_power_plan: String,
    #[serde(default = "default_auto")]
    pub linux_platform_profile: String,
    /// `"unchanged"` or `"best_effort:0..7"`.
    #[serde(default = "default_unchanged")]
    pub linux_io_priority: String,
    /// When `true`, maps cleanly to writing `"0"` to `/proc/sys/kernel/split_lock_mitigate`.
    #[serde(default)]
    pub linux_disable_split_lock: bool,
    /// Strictly user-allowlisted non-system background applications.
    #[serde(default)]
    pub throttle_background_apps: Vec<String>,
    /// `0` = untouched; non-zero requires elevated broker and VBIOS `[min, max]` validation.
    #[serde(default)]
    pub gpu_power_limit_mw: u32,
}

impl Default for ProfilePowerAndScheduler {
    fn default() -> Self {
        Self {
            gpu_preference: default_gpu_pref(),
            windows_power_plan: default_keep(),
            linux_platform_profile: default_auto(),
            linux_io_priority: default_unchanged(),
            linux_disable_split_lock: false,
            throttle_background_apps: Vec::new(),
            gpu_power_limit_mw: 0,
        }
    }
}

const fn default_gpu_pref() -> GpuPref {
    GpuPref::HighPerformance
}
fn default_keep() -> String {
    "keep".to_string()
}
fn default_auto() -> String {
    "auto".to_string()
}
fn default_unchanged() -> String {
    "unchanged".to_string()
}

/// Live overlay mode (default: `Off`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OverlayMode {
    #[default]
    Off,
    Tier2External,
    GamescopeMangoapp,
    MetalHud,
    Tier3ExplicitMangohud,
}

/// `[overlay]` section of TOML v1 profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileOverlay {
    #[serde(default)]
    pub mode: OverlayMode,
    #[serde(default = "default_refresh_hz")]
    pub refresh_hz: u8,
    #[serde(default = "default_chart_max_hz")]
    pub chart_max_hz: u8,
}

impl Default for ProfileOverlay {
    fn default() -> Self {
        Self {
            mode: OverlayMode::Off,
            refresh_hz: default_refresh_hz(),
            chart_max_hz: default_chart_max_hz(),
        }
    }
}

const fn default_refresh_hz() -> u8 {
    1
}
const fn default_chart_max_hz() -> u8 {
    10
}

/// Runtime-scoped `[launch_env]` section preventing `DXVK_*`/`VKD3D_*` leaks onto native games.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ProfileLaunchEnv {
    #[serde(default)]
    pub proton_only: BTreeMap<String, String>,
    #[serde(default)]
    pub linux_native: BTreeMap<String, String>,
    #[serde(default)]
    pub macos: BTreeMap<String, String>,
    #[serde(default)]
    pub windows: BTreeMap<String, String>,
}

/// Complete TOML v1 per-game profile schema (`design.md` §10).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameProfile {
    pub schema_version: u32,
    pub id: String,
    pub display_name: String,
    #[serde(default)]
    pub r#match: ProfileMatch,
    #[serde(default)]
    pub safety: ProfileSafety,
    #[serde(default)]
    pub display: ProfileDisplay,
    #[serde(default)]
    pub frame_cap: ProfileFrameCap,
    #[serde(default)]
    pub upscaling_and_fg: ProfileUpscalingAndFg,
    #[serde(default)]
    pub power_and_scheduler: ProfilePowerAndScheduler,
    #[serde(default)]
    pub overlay: ProfileOverlay,
    #[serde(default)]
    pub launch_env: ProfileLaunchEnv,
}

impl GameProfile {
    /// Creates a minimal safe default profile (`schema_version = 1`, overlay `Off`).
    pub fn minimal(id: impl Into<String>, display_name: impl Into<String>) -> Self {
        Self {
            schema_version: 1,
            id: id.into(),
            display_name: display_name.into(),
            r#match: ProfileMatch::default(),
            safety: ProfileSafety::default(),
            display: ProfileDisplay::default(),
            frame_cap: ProfileFrameCap::default(),
            upscaling_and_fg: ProfileUpscalingAndFg::default(),
            power_and_scheduler: ProfilePowerAndScheduler::default(),
            overlay: ProfileOverlay::default(),
            launch_env: ProfileLaunchEnv::default(),
        }
    }
}

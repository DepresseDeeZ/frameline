// SPDX-License-Identifier: Apache-2.0

//! Honest, scoped [`PlatformAdapter`] for macOS 14–27 Apple Silicon.
//!
//! Safety invariants:
//! - Declares read-only capabilities honestly: `p_core_pinning = false`, `clock_control = false`,
//!   `voltage_control = false`, `tdp_control = false`.
//! - Zero `sudo`, zero SIP weakening, zero dylib env-var injection.
//! - Returns [`ApplyOutcome::SkippedUnavailable`] for blocked/unsupported tuning actions.

use frameline_core::{
    ApplyOutcome, CapabilityTier, CpuTopology, HostCapabilities, HostDaemonState, OsKind,
    PlatformAdapter, PlatformError, ProcessExitWaiter, ProcessIdentity, RuntimePmState,
    SettingKey, SettingTarget, SettingValue,
};
use serde::{Deserialize, Serialize};

/// Honest Apple Silicon tuning capability flags reported by [`MacosAdapter`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MacosCapabilityMatrix {
    pub p_core_pinning: bool,
    pub clock_control: bool,
    pub voltage_control: bool,
    pub tdp_control: bool,
    pub display_mode_descriptor: bool,
    pub metal_hud_env: bool,
    pub memory_pressure_read: bool,
    pub thermal_state_read: bool,
}

impl Default for MacosCapabilityMatrix {
    fn default() -> Self {
        Self {
            p_core_pinning: false,
            clock_control: false,
            voltage_control: false,
            tdp_control: false,
            display_mode_descriptor: true,
            metal_hud_env: true,
            memory_pressure_read: true,
            thermal_state_read: true,
        }
    }
}

/// Normalized macOS memory pressure level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MacMemoryPressure {
    Normal,
    Warn,
    Critical,
    Unknown,
}

/// Normalized macOS thermal pressure level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MacThermalLevel {
    Nominal,
    Fair,
    Serious,
    Critical,
    Unknown,
}

/// Parses `sysctl -n kern.memorystatus_vm_pressure_level` numeric output (`1`/`2`/`4`).
pub fn parse_memory_pressure_level(raw: &str) -> MacMemoryPressure {
    match raw.trim() {
        "1" => MacMemoryPressure::Normal,
        "2" => MacMemoryPressure::Warn,
        "4" => MacMemoryPressure::Critical,
        _ => MacMemoryPressure::Unknown,
    }
}

/// Parses macOS thermal state labels (`Nominal`, `Fair`, `Serious`, `Critical`).
pub fn parse_thermal_level(raw: &str) -> MacThermalLevel {
    let lower = raw.trim().to_ascii_lowercase();
    if lower.contains("nominal") || lower == "0" {
        MacThermalLevel::Nominal
    } else if lower.contains("fair") || lower == "1" {
        MacThermalLevel::Fair
    } else if lower.contains("serious") || lower == "2" {
        MacThermalLevel::Serious
    } else if lower.contains("critical") || lower == "3" {
        MacThermalLevel::Critical
    } else {
        MacThermalLevel::Unknown
    }
}

/// Validates a `MacDisplayMode` descriptor token such as `"2560x1440@120"` or `"1920x1080@60.0"`.
pub fn validate_display_mode_token(token: &str) -> Result<(u32, u32, String), PlatformError> {
    let trimmed = token.trim();
    let Some((dims, hz)) = trimmed.split_once('@') else {
        return Err(PlatformError::InvalidTarget(format!(
            "display mode must be WxH@Hz: {trimmed}"
        )));
    };
    let Some((w_str, h_str)) = dims.split_once('x') else {
        return Err(PlatformError::InvalidTarget(format!(
            "display mode dimensions must be WxH: {trimmed}"
        )));
    };
    let width: u32 = w_str
        .parse()
        .map_err(|_| PlatformError::InvalidTarget(format!("invalid width: {w_str}")))?;
    let height: u32 = h_str
        .parse()
        .map_err(|_| PlatformError::InvalidTarget(format!("invalid height: {h_str}")))?;
    let hz_val: f64 = hz
        .parse()
        .map_err(|_| PlatformError::InvalidTarget(format!("invalid refresh rate: {hz}")))?;
    if width == 0 || height == 0 || !hz_val.is_finite() || hz_val <= 0.0 || hz_val > 1000.0 {
        return Err(PlatformError::InvalidTarget(format!(
            "display mode out of bounds: {trimmed}"
        )));
    }
    Ok((width, height, hz.to_string()))
}

/// Honest read-only + scoped-display [`PlatformAdapter`] for macOS Apple Silicon.
#[derive(Debug, Clone, Default)]
pub struct MacosAdapter {
    matrix: MacosCapabilityMatrix,
}

impl MacosAdapter {
    /// Creates a new [`MacosAdapter`].
    pub fn new() -> Self {
        Self {
            matrix: MacosCapabilityMatrix::default(),
        }
    }

    /// Returns the honest macOS capability matrix.
    pub const fn capability_matrix(&self) -> MacosCapabilityMatrix {
        self.matrix
    }

    /// Reads macOS memory pressure using `/usr/sbin/sysctl` without `sudo`.
    #[cfg(target_os = "macos")]
    pub fn read_memory_pressure(&self) -> MacMemoryPressure {
        std::process::Command::new("/usr/sbin/sysctl")
            .args(["-n", "kern.memorystatus_vm_pressure_level"])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| parse_memory_pressure_level(&String::from_utf8_lossy(&o.stdout)))
            .unwrap_or(MacMemoryPressure::Unknown)
    }

    /// Returns `Unknown` off macOS.
    #[cfg(not(target_os = "macos"))]
    pub fn read_memory_pressure(&self) -> MacMemoryPressure {
        MacMemoryPressure::Unknown
    }

    /// Reads macOS thermal state hint using `/usr/bin/pmset -g therm` without `sudo`.
    #[cfg(target_os = "macos")]
    pub fn read_thermal_level(&self) -> MacThermalLevel {
        std::process::Command::new("/usr/bin/pmset")
            .args(["-g", "therm"])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| parse_thermal_level(&String::from_utf8_lossy(&o.stdout)))
            .unwrap_or(MacThermalLevel::Unknown)
    }

    /// Returns `Unknown` off macOS.
    #[cfg(not(target_os = "macos"))]
    pub fn read_thermal_level(&self) -> MacThermalLevel {
        MacThermalLevel::Unknown
    }
}

impl PlatformAdapter for MacosAdapter {
    fn probe_capabilities(&self) -> Result<HostCapabilities, PlatformError> {
        let logical_cores = std::thread::available_parallelism()
            .map(|n| n.get() as u32)
            .unwrap_or(1);
        Ok(HostCapabilities {
            os: OsKind::MacOs,
            is_immutable_root: true,
            on_battery: false,
            is_handheld: false,
            cpu: CpuTopology {
                logical_cores,
                physical_cores: logical_cores,
                is_hybrid_pe: false,
                is_dual_ccd_x3d: false,
            },
            gpus: Vec::new(),
            kernel_version: None,
            has_ntsync: false,
            has_gamescope: false,
            has_mangohud: false,
            has_etw_access: false,
            elevated_broker_available: false,
            max_os_tier: CapabilityTier::Tier2ExternalOverlay,
        })
    }

    fn probe_host_daemons(&self) -> HostDaemonState {
        HostDaemonState::default()
    }

    fn read_setting(&self, key: &SettingKey) -> Result<Option<SettingValue>, PlatformError> {
        match key {
            SettingKey::ManagedFile { path } => match std::fs::read(path) {
                Ok(bytes) => Ok(Some(SettingValue::FileSha256(
                    crate::sha256::sha256_bytes(&bytes),
                ))),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(e) => Err(PlatformError::Io(e.to_string())),
            },
            SettingKey::MacDisplayMode { .. } => Ok(None),
            _ => Ok(None),
        }
    }

    fn apply_setting(&self, target: &SettingTarget) -> Result<ApplyOutcome, PlatformError> {
        match target {
            SettingTarget::MacDisplayMode {
                display_id,
                mode_token,
            } => {
                validate_display_mode_token(mode_token)?;
                let _ = display_id;
                Ok(ApplyOutcome::SkippedUnavailable {
                    reason: "CGDisplaySetDisplayMode invocation requires macOS CoreGraphics helper"
                        .to_string(),
                })
            }
            SettingTarget::ManagedFileReplace { .. } => Ok(ApplyOutcome::SkippedUnavailable {
                reason: "ManagedFileReplace is executed via RevertEngine backup flow".to_string(),
            }),
            SettingTarget::PowerSchemeGuid(_)
            | SettingTarget::LinuxPlatformProfile(_)
            | SettingTarget::LinuxCpuGovernor(_)
            | SettingTarget::LinuxSplitLockMitigate(_)
            | SettingTarget::LinuxIoPriority(_)
            | SettingTarget::ProcessPriority { .. }
            | SettingTarget::ProcessCpuSets { .. }
            | SettingTarget::BackgroundEcoQos { .. }
            | SettingTarget::GpuPowerLimitMw { .. }
            | SettingTarget::WindowsGpuPreference { .. } => Ok(ApplyOutcome::SkippedUnavailable {
                reason: "blocked or unsupported on macOS Apple Silicon (honest scoped mode)"
                    .to_string(),
            }),
        }
    }

    fn watch_process_exit(
        &self,
        identity: ProcessIdentity,
    ) -> Result<Box<dyn ProcessExitWaiter>, PlatformError> {
        let _ = identity;
        Err(PlatformError::Unsupported(
            "macOS kqueue EVFILT_PROC exit watching is provided by frameline-daemon".to_string(),
        ))
    }

    fn detect_dgpu_runtime_pm(&self, _pci_bdf: &str) -> RuntimePmState {
        // Apple Silicon uses unified memory with no discrete PCIe dGPU in D3cold.
        RuntimePmState::Unknown
    }
}

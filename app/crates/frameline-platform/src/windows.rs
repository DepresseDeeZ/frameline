// SPDX-License-Identifier: Apache-2.0

//! Windows 10/11 (and handheld) [`PlatformAdapter`].
//!
//! Safety invariants:
//! - Zero `unsafe` code: uses explicit absolute system executable paths
//!   (`C:\Windows\System32\powercfg.exe`, `C:\Windows\System32\reg.exe`) with direct argv
//!   passing — zero shell invocation and zero `PATH` lookup.
//! - `ERROR_ACCESS_DENIED` (5) maps cleanly to [`ApplyOutcome::SkippedProtected`] once — never retried.
//! - Honors the `D3cold` guard before any optional GPU query.
//! - Optional `NVML` / `ADLX v2.0` / `IGCL` FFI is intentionally NOT enabled or vendored here
//!   pending verbatim `LICENSE`/EULA inspection (`design.md` §13).

use std::collections::HashMap;
#[cfg(windows)]
use std::path::Path;
use std::sync::{Arc, Mutex};

use frameline_core::{
    ApplyOutcome, GpuPref, HostCapabilities, HostDaemonState, PlatformAdapter, PlatformError,
    ProcessExitWaiter, ProcessIdentity, RuntimePmState, SettingKey, SettingTarget, SettingValue,
};
#[cfg(windows)]
use frameline_core::{CapabilityTier, CpuTopology, OsKind};

#[cfg(windows)]
use crate::broker::{is_safe_absolute_path, validate_power_scheme_guid};
#[cfg(not(windows))]
use crate::broker::validate_power_scheme_guid;

/// Win32 `ERROR_ACCESS_DENIED` numeric code.
pub const WIN32_ERROR_ACCESS_DENIED: u32 = 5;

/// Explicit absolute path to `powercfg.exe` (never looked up via `PATH` or shell).
#[cfg(windows)]
const POWERCFG_EXE: &str = r"C:\Windows\System32\powercfg.exe";
/// Explicit absolute path to `reg.exe` (never looked up via `PATH` or shell).
#[cfg(windows)]
const REG_EXE: &str = r"C:\Windows\System32\reg.exe";
/// Registry key holding per-executable Windows GPU preferences.
#[cfg(windows)]
const USER_GPU_PREFS_KEY: &str = r"HKCU\Software\Microsoft\DirectX\UserGpuPreferences";

/// Advisory host hints detected on Windows without opening protected process handles.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WindowsHostHints {
    pub steam_installed: bool,
    pub xbox_fse_hint: bool,
    pub process_lasso_installed: bool,
}

/// Maps a Win32 error code to [`ApplyOutcome::SkippedProtected`] when access is denied.
pub fn map_win32_error_to_outcome(code: u32, context: &str) -> Option<ApplyOutcome> {
    if code == WIN32_ERROR_ACCESS_DENIED {
        Some(ApplyOutcome::SkippedProtected {
            reason: format!("ERROR_ACCESS_DENIED (5): {context}"),
        })
    } else {
        None
    }
}

/// Extracts the active power scheme GUID from `powercfg.exe /getactivescheme` output.
pub fn parse_powercfg_active_guid(stdout: &str) -> Option<String> {
    for token in stdout.split_whitespace() {
        let candidate = token.trim_matches(|c: char| matches!(c, '(' | ')' | ',' | ';'));
        if validate_power_scheme_guid(candidate).is_ok() {
            return Some(candidate.to_ascii_lowercase());
        }
    }
    None
}

/// Formats a [`GpuPref`] into the Windows `UserGpuPreferences` registry value string.
pub const fn format_user_gpu_pref(pref: GpuPref) -> &'static str {
    match pref {
        GpuPref::SystemDefault => "GpuPreference=0;",
        GpuPref::PowerSaving => "GpuPreference=1;",
        GpuPref::HighPerformance => "GpuPreference=2;",
    }
}

/// Parses a Windows `UserGpuPreferences` registry value string (including full `reg query` lines)
/// into [`GpuPref`].
pub fn parse_user_gpu_pref(raw: &str) -> Option<GpuPref> {
    for part in raw.split(';') {
        if let Some((_, val)) = part.rsplit_once("GpuPreference=") {
            return match val.trim() {
                "0" => Some(GpuPref::SystemDefault),
                "1" => Some(GpuPref::PowerSaving),
                "2" => Some(GpuPref::HighPerformance),
                _ => None,
            };
        }
    }
    None
}

/// Concrete Windows [`PlatformAdapter`].
#[derive(Debug, Clone)]
pub struct WindowsAdapter {
    runtime_pm_overrides: Arc<Mutex<HashMap<String, RuntimePmState>>>,
}

impl Default for WindowsAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl WindowsAdapter {
    /// Creates a new [`WindowsAdapter`].
    pub fn new() -> Self {
        Self {
            runtime_pm_overrides: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Creates a constructor result returning `Err(PlatformError::Unsupported)` off Windows.
    pub fn try_native() -> Result<Self, PlatformError> {
        #[cfg(windows)]
        {
            Ok(Self::new())
        }
        #[cfg(not(windows))]
        {
            Err(PlatformError::Unsupported(
                "WindowsAdapter requires Windows 10/11".to_string(),
            ))
        }
    }

    /// Records a known runtime PM state (e.g. from DXGI/vendor telemetry) for the `D3cold` guard.
    pub fn set_runtime_pm_state(&self, pci_bdf: impl Into<String>, state: RuntimePmState) {
        let mut guard = self
            .runtime_pm_overrides
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.insert(pci_bdf.into(), state);
    }

    /// Detects read-only filesystem hints for Steam, Xbox FSE, and Process Lasso without
    /// opening process handles or enumerating anti-cheat drivers.
    pub fn probe_host_hints(&self) -> WindowsHostHints {
        #[cfg(windows)]
        {
            let program_files =
                std::env::var_os("ProgramFiles").map(std::path::PathBuf::from);
            let program_files_x86 =
                std::env::var_os("ProgramFiles(x86)").map(std::path::PathBuf::from);
            let steam_installed = program_files_x86
                .as_ref()
                .is_some_and(|p| p.join("Steam").is_dir());
            let process_lasso_installed = program_files
                .as_ref()
                .is_some_and(|p| p.join("Process Lasso").is_dir());
            let xbox_fse_hint = std::env::var_os("LOCALAPPDATA")
                .map(std::path::PathBuf::from)
                .is_some_and(|p| p.join("Packages").is_dir())
                && Path::new(r"C:\XboxGames").exists();
            WindowsHostHints {
                steam_installed,
                xbox_fse_hint,
                process_lasso_installed,
            }
        }
        #[cfg(not(windows))]
        {
            WindowsHostHints::default()
        }
    }

    #[cfg(windows)]
    fn read_active_power_scheme(&self) -> Result<Option<String>, PlatformError> {
        let output = std::process::Command::new(POWERCFG_EXE)
            .arg("/getactivescheme")
            .output()
            .map_err(|e| PlatformError::Io(format!("failed running powercfg.exe: {e}")))?;
        if !output.status.success() {
            return Err(PlatformError::Io(format!(
                "powercfg /getactivescheme exited with {}",
                output.status
            )));
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        Ok(parse_powercfg_active_guid(&stdout))
    }

    #[cfg(windows)]
    fn set_active_power_scheme(&self, guid: &str) -> Result<ApplyOutcome, PlatformError> {
        validate_power_scheme_guid(guid).map_err(|e| PlatformError::InvalidTarget(e.to_string()))?;
        let previous = self
            .read_active_power_scheme()?
            .map(SettingValue::PowerSchemeGuid);
        if previous
            .as_ref()
            .is_some_and(|v| v == &SettingValue::PowerSchemeGuid(guid.to_ascii_lowercase()))
        {
            return Ok(ApplyOutcome::Unchanged);
        }
        let output = std::process::Command::new(POWERCFG_EXE)
            .args(["/setactive", guid])
            .output()
            .map_err(|e| {
                if e.raw_os_error() == Some(WIN32_ERROR_ACCESS_DENIED as i32) {
                    return PlatformError::AccessDenied("powercfg /setactive".to_string());
                }
                PlatformError::Io(format!("failed running powercfg.exe: {e}"))
            })?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            if stderr.to_ascii_lowercase().contains("access is denied") {
                return Ok(ApplyOutcome::SkippedProtected {
                    reason: "ERROR_ACCESS_DENIED on powercfg /setactive".to_string(),
                });
            }
            return Err(PlatformError::Io(format!(
                "powercfg /setactive failed ({}): {}",
                output.status,
                stderr.trim()
            )));
        }
        Ok(ApplyOutcome::Applied {
            previous,
            applied: SettingValue::PowerSchemeGuid(guid.to_ascii_lowercase()),
        })
    }

    #[cfg(windows)]
    fn read_user_gpu_pref(&self, exe_path: &Path) -> Result<Option<GpuPref>, PlatformError> {
        if !is_safe_absolute_path(exe_path) {
            return Err(PlatformError::InvalidTarget(format!(
                "exe_path must be absolute without '..': {}",
                exe_path.display()
            )));
        }
        let output = std::process::Command::new(REG_EXE)
            .args([
                "query",
                USER_GPU_PREFS_KEY,
                "/v",
                &exe_path.to_string_lossy(),
            ])
            .output()
            .map_err(|e| PlatformError::Io(format!("failed running reg.exe: {e}")))?;
        if !output.status.success() {
            return Ok(None);
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        Ok(parse_user_gpu_pref(&stdout))
    }

    #[cfg(windows)]
    fn write_user_gpu_pref(
        &self,
        exe_path: &Path,
        pref: GpuPref,
    ) -> Result<ApplyOutcome, PlatformError> {
        if !is_safe_absolute_path(exe_path) {
            return Err(PlatformError::InvalidTarget(format!(
                "exe_path must be absolute without '..': {}",
                exe_path.display()
            )));
        }
        let previous = self
            .read_user_gpu_pref(exe_path)?
            .map(SettingValue::WindowsGpuPreference);
        let expected = SettingValue::WindowsGpuPreference(pref);
        if previous.as_ref() == Some(&expected) {
            return Ok(ApplyOutcome::Unchanged);
        }
        let value = format_user_gpu_pref(pref);
        let output = std::process::Command::new(REG_EXE)
            .args([
                "add",
                USER_GPU_PREFS_KEY,
                "/v",
                &exe_path.to_string_lossy(),
                "/t",
                "REG_SZ",
                "/d",
                value,
                "/f",
            ])
            .output()
            .map_err(|e| PlatformError::Io(format!("failed running reg.exe: {e}")))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            if stderr.to_ascii_lowercase().contains("access is denied") {
                return Ok(ApplyOutcome::SkippedProtected {
                    reason: "ERROR_ACCESS_DENIED updating UserGpuPreferences".to_string(),
                });
            }
            return Err(PlatformError::Io(format!(
                "reg add UserGpuPreferences failed ({}): {}",
                output.status,
                stderr.trim()
            )));
        }
        Ok(ApplyOutcome::Applied {
            previous,
            applied: expected,
        })
    }
}

impl PlatformAdapter for WindowsAdapter {
    fn probe_capabilities(&self) -> Result<HostCapabilities, PlatformError> {
        #[cfg(not(windows))]
        {
            Err(PlatformError::Unsupported(
                "WindowsAdapter::probe_capabilities requires Windows".to_string(),
            ))
        }
        #[cfg(windows)]
        {
            let logical_cores = std::thread::available_parallelism()
                .map(|n| n.get() as u32)
                .unwrap_or(1);
            let hints = self.probe_host_hints();
            Ok(HostCapabilities {
                os: OsKind::Windows,
                is_immutable_root: false,
                on_battery: false,
                is_handheld: hints.xbox_fse_hint,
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
    }

    fn probe_host_daemons(&self) -> HostDaemonState {
        HostDaemonState::default()
    }

    fn read_setting(&self, key: &SettingKey) -> Result<Option<SettingValue>, PlatformError> {
        #[cfg(not(windows))]
        {
            let _ = key;
            Err(PlatformError::Unsupported(
                "WindowsAdapter::read_setting requires Windows".to_string(),
            ))
        }
        #[cfg(windows)]
        {
            match key {
                SettingKey::PowerSchemeGuid => Ok(self
                    .read_active_power_scheme()?
                    .map(SettingValue::PowerSchemeGuid)),
                SettingKey::WindowsGpuPreference { exe_path } => Ok(self
                    .read_user_gpu_pref(exe_path)?
                    .map(SettingValue::WindowsGpuPreference)),
                SettingKey::ManagedFile { path } => match std::fs::read(path) {
                    Ok(bytes) => Ok(Some(SettingValue::FileSha256(
                        crate::sha256::sha256_bytes(&bytes),
                    ))),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
                    Err(e) => Err(PlatformError::Io(e.to_string())),
                },
                _ => Ok(None),
            }
        }
    }

    fn apply_setting(&self, target: &SettingTarget) -> Result<ApplyOutcome, PlatformError> {
        #[cfg(not(windows))]
        {
            let _ = target;
            Err(PlatformError::Unsupported(
                "WindowsAdapter::apply_setting requires Windows".to_string(),
            ))
        }
        #[cfg(windows)]
        {
            match target {
                SettingTarget::PowerSchemeGuid(guid) => self.set_active_power_scheme(guid),
                SettingTarget::WindowsGpuPreference { exe_path, pref } => {
                    self.write_user_gpu_pref(exe_path, *pref)
                }
                SettingTarget::GpuPowerLimitMw { pci_bdf, .. } => {
                    if self.detect_dgpu_runtime_pm(pci_bdf) == RuntimePmState::Suspended {
                        return Err(PlatformError::DeviceSuspended(pci_bdf.clone()));
                    }
                    // Optional NVML / ADLX v2.0 / IGCL vendor control is intentionally deferred
                    // pending verbatim LICENSE/EULA verification (`design.md` §13).
                    Ok(ApplyOutcome::SkippedUnavailable {
                        reason: "vendor GPU power control requires EULA-reviewed feature flag and elevated broker".to_string(),
                    })
                }
                SettingTarget::ProcessPriority { .. }
                | SettingTarget::ProcessCpuSets { .. }
                | SettingTarget::BackgroundEcoQos { .. } => {
                    // Minimum-mask PROCESS_SET_INFORMATION calls require a dedicated Win32 helper
                    // (never full-access or VM-read handles). Refuse honestly rather than faking success.
                    Ok(ApplyOutcome::SkippedUnavailable {
                        reason: "direct PROCESS_SET_INFORMATION helper not linked in safe-only build".to_string(),
                    })
                }
                SettingTarget::ManagedFileReplace { path, .. } => {
                    if !is_safe_absolute_path(path) {
                        return Err(PlatformError::InvalidTarget(path.display().to_string()));
                    }
                    Ok(ApplyOutcome::SkippedUnavailable {
                        reason: "ManagedFileReplace is executed via RevertEngine backup flow"
                            .to_string(),
                    })
                }
                SettingTarget::LinuxPlatformProfile(_)
                | SettingTarget::LinuxCpuGovernor(_)
                | SettingTarget::LinuxSplitLockMitigate(_)
                | SettingTarget::LinuxIoPriority(_)
                | SettingTarget::MacDisplayMode { .. } => Ok(ApplyOutcome::SkippedUnavailable {
                    reason: "setting target not supported on Windows".to_string(),
                }),
            }
        }
    }

    fn watch_process_exit(
        &self,
        identity: ProcessIdentity,
    ) -> Result<Box<dyn ProcessExitWaiter>, PlatformError> {
        let _ = identity;
        Err(PlatformError::Unsupported(
            "Windows process-handle exit watching is provided by frameline-daemon".to_string(),
        ))
    }

    fn detect_dgpu_runtime_pm(&self, pci_bdf: &str) -> RuntimePmState {
        let guard = self
            .runtime_pm_overrides
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard
            .get(pci_bdf)
            .copied()
            .unwrap_or(RuntimePmState::Unknown)
    }
}

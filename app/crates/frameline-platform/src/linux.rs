// SPDX-License-Identifier: Apache-2.0

//! Linux [`PlatformAdapter`] for mutable desktops and immutable SteamOS/Bazzite/ChimeraOS hosts.
//!
//! Safety invariants:
//! - Uses [`crate::distro`] 4-axis fingerprint and NEVER writes under `/usr` on immutable OSes.
//! - Checks PCIe `runtime_status` (`D3cold`) before reading GPU power telemetry.
//! - `LinuxSplitLockMitigate(true)` ALWAYS produces payload `"0"` (never echoes initial value).
//! - `LinuxIoPriority(None)` ALWAYS performs zero write (never clamps `IOPRIO_DONT_SET` `-2` to `0`).
//! - Maps `EPERM` (1) / `EACCES` (13) to [`ApplyOutcome::SkippedProtected`] once — never retries.
//! - Guards `amdgpu` `power1_cap` reads on legacy kernels/cards where hang risks were noted.

use std::fs;
use std::path::{Path, PathBuf};

use frameline_core::{
    ApplyOutcome, CapabilityTier, CpuTopology, HostCapabilities, HostDaemonState, IoPrioLevel,
    PlatformAdapter, PlatformError, ProcessExitWaiter, ProcessIdentity, RuntimePmState,
    SettingKey, SettingTarget, SettingValue, split_lock_sysctl_value,
};

use crate::broker::{is_safe_absolute_path, validate_pci_bdf};
use crate::distro::{LinuxDistroFingerprint, probe_linux_distro_at};

/// Standard Linux errno value for `EPERM`.
pub const ERRNO_EPERM: i32 = 1;
/// Standard Linux errno value for `EACCES`.
pub const ERRNO_EACCES: i32 = 13;

/// Typed representation of a Linux `ioprio_set` request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IoPrioSpec {
    /// `IOPRIO_CLASS_IDLE` (`class = 3, level = 0`).
    Idle,
    /// `IOPRIO_CLASS_BE` (`class = 2, level = 0..=7`).
    BestEffort(u8),
}

/// Returns the exact sysctl byte payload for `/proc/sys/kernel/split_lock_mitigate`.
///
/// `disable_mitigation == true` -> `"0"`.
/// `disable_mitigation == false` -> `"1"`.
pub const fn split_lock_mitigate_payload(disable_mitigation: bool) -> &'static str {
    split_lock_sysctl_value(disable_mitigation)
}

/// Maps `Option<IoPrioLevel>` into an optional typed syscall specification.
///
/// Returning `None` guarantees zero write and prevents clamping `IOPRIO_DONT_SET` (`-2`) to `0`.
pub fn io_priority_payload(level: Option<IoPrioLevel>) -> Result<Option<IoPrioSpec>, PlatformError> {
    match level {
        None => Ok(None),
        Some(IoPrioLevel::Idle) => Ok(Some(IoPrioSpec::Idle)),
        Some(IoPrioLevel::BestEffort(n)) => {
            if n <= 7 {
                Ok(Some(IoPrioSpec::BestEffort(n)))
            } else {
                Err(PlatformError::InvalidTarget(format!(
                    "best_effort ioprio out of range (0..=7): {n}"
                )))
            }
        }
    }
}

/// Maps raw Linux errno values (`EPERM`, `EACCES`) to [`ApplyOutcome::SkippedProtected`] once.
pub fn map_errno_to_outcome(errno: i32, context: &str) -> Option<ApplyOutcome> {
    if errno == ERRNO_EPERM || errno == ERRNO_EACCES {
        Some(ApplyOutcome::SkippedProtected {
            reason: format!("errno {errno} ({context})"),
        })
    } else {
        None
    }
}

/// Parses `/sys/bus/pci/devices/<bdf>/power/runtime_status`.
pub fn parse_runtime_pm_status(raw: &str) -> RuntimePmState {
    match raw.trim().to_ascii_lowercase().as_str() {
        "active" => RuntimePmState::Active,
        "suspended" | "suspending" => RuntimePmState::Suspended,
        _ => RuntimePmState::Unknown,
    }
}

/// Conservative hang guard before reading `amdgpu` `hwmon/power1_cap`.
///
/// Returns `false` if the caller flagged a legacy hang risk, if `kernel_version` is unknown or
/// older than `5.15`, or if `device_id` is not a valid hex PCI device ID.
pub fn is_amdgpu_power1_cap_safe(
    device_id: &str,
    kernel_version: Option<(u32, u32)>,
    legacy_hang_risk_flagged: bool,
) -> bool {
    if legacy_hang_risk_flagged {
        return false;
    }
    let Some((major, minor)) = kernel_version else {
        return false;
    };
    if (major, minor) < (5, 15) {
        return false;
    }
    let hex = device_id
        .trim()
        .strip_prefix("0x")
        .or_else(|| device_id.trim().strip_prefix("0X"))
        .unwrap_or_else(|| device_id.trim());
    !hex.is_empty() && hex.len() <= 4 && hex.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Concrete Linux adapter supporting both live `/` and injectable `sysroot` directories for tests.
#[derive(Debug, Clone)]
pub struct LinuxAdapter {
    sysroot: PathBuf,
    fingerprint: LinuxDistroFingerprint,
}

impl LinuxAdapter {
    /// Creates an adapter bound to the live Linux root `/`.
    pub fn new() -> Self {
        Self::with_sysroot(PathBuf::from("/"))
    }

    /// Creates an adapter bound to a custom `sysroot` directory (useful for deterministic tests).
    pub fn with_sysroot(sysroot: PathBuf) -> Self {
        let fingerprint = probe_linux_distro_at(&sysroot);
        Self {
            sysroot,
            fingerprint,
        }
    }

    /// Creates an adapter with an explicit precomputed [`LinuxDistroFingerprint`].
    pub fn with_sysroot_and_fingerprint(
        sysroot: PathBuf,
        fingerprint: LinuxDistroFingerprint,
    ) -> Self {
        Self {
            sysroot,
            fingerprint,
        }
    }

    /// Returns the detected 4-axis distribution fingerprint.
    pub fn fingerprint(&self) -> &LinuxDistroFingerprint {
        &self.fingerprint
    }

    /// Guards writes under `/usr` when running on an immutable root filesystem.
    pub fn ensure_writable_path(&self, path: &Path) -> Result<(), PlatformError> {
        let raw = path.to_string_lossy();
        let is_posix_abs = raw.starts_with('/')
            && !raw.contains('\0')
            && !raw.contains('\n')
            && !raw.contains('\r')
            && !path
                .components()
                .any(|c| matches!(c, std::path::Component::ParentDir));
        if !is_safe_absolute_path(path) && !is_posix_abs {
            return Err(PlatformError::InvalidTarget(format!(
                "path must be absolute without '..': {}",
                path.display()
            )));
        }
        if self.fingerprint.is_immutable_root && path.starts_with("/usr") {
            return Err(PlatformError::ImmutableRoot(format!(
                "refusing write to {} on immutable root",
                path.display()
            )));
        }
        Ok(())
    }

    /// Reads `amdgpu` `power1_cap` (in microwatts) converted to milliwatts while honoring both
    /// the `D3cold` guard and the legacy `power1_cap` hang guard.
    pub fn read_amdgpu_power_cap_mw(
        &self,
        pci_bdf: &str,
        device_id: &str,
        legacy_hang_risk_flagged: bool,
    ) -> Result<Option<u32>, PlatformError> {
        if self.detect_dgpu_runtime_pm(pci_bdf) == RuntimePmState::Suspended {
            return Err(PlatformError::DeviceSuspended(pci_bdf.to_string()));
        }
        if !is_amdgpu_power1_cap_safe(
            device_id,
            self.fingerprint.kernel_version,
            legacy_hang_risk_flagged,
        ) {
            return Ok(None);
        }
        validate_pci_bdf(pci_bdf).map_err(|e| PlatformError::InvalidTarget(e.to_string()))?;
        let hwmon_dir = self
            .sysroot
            .join("sys/bus/pci/devices")
            .join(pci_bdf)
            .join("hwmon");
        let Ok(entries) = fs::read_dir(&hwmon_dir) else {
            return Ok(None);
        };
        for entry in entries.flatten() {
            let cap_path = entry.path().join("power1_cap");
            let Ok(raw) = fs::read_to_string(&cap_path) else {
                continue;
            };
            if let Ok(uw) = raw.trim().parse::<u64>() {
                return Ok(Some((uw / 1_000) as u32));
            }
        }
        Ok(None)
    }

    fn split_lock_path(&self) -> PathBuf {
        self.sysroot.join("proc/sys/kernel/split_lock_mitigate")
    }

    fn platform_profile_path(&self) -> PathBuf {
        self.sysroot.join("sys/firmware/acpi/platform_profile")
    }

    fn cpu0_governor_path(&self) -> PathBuf {
        self.sysroot
            .join("sys/devices/system/cpu/cpu0/cpufreq/scaling_governor")
    }

    fn write_sys_file(&self, path: &Path, content: &str) -> Result<ApplyOutcome, PlatformError> {
        match fs::write(path, content) {
            Ok(()) => Ok(ApplyOutcome::Unchanged), // Caller overrides with Applied
            Err(err) => {
                if let Some(outcome) = err
                    .raw_os_error()
                    .and_then(|errno| map_errno_to_outcome(errno, &path.display().to_string()))
                {
                    return Ok(outcome);
                }
                if err.kind() == std::io::ErrorKind::PermissionDenied {
                    return Ok(ApplyOutcome::SkippedProtected {
                        reason: format!("permission denied writing {}", path.display()),
                    });
                }
                if err.kind() == std::io::ErrorKind::NotFound {
                    return Ok(ApplyOutcome::SkippedUnavailable {
                        reason: format!("sysfs/proc path not present: {}", path.display()),
                    });
                }
                Err(PlatformError::Io(format!(
                    "failed writing {}: {err}",
                    path.display()
                )))
            }
        }
    }
}

impl Default for LinuxAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl PlatformAdapter for LinuxAdapter {
    fn probe_capabilities(&self) -> Result<HostCapabilities, PlatformError> {
        let logical_cores = std::thread::available_parallelism()
            .map(|n| n.get() as u32)
            .unwrap_or(1);
        let max_os_tier = if self.fingerprint.is_immutable_root {
            CapabilityTier::Tier2ExternalOverlay
        } else {
            CapabilityTier::Tier3OptInGameLayer
        };

        Ok(HostCapabilities {
            os: self.fingerprint.os_kind(),
            is_immutable_root: self.fingerprint.is_immutable_root,
            on_battery: detect_on_battery(&self.sysroot),
            is_handheld: self.fingerprint.is_handheld,
            cpu: CpuTopology {
                logical_cores,
                physical_cores: logical_cores,
                is_hybrid_pe: false,
                is_dual_ccd_x3d: false,
            },
            gpus: Vec::new(),
            kernel_version: self.fingerprint.kernel_version,
            has_ntsync: self.fingerprint.has_ntsync,
            has_gamescope: self.fingerprint.has_gamescope,
            has_mangohud: self.fingerprint.has_mangohud,
            has_etw_access: false,
            elevated_broker_available: !self.fingerprint.is_immutable_root
                && self.sysroot.join("usr/bin/pkexec").exists(),
            max_os_tier,
        })
    }

    fn probe_host_daemons(&self) -> HostDaemonState {
        self.fingerprint.daemons.clone()
    }

    fn read_setting(&self, key: &SettingKey) -> Result<Option<SettingValue>, PlatformError> {
        match key {
            SettingKey::LinuxPlatformProfile => Ok(fs::read_to_string(self.platform_profile_path())
                .ok()
                .map(|s| SettingValue::LinuxPlatformProfile(s.trim().to_string()))),
            SettingKey::LinuxCpuGovernor => Ok(fs::read_to_string(self.cpu0_governor_path())
                .ok()
                .map(|s| SettingValue::LinuxCpuGovernor(s.trim().to_string()))),
            SettingKey::LinuxSplitLockMitigate => Ok(fs::read_to_string(self.split_lock_path())
                .ok()
                .and_then(|s| match s.trim() {
                    "0" => Some(SettingValue::LinuxSplitLockMitigateDisabled(true)),
                    "1" => Some(SettingValue::LinuxSplitLockMitigateDisabled(false)),
                    _ => None,
                })),
            SettingKey::LinuxIoPriority { .. } => Ok(None),
            SettingKey::ManagedFile { path } => match fs::read(path) {
                Ok(bytes) => Ok(Some(SettingValue::FileSha256(
                    crate::sha256::sha256_bytes(&bytes),
                ))),
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(err) => Err(PlatformError::Io(err.to_string())),
            },
            _ => Ok(None),
        }
    }

    fn apply_setting(&self, target: &SettingTarget) -> Result<ApplyOutcome, PlatformError> {
        match target {
            SettingTarget::LinuxIoPriority(level) => {
                let spec = io_priority_payload(*level)?;
                if spec.is_none() {
                    // Explicit no-op: never clamp IOPRIO_DONT_SET (-2) to 0.
                    return Ok(ApplyOutcome::Unchanged);
                }
                Ok(ApplyOutcome::SkippedUnavailable {
                    reason: "direct ioprio_set requires elevated/syscall helper".to_string(),
                })
            }
            SettingTarget::LinuxSplitLockMitigate(disable_mitigation) => {
                if self.fingerprint.is_immutable_root {
                    return Err(PlatformError::ImmutableRoot(
                        "split_lock_mitigate write refused on immutable root".to_string(),
                    ));
                }
                let path = self.split_lock_path();
                let previous = self.read_setting(&SettingKey::LinuxSplitLockMitigate)?;
                let expected = SettingValue::LinuxSplitLockMitigateDisabled(*disable_mitigation);
                if previous.as_ref() == Some(&expected) {
                    return Ok(ApplyOutcome::Unchanged);
                }
                let payload = split_lock_mitigate_payload(*disable_mitigation);
                match self.write_sys_file(&path, payload)? {
                    ApplyOutcome::SkippedProtected { reason } => {
                        Ok(ApplyOutcome::SkippedProtected { reason })
                    }
                    ApplyOutcome::SkippedUnavailable { reason } => {
                        Ok(ApplyOutcome::SkippedUnavailable { reason })
                    }
                    _ => Ok(ApplyOutcome::Applied {
                        previous,
                        applied: expected,
                    }),
                }
            }
            SettingTarget::LinuxPlatformProfile(profile) => {
                if self.fingerprint.is_immutable_root {
                    return Err(PlatformError::ImmutableRoot(
                        "platform_profile write refused on immutable root".to_string(),
                    ));
                }
                let path = self.platform_profile_path();
                let previous = self.read_setting(&SettingKey::LinuxPlatformProfile)?;
                let expected = SettingValue::LinuxPlatformProfile(profile.clone());
                if previous.as_ref() == Some(&expected) {
                    return Ok(ApplyOutcome::Unchanged);
                }
                match self.write_sys_file(&path, profile)? {
                    ApplyOutcome::SkippedProtected { reason } => {
                        Ok(ApplyOutcome::SkippedProtected { reason })
                    }
                    ApplyOutcome::SkippedUnavailable { reason } => {
                        Ok(ApplyOutcome::SkippedUnavailable { reason })
                    }
                    _ => Ok(ApplyOutcome::Applied {
                        previous,
                        applied: expected,
                    }),
                }
            }
            SettingTarget::LinuxCpuGovernor(governor) => {
                if self.fingerprint.is_immutable_root {
                    return Err(PlatformError::ImmutableRoot(
                        "scaling_governor write refused on immutable root".to_string(),
                    ));
                }
                let path = self.cpu0_governor_path();
                let previous = self.read_setting(&SettingKey::LinuxCpuGovernor)?;
                let expected = SettingValue::LinuxCpuGovernor(governor.clone());
                if previous.as_ref() == Some(&expected) {
                    return Ok(ApplyOutcome::Unchanged);
                }
                match self.write_sys_file(&path, governor)? {
                    ApplyOutcome::SkippedProtected { reason } => {
                        Ok(ApplyOutcome::SkippedProtected { reason })
                    }
                    ApplyOutcome::SkippedUnavailable { reason } => {
                        Ok(ApplyOutcome::SkippedUnavailable { reason })
                    }
                    _ => Ok(ApplyOutcome::Applied {
                        previous,
                        applied: expected,
                    }),
                }
            }
            SettingTarget::GpuPowerLimitMw { pci_bdf, .. } => {
                if self.detect_dgpu_runtime_pm(pci_bdf) == RuntimePmState::Suspended {
                    return Err(PlatformError::DeviceSuspended(pci_bdf.clone()));
                }
                Ok(ApplyOutcome::SkippedUnavailable {
                    reason: "GPU power limit changes must go through the single elevated broker"
                        .to_string(),
                })
            }
            SettingTarget::ManagedFileReplace { path, .. } => {
                self.ensure_writable_path(path)?;
                Ok(ApplyOutcome::SkippedUnavailable {
                    reason: "ManagedFileReplace is executed via RevertEngine backup flow"
                        .to_string(),
                })
            }
            SettingTarget::PowerSchemeGuid(_)
            | SettingTarget::WindowsGpuPreference { .. }
            | SettingTarget::MacDisplayMode { .. }
            | SettingTarget::BackgroundEcoQos { .. } => Ok(ApplyOutcome::SkippedUnavailable {
                reason: "setting target not supported on Linux".to_string(),
            }),
            SettingTarget::ProcessPriority { .. } | SettingTarget::ProcessCpuSets { .. } => {
                Ok(ApplyOutcome::SkippedUnavailable {
                    reason: "direct process scheduling mutation requires safe helper".to_string(),
                })
            }
        }
    }

    fn watch_process_exit(
        &self,
        identity: ProcessIdentity,
    ) -> Result<Box<dyn ProcessExitWaiter>, PlatformError> {
        #[cfg(target_os = "linux")]
        {
            let _ = identity;
            Err(PlatformError::Unsupported(
                "pidfd exit watcher is provided by frameline-daemon event loop".to_string(),
            ))
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = identity;
            Err(PlatformError::Unsupported(
                "Linux process exit watching is only supported on Linux".to_string(),
            ))
        }
    }

    fn detect_dgpu_runtime_pm(&self, pci_bdf: &str) -> RuntimePmState {
        if validate_pci_bdf(pci_bdf).is_err() {
            return RuntimePmState::Unknown;
        }
        let status_path = self
            .sysroot
            .join("sys/bus/pci/devices")
            .join(pci_bdf)
            .join("power/runtime_status");
        fs::read_to_string(status_path)
            .map(|s| parse_runtime_pm_status(&s))
            .unwrap_or(RuntimePmState::Unknown)
    }
}

fn detect_on_battery(sysroot: &Path) -> bool {
    let ps_dir = sysroot.join("sys/class/power_supply");
    let Ok(entries) = fs::read_dir(ps_dir) else {
        return false;
    };
    for entry in entries.flatten() {
        let base = entry.path();
        let kind = fs::read_to_string(base.join("type")).unwrap_or_default();
        if kind.trim().eq_ignore_ascii_case("Battery") {
            let status = fs::read_to_string(base.join("status")).unwrap_or_default();
            if status.trim().eq_ignore_ascii_case("Discharging") {
                return true;
            }
        }
    }
    false
}

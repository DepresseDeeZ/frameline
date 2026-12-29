// SPDX-License-Identifier: Apache-2.0

//! Deterministic in-memory [`PlatformAdapter`] and [`ProcessExitWaiter`] for unit and integration tests.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use frameline_core::{
    ApplyOutcome, CapabilityTier, CpuTopology, HostCapabilities, HostDaemonState, OsKind,
    PlatformAdapter, PlatformError, ProcessExitWaiter, ProcessIdentity, RuntimePmState,
    SettingKey, SettingTarget, SettingValue,
};

/// Recorded operation performed against [`FakePlatformAdapter`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FakeOp {
    ProbeCapabilities,
    ProbeHostDaemons,
    ReadSetting(SettingKey),
    ApplySetting(SettingTarget),
    WatchProcessExit(ProcessIdentity),
    DetectDgpuRuntimePm(String),
    GpuPowerReadSkippedD3Cold(String),
    GpuPowerReadExecuted(String),
}

/// Scripted behavior for [`FakeExitWaiter`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FakeExitBehavior {
    /// Returns `Ok(Some(code))` on the first `wait()` call.
    ExitImmediately(i32),
    /// Returns `Ok(None)` `polls_before_exit` times, then `Ok(Some(code))`.
    ExitAfterTimeouts {
        polls_before_exit: usize,
        exit_code: i32,
    },
    /// Always returns `Ok(None)` (process still alive).
    StayAlive,
}

/// Deterministic [`ProcessExitWaiter`] returned by [`FakePlatformAdapter::watch_process_exit`].
#[derive(Debug)]
pub struct FakeExitWaiter {
    identity: ProcessIdentity,
    behavior: FakeExitBehavior,
    calls: usize,
    exited: bool,
}

impl FakeExitWaiter {
    /// Creates a new fake exit waiter for `identity`.
    pub fn new(identity: ProcessIdentity, behavior: FakeExitBehavior) -> Self {
        Self {
            identity,
            behavior,
            calls: 0,
            exited: false,
        }
    }

    /// Returns the watched process identity.
    pub fn identity(&self) -> ProcessIdentity {
        self.identity
    }

    /// Returns how many times `wait()` was invoked.
    pub fn call_count(&self) -> usize {
        self.calls
    }
}

impl ProcessExitWaiter for FakeExitWaiter {
    fn wait(&mut self, _timeout: Duration) -> Result<Option<i32>, PlatformError> {
        self.calls += 1;
        if self.exited {
            return Err(PlatformError::ProcessExited(self.identity));
        }
        match self.behavior {
            FakeExitBehavior::ExitImmediately(code) => {
                self.exited = true;
                Ok(Some(code))
            }
            FakeExitBehavior::ExitAfterTimeouts {
                polls_before_exit,
                exit_code,
            } => {
                if self.calls > polls_before_exit {
                    self.exited = true;
                    Ok(Some(exit_code))
                } else {
                    Ok(None)
                }
            }
            FakeExitBehavior::StayAlive => Ok(None),
        }
    }
}

#[derive(Debug)]
struct FakeState {
    caps: HostCapabilities,
    daemons: HostDaemonState,
    settings: HashMap<SettingKey, SettingValue>,
    protected_keys: HashMap<SettingKey, String>,
    unavailable_keys: HashMap<SettingKey, String>,
    runtime_pm: HashMap<String, RuntimePmState>,
    gpu_power_readings: HashMap<String, u32>,
    exit_behaviors: HashMap<ProcessIdentity, FakeExitBehavior>,
    already_exited: HashSet<ProcessIdentity>,
    ops: Vec<FakeOp>,
    apply_attempts: HashMap<SettingKey, usize>,
}

/// Thread-safe, deterministic in-memory [`PlatformAdapter`] for Wave 1/2/3 tests.
///
/// Mirrors every safety invariant of production adapters:
/// - `protected_keys` return [`ApplyOutcome::SkippedProtected`] once without retrying.
/// - `RuntimePmState::Suspended` (`D3cold`) skips GPU power reads immediately.
/// - `is_immutable_root` blocks [`SettingTarget::ManagedFileReplace`] under `/usr` and
///   system-wide Linux tuning targets that require mutable root paths.
#[derive(Debug, Clone)]
pub struct FakePlatformAdapter {
    inner: Arc<Mutex<FakeState>>,
}

impl Default for FakePlatformAdapter {
    fn default() -> Self {
        Self::new(default_caps(OsKind::LinuxMutable, false))
    }
}

impl FakePlatformAdapter {
    /// Creates a fake adapter with the provided host capabilities.
    pub fn new(caps: HostCapabilities) -> Self {
        Self {
            inner: Arc::new(Mutex::new(FakeState {
                caps,
                daemons: HostDaemonState::default(),
                settings: HashMap::new(),
                protected_keys: HashMap::new(),
                unavailable_keys: HashMap::new(),
                runtime_pm: HashMap::new(),
                gpu_power_readings: HashMap::new(),
                exit_behaviors: HashMap::new(),
                already_exited: HashSet::new(),
                ops: Vec::new(),
                apply_attempts: HashMap::new(),
            })),
        }
    }

    /// Creates a fake adapter configured as an immutable OS (SteamOS/Bazzite/ChimeraOS).
    pub fn immutable_linux() -> Self {
        Self::new(default_caps(OsKind::LinuxImmutable, true))
    }

    /// Replaces host capabilities.
    pub fn set_capabilities(&self, caps: HostCapabilities) {
        self.lock().caps = caps;
    }

    /// Replaces host daemon presence flags.
    pub fn set_host_daemons(&self, daemons: HostDaemonState) {
        self.lock().daemons = daemons;
    }

    /// Seeds an initial setting value.
    pub fn set_setting(&self, key: SettingKey, value: SettingValue) {
        self.lock().settings.insert(key, value);
    }

    /// Marks `key` as protected so `apply_setting` returns `ApplyOutcome::SkippedProtected`.
    pub fn inject_protected(&self, key: SettingKey, reason: impl Into<String>) {
        self.lock().protected_keys.insert(key, reason.into());
    }

    /// Marks `key` as unavailable so `apply_setting` returns `ApplyOutcome::SkippedUnavailable`.
    pub fn inject_unavailable(&self, key: SettingKey, reason: impl Into<String>) {
        self.lock().unavailable_keys.insert(key, reason.into());
    }

    /// Sets the PCIe runtime PM state (`Active`, `Suspended`/`D3cold`, `Unknown`) for `pci_bdf`.
    pub fn set_runtime_pm(&self, pci_bdf: impl Into<String>, state: RuntimePmState) {
        self.lock().runtime_pm.insert(pci_bdf.into(), state);
    }

    /// Seeds a fake GPU power reading (in milliwatts) for `pci_bdf`.
    pub fn set_gpu_power_mw(&self, pci_bdf: impl Into<String>, power_mw: u32) {
        self.lock()
            .gpu_power_readings
            .insert(pci_bdf.into(), power_mw);
    }

    /// Reads GPU power (mW) while strictly honoring the `D3cold` guard.
    ///
    /// When `runtime_pm` is [`RuntimePmState::Suspended`], returns `Ok(None)` immediately and
    /// logs [`FakeOp::GpuPowerReadSkippedD3Cold`] without executing the underlying power read.
    pub fn read_gpu_power_guarded(&self, pci_bdf: &str) -> Result<Option<u32>, PlatformError> {
        let mut guard = self.lock();
        let state = guard
            .runtime_pm
            .get(pci_bdf)
            .copied()
            .unwrap_or(RuntimePmState::Unknown);
        guard.ops.push(FakeOp::DetectDgpuRuntimePm(pci_bdf.to_string()));
        if state == RuntimePmState::Suspended {
            guard
                .ops
                .push(FakeOp::GpuPowerReadSkippedD3Cold(pci_bdf.to_string()));
            return Ok(None);
        }
        guard
            .ops
            .push(FakeOp::GpuPowerReadExecuted(pci_bdf.to_string()));
        Ok(guard.gpu_power_readings.get(pci_bdf).copied())
    }

    /// Configures scripted exit-waiter behavior for `identity`.
    pub fn set_exit_behavior(&self, identity: ProcessIdentity, behavior: FakeExitBehavior) {
        self.lock().exit_behaviors.insert(identity, behavior);
    }

    /// Marks `identity` as already exited before `watch_process_exit` is called.
    pub fn mark_process_exited(&self, identity: ProcessIdentity) {
        self.lock().already_exited.insert(identity);
    }

    /// Returns a snapshot of the recorded operation log.
    pub fn ops(&self) -> Vec<FakeOp> {
        self.lock().ops.clone()
    }

    /// Clears the recorded operation log.
    pub fn clear_ops(&self) {
        self.lock().ops.clear();
    }

    /// Returns the number of times `apply_setting` was invoked for `key`.
    pub fn apply_attempt_count(&self, key: &SettingKey) -> usize {
        self.lock().apply_attempts.get(key).copied().unwrap_or(0)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, FakeState> {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl PlatformAdapter for FakePlatformAdapter {
    fn probe_capabilities(&self) -> Result<HostCapabilities, PlatformError> {
        let mut guard = self.lock();
        guard.ops.push(FakeOp::ProbeCapabilities);
        Ok(guard.caps.clone())
    }

    fn probe_host_daemons(&self) -> HostDaemonState {
        let mut guard = self.lock();
        guard.ops.push(FakeOp::ProbeHostDaemons);
        guard.daemons.clone()
    }

    fn read_setting(&self, key: &SettingKey) -> Result<Option<SettingValue>, PlatformError> {
        let mut guard = self.lock();
        guard.ops.push(FakeOp::ReadSetting(key.clone()));
        Ok(guard.settings.get(key).cloned())
    }

    fn apply_setting(&self, target: &SettingTarget) -> Result<ApplyOutcome, PlatformError> {
        let key = target.key();
        let mut guard = self.lock();
        guard.ops.push(FakeOp::ApplySetting(target.clone()));
        *guard.apply_attempts.entry(key.clone()).or_insert(0) += 1;

        match target {
            SettingTarget::ManagedFileReplace { path, .. }
                if guard.caps.is_immutable_root && path.starts_with("/usr") =>
            {
                return Err(PlatformError::ImmutableRoot(path.display().to_string()));
            }
            SettingTarget::GpuPowerLimitMw { pci_bdf, .. }
                if guard.runtime_pm.get(pci_bdf).copied() == Some(RuntimePmState::Suspended) =>
            {
                return Err(PlatformError::DeviceSuspended(pci_bdf.clone()));
            }
            // `LinuxIoPriority(None)` MUST leave I/O priority completely untouched.
            SettingTarget::LinuxIoPriority(None) => {
                return Ok(ApplyOutcome::Unchanged);
            }
            _ => {}
        }

        if let Some(reason) = guard.protected_keys.get(&key).cloned() {
            return Ok(ApplyOutcome::SkippedProtected { reason });
        }

        if let Some(reason) = guard.unavailable_keys.get(&key).cloned() {
            return Ok(ApplyOutcome::SkippedUnavailable { reason });
        }

        let Some(next_value) = target.as_value() else {
            // For ManagedFileReplace in fake mode, record a deterministic marker.
            return Ok(ApplyOutcome::SkippedUnavailable {
                reason: "fake adapter does not write ManagedFileReplace bytes".to_string(),
            });
        };

        let previous = guard.settings.get(&key).cloned();
        if previous.as_ref() == Some(&next_value) {
            return Ok(ApplyOutcome::Unchanged);
        }
        guard.settings.insert(key, next_value.clone());
        Ok(ApplyOutcome::Applied {
            previous,
            applied: next_value,
        })
    }

    fn watch_process_exit(
        &self,
        identity: ProcessIdentity,
    ) -> Result<Box<dyn ProcessExitWaiter>, PlatformError> {
        let mut guard = self.lock();
        guard.ops.push(FakeOp::WatchProcessExit(identity));
        if guard.already_exited.contains(&identity) {
            return Err(PlatformError::ProcessExited(identity));
        }
        let behavior = guard
            .exit_behaviors
            .get(&identity)
            .copied()
            .unwrap_or(FakeExitBehavior::ExitImmediately(0));
        Ok(Box::new(FakeExitWaiter::new(identity, behavior)))
    }

    fn detect_dgpu_runtime_pm(&self, pci_bdf: &str) -> RuntimePmState {
        let mut guard = self.lock();
        guard
            .ops
            .push(FakeOp::DetectDgpuRuntimePm(pci_bdf.to_string()));
        guard
            .runtime_pm
            .get(pci_bdf)
            .copied()
            .unwrap_or(RuntimePmState::Unknown)
    }
}

fn default_caps(os: OsKind, is_immutable_root: bool) -> HostCapabilities {
    HostCapabilities {
        os,
        is_immutable_root,
        on_battery: false,
        is_handheld: false,
        cpu: CpuTopology {
            logical_cores: 8,
            physical_cores: 4,
            is_hybrid_pe: false,
            is_dual_ccd_x3d: false,
        },
        gpus: Vec::new(),
        kernel_version: Some((6, 12)),
        has_ntsync: false,
        has_gamescope: false,
        has_mangohud: false,
        has_etw_access: false,
        elevated_broker_available: false,
        max_os_tier: if is_immutable_root {
            CapabilityTier::Tier2ExternalOverlay
        } else {
            CapabilityTier::Tier3OptInGameLayer
        },
    }
}

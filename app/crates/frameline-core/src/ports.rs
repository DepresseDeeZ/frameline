// SPDX-License-Identifier: Apache-2.0

//! External port traits implemented in `frameline-platform` and `frameline-metrics`.

use core::time::Duration;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::types::{
    ApplyOutcome, HostCapabilities, HostDaemonState, PlatformError, ProcessIdentity,
    RuntimePmState, SettingKey, SettingTarget, SettingValue,
};

/// Opaque exit-waiter port returned by [`PlatformAdapter::watch_process_exit`].
pub trait ProcessExitWaiter: Send {
    /// Blocks up to `timeout` waiting for the target process to terminate.
    /// Returns `Ok(Some(exit_code))` on exit, `Ok(None)` on timeout.
    fn wait(&mut self, timeout: Duration) -> Result<Option<i32>, PlatformError>;
}

/// Platform seam with concrete adapters in `frameline-platform`:
/// Windows, Linux, macOS, and `FakePlatformAdapter`.
///
/// Error invariant: `ERROR_ACCESS_DENIED` / `EPERM` maps to [`ApplyOutcome::SkippedProtected`],
/// never retried in a loop, and never escalated via bypasses.
pub trait PlatformAdapter: Send + Sync {
    fn probe_capabilities(&self) -> Result<HostCapabilities, PlatformError>;
    fn probe_host_daemons(&self) -> HostDaemonState;
    fn read_setting(&self, key: &SettingKey) -> Result<Option<SettingValue>, PlatformError>;
    fn apply_setting(&self, target: &SettingTarget) -> Result<ApplyOutcome, PlatformError>;
    fn watch_process_exit(
        &self,
        identity: ProcessIdentity,
    ) -> Result<Box<dyn ProcessExitWaiter>, PlatformError>;
    /// `D3cold` guard invoked before any NVML query on hybrid laptops.
    fn detect_dgpu_runtime_pm(&self, pci_bdf: &str) -> RuntimePmState;
}

/// Filter selecting which process/swapchain to capture metrics from.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TargetFilter {
    pub pid: Option<u32>,
    pub exe_name: Option<String>,
    pub track_all_foreground: bool,
}

/// Options controlling metric capture overhead.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptureOpts {
    pub track_gpu_busy: bool,
    pub track_pc_latency: bool,
    pub track_frame_type: bool,
    pub ring_capacity: usize,
}

impl Default for CaptureOpts {
    fn default() -> Self {
        Self {
            track_gpu_busy: true,
            track_pc_latency: true,
            track_frame_type: true,
            ring_capacity: 16_384,
        }
    }
}

/// Distinguishes application-rendered frames from generated/interpolated frames.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FrameType {
    #[default]
    Application,
    Generated,
    Repeated,
    Unknown,
}

/// Normalized per-frame telemetry record stored in fixed-capacity ring buffers.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct FrameSample {
    pub present_ts_ns: u64,
    pub frame_ms: f64,
    pub display_ms: f64,
    pub gpu_busy_ms: f64,
    pub cpu_busy_ms: f64,
    pub cpu_wait_ms: f64,
    pub gpu_wait_ms: f64,
    pub pc_latency_ms: Option<f64>,
    pub frame_type: FrameType,
    pub dropped: bool,
    pub layer_index: u32,
}

/// Low-frequency host telemetry snapshot (polled >=1000 ms only while requested).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct SystemSnapshot {
    pub timestamp_ns: u64,
    pub cpu_total_pct: f64,
    pub max_single_thread_pct: f64,
    pub gpu_util_pct: Option<f64>,
    pub gpu_temp_c: Option<f64>,
    pub cpu_temp_c: Option<f64>,
    pub gpu_power_w: Option<f64>,
    pub gpu_power_limited: bool,
    pub thermal_throttling: bool,
    pub vram_used_mb: Option<u64>,
    pub vram_budget_mb: Option<u64>,
    pub shared_gpu_mem_mb: Option<u64>,
    pub hard_page_faults_per_sec: f64,
}

/// Health summary returned when stopping capture.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CaptureHealth {
    pub frames_captured: u64,
    pub lost_events: u64,
    pub notes: Vec<String>,
}

/// Error type for [`MetricsBackend`] adapters.
#[derive(Debug, Clone, PartialEq, Eq, Error, Serialize, Deserialize)]
pub enum MetricsError {
    #[error("capture already active")]
    AlreadyRunning,
    #[error("capture is not running")]
    NotRunning,
    #[error("insufficient telemetry permissions: {0}")]
    AccessDenied(String),
    #[error("dGPU suspended in D3cold: {0}")]
    DeviceSuspended(String),
    #[error("telemetry backend error: {0}")]
    Backend(String),
    #[error("fixture parse error: {0}")]
    Parse(String),
}

/// External seam with 4 real adapters in `frameline-metrics`:
/// `PresentMonEtw`, `LinuxProcSysfs`, `MacosReadOnly`, and `ReplayFixture`.
///
/// Performance invariant: fixed pre-allocated ring buffers; zero allocations in `drain_batch`.
pub trait MetricsBackend: Send {
    fn start_capture(&mut self, filter: TargetFilter, opts: CaptureOpts)
    -> Result<(), MetricsError>;
    fn drain_batch(&mut self, out: &mut [FrameSample]) -> usize;
    fn poll_system_snapshot(&mut self) -> Result<SystemSnapshot, MetricsError>;
    fn stop_capture(&mut self) -> Result<CaptureHealth, MetricsError>;
}

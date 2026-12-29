// SPDX-License-Identifier: Apache-2.0

//! Pure domain model, port traits, planner, bottleneck classifier, conflict auditor,
//! PCIe dual-GPU link calculator, exact statistical formulas, and IPC v1 wire protocol.
//!
//! This crate has zero OS/IO dependencies so planning, safety gates, and math can be
//! tested deterministically on every platform.

pub mod bottleneck;
pub mod conflicts;
pub mod ipc;
pub mod pcie;
pub mod planner;
pub mod ports;
pub mod stats;
pub mod types;

pub use bottleneck::{
    BottleneckConfidence, BottleneckRegime, BottleneckReport, CaptureContext, MetricWindow,
    classify_bottleneck,
};
pub use conflicts::{
    ConflictCode, ConflictFinding, ConflictSeverity, ConflictSnapshot, audit_conflicts,
};
pub use ipc::{
    IPC_VERSION, IpcCommand, IpcError, IpcResponseBody, MAX_FRAME_BYTES, RequestEnvelope,
    ResponseEnvelope, decode_frame, encode_frame,
};
pub use pcie::{
    DEFAULT_WARN_RATIO, DualGpuFeasibility, DualGpuLinkRequest, PcieVerdict,
    evaluate_dual_gpu_link, sharpness_pct_to_gamescope,
};
pub use planner::{
    OptimizationPlan, PlanDecisionNote, PlanInput, PlannedAction, plan_session,
    split_lock_sysctl_value,
};
pub use ports::{
    CaptureHealth, CaptureOpts, FrameSample, FrameType, MetricsBackend, MetricsError,
    PlatformAdapter, ProcessExitWaiter, SystemSnapshot, TargetFilter,
};
pub use stats::{
    BenchmarkClaim, BenchmarkStats, ComparisonInput, ComparisonVerdict, FgColumnSummary,
    LatencySource, OutlierFilter, PairedComparisonReport, RawAndFiltered, VarianceBuckets,
    compute_benchmark_stats, compute_frame_stats_filtered, evaluate_paired_comparison,
    harmonic_avg_fps, quantile_r8,
};
pub use types::{
    AntiCheatAssessment, AntiCheatSignalSource, AntiCheatStatus, ApplyOutcome, CapabilityTier,
    CpuTopology, DisplayMode, DriverProfilePin, DriverState, FrameCapStrategy, GameProfile,
    GpuInfo, GpuPref, GpuVendor, HostCapabilities, HostDaemonState, IoPrioLevel, OsKind,
    OverlayMode, PlatformError, PriorityClass, ProcessIdentity, ProfileDisplay, ProfileFrameCap,
    ProfileLaunchEnv, ProfileMatch, ProfileOverlay, ProfilePowerAndScheduler, ProfileSafety,
    ProfileUpscalingAndFg, RuntimePmState, SafetyClassification, SessionId, SettingKey,
    SettingTarget, SettingValue,
};

// SPDX-License-Identifier: Apache-2.0

//! Pure headless UI state machine for Frameline.
//!
//! Zero GPU, display, or OS dependencies so every transition, anti-cheat clamp,
//! Tier 3 hard-block, Revert All dispatch, and offline Dual-GPU calculation can
//! be tested deterministically in unit/integration tests.

use std::collections::BTreeMap;

use frameline_core::bottleneck::BottleneckReport;
use frameline_core::conflicts::ConflictFinding;
use frameline_core::ipc::{IpcCommand, IpcResponseBody, ResponseEnvelope};
use frameline_core::pcie::{
    DualGpuFeasibility, DualGpuLinkRequest, evaluate_dual_gpu_link, sharpness_pct_to_gamescope,
};
use frameline_core::stats::{
    FgColumnSummary, OutlierFilter, PairedComparisonReport, RawAndFiltered,
};
use frameline_core::types::{
    AntiCheatAssessment, AntiCheatStatus, CapabilityTier, GameProfile, OverlayMode,
    SafetyClassification, SessionId,
};

use crate::overlay::OverlayWindowSpec;

/// Honest trade-off chip displayed beside tuning controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TradeOffChip {
    pub control: &'static str,
    pub chip: &'static str,
    pub note: &'static str,
}

/// Static trade-off chips shown across Overview and Profiles tabs.
pub const TRADE_OFF_CHIPS: &[TradeOffChip] = &[
    TradeOffChip {
        control: "Display Scaling",
        chip: "+FPS / -detail",
        note: "Spatial scaling (gamescope FSR/NIS) also scales HUD/text and disables direct scanout.",
    },
    TradeOffChip {
        control: "Frame Cap",
        chip: "+pacing / +0..1 frame latency",
        note: "Keep exactly one active limiter to avoid pacing distortion.",
    },
    TradeOffChip {
        control: "Upscaling",
        chip: "+FPS / -native sharpness / +VRAM",
        note: "Temporal upscaling reduces internal render cost; RTX 20/30 favors DLSS 4 Model K over FP8 paths.",
    },
    TradeOffChip {
        control: "Frame Generation",
        chip: "+smoothness / +latency / +VRAM",
        note: "Causal wait floor delta-L >= T_base applies; monitor Base/Rendered FPS separately.",
    },
    TradeOffChip {
        control: "Power & Scheduler",
        chip: "+sustained clocks / +power / +heat",
        note: "Reverted on session stop; High Performance plan blocked on battery and dual-CCD X3D CPUs.",
    },
    TradeOffChip {
        control: "External Overlay",
        chip: "+visibility / +0.1-0.5 ms GPU (Estimate)",
        note: "Default OFF; even tiny second-client GPU ticks can add cost on a 97-100% busy GPU.",
    },
];

/// Honest epistemic and anti-cheat disclosures shown in Safety & Diff and footer copy.
pub const HONEST_DISCLOSURES: &[&str] = &[
    "Physical trade-off floor: lossless visual quality, zero interpolation latency, and zero GPU/VRAM cost simultaneously is impossible (Nyquist-Shannon + causal wait floor).",
    "Anti-cheat honesty: no third-party tool can guarantee zero anti-cheat ban risk. Frameline operates in user mode only, avoids injection/memory reads/driver probing, and fails closed.",
    "Overlay default is OFF (0 MiB VRAM, 0% GPU overhead) during normal play and benchmarking. Tier 2 external overlays never set capture-exclusion display affinity flags.",
    "Frame Generation honesty: when driver-level FG (Smooth Motion / AFMF 2.1) is active, PresentMon FPS reflects Base/Native Present FPS only.",
    "Dual-GPU warning ratio (default 0.40) is a configurable heuristic design Estimate, not a vendor specification.",
    "Closing this window exits Frameline UI completely (0 B residual GUI RAM/VRAM, no hidden tray WebView).",
];

/// Top-level power button state machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PowerPhase {
    Idle,
    Starting,
    Boosted,
    Reverting,
    Error(String),
}

/// Active dashboard navigation tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UiTab {
    Overview,
    Profiles,
    Benchmark,
    DualGpu,
    SafetyAndDiff,
}

impl UiTab {
    pub const ALL: [Self; 5] = [
        Self::Overview,
        Self::Profiles,
        Self::Benchmark,
        Self::DualGpu,
        Self::SafetyAndDiff,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Profiles => "Profiles",
            Self::Benchmark => "Bench",
            Self::DualGpu => "Dual-GPU",
            Self::SafetyAndDiff => "Safety & Diff",
        }
    }
}

/// Typed intent emitted by [`UiState`] for execution by [`crate::ipc_client::IpcClient`].
#[derive(Debug, Clone, PartialEq)]
pub enum SessionIntent {
    StartSession {
        profile_id: String,
        dry_run: bool,
        apply_and_exit: bool,
    },
    StopSession {
        session_id: Option<SessionId>,
    },
    RevertAll,
    RefreshStatus,
    RefreshDiff,
    SaveProfile {
        profile: Box<GameProfile>,
    },
    AuditConflicts,
    RunBenchmark {
        profile_id: String,
        runs: u32,
        warmup: u32,
        duration_secs: u32,
    },
    CancelMetricsSubscription,
}

impl SessionIntent {
    /// Converts this UI intent into its exact IPC v1 wire command.
    pub fn into_ipc_command(self) -> IpcCommand {
        match self {
            Self::StartSession {
                profile_id,
                dry_run,
                apply_and_exit,
            } => IpcCommand::StartSession {
                profile_id,
                dry_run,
                apply_and_exit,
            },
            Self::StopSession { session_id } => IpcCommand::StopSession { session_id },
            Self::RevertAll => IpcCommand::RevertAll,
            Self::RefreshStatus => IpcCommand::GetStatus,
            Self::RefreshDiff => IpcCommand::GetDiff,
            Self::SaveProfile { profile } => IpcCommand::SaveProfile { profile },
            Self::AuditConflicts => IpcCommand::AuditConflicts { snapshot: None },
            Self::RunBenchmark {
                profile_id,
                runs,
                warmup,
                duration_secs,
            } => IpcCommand::RunBenchmark {
                profile_id,
                runs,
                warmup,
                duration_secs,
            },
            Self::CancelMetricsSubscription => IpcCommand::SubscribeMetrics {
                ttl_secs: 0,
                cancel: true,
            },
        }
    }
}

/// Status of an entry inside the active session diff drawer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DiffStatus {
    Applied,
    Reverted,
    DriftSkipped,
    SkippedProtected,
}

impl DiffStatus {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Applied => "APPLIED",
            Self::Reverted => "REVERTED",
            Self::DriftSkipped => "DRIFT_SKIPPED",
            Self::SkippedProtected => "SKIPPED_PROTECTED",
        }
    }
}

/// One row displayed in the diff drawer and Safety & Diff tab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffEntryView {
    pub key_label: String,
    pub from_label: String,
    pub to_label: String,
    pub status: DiffStatus,
}

/// Single pre-flight gate item inside the Benchmark tab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BenchmarkChecklistItem {
    pub label: &'static str,
    pub passed: bool,
    pub detail: String,
}

/// Benchmark run configuration matching `frameline bench run` defaults.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BenchmarkConfig {
    pub runs: u32,
    pub warmup: u32,
    pub duration_secs: u32,
    pub filter: OutlierFilter,
}

impl Default for BenchmarkConfig {
    fn default() -> Self {
        Self {
            runs: 5,
            warmup: 1,
            duration_secs: 60,
            filter: OutlierFilter::None,
        }
    }
}

/// Complete headless state backing `FramelineApp`.
#[derive(Debug, Clone)]
pub struct UiState {
    pub active_tab: UiTab,
    pub power_phase: PowerPhase,
    pub active_session_id: Option<SessionId>,
    pub daemon_connected: bool,
    pub daemon_status_message: String,
    pub dry_run: bool,
    pub apply_and_exit: bool,
    pub profile: GameProfile,
    pub steam_app_id_text: String,
    pub target_fps_text: String,
    pub render_res_text: String,
    pub output_res_text: String,
    pub throttle_apps_text: String,
    pub env_proton_text: String,
    pub env_linux_native_text: String,
    pub env_macos_text: String,
    pub env_windows_text: String,
    pub profile_dirty: bool,
    pub anti_cheat: AntiCheatAssessment,
    pub requested_tier: CapabilityTier,
    pub tier3_opt_in_requested: bool,
    pub effective_tier: CapabilityTier,
    pub tier3_hard_blocked: bool,
    pub overlay_spec: OverlayWindowSpec,
    pub mpo_active: bool,
    pub diff_drawer_open: bool,
    pub active_diffs: Vec<DiffEntryView>,
    pub skipped_notes: Vec<String>,
    pub bottleneck_report: Option<BottleneckReport>,
    pub conflict_findings: Vec<ConflictFinding>,
    pub bench_config: BenchmarkConfig,
    pub bench_checklist: Vec<BenchmarkChecklistItem>,
    pub bench_fg_summary: Option<FgColumnSummary>,
    pub bench_raw_and_filtered: Option<RawAndFiltered>,
    pub bench_comparison: Option<PairedComparisonReport>,
    pub dual_gpu_request: DualGpuLinkRequest,
    pub dual_gpu_result: DualGpuFeasibility,
    pub metrics_subscribed: bool,
    pub last_error: Option<String>,
    pub last_notice: Option<String>,
    pub pending_intents: Vec<SessionIntent>,
}

impl Default for UiState {
    fn default() -> Self {
        Self::new()
    }
}

impl UiState {
    /// Creates a safe fail-closed initial state:
    /// - Anti-cheat status defaults to `Unknown` (Tier 3 hard-blocked)
    /// - Live overlay defaults to `Off` (`overlay_spec.enabled == false`)
    /// - Inline Dual-GPU calculator is pre-evaluated (4K FP16 HDR PCIe 3.0 x4 @ 60 Hz)
    pub fn new() -> Self {
        let profile = GameProfile::minimal("custom:default", "Default Profile");
        let dual_gpu_request = DualGpuLinkRequest::new(3, 4, 3840, 2160, 8, 60.0);
        let dual_gpu_result = evaluate_dual_gpu_link(&dual_gpu_request);
        let overlay_spec = OverlayWindowSpec::from_profile(&profile.overlay, true);

        let mut state = Self {
            active_tab: UiTab::Overview,
            power_phase: PowerPhase::Idle,
            active_session_id: None,
            daemon_connected: false,
            daemon_status_message: "Daemon offline — inline Dual-GPU calculator & profile editor ready."
                .to_string(),
            dry_run: false,
            apply_and_exit: false,
            steam_app_id_text: String::new(),
            target_fps_text: String::new(),
            render_res_text: String::new(),
            output_res_text: String::new(),
            throttle_apps_text: String::new(),
            env_proton_text: String::new(),
            env_linux_native_text: String::new(),
            env_macos_text: String::new(),
            env_windows_text: String::new(),
            profile,
            profile_dirty: false,
            anti_cheat: AntiCheatAssessment::unknown(),
            requested_tier: CapabilityTier::Tier2ExternalOverlay,
            tier3_opt_in_requested: false,
            effective_tier: CapabilityTier::Tier1OsSchedulerPower,
            tier3_hard_blocked: true,
            overlay_spec,
            mpo_active: true,
            diff_drawer_open: false,
            active_diffs: Vec::new(),
            skipped_notes: Vec::new(),
            bottleneck_report: None,
            conflict_findings: Vec::new(),
            bench_config: BenchmarkConfig::default(),
            bench_checklist: default_benchmark_checklist(),
            bench_fg_summary: None,
            bench_raw_and_filtered: None,
            bench_comparison: None,
            dual_gpu_request,
            dual_gpu_result,
            metrics_subscribed: false,
            last_error: None,
            last_notice: None,
            pending_intents: Vec::new(),
        };
        state.recompute_tier();
        state
    }

    /// Dominant label on the primary power button.
    pub const fn power_button_label(&self) -> &'static str {
        match self.power_phase {
            PowerPhase::Idle => "Boost / Launch",
            PowerPhase::Starting => "Starting…",
            PowerPhase::Boosted => "Stop / Revert",
            PowerPhase::Reverting => "Reverting…",
            PowerPhase::Error(_) => "Retry Boost / Launch",
        }
    }

    /// Whether the dominant power button is currently clickable.
    pub const fn power_button_enabled(&self) -> bool {
        !matches!(
            self.power_phase,
            PowerPhase::Starting | PowerPhase::Reverting
        )
    }

    /// Handles clicking the dominant Power Button (`Boost / Launch` <-> `Stop / Revert`).
    pub fn on_power_button_pressed(&mut self) -> Option<SessionIntent> {
        self.sync_profile_text_fields();
        let intent = match self.power_phase {
            PowerPhase::Idle | PowerPhase::Error(_) => {
                self.last_error = None;
                self.power_phase = PowerPhase::Starting;
                SessionIntent::StartSession {
                    profile_id: self.profile.id.clone(),
                    dry_run: self.dry_run,
                    apply_and_exit: self.apply_and_exit,
                }
            }
            PowerPhase::Boosted => {
                self.power_phase = PowerPhase::Reverting;
                SessionIntent::StopSession {
                    session_id: self.active_session_id.clone(),
                }
            }
            PowerPhase::Starting | PowerPhase::Reverting => return None,
        };
        self.pending_intents.push(intent.clone());
        Some(intent)
    }

    /// Handles clicking the persistent `Revert All Changes` action.
    pub fn on_revert_all_pressed(&mut self) -> SessionIntent {
        self.last_error = None;
        self.power_phase = PowerPhase::Reverting;
        let intent = SessionIntent::RevertAll;
        self.pending_intents.push(intent.clone());
        intent
    }

    /// Marks the daemon as offline cleanly without panicking.
    pub fn mark_daemon_offline(&mut self, reason: impl Into<String>) {
        let reason_str = reason.into();
        self.daemon_connected = false;
        self.metrics_subscribed = false;
        self.daemon_status_message =
            format!("Daemon offline ({reason_str}) — inline Dual-GPU calculator still active.");
        if matches!(
            self.power_phase,
            PowerPhase::Starting | PowerPhase::Reverting
        ) {
            self.power_phase = PowerPhase::Error(format!("Daemon offline: {reason_str}"));
            self.last_error = Some(reason_str);
        }
    }

    /// Applies a decoded IPC v1 [`ResponseEnvelope`] to local UI state.
    pub fn apply_response(&mut self, resp: &ResponseEnvelope, origin: &IpcCommand) {
        self.daemon_connected = true;
        self.daemon_status_message = "Daemon connected (IPC v1)".to_string();

        match &resp.result {
            IpcResponseBody::Ok {
                session_id,
                effective_tier,
                applied,
                skipped,
                conflicts,
                plan,
                dual_gpu,
                payload: _,
            } => {
                self.last_error = None;
                if let Some(tier) = effective_tier {
                    self.effective_tier = *tier;
                }
                if !conflicts.is_empty() || matches!(origin, IpcCommand::AuditConflicts { .. }) {
                    self.conflict_findings.clone_from(conflicts);
                }
                if !skipped.is_empty() || matches!(origin, IpcCommand::StartSession { .. }) {
                    self.skipped_notes = skipped
                        .iter()
                        .map(|s| format!("{}: {}", s.key, s.reason))
                        .collect();
                }
                if let Some(plan_box) = plan {
                    self.effective_tier = plan_box.effective_tier;
                    self.tier3_hard_blocked = plan_box.tier3_hard_blocked;
                }
                if let Some(dg) = dual_gpu {
                    self.dual_gpu_result = dg.clone();
                }
                if !applied.is_empty()
                    || matches!(origin, IpcCommand::GetDiff | IpcCommand::RevertAll)
                {
                    let status = if matches!(origin, IpcCommand::RevertAll) {
                        DiffStatus::Reverted
                    } else {
                        DiffStatus::Applied
                    };
                    self.active_diffs = applied
                        .iter()
                        .map(|entry| DiffEntryView {
                            key_label: format!("{:?}", entry.key),
                            from_label: entry
                                .from
                                .as_ref()
                                .map(|v| format!("{v:?}"))
                                .unwrap_or_else(|| "<none>".to_string()),
                            to_label: format!("{:?}", entry.to),
                            status,
                        })
                        .collect();
                }

                match origin {
                    IpcCommand::StartSession { .. } => {
                        self.active_session_id.clone_from(session_id);
                        self.power_phase = PowerPhase::Boosted;
                        self.last_notice = Some("Session started safely.".to_string());
                    }
                    IpcCommand::StopSession { .. } => {
                        self.active_session_id = None;
                        self.power_phase = PowerPhase::Idle;
                        self.last_notice = Some("Session stopped and reverted.".to_string());
                    }
                    IpcCommand::RevertAll => {
                        self.active_session_id = None;
                        self.power_phase = PowerPhase::Idle;
                        self.last_notice = Some("All tracked changes reverted.".to_string());
                    }
                    IpcCommand::SaveProfile { .. } => {
                        self.profile_dirty = false;
                        self.last_notice = Some(format!("Saved profile '{}'.", self.profile.id));
                    }
                    IpcCommand::SubscribeMetrics { cancel, .. } => {
                        self.metrics_subscribed = !cancel;
                    }
                    IpcCommand::GetStatus => {
                        if let Some(sid) = session_id {
                            self.active_session_id = Some(sid.clone());
                            self.power_phase = PowerPhase::Boosted;
                        } else if matches!(self.power_phase, PowerPhase::Starting) {
                            self.power_phase = PowerPhase::Idle;
                        }
                    }
                    IpcCommand::AuditConflicts { .. } => {
                        self.last_notice = Some(format!(
                            "Conflict audit complete ({} finding(s)).",
                            self.conflict_findings.len()
                        ));
                    }
                    IpcCommand::RunBenchmark { .. } => {
                        self.last_notice = Some("Benchmark completed.".to_string());
                    }
                    _ => {}
                }
            }
            IpcResponseBody::Error { code, message } => {
                let full = format!("{code}: {message}");
                self.last_error = Some(full.clone());
                self.power_phase = PowerPhase::Error(full);
            }
        }
    }

    /// Updates passive anti-cheat status and immediately enforces fail-closed tier clamping.
    pub fn set_anti_cheat(&mut self, assessment: AntiCheatAssessment) {
        self.anti_cheat = assessment;
        self.recompute_tier();
    }

    /// Updates profile safety classification and immediately enforces fail-closed tier clamping.
    pub fn set_profile_classification(&mut self, classification: SafetyClassification) {
        self.profile.safety.classification = classification;
        self.profile_dirty = true;
        self.recompute_tier();
    }

    /// Updates requested ceiling tier and immediately enforces fail-closed tier clamping.
    pub fn set_requested_tier(&mut self, tier: CapabilityTier) {
        self.requested_tier = tier;
        self.profile.safety.max_tier = tier;
        self.profile_dirty = true;
        self.recompute_tier();
    }

    /// Attempts to toggle Tier 3 game-layer / `.ini` opt-in.
    ///
    /// Hard-blocked whenever anti-cheat is detected (even if manual Offline SP
    /// override is checked) or status is `Unknown` without Offline SP confirmation.
    pub fn set_tier3_opt_in(&mut self, enabled: bool) -> Result<(), &'static str> {
        self.recompute_tier();
        if enabled && self.tier3_hard_blocked {
            self.tier3_opt_in_requested = false;
            self.profile.safety.allow_tier3_ini_edits = false;
            return Err(
                "Tier 3 is hard-blocked while anti-cheat is detected or status is Unknown.",
            );
        }
        self.tier3_opt_in_requested = enabled;
        self.profile.safety.allow_tier3_ini_edits = enabled;
        self.profile_dirty = true;
        self.recompute_tier();
        Ok(())
    }

    /// Attempts to change overlay mode, blocking Tier 3 explicit layers when clamped.
    pub fn set_overlay_mode(&mut self, mode: OverlayMode) -> Result<(), &'static str> {
        self.recompute_tier();
        if mode == OverlayMode::Tier3ExplicitMangohud && self.tier3_hard_blocked {
            self.profile.overlay.mode = OverlayMode::Off;
            self.overlay_spec = OverlayWindowSpec::from_profile(&self.profile.overlay, self.mpo_active);
            return Err("Tier 3 explicit MangoHud layer is hard-blocked by anti-cheat policy.");
        }
        self.profile.overlay.mode = mode;
        self.profile_dirty = true;
        self.overlay_spec = OverlayWindowSpec::from_profile(&self.profile.overlay, self.mpo_active);
        self.refresh_overlay_checklist_item();
        Ok(())
    }

    /// Updates Hardware MPO flag and rebuilds `overlay_spec` with `EmptyFrame` safeguard.
    pub fn set_mpo_active(&mut self, mpo_active: bool) {
        self.mpo_active = mpo_active;
        self.overlay_spec = OverlayWindowSpec::from_profile(&self.profile.overlay, mpo_active);
    }

    /// Recomputes fail-closed `effective_tier` and `tier3_hard_blocked`, matching
    /// `frameline_core::planner::plan_session` semantics strictly.
    pub fn recompute_tier(&mut self) {
        let known_ac = matches!(self.anti_cheat.status, AntiCheatStatus::Detected { .. });
        let unknown_ac = matches!(self.anti_cheat.status, AntiCheatStatus::Unknown);
        let profile_sp =
            self.profile.safety.classification == SafetyClassification::OfflineSinglePlayer;
        let user_sp = self.anti_cheat.offline_sp_user_override;
        let profile_protected_or_online = matches!(
            self.profile.safety.classification,
            SafetyClassification::Protected | SafetyClassification::OnlineUnknown
        );
        let explicitly_offline_sp = profile_sp || user_sp;

        let requested = self.requested_tier.min(self.profile.safety.max_tier);

        if known_ac || profile_protected_or_online || (unknown_ac && !explicitly_offline_sp) {
            self.tier3_hard_blocked = true;
            self.effective_tier = requested.min(CapabilityTier::Tier1OsSchedulerPower);
        } else if explicitly_offline_sp
            && (self.tier3_opt_in_requested || self.profile.safety.allow_tier3_ini_edits)
            && requested >= CapabilityTier::Tier3OptInGameLayer
        {
            self.tier3_hard_blocked = false;
            self.effective_tier = CapabilityTier::Tier3OptInGameLayer;
        } else {
            self.tier3_hard_blocked = !explicitly_offline_sp;
            self.effective_tier = requested.min(CapabilityTier::Tier2ExternalOverlay);
        }

        if self.tier3_hard_blocked {
            self.tier3_opt_in_requested = false;
            self.profile.safety.allow_tier3_ini_edits = false;
            if self.profile.overlay.mode == OverlayMode::Tier3ExplicitMangohud {
                self.profile.overlay.mode = OverlayMode::Off;
            }
        }

        self.overlay_spec = OverlayWindowSpec::from_profile(&self.profile.overlay, self.mpo_active);
    }

    /// Returns whether Tier 3 controls must be disabled and hard-blocked right now.
    pub const fn is_tier3_hard_blocked(&self) -> bool {
        self.tier3_hard_blocked
    }

    /// Human-readable effective-tier anti-cheat badge displayed prominently in the header.
    pub fn effective_tier_badge(&self) -> String {
        match &self.anti_cheat.status {
            AntiCheatStatus::Detected { name, .. } => {
                format!(
                    "{} Safe — Protected Anti-Cheat Detected ({name})",
                    tier_short_label(self.effective_tier)
                )
            }
            AntiCheatStatus::Unknown
                if !self.anti_cheat.offline_sp_user_override
                    && self.profile.safety.classification
                        != SafetyClassification::OfflineSinglePlayer =>
            {
                format!(
                    "{} Fail-Closed — Anti-Cheat Status Unknown",
                    tier_short_label(self.effective_tier)
                )
            }
            _ => match self.profile.safety.classification {
                SafetyClassification::Protected | SafetyClassification::OnlineUnknown => {
                    format!(
                        "{} Safe — Protected/Online Profile",
                        tier_short_label(self.effective_tier)
                    )
                }
                SafetyClassification::OfflineSinglePlayer
                    if !self.tier3_hard_blocked
                        && self.effective_tier == CapabilityTier::Tier3OptInGameLayer =>
                {
                    "Tier 3 Opt-In — Offline Single-Player".to_string()
                }
                _ => format!("{} — Safe Mode", self.effective_tier.as_str()),
            },
        }
    }

    /// Number of currently active/unreverted diff entries shown on the Diff Drawer button.
    pub fn active_diff_count(&self) -> usize {
        self.active_diffs
            .iter()
            .filter(|entry| {
                matches!(
                    entry.status,
                    DiffStatus::Applied | DiffStatus::DriftSkipped
                )
            })
            .count()
    }

    /// Evaluates the dual-GPU PCIe link calculator inline (works 100% offline).
    pub fn recompute_dual_gpu(&mut self) {
        self.dual_gpu_result = evaluate_dual_gpu_link(&self.dual_gpu_request);
    }

    /// Maps the current profile's canonical sharpness percentage (`0..=100`) to
    /// `gamescope`'s inverted scale (`20..=0`).
    pub fn gamescope_sharpness_preview(&self) -> u8 {
        sharpness_pct_to_gamescope(self.profile.display.sharpness_pct)
    }

    /// Synchronizes editable text fields back into `self.profile`.
    pub fn sync_profile_text_fields(&mut self) {
        let app_id = self.steam_app_id_text.trim();
        self.profile.r#match.steam_app_id = if app_id.is_empty() {
            None
        } else {
            app_id.parse::<u64>().ok()
        };

        let fps = self.target_fps_text.trim();
        self.profile.frame_cap.target_fps = if fps.is_empty() {
            None
        } else {
            fps.parse::<u32>().ok()
        };

        self.profile.display.render_resolution = non_empty_opt(&self.render_res_text);
        self.profile.display.output_resolution = non_empty_opt(&self.output_res_text);

        self.profile.power_and_scheduler.throttle_background_apps = self
            .throttle_apps_text
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect();

        self.profile.launch_env.proton_only = parse_env_lines(&self.env_proton_text);
        self.profile.launch_env.linux_native = parse_env_lines(&self.env_linux_native_text);
        self.profile.launch_env.macos = parse_env_lines(&self.env_macos_text);
        self.profile.launch_env.windows = parse_env_lines(&self.env_windows_text);
    }

    /// Returns a metrics-subscription cancellation intent when the UI closes.
    pub fn prepare_close_intent(&mut self) -> Option<SessionIntent> {
        if self.metrics_subscribed {
            self.metrics_subscribed = false;
            let intent = SessionIntent::CancelMetricsSubscription;
            self.pending_intents.push(intent.clone());
            Some(intent)
        } else {
            None
        }
    }

    /// Returns all static UI copy strings so automated tests can assert honesty rules.
    pub fn all_static_copy_strings() -> Vec<&'static str> {
        let mut copy = Vec::with_capacity(64);
        copy.push("Frameline");
        copy.push("Boost / Launch");
        copy.push("Stop / Revert");
        copy.push("Revert All Changes");
        copy.push("Base / Rendered FPS");
        copy.push("Displayed FPS");
        copy.push("End-to-End Input Latency (ms)");
        copy.push("Overlay OFF by default (0 MiB VRAM, 0% GPU overhead)");
        copy.push("No hidden tray WebView — closing exits completely");
        copy.push("Tier 3 is hard-blocked while anti-cheat is detected or status is Unknown.");
        for tab in UiTab::ALL {
            copy.push(tab.label());
        }
        for chip in TRADE_OFF_CHIPS {
            copy.push(chip.control);
            copy.push(chip.chip);
            copy.push(chip.note);
        }
        copy.extend_from_slice(HONEST_DISCLOSURES);
        copy
    }

    fn refresh_overlay_checklist_item(&mut self) {
        if let Some(item) = self
            .bench_checklist
            .iter_mut()
            .find(|i| i.label == "Live overlay OFF")
        {
            let is_off = self.profile.overlay.mode == OverlayMode::Off;
            item.passed = is_off;
            item.detail = if is_off {
                "Overlay is OFF (recommended for unbiased benchmarks).".to_string()
            } else {
                "Turn overlay OFF before final A/B measurements.".to_string()
            };
        }
    }
}

const fn tier_short_label(tier: CapabilityTier) -> &'static str {
    match tier {
        CapabilityTier::Tier0ReadOnly => "Tier 0",
        CapabilityTier::Tier1OsSchedulerPower => "Tier 1",
        CapabilityTier::Tier2ExternalOverlay => "Tier 2",
        CapabilityTier::Tier3OptInGameLayer => "Tier 3",
    }
}

fn non_empty_opt(s: &str) -> Option<String> {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// Parses `KEY=VALUE` lines into a deterministic `BTreeMap`.
pub fn parse_env_lines(input: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for line in input.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = trimmed.split_once('=') {
            let key = k.trim();
            if !key.is_empty() {
                map.insert(key.to_string(), v.trim().to_string());
            }
        }
    }
    map
}

/// Formats a `BTreeMap` of environment variables back into `KEY=VALUE` lines.
pub fn format_env_lines(map: &BTreeMap<String, String>) -> String {
    map.iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn default_benchmark_checklist() -> Vec<BenchmarkChecklistItem> {
    vec![
        BenchmarkChecklistItem {
            label: "AC power connected",
            passed: false,
            detail: "Connect charger before benchmarking; battery throttling invalidates deltas."
                .to_string(),
        },
        BenchmarkChecklistItem {
            label: "Live overlay OFF",
            passed: true,
            detail: "Overlay is OFF (recommended for unbiased benchmarks).".to_string(),
        },
        BenchmarkChecklistItem {
            label: "Zero stacked frame limiters",
            passed: false,
            detail: "Confirm only one cap/limiter is active (or uncap for throughput tests)."
                .to_string(),
        },
        BenchmarkChecklistItem {
            label: "DRS / dynamic res OFF",
            passed: false,
            detail: "Disable dynamic resolution scaling for repeatable A/B comparisons."
                .to_string(),
        },
        BenchmarkChecklistItem {
            label: "Shader cache warmed",
            passed: false,
            detail: "Discard 1 warm-up pass before recording N >= 3 (N >= 5 recommended) pairs."
                .to_string(),
        },
        BenchmarkChecklistItem {
            label: "Driver pin & HAGS verified",
            passed: false,
            detail: "Verify GPU driver version matches profile pin and record HAGS state."
                .to_string(),
        },
    ]
}

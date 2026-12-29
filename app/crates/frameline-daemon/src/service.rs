// SPDX-License-Identifier: Apache-2.0

//! Stateful daemon service implementing all 14 IPC v1 commands, WAL startup recovery,
//! `Apply & Exit` Tier 1 enforcement, active session FSM, and TTL-scoped metrics polling.

use std::collections::HashMap;
use std::fmt;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use frameline_core::ipc::{
    AppliedEntry, IPC_VERSION, IpcCommand, IpcResponseBody, RequestEnvelope, ResponseEnvelope,
    SkippedEntry,
};
use frameline_core::ports::ProcessExitWaiter;
use frameline_core::{
    AntiCheatAssessment, CapabilityTier, ConflictFinding, ConflictSnapshot, DriverState,
    DualGpuFeasibility, DualGpuLinkRequest, FrameSample, GameProfile, HostCapabilities,
    HostDaemonState, LatencySource, OptimizationPlan, OsKind, OutlierFilter, PlanInput,
    PlatformAdapter, ProcessIdentity, SessionId, SettingKey, SettingTarget, SettingValue,
    audit_conflicts, evaluate_dual_gpu_link, plan_session,
};
use frameline_metrics::{
    BenchConfig, BenchError, PreflightState, ReplayFixtureBackend, run_ab_benchmark,
};
use frameline_platform::{AntiCheatDb, PassiveGameQuery, assess_game, assess_game_with_db};
use frameline_profiles::{ProfileError, ProfileStore, RuntimeTarget, build_launch_env};
use frameline_revert::{JournalState, RevertEngine, RevertError, RevertReport};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::paths::DaemonPaths;

/// Maximum accepted TTL (in seconds) for a metrics subscription (prevents `Instant` overflow).
pub const MAX_METRICS_TTL_SECS: u64 = 86_400;

/// Errors produced during daemon initialization or startup recovery.
#[derive(Debug, Error)]
pub enum DaemonError {
    #[error("revert engine error: {0}")]
    Revert(#[from] RevertError),
    #[error("profile store error: {0}")]
    Profile(#[from] ProfileError),
    #[error("platform error: {0}")]
    Platform(String),
}

/// Active session state tracked by the daemon FSM.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionState {
    pub session_id: SessionId,
    pub profile_id: String,
    pub effective_tier: CapabilityTier,
    pub dry_run: bool,
    pub apply_and_exit: bool,
    pub started_at_ns: u64,
    pub target_process: Option<ProcessIdentity>,
    pub skipped_protected_keys: Vec<String>,
}

/// Explicit TTL-scoped metrics subscription controlling whether polling is permitted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetricsSubscription {
    pub ttl: Duration,
    pub expires_at: Instant,
}

/// Core daemon coordinator owning profiles, WAL revert journal, platform adapter,
/// passive anti-cheat database, active session FSM, and metrics subscription state.
///
/// Zero-write idle invariant: handling `GetStatus`, `Healthcheck`, `AuditConflicts`,
/// `CalcDualGpu`, `ListProfiles`, `PreviewPlan`, `GetDiff`, and `SubscribeMetrics`
/// writes **0 bytes** to disk.
pub struct DaemonService {
    paths: DaemonPaths,
    profiles: ProfileStore,
    revert: RevertEngine,
    platform: Box<dyn PlatformAdapter>,
    anticheat_db: Option<AntiCheatDb>,
    driver_state: DriverState,
    active_session: Option<SessionState>,
    metrics_sub: Option<MetricsSubscription>,
    benchmark_fixture: Option<Vec<FrameSample>>,
    shutdown_requested: bool,
    session_counter: u64,
}

impl fmt::Debug for DaemonService {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DaemonService")
            .field("paths", &self.paths)
            .field("profiles_root", &self.profiles.root())
            .field("journal_path", &self.revert.journal_path())
            .field("has_anticheat_db", &self.anticheat_db.is_some())
            .field("active_session", &self.active_session)
            .field("metrics_sub_active", &self.metrics_sub.is_some())
            .field("has_benchmark_fixture", &self.benchmark_fixture.is_some())
            .field("shutdown_requested", &self.shutdown_requested)
            .field("session_counter", &self.session_counter)
            .finish_non_exhaustive()
    }
}

impl DaemonService {
    /// Opens the daemon service against `paths` and `platform`.
    ///
    /// Does not create the profiles directory. Loads the bundled passive anti-cheat
    /// snapshot in memory with zero filesystem or process probing.
    pub fn open(
        paths: DaemonPaths,
        platform: Box<dyn PlatformAdapter>,
    ) -> Result<Self, DaemonError> {
        let profiles = ProfileStore::new(&paths.config_dir);
        let revert = RevertEngine::open(&paths.state_dir)?;
        let anticheat_db = AntiCheatDb::bundled().ok();

        Ok(Self {
            paths,
            profiles,
            revert,
            platform,
            anticheat_db,
            driver_state: DriverState::default(),
            active_session: None,
            metrics_sub: None,
            benchmark_fixture: None,
            shutdown_requested: false,
            session_counter: 0,
        })
    }

    /// Attaches a precomputed [`DriverState`] (e.g., detected by host probe or tests).
    #[must_use]
    pub fn with_driver_state(mut self, driver_state: DriverState) -> Self {
        self.driver_state = driver_state;
        self
    }

    /// Attaches a deterministic replay fixture for `RunBenchmark` commands.
    #[must_use]
    pub fn with_benchmark_fixture(mut self, samples: Vec<FrameSample>) -> Self {
        self.benchmark_fixture = Some(samples);
        self
    }

    /// Returns resolved daemon paths.
    #[must_use]
    pub fn paths(&self) -> &DaemonPaths {
        &self.paths
    }

    /// Returns the currently active session, if any.
    #[must_use]
    pub fn active_session(&self) -> Option<&SessionState> {
        self.active_session.as_ref()
    }

    /// Returns `true` after a `Shutdown` IPC command has been processed.
    #[must_use]
    pub fn is_shutdown_requested(&self) -> bool {
        self.shutdown_requested
    }

    /// Checks whether a metrics subscription is active right now, expiring stale leases.
    pub fn is_metrics_subscription_active(&mut self) -> bool {
        self.check_metrics_subscription_at(Instant::now())
    }

    /// Checks and expires any active metrics subscription at an explicit timestamp `now`.
    pub fn check_metrics_subscription_at(&mut self, now: Instant) -> bool {
        if let Some(sub) = &self.metrics_sub
            && now >= sub.expires_at
        {
            self.metrics_sub = None;
        }
        self.metrics_sub.is_some()
    }

    /// Replays and reverts any dirty journal rows left over from a prior crash in reverse `seq`
    /// order. Performs **0 writes** when no dirty entries exist.
    pub fn startup_recover(&mut self) -> Result<RevertReport, DaemonError> {
        let dirty = self.revert.pending_dirty_entries()?;
        if dirty.is_empty() {
            return Ok(RevertReport::default());
        }
        let report = self.revert.revert_all(self.platform.as_ref())?;
        Ok(report)
    }

    /// Reverts any active session automatically when its watched game process exits.
    pub fn poll_active_process_exit(
        &mut self,
        waiter: &mut dyn ProcessExitWaiter,
        timeout: Duration,
    ) -> Result<Option<RevertReport>, DaemonError> {
        let Some(active_id) = self.active_session.as_ref().map(|s| s.session_id.clone()) else {
            return Ok(None);
        };
        match waiter.wait(timeout) {
            Ok(Some(_exit_code)) => {
                let report = self
                    .revert
                    .revert_session(active_id, self.platform.as_ref())?;
                self.active_session = None;
                self.metrics_sub = None;
                Ok(Some(report))
            }
            Ok(None) => Ok(None),
            Err(err) => Err(DaemonError::Platform(err.to_string())),
        }
    }

    /// Dispatches a single validated IPC v1 request envelope.
    pub fn handle_request(&mut self, req: RequestEnvelope) -> ResponseEnvelope {
        let id = req.id;
        match req.cmd {
            IpcCommand::GetStatus => self.handle_get_status(id),
            IpcCommand::ListProfiles => self.handle_list_profiles(id),
            IpcCommand::SaveProfile { profile } => self.handle_save_profile(id, &profile),
            IpcCommand::PreviewPlan {
                profile_id,
                apply_and_exit,
            } => self.handle_preview_plan(id, &profile_id, apply_and_exit),
            IpcCommand::StartSession {
                profile_id,
                dry_run,
                apply_and_exit,
            } => self.handle_start_session(id, &profile_id, dry_run, apply_and_exit),
            IpcCommand::StopSession { session_id } => self.handle_stop_session(id, session_id),
            IpcCommand::RevertAll => self.handle_revert_all(id),
            IpcCommand::GetDiff => self.handle_get_diff(id),
            IpcCommand::SubscribeMetrics { ttl_secs, cancel } => {
                self.handle_subscribe_metrics(id, ttl_secs, cancel)
            }
            IpcCommand::RunBenchmark {
                profile_id,
                runs,
                warmup,
                duration_secs,
            } => self.handle_run_benchmark(id, &profile_id, runs, warmup, duration_secs),
            IpcCommand::AuditConflicts { snapshot } => self.handle_audit_conflicts(id, snapshot),
            IpcCommand::CalcDualGpu { request } => self.handle_calc_dual_gpu(id, &request),
            IpcCommand::Healthcheck => self.handle_healthcheck(id),
            IpcCommand::Shutdown => self.handle_shutdown(id),
        }
    }

    fn handle_get_status(&mut self, id: u64) -> ResponseEnvelope {
        let metrics_active = self.is_metrics_subscription_active();
        let caps = match self.platform.probe_capabilities() {
            Ok(c) => c,
            Err(err) => return ResponseEnvelope::error(id, "platform_error", err.to_string()),
        };
        let host_daemons = self.platform.probe_host_daemons();
        let dirty_count = match self.revert.pending_dirty_entries() {
            Ok(rows) => rows.len(),
            Err(err) => return ResponseEnvelope::error(id, "journal_error", err.to_string()),
        };
        let effective_tier = self
            .active_session
            .as_ref()
            .map(|s| s.effective_tier)
            .unwrap_or(CapabilityTier::Tier0ReadOnly);
        let session_id = self.active_session.as_ref().map(|s| s.session_id.clone());

        let payload = serde_json::json!({
            "ipc_version": IPC_VERSION,
            "state": if self.active_session.is_some() { "active_session" } else { "idle" },
            "zero_write_idle": true,
            "active_session": self.active_session,
            "dirty_journal_entries": dirty_count,
            "metrics_subscription_active": metrics_active,
            "capabilities": caps,
            "host_daemons": host_daemons,
            "driver_state": self.driver_state,
        });

        ok_response(
            id,
            session_id,
            Some(effective_tier),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            None,
            None,
            Some(payload),
        )
    }

    fn handle_list_profiles(&self, id: u64) -> ResponseEnvelope {
        match self.profiles.list() {
            Ok(list) => match serde_json::to_value(&list) {
                Ok(payload) => ok_response(
                    id,
                    None,
                    None,
                    Vec::new(),
                    Vec::new(),
                    Vec::new(),
                    None,
                    None,
                    Some(serde_json::json!({ "profiles": payload })),
                ),
                Err(err) => ResponseEnvelope::error(id, "serialization_error", err.to_string()),
            },
            Err(err) => ResponseEnvelope::error(id, "profile_error", err.to_string()),
        }
    }

    fn handle_save_profile(&self, id: u64, profile: &GameProfile) -> ResponseEnvelope {
        match self.profiles.save(profile) {
            Ok(path) => ok_response(
                id,
                None,
                None,
                Vec::new(),
                Vec::new(),
                Vec::new(),
                None,
                None,
                Some(serde_json::json!({
                    "profile_id": profile.id,
                    "path": path,
                })),
            ),
            Err(err) => {
                let code = match err {
                    ProfileError::Validation(_)
                    | ProfileError::InvalidProfileId(_)
                    | ProfileError::UnsupportedSchemaVersion { .. } => "invalid_profile",
                    _ => "profile_save_failed",
                };
                ResponseEnvelope::error(id, code, err.to_string())
            }
        }
    }

    fn handle_preview_plan(
        &self,
        id: u64,
        profile_id: &str,
        apply_and_exit: bool,
    ) -> ResponseEnvelope {
        let profile = match self.profiles.load(profile_id) {
            Ok(p) => p,
            Err(ProfileError::NotFound(_)) => {
                return ResponseEnvelope::error(
                    id,
                    "profile_not_found",
                    format!("profile '{profile_id}' not found"),
                );
            }
            Err(err) => return ResponseEnvelope::error(id, "profile_error", err.to_string()),
        };
        let caps = match self.platform.probe_capabilities() {
            Ok(c) => c,
            Err(err) => return ResponseEnvelope::error(id, "platform_error", err.to_string()),
        };
        let host_daemons = self.platform.probe_host_daemons();
        let anti_cheat = self.assess_profile_anticheat(&profile);
        let plan = plan_session(&PlanInput {
            profile: profile.clone(),
            caps: caps.clone(),
            anti_cheat,
            host_daemons: host_daemons.clone(),
            driver_state: self.driver_state.clone(),
            apply_and_exit,
            resolved_exe_path: resolve_exe_path(&profile),
        });

        let conflicts = audit_conflicts(&self.default_conflict_snapshot(&caps, &host_daemons));
        let skipped = plan
            .skipped
            .iter()
            .map(|n| SkippedEntry {
                key: n.code.clone(),
                reason: n.message.clone(),
            })
            .collect();

        ok_response(
            id,
            None,
            Some(plan.effective_tier),
            Vec::new(),
            skipped,
            conflicts,
            Some(Box::new(plan)),
            None,
            None,
        )
    }

    fn handle_start_session(
        &mut self,
        id: u64,
        profile_id: &str,
        dry_run: bool,
        apply_and_exit: bool,
    ) -> ResponseEnvelope {
        if self.active_session.is_some() && !dry_run {
            return ResponseEnvelope::error(
                id,
                "session_already_active",
                "an optimization session is already active; stop or revert it first",
            );
        }

        let profile = match self.profiles.load(profile_id) {
            Ok(p) => p,
            Err(ProfileError::NotFound(_)) => {
                return ResponseEnvelope::error(
                    id,
                    "profile_not_found",
                    format!("profile '{profile_id}' not found"),
                );
            }
            Err(err) => return ResponseEnvelope::error(id, "profile_error", err.to_string()),
        };

        let caps = match self.platform.probe_capabilities() {
            Ok(c) => c,
            Err(err) => return ResponseEnvelope::error(id, "platform_error", err.to_string()),
        };
        let host_daemons = self.platform.probe_host_daemons();
        let anti_cheat = self.assess_profile_anticheat(&profile);
        let resolved_exe_path = resolve_exe_path(&profile);

        // First compute the unrestricted plan so `apply_and_exit` can reject session-scoped
        // Tier 1 OS mutations with an explicit typed error instead of silently dropping them.
        if apply_and_exit {
            let full_plan = plan_session(&PlanInput {
                profile: profile.clone(),
                caps: caps.clone(),
                anti_cheat: anti_cheat.clone(),
                host_daemons: host_daemons.clone(),
                driver_state: self.driver_state.clone(),
                apply_and_exit: false,
                resolved_exe_path: resolved_exe_path.clone(),
            });
            let forbidden: Vec<String> = full_plan
                .actions
                .iter()
                .filter(|a| a.target.is_session_scoped())
                .map(|a| format_setting_key(&a.target.key()))
                .collect();
            if !forbidden.is_empty() {
                return ResponseEnvelope::error(
                    id,
                    "apply_and_exit_rejected",
                    format!(
                        "Apply & Exit mode rejects session-scoped Tier 1 OS changes: {}",
                        forbidden.join(", ")
                    ),
                );
            }
        }

        let plan = plan_session(&PlanInput {
            profile: profile.clone(),
            caps: caps.clone(),
            anti_cheat,
            host_daemons: host_daemons.clone(),
            driver_state: self.driver_state.clone(),
            apply_and_exit,
            resolved_exe_path,
        });

        let conflicts = audit_conflicts(&self.default_conflict_snapshot(&caps, &host_daemons));
        let launch_env = build_launch_env(&profile, runtime_target_for_os(caps.os));

        if dry_run {
            let skipped = plan
                .skipped
                .iter()
                .map(|n| SkippedEntry {
                    key: n.code.clone(),
                    reason: n.message.clone(),
                })
                .collect();
            return ok_response(
                id,
                None,
                Some(plan.effective_tier),
                Vec::new(),
                skipped,
                conflicts,
                Some(Box::new(plan)),
                None,
                Some(serde_json::json!({
                    "dry_run": true,
                    "apply_and_exit": apply_and_exit,
                    "launch_env": launch_env,
                })),
            );
        }

        let session_id = self.next_session_id();
        let targets: Vec<SettingTarget> = plan.actions.iter().map(|a| a.target.clone()).collect();

        // Capture pre-apply values strictly for IPC summary reporting (read-only).
        let mut before_by_key: HashMap<SettingKey, Option<SettingValue>> =
            HashMap::with_capacity(targets.len());
        let mut target_val_by_key: HashMap<SettingKey, Option<SettingValue>> =
            HashMap::with_capacity(targets.len());
        for t in &targets {
            let key = t.key();
            let prev = self.platform.read_setting(&key).ok().flatten();
            before_by_key.insert(key.clone(), prev);
            target_val_by_key.insert(key, t.as_value());
        }

        let report = match self.revert.apply_transaction(
            session_id.clone(),
            &targets,
            self.platform.as_ref(),
        ) {
            Ok(r) => r,
            Err(err) => return ResponseEnvelope::error(id, "transaction_failed", err.to_string()),
        };

        let mut applied = Vec::with_capacity(report.applied.len());
        for item in &report.applied {
            if let Some(Some(to)) = target_val_by_key.get(&item.setting_key) {
                applied.push(AppliedEntry {
                    key: item.setting_key.clone(),
                    from: before_by_key
                        .get(&item.setting_key)
                        .cloned()
                        .unwrap_or(None),
                    to: to.clone(),
                });
            }
        }

        let mut skipped: Vec<SkippedEntry> = plan
            .skipped
            .iter()
            .map(|n| SkippedEntry {
                key: n.code.clone(),
                reason: n.message.clone(),
            })
            .collect();
        let mut skipped_protected_keys = Vec::new();
        for item in &report.skipped {
            let key_label = format_setting_key(&item.setting_key);
            if item.state == JournalState::FailedSkipped {
                skipped_protected_keys.push(key_label.clone());
            }
            skipped.push(SkippedEntry {
                key: key_label,
                reason: item
                    .reason
                    .clone()
                    .unwrap_or_else(|| item.state.as_str().to_string()),
            });
        }

        let payload = serde_json::json!({
            "dry_run": false,
            "apply_and_exit": apply_and_exit,
            "launch_env": launch_env,
            "unchanged_count": report.unchanged.len(),
        });

        self.active_session = Some(SessionState {
            session_id: session_id.clone(),
            profile_id: profile.id,
            effective_tier: plan.effective_tier,
            dry_run: false,
            apply_and_exit,
            started_at_ns: now_ns(),
            target_process: None,
            skipped_protected_keys,
        });

        ok_response(
            id,
            Some(session_id),
            Some(plan.effective_tier),
            applied,
            skipped,
            conflicts,
            Some(Box::new(plan)),
            None,
            Some(payload),
        )
    }

    fn handle_stop_session(&mut self, id: u64, requested: Option<SessionId>) -> ResponseEnvelope {
        let target_sid = match (requested, self.active_session.as_ref()) {
            (Some(req_sid), Some(active)) if req_sid != active.session_id => {
                return ResponseEnvelope::error(
                    id,
                    "session_mismatch",
                    format!(
                        "requested session '{}' does not match active session '{}'",
                        req_sid.as_str(),
                        active.session_id.as_str()
                    ),
                );
            }
            (Some(req_sid), _) => req_sid,
            (None, Some(active)) => active.session_id.clone(),
            (None, None) => {
                return ok_response(
                    id,
                    None,
                    Some(CapabilityTier::Tier0ReadOnly),
                    Vec::new(),
                    Vec::new(),
                    Vec::new(),
                    None,
                    None,
                    Some(serde_json::json!({ "stopped": false, "message": "no active session" })),
                );
            }
        };

        let report = match self
            .revert
            .revert_session(target_sid.clone(), self.platform.as_ref())
        {
            Ok(r) => r,
            Err(err) => return ResponseEnvelope::error(id, "revert_failed", err.to_string()),
        };

        if self
            .active_session
            .as_ref()
            .is_some_and(|s| s.session_id == target_sid)
        {
            self.active_session = None;
            self.metrics_sub = None;
        }

        let skipped = revert_report_skipped(&report);
        let payload = serde_json::to_value(&report).ok();

        ok_response(
            id,
            Some(target_sid),
            Some(CapabilityTier::Tier0ReadOnly),
            Vec::new(),
            skipped,
            Vec::new(),
            None,
            None,
            payload,
        )
    }

    fn handle_revert_all(&mut self, id: u64) -> ResponseEnvelope {
        let report = match self.revert.revert_all(self.platform.as_ref()) {
            Ok(r) => r,
            Err(err) => return ResponseEnvelope::error(id, "revert_failed", err.to_string()),
        };
        self.active_session = None;
        self.metrics_sub = None;

        let skipped = revert_report_skipped(&report);
        let payload = serde_json::to_value(&report).ok();

        ok_response(
            id,
            None,
            Some(CapabilityTier::Tier0ReadOnly),
            Vec::new(),
            skipped,
            Vec::new(),
            None,
            None,
            payload,
        )
    }

    fn handle_get_diff(&self, id: u64) -> ResponseEnvelope {
        match self.revert.diff_active_changes(self.platform.as_ref()) {
            Ok(diffs) => match serde_json::to_value(&diffs) {
                Ok(val) => ok_response(
                    id,
                    self.active_session.as_ref().map(|s| s.session_id.clone()),
                    self.active_session.as_ref().map(|s| s.effective_tier),
                    Vec::new(),
                    Vec::new(),
                    Vec::new(),
                    None,
                    None,
                    Some(serde_json::json!({ "diffs": val, "count": diffs.len() })),
                ),
                Err(err) => ResponseEnvelope::error(id, "serialization_error", err.to_string()),
            },
            Err(err) => ResponseEnvelope::error(id, "diff_error", err.to_string()),
        }
    }

    fn handle_subscribe_metrics(
        &mut self,
        id: u64,
        ttl_secs: u64,
        cancel: bool,
    ) -> ResponseEnvelope {
        if cancel || ttl_secs == 0 {
            self.metrics_sub = None;
            return ok_response(
                id,
                self.active_session.as_ref().map(|s| s.session_id.clone()),
                None,
                Vec::new(),
                Vec::new(),
                Vec::new(),
                None,
                None,
                Some(serde_json::json!({
                    "active": false,
                    "ttl_secs": 0,
                })),
            );
        }

        let bounded_secs = ttl_secs.min(MAX_METRICS_TTL_SECS);
        let ttl = Duration::from_secs(bounded_secs);
        self.metrics_sub = Some(MetricsSubscription {
            ttl,
            expires_at: Instant::now() + ttl,
        });

        ok_response(
            id,
            self.active_session.as_ref().map(|s| s.session_id.clone()),
            None,
            Vec::new(),
            Vec::new(),
            Vec::new(),
            None,
            None,
            Some(serde_json::json!({
                "active": true,
                "ttl_secs": bounded_secs,
            })),
        )
    }

    fn handle_run_benchmark(
        &self,
        id: u64,
        profile_id: &str,
        runs: u32,
        warmup: u32,
        duration_secs: u32,
    ) -> ResponseEnvelope {
        if let Err(ProfileError::NotFound(_)) = self.profiles.load(profile_id) {
            return ResponseEnvelope::error(
                id,
                "profile_not_found",
                format!("profile '{profile_id}' not found"),
            );
        }

        let Some(fixture) = self.benchmark_fixture.as_ref() else {
            return ResponseEnvelope::error(
                id,
                "benchmark_backend_unavailable",
                "no replay fixture or live telemetry backend is attached to this daemon instance",
            );
        };

        let on_battery = self
            .platform
            .probe_capabilities()
            .map(|c| c.on_battery)
            .unwrap_or(false);

        let config = BenchConfig {
            warmup_runs: warmup as usize,
            runs: runs as usize,
            duration_s: u64::from(duration_secs),
            outlier_filter: OutlierFilter::None,
            overlay_off: true,
            frame_generation_active: false,
            latency_source: LatencySource::SoftwarePclPresentMon,
            ..BenchConfig::default()
        };
        let preflight = PreflightState {
            on_ac_power: !on_battery,
            ..PreflightState::default()
        };

        match run_ab_benchmark(
            &config,
            &preflight,
            |_| ReplayFixtureBackend::from_samples(fixture.clone()),
            |_| ReplayFixtureBackend::from_samples(fixture.clone()),
        ) {
            Ok(report) => match serde_json::to_value(&report) {
                Ok(val) => ok_response(
                    id,
                    None,
                    None,
                    Vec::new(),
                    Vec::new(),
                    Vec::new(),
                    None,
                    None,
                    Some(val),
                ),
                Err(err) => ResponseEnvelope::error(id, "serialization_error", err.to_string()),
            },
            Err(BenchError::PreflightFailed(failures)) => ResponseEnvelope::error(
                id,
                "benchmark_preflight_failed",
                format!("benchmark pre-flight gates failed: {failures:?}"),
            ),
            Err(err) => ResponseEnvelope::error(id, "benchmark_failed", err.to_string()),
        }
    }

    fn handle_audit_conflicts(
        &self,
        id: u64,
        snapshot: Option<ConflictSnapshot>,
    ) -> ResponseEnvelope {
        let effective_snapshot = match snapshot {
            Some(s) => s,
            None => {
                let caps = match self.platform.probe_capabilities() {
                    Ok(c) => c,
                    Err(err) => {
                        return ResponseEnvelope::error(id, "platform_error", err.to_string());
                    }
                };
                let host_daemons = self.platform.probe_host_daemons();
                self.default_conflict_snapshot(&caps, &host_daemons)
            }
        };

        let conflicts = audit_conflicts(&effective_snapshot);
        ok_response(
            id,
            None,
            Some(CapabilityTier::Tier0ReadOnly),
            Vec::new(),
            Vec::new(),
            conflicts,
            None,
            None,
            None,
        )
    }

    fn handle_calc_dual_gpu(&self, id: u64, request: &DualGpuLinkRequest) -> ResponseEnvelope {
        let report = evaluate_dual_gpu_link(request);
        ok_response(
            id,
            None,
            Some(CapabilityTier::Tier0ReadOnly),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            None,
            Some(report),
            None,
        )
    }

    fn handle_healthcheck(&self, id: u64) -> ResponseEnvelope {
        let caps = match self.platform.probe_capabilities() {
            Ok(c) => c,
            Err(err) => return ResponseEnvelope::error(id, "platform_error", err.to_string()),
        };
        let host_daemons = self.platform.probe_host_daemons();
        let dirty_count = match self.revert.pending_dirty_entries() {
            Ok(rows) => rows.len(),
            Err(err) => return ResponseEnvelope::error(id, "journal_error", err.to_string()),
        };
        let ac_entries = self.anticheat_db.as_ref().map_or(0, AntiCheatDb::len);
        let ac_source = self
            .anticheat_db
            .as_ref()
            .map_or("unavailable", AntiCheatDb::source_label);

        let payload = serde_json::json!({
            "healthy": true,
            "ipc_version": IPC_VERSION,
            "state_dir": self.paths.state_dir,
            "config_dir": self.paths.config_dir,
            "ipc_endpoint": self.paths.ipc_endpoint,
            "journal_path": self.revert.journal_path(),
            "journal_dirty_count": dirty_count,
            "anticheat_db_entries": ac_entries,
            "anticheat_db_source": ac_source,
            "driver_hash_mismatch": self.driver_state.pinned_hash_mismatch,
            "has_ntsync": caps.has_ntsync,
            "has_gamescope": caps.has_gamescope,
            "has_mangohud": caps.has_mangohud,
            "has_etw_access": caps.has_etw_access,
            "os": caps.os,
            "is_immutable_root": caps.is_immutable_root,
            "host_daemons": host_daemons,
        });

        ok_response(
            id,
            self.active_session.as_ref().map(|s| s.session_id.clone()),
            Some(CapabilityTier::Tier0ReadOnly),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            None,
            None,
            Some(payload),
        )
    }

    fn handle_shutdown(&mut self, id: u64) -> ResponseEnvelope {
        let report = match self.revert.revert_all(self.platform.as_ref()) {
            Ok(r) => r,
            Err(err) => return ResponseEnvelope::error(id, "shutdown_revert_failed", err.to_string()),
        };
        self.active_session = None;
        self.metrics_sub = None;
        self.shutdown_requested = true;

        let skipped = revert_report_skipped(&report);
        ok_response(
            id,
            None,
            Some(CapabilityTier::Tier0ReadOnly),
            Vec::new(),
            skipped,
            Vec::new(),
            None,
            None,
            Some(serde_json::json!({
                "shutting_down": true,
                "revert_report": report,
            })),
        )
    }

    fn assess_profile_anticheat(&self, profile: &GameProfile) -> AntiCheatAssessment {
        let query = PassiveGameQuery {
            steam_app_id: profile.r#match.steam_app_id,
            title: Some(profile.display_name.as_str()),
            install_dir: None,
        };
        match &self.anticheat_db {
            Some(db) => assess_game_with_db(&query, db),
            None => assess_game(&query),
        }
    }

    fn default_conflict_snapshot(
        &self,
        caps: &HostCapabilities,
        host_daemons: &HostDaemonState,
    ) -> ConflictSnapshot {
        ConflictSnapshot {
            host_daemons: host_daemons.clone(),
            rebar_enabled: self.driver_state.rebar_enabled,
            gpu_vendor: caps.gpus.first().map(|g| g.vendor),
            hags_enabled: self.driver_state.hags_enabled,
            driver_fg_active: self.driver_state.smooth_motion_active
                || self.driver_state.afmf_active,
            is_rtx_20_or_30: caps.gpus.iter().any(|g| g.is_rtx_20_or_30),
            ..ConflictSnapshot::default()
        }
    }

    fn next_session_id(&mut self) -> SessionId {
        self.session_counter = self.session_counter.saturating_add(1);
        let ts = now_ns();
        SessionId(format!("fl-{ts:016x}-{:04x}", self.session_counter))
    }
}

#[allow(clippy::too_many_arguments)]
fn ok_response(
    id: u64,
    session_id: Option<SessionId>,
    effective_tier: Option<CapabilityTier>,
    applied: Vec<AppliedEntry>,
    skipped: Vec<SkippedEntry>,
    conflicts: Vec<ConflictFinding>,
    plan: Option<Box<OptimizationPlan>>,
    dual_gpu: Option<DualGpuFeasibility>,
    payload: Option<serde_json::Value>,
) -> ResponseEnvelope {
    ResponseEnvelope {
        v: IPC_VERSION,
        id,
        result: IpcResponseBody::Ok {
            session_id,
            effective_tier,
            applied,
            skipped,
            conflicts,
            plan,
            dual_gpu,
            payload,
        },
    }
}

fn revert_report_skipped(report: &RevertReport) -> Vec<SkippedEntry> {
    report
        .drift_skipped
        .iter()
        .chain(report.failed_skipped.iter())
        .map(|item| SkippedEntry {
            key: format_setting_key(&item.setting_key),
            reason: item
                .reason
                .clone()
                .unwrap_or_else(|| item.state.as_str().to_string()),
        })
        .collect()
}

fn resolve_exe_path(profile: &GameProfile) -> Option<PathBuf> {
    profile
        .r#match
        .exe_path_suffixes
        .first()
        .map(PathBuf::from)
}

const fn runtime_target_for_os(os: OsKind) -> RuntimeTarget {
    match os {
        OsKind::Windows => RuntimeTarget::Windows,
        OsKind::LinuxMutable | OsKind::LinuxImmutable => RuntimeTarget::LinuxNative,
        OsKind::MacOs => RuntimeTarget::Macos,
    }
}

fn format_setting_key(key: &SettingKey) -> String {
    match key {
        SettingKey::PowerSchemeGuid => "win.power_scheme".to_string(),
        SettingKey::LinuxPlatformProfile => "linux.platform_profile".to_string(),
        SettingKey::LinuxCpuGovernor => "linux.cpu_governor".to_string(),
        SettingKey::LinuxSplitLockMitigate => "linux.split_lock_mitigate".to_string(),
        SettingKey::LinuxIoPriority { pid, .. } => format!("linux.io_priority:{pid}"),
        SettingKey::ProcessPriority { pid, .. } => format!("process.priority:{pid}"),
        SettingKey::ProcessCpuSets { pid, .. } => format!("process.cpu_sets:{pid}"),
        SettingKey::BackgroundEcoQos { pid, .. } => format!("process.eco_qos:{pid}"),
        SettingKey::GpuPowerLimitMw { pci_bdf, .. } => format!("gpu.power_limit_mw:{pci_bdf}"),
        SettingKey::WindowsGpuPreference { exe_path } => {
            format!("win.gpu_preference:{}", exe_path.display())
        }
        SettingKey::MacDisplayMode { display_id } => format!("mac.display_mode:{display_id}"),
        SettingKey::ManagedFile { path } => format!("file:{}", path.display()),
    }
}

fn now_ns() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos().min(u128::from(u64::MAX)) as u64)
        .unwrap_or(0)
}

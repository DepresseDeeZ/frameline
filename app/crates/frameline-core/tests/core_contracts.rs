// SPDX-License-Identifier: Apache-2.0

use std::path::PathBuf;

use frameline_core::*;

fn base_caps(os: OsKind) -> HostCapabilities {
    HostCapabilities {
        os,
        is_immutable_root: os == OsKind::LinuxImmutable,
        on_battery: false,
        is_handheld: false,
        cpu: CpuTopology {
            logical_cores: 16,
            physical_cores: 8,
            is_hybrid_pe: false,
            is_dual_ccd_x3d: false,
        },
        gpus: Vec::new(),
        kernel_version: Some((6, 12)),
        has_ntsync: true,
        has_gamescope: true,
        has_mangohud: true,
        has_etw_access: true,
        elevated_broker_available: true,
        max_os_tier: CapabilityTier::Tier3OptInGameLayer,
    }
}

#[test]
fn planner_hard_blocks_tier3_on_known_ac_even_with_manual_offline_sp_override() {
    let mut profile = GameProfile::minimal("steam:730", "Counter-Strike 2");
    profile.safety.classification = SafetyClassification::OfflineSinglePlayer;
    profile.safety.max_tier = CapabilityTier::Tier3OptInGameLayer;
    profile.safety.allow_tier3_ini_edits = true;
    profile.overlay.mode = OverlayMode::Tier3ExplicitMangohud;
    profile.power_and_scheduler.windows_power_plan = "high_performance".to_string();
    profile.r#match.exe_path_suffixes = vec!["game/bin/win64/cs2.exe".to_string()];

    let mut anti_cheat =
        AntiCheatAssessment::detected("VAC", AntiCheatSignalSource::AreWeAntiCheatYetDb);
    anti_cheat.offline_sp_user_override = true;

    let plan = plan_session(&PlanInput {
        profile,
        caps: base_caps(OsKind::Windows),
        anti_cheat,
        host_daemons: HostDaemonState::default(),
        driver_state: DriverState::default(),
        apply_and_exit: false,
        resolved_exe_path: None,
    });

    assert!(plan.tier3_hard_blocked);
    assert!(plan.effective_tier <= CapabilityTier::Tier1OsSchedulerPower);
    assert_eq!(plan.allowed_overlay, OverlayMode::Off);
    assert!(
        plan.warnings
            .iter()
            .any(|w| w.code == "ac_override_rejected")
    );
    assert!(plan.actions.iter().all(|a| a.tier <= plan.effective_tier));
}

#[test]
fn planner_fails_closed_on_unknown_ac_and_allows_offline_sp_only_when_clean() {
    let mut profile = GameProfile::minimal("steam:1091500", "Cyberpunk 2077");
    profile.safety.classification = SafetyClassification::Auto;
    profile.safety.max_tier = CapabilityTier::Tier3OptInGameLayer;
    profile.safety.allow_tier3_ini_edits = true;
    profile.overlay.mode = OverlayMode::Tier3ExplicitMangohud;

    let unknown_plan = plan_session(&PlanInput {
        profile: profile.clone(),
        caps: base_caps(OsKind::LinuxMutable),
        anti_cheat: AntiCheatAssessment::unknown(),
        host_daemons: HostDaemonState::default(),
        driver_state: DriverState::default(),
        apply_and_exit: false,
        resolved_exe_path: None,
    });
    assert!(unknown_plan.tier3_hard_blocked);
    assert!(unknown_plan.effective_tier <= CapabilityTier::Tier1OsSchedulerPower);
    assert_eq!(unknown_plan.allowed_overlay, OverlayMode::Off);
    assert!(
        unknown_plan
            .actions
            .iter()
            .all(|a| a.tier <= unknown_plan.effective_tier)
    );

    profile.safety.classification = SafetyClassification::OfflineSinglePlayer;
    let sp_plan = plan_session(&PlanInput {
        profile,
        caps: base_caps(OsKind::LinuxMutable),
        anti_cheat: AntiCheatAssessment::none_detected_offline_sp(),
        host_daemons: HostDaemonState::default(),
        driver_state: DriverState::default(),
        apply_and_exit: false,
        resolved_exe_path: None,
    });
    assert!(!sp_plan.tier3_hard_blocked);
    assert_eq!(sp_plan.effective_tier, CapabilityTier::Tier3OptInGameLayer);
    assert_eq!(sp_plan.allowed_overlay, OverlayMode::Tier3ExplicitMangohud);
}

#[test]
fn planner_allows_conditional_tier2_external_hud_with_ac_match() {
    let mut profile = GameProfile::minimal("steam:123", "Online Game");
    profile.overlay.mode = OverlayMode::Tier2External;
    let plan = plan_session(&PlanInput {
        profile: profile.clone(),
        caps: base_caps(OsKind::Windows),
        anti_cheat: AntiCheatAssessment::detected("EAC", AntiCheatSignalSource::FolderMarkerStat),
        host_daemons: HostDaemonState::default(),
        driver_state: DriverState::default(),
        apply_and_exit: false,
        resolved_exe_path: None,
    });
    assert!(plan.tier3_hard_blocked);
    assert_eq!(plan.effective_tier, CapabilityTier::Tier1OsSchedulerPower);
    assert_eq!(plan.allowed_overlay, OverlayMode::Tier2External);

    // Defect #2 regression: respect Tier0ReadOnly cap & OS compatibility.
    let mut tier0_profile = profile.clone();
    tier0_profile.safety.max_tier = CapabilityTier::Tier0ReadOnly;
    let capped_plan = plan_session(&PlanInput {
        profile: tier0_profile,
        caps: base_caps(OsKind::Windows),
        anti_cheat: AntiCheatAssessment::none_detected_offline_sp(),
        host_daemons: HostDaemonState::default(),
        driver_state: DriverState::default(),
        apply_and_exit: false,
        resolved_exe_path: None,
    });
    assert_eq!(capped_plan.allowed_overlay, OverlayMode::Off);

    let mut metal_on_win = profile.clone();
    metal_on_win.overlay.mode = OverlayMode::MetalHud;
    let win_metal = plan_session(&PlanInput {
        profile: metal_on_win,
        caps: base_caps(OsKind::Windows),
        anti_cheat: AntiCheatAssessment::none_detected_offline_sp(),
        host_daemons: HostDaemonState::default(),
        driver_state: DriverState::default(),
        apply_and_exit: false,
        resolved_exe_path: None,
    });
    assert_eq!(win_metal.allowed_overlay, OverlayMode::Off);

    let mut no_gamescope = base_caps(OsKind::LinuxMutable);
    no_gamescope.has_gamescope = false;
    let mut gs_profile = profile;
    gs_profile.overlay.mode = OverlayMode::GamescopeMangoapp;
    let gs_plan = plan_session(&PlanInput {
        profile: gs_profile,
        caps: no_gamescope,
        anti_cheat: AntiCheatAssessment::none_detected_offline_sp(),
        host_daemons: HostDaemonState::default(),
        driver_state: DriverState::default(),
        apply_and_exit: false,
        resolved_exe_path: None,
    });
    assert_eq!(gs_plan.allowed_overlay, OverlayMode::Off);

    // Defect #1 regression: NoneDetected + Auto + no offline_sp override must block Tier 3.
    let mut auto_t3 = GameProfile::minimal("steam:456", "Auto Game");
    auto_t3.safety.classification = SafetyClassification::Auto;
    auto_t3.safety.max_tier = CapabilityTier::Tier3OptInGameLayer;
    auto_t3.safety.allow_tier3_ini_edits = true;
    auto_t3.overlay.mode = OverlayMode::Tier3ExplicitMangohud;
    let auto_plan = plan_session(&PlanInput {
        profile: auto_t3,
        caps: base_caps(OsKind::LinuxMutable),
        anti_cheat: AntiCheatAssessment {
            status: AntiCheatStatus::NoneDetected,
            signals: Vec::new(),
            offline_sp_user_override: false,
        },
        host_daemons: HostDaemonState::default(),
        driver_state: DriverState::default(),
        apply_and_exit: false,
        resolved_exe_path: None,
    });
    assert!(auto_plan.tier3_hard_blocked);
    assert!(auto_plan.effective_tier <= CapabilityTier::Tier2ExternalOverlay);
    assert_eq!(auto_plan.allowed_overlay, OverlayMode::Off);
}

#[test]
fn planner_gamemode_regressions_and_guards() {
    assert_eq!(split_lock_sysctl_value(true), "0");
    assert_eq!(split_lock_sysctl_value(false), "1");
    assert_eq!(planner::parse_linux_io_priority("unchanged"), Ok(None));
    assert_eq!(
        planner::parse_linux_io_priority("best_effort:5"),
        Ok(Some(IoPrioLevel::BestEffort(5)))
    );
    assert!(planner::parse_linux_io_priority("best_effort:8").is_err());
    assert!(planner::parse_linux_io_priority("-2").is_err());

    // Mutable Linux emits split_lock(true) and leaves "unchanged" ioprio untouched.
    let mut linux_profile = GameProfile::minimal("steam:42", "Linux Game");
    linux_profile.power_and_scheduler.linux_disable_split_lock = true;
    linux_profile.power_and_scheduler.linux_io_priority = "unchanged".to_string();
    linux_profile.power_and_scheduler.linux_platform_profile = "performance".to_string();
    let linux_plan = plan_session(&PlanInput {
        profile: linux_profile.clone(),
        caps: base_caps(OsKind::LinuxMutable),
        anti_cheat: AntiCheatAssessment::none_detected_offline_sp(),
        host_daemons: HostDaemonState::default(),
        driver_state: DriverState::default(),
        apply_and_exit: false,
        resolved_exe_path: None,
    });
    assert!(
        linux_plan
            .actions
            .iter()
            .any(|a| a.target == SettingTarget::LinuxSplitLockMitigate(true))
    );
    assert!(
        !linux_plan
            .actions
            .iter()
            .any(|a| matches!(a.target, SettingTarget::LinuxIoPriority(_)))
    );
    // platform_profile must precede split_lock/governor adjustments.
    assert!(matches!(
        linux_plan.actions.first().map(|a| &a.target),
        Some(SettingTarget::LinuxPlatformProfile(_))
    ));

    // Immutable OS skips /usr/root mutations and enters coexist mode under SteamOS QAM.
    let immutable_plan = plan_session(&PlanInput {
        profile: linux_profile.clone(),
        caps: base_caps(OsKind::LinuxImmutable),
        anti_cheat: AntiCheatAssessment::none_detected_offline_sp(),
        host_daemons: HostDaemonState {
            steamos_qam_active: true,
            ..HostDaemonState::default()
        },
        driver_state: DriverState::default(),
        apply_and_exit: false,
        resolved_exe_path: None,
    });
    assert!(immutable_plan.coexist_advisory_only);
    assert!(immutable_plan.actions.is_empty());

    // Apply & Exit blocks session-scoped Tier 1 OS changes, preserves persistent GPU preference.
    let mut win_profile = GameProfile::minimal("steam:99", "Win Game");
    win_profile.power_and_scheduler.windows_power_plan = "high_performance".to_string();
    win_profile.power_and_scheduler.gpu_power_limit_mw = 95_000;
    let apply_exit_plan = plan_session(&PlanInput {
        profile: win_profile.clone(),
        caps: base_caps(OsKind::Windows),
        anti_cheat: AntiCheatAssessment::none_detected_offline_sp(),
        host_daemons: HostDaemonState::default(),
        driver_state: DriverState {
            active_gpu_pci_bdf: Some("0000:01:00.0".to_string()),
            driver_hash: Some("abc123".to_string()),
            ..DriverState::default()
        },
        apply_and_exit: true,
        resolved_exe_path: Some(PathBuf::from(r"C:\Games\Test\game.exe")),
    });
    assert!(
        apply_exit_plan
            .actions
            .iter()
            .all(|a| !a.target.is_session_scoped())
    );
    assert!(
        apply_exit_plan
            .actions
            .iter()
            .any(|a| matches!(a.target, SettingTarget::WindowsGpuPreference { .. }))
    );

    // Battery and dual-CCD X3D guards block High Performance scheme.
    let mut battery_caps = base_caps(OsKind::Windows);
    battery_caps.on_battery = true;
    let battery_plan = plan_session(&PlanInput {
        profile: win_profile.clone(),
        caps: battery_caps,
        anti_cheat: AntiCheatAssessment::none_detected_offline_sp(),
        host_daemons: HostDaemonState::default(),
        driver_state: DriverState::default(),
        apply_and_exit: false,
        resolved_exe_path: None,
    });
    assert!(
        battery_plan
            .skipped
            .iter()
            .any(|s| s.code == "battery_power_plan_guard")
    );

    let mut x3d_caps = base_caps(OsKind::Windows);
    x3d_caps.cpu.is_dual_ccd_x3d = true;
    let x3d_plan = plan_session(&PlanInput {
        profile: win_profile,
        caps: x3d_caps,
        anti_cheat: AntiCheatAssessment::none_detected_offline_sp(),
        host_daemons: HostDaemonState::default(),
        driver_state: DriverState::default(),
        apply_and_exit: false,
        resolved_exe_path: None,
    });
    assert!(
        x3d_plan
            .skipped
            .iter()
            .any(|s| s.code == "x3d_dual_ccd_guard")
    );
}

#[test]
fn bottleneck_checks_fps_cap_before_cpu_bound_and_flags_hags() {
    let capped_window = MetricWindow {
        frame_count: 3600,
        mean_frame_ms: 1000.0 / 138.0,
        mean_gpu_busy_ms: 3.0,
        mean_cpu_busy_ms: 4.0,
        mean_gpu_wait_ms: 3.5,
        frame_ms_cv: 0.01,
        max_single_thread_pct: 95.0,
        ..MetricWindow::default()
    };
    let report = classify_bottleneck(
        &capped_window,
        &CaptureContext {
            fps_cap_active: true,
            cap_target_fps: Some(138.0),
            is_windows: true,
            hags_enabled: Some(true),
            driver_fg_active: true,
            ..CaptureContext::default()
        },
    );
    assert_eq!(report.regime, BottleneckRegime::FpsCapped);
    assert!(report.hags_skew_caveat);
    assert!(report.fg_active_label);

    let gpu_report = classify_bottleneck(
        &MetricWindow {
            frame_count: 3600,
            mean_frame_ms: 16.67,
            mean_gpu_busy_ms: 15.8,
            ..MetricWindow::default()
        },
        &CaptureContext {
            is_windows: true,
            hags_enabled: Some(true),
            ..CaptureContext::default()
        },
    );
    assert_eq!(gpu_report.regime, BottleneckRegime::GpuBound);
    assert!(gpu_report.hags_skew_caveat);

    let vram_report = classify_bottleneck(
        &MetricWindow {
            mean_frame_ms: 20.0,
            vram_used_mb: Some(3980),
            vram_budget_mb: Some(4096),
            shared_gpu_mem_mb: Some(512),
            ..MetricWindow::default()
        },
        &CaptureContext::default(),
    );
    assert_eq!(vram_report.regime, BottleneckRegime::VramOvercommit);

    let cpu_report = classify_bottleneck(
        &MetricWindow {
            mean_frame_ms: 12.0,
            mean_gpu_busy_ms: 5.5,
            mean_gpu_wait_ms: 4.0,
            max_single_thread_pct: 93.0,
            ..MetricWindow::default()
        },
        &CaptureContext {
            is_dual_ccd_x3d: true,
            ..CaptureContext::default()
        },
    );
    assert_eq!(cpu_report.regime, BottleneckRegime::CpuBound);
    assert_eq!(cpu_report.confidence, BottleneckConfidence::High);

    let power_report = classify_bottleneck(
        &MetricWindow {
            mean_frame_ms: 16.0,
            gpu_power_limited_ratio: 0.30,
            ..MetricWindow::default()
        },
        &CaptureContext::default(),
    );
    assert_eq!(power_report.regime, BottleneckRegime::PowerLimited);
    assert_eq!(power_report.confidence, BottleneckConfidence::High);

    let thermal_report = classify_bottleneck(
        &MetricWindow {
            mean_frame_ms: 16.0,
            thermal_throttling: true,
            ..MetricWindow::default()
        },
        &CaptureContext::default(),
    );
    assert_eq!(thermal_report.regime, BottleneckRegime::ThermalThrottling);

    let ram_report = classify_bottleneck(
        &MetricWindow {
            mean_frame_ms: 25.0,
            hard_page_faults_per_sec: 250.0,
            ..MetricWindow::default()
        },
        &CaptureContext::default(),
    );
    assert_eq!(ram_report.regime, BottleneckRegime::RamExhaustion);

    let shader_report = classify_bottleneck(
        &MetricWindow {
            mean_frame_ms: 16.0,
            shader_burst_detected: true,
            vram_used_mb: Some(2000),
            vram_budget_mb: Some(8000),
            ..MetricWindow::default()
        },
        &CaptureContext::default(),
    );
    assert_eq!(shader_report.regime, BottleneckRegime::ShaderStutter);
}

#[test]
fn conflict_auditor_covers_all_15_checks() {
    assert!(audit_conflicts(&ConflictSnapshot::default()).is_empty());

    let snapshot = ConflictSnapshot {
        nvidia_game_filters_enabled: true,
        ugc_tracker_crc_thrash: true,
        driver_fg_active: true,
        native_or_external_fg_active: true,
        reflex_2_enabled: true,
        dlss_fg_enabled: true,
        active_frame_limiters: vec!["in_game".into(), "rtss".into()],
        active_smbus_pollers: vec!["afterburner".into(), "hwinfo".into()],
        host_daemons: HostDaemonState {
            steamos_qam_active: true,
            gamemoded_active: true,
            ..HostDaemonState::default()
        },
        rebar_enabled: Some(false),
        gpu_vendor: Some(GpuVendor::Intel),
        single_channel_ram: true,
        pagefile_disabled: true,
        nvidia_shader_cache_gb: Some(4),
        hags_enabled: Some(false),
        dlss_fg_requested: true,
        macos_low_power_mode_on_ac: true,
        hybrid_laptop: true,
        game_running_on_igpu: true,
        is_rtx_20_or_30: true,
        dlss_45_requested: true,
    };

    let findings = audit_conflicts(&snapshot);
    assert_eq!(findings.len(), 15);
    assert!(
        findings
            .iter()
            .any(|f| f.code == ConflictCode::RebarOff && f.severity == ConflictSeverity::Critical)
    );
    assert!(findings.iter().any(|f| {
        f.code == ConflictCode::DoubleStackedFg && f.severity == ConflictSeverity::Critical
    }));
    assert!(findings.iter().any(|f| {
        f.code == ConflictCode::HybridLaptopIgpuMisroute && f.severity == ConflictSeverity::Critical
    }));
    assert!(
        findings
            .iter()
            .any(|f| f.code == ConflictCode::Rtx20Or30Dlss45ModelK)
    );
}

#[test]
fn pcie_calculator_matches_19_15_ms_4k_hdr_on_gen3_x4() {
    let req = DualGpuLinkRequest::new(3, 4, 3840, 2160, 8, 60.0);
    let res = evaluate_dual_gpu_link(&req);
    assert_eq!(res.frame_bytes, 66_355_200);
    assert!((res.serialization_ms - 19.15).abs() < 0.02);
    assert!((res.frame_budget_ms - 16.6667).abs() < 0.01);
    assert_eq!(res.verdict, PcieVerdict::HardOverflow);
    assert!((res.warn_ratio - 0.4).abs() < f64::EPSILON);

    let mut req_gen4 = DualGpuLinkRequest::new(4, 4, 3840, 2160, 8, 60.0);
    let warn_res = evaluate_dual_gpu_link(&req_gen4);
    assert!((warn_res.serialization_ms - 9.57).abs() < 0.02);
    assert_eq!(warn_res.verdict, PcieVerdict::SaturationWarning);

    req_gen4.warn_ratio = 0.7;
    assert_eq!(evaluate_dual_gpu_link(&req_gen4).verdict, PcieVerdict::Ok);

    assert_eq!(sharpness_pct_to_gamescope(0), 20);
    assert_eq!(sharpness_pct_to_gamescope(50), 10);
    assert_eq!(sharpness_pct_to_gamescope(100), 0);
    assert_eq!(sharpness_pct_to_gamescope(200), 0);
}

#[test]
fn stats_harmonic_avg_r8_outliers_and_paired_student_t() {
    let samples = [10.0, 10.0, 10.0, 50.0];
    let avg = harmonic_avg_fps(&samples).unwrap();
    assert!((avg - 50.0).abs() < 1e-9);

    let sorted = [10.0, 20.0, 30.0, 40.0, 50.0];
    // R-8 at p=0.5 is exact median 30.0
    assert!((quantile_r8(&sorted, 0.5).unwrap() - 30.0).abs() < 1e-9);

    let mut frames = vec![10.0; 200];
    frames[50] = 60.0;
    frames[150] = 20.0;
    let stats = compute_benchmark_stats(&frames).unwrap();
    assert!(stats.low_1pct_avg_fps <= stats.p1_fps + 1e-9);
    assert!(stats.adaptive_stutter_count >= 1);
    assert_eq!(stats.fixed_gt_16_67, 2);
    assert_eq!(stats.fixed_gt_33_3, 1);
    assert_eq!(stats.fixed_gt_50_0, 1);
    assert!(stats.variance_buckets.ge_12ms >= 2);

    for filter in [
        OutlierFilter::DeciPercentile,
        OutlierFilter::Iqr,
        OutlierFilter::ThreeSigma,
    ] {
        let rf = compute_frame_stats_filtered(&frames, filter).unwrap();
        assert!(rf.removed_count >= 1, "filter {filter:?} should remove outlier");
        assert!(rf.raw.fixed_gt_50_0 == 1);
        assert!(rf.filtered.harmonic_avg_fps > rf.raw.harmonic_avg_fps);
    }

    // Exact N=3 with sample SD = 1.5%: deltas = [1.5, 3.0, 4.5] -> mean 3.0, SD 1.5
    let n3 = evaluate_paired_comparison(&ComparisonInput {
        paired_avg_fps_delta_pct: vec![1.5, 3.0, 4.5],
        low_1pct_delta_pct: 0.0,
        added_latency_ms: 0.0,
    })
    .unwrap();
    assert!((n3.ci_half_width_pct - 3.726).abs() < 0.02);
    assert_eq!(n3.verdict, ComparisonVerdict::Tie);

    // Exact N=5 with sample SD = 1.5% (mean 3.0 -> Minor, mean 6.0 -> Verified)
    let sd_unit = 1.5 / (2.5_f64).sqrt();
    let n5_minor = evaluate_paired_comparison(&ComparisonInput {
        paired_avg_fps_delta_pct: vec![
            3.0 - 2.0 * sd_unit,
            3.0 - sd_unit,
            3.0,
            3.0 + sd_unit,
            3.0 + 2.0 * sd_unit,
        ],
        low_1pct_delta_pct: 1.0,
        added_latency_ms: 0.0,
    })
    .unwrap();
    assert!((n5_minor.ci_half_width_pct - 1.862).abs() < 0.02);
    assert_eq!(n5_minor.verdict, ComparisonVerdict::Minor);

    let n5_verified = evaluate_paired_comparison(&ComparisonInput {
        paired_avg_fps_delta_pct: vec![
            6.0 - 2.0 * sd_unit,
            6.0 - sd_unit,
            6.0,
            6.0 + sd_unit,
            6.0 + 2.0 * sd_unit,
        ],
        low_1pct_delta_pct: 2.0,
        added_latency_ms: 0.1,
    })
    .unwrap();
    assert_eq!(n5_verified.verdict, ComparisonVerdict::Verified);

    let n5_tradeoff = evaluate_paired_comparison(&ComparisonInput {
        paired_avg_fps_delta_pct: vec![6.0, 6.1, 5.9, 6.2, 5.8],
        low_1pct_delta_pct: -6.5,
        added_latency_ms: 0.2,
    })
    .unwrap();
    assert_eq!(n5_tradeoff.verdict, ComparisonVerdict::MixedTradeOff);

    let fg = FgColumnSummary {
        base_rendered_fps: 60.0,
        displayed_fps: 120.0,
        end_to_end_latency_ms: Some(42.5),
        latency_source: LatencySource::SoftwarePclPresentMon,
    };
    assert_eq!(fg.displayed_fps, 120.0);
    assert_eq!(fg.base_rendered_fps, 60.0);
}

#[test]
fn ipc_v1_round_trip_and_limits() {
    let cmds = vec![
        IpcCommand::GetStatus,
        IpcCommand::ListProfiles,
        IpcCommand::SaveProfile {
            profile: Box::new(GameProfile::minimal("steam:1", "One")),
        },
        IpcCommand::PreviewPlan {
            profile_id: "steam:1".into(),
            apply_and_exit: false,
        },
        IpcCommand::StartSession {
            profile_id: "steam:1".into(),
            dry_run: true,
            apply_and_exit: false,
        },
        IpcCommand::StopSession {
            session_id: Some(SessionId("01J8".into())),
        },
        IpcCommand::RevertAll,
        IpcCommand::GetDiff,
        IpcCommand::SubscribeMetrics {
            ttl_secs: 30,
            cancel: false,
        },
        IpcCommand::RunBenchmark {
            profile_id: "steam:1".into(),
            runs: 5,
            warmup: 1,
            duration_secs: 60,
        },
        IpcCommand::AuditConflicts { snapshot: None },
        IpcCommand::CalcDualGpu {
            request: DualGpuLinkRequest::new(3, 4, 3840, 2160, 8, 60.0),
        },
        IpcCommand::Healthcheck,
        IpcCommand::Shutdown,
    ];

    for (i, cmd) in cmds.into_iter().enumerate() {
        let req = RequestEnvelope::new(i as u64, cmd);
        let bytes = encode_frame(&req).unwrap();
        let decoded = ipc::decode_request_frame(&bytes).unwrap();
        assert_eq!(decoded, req);
    }

    // Reject > 1 MiB header claim cleanly without allocating.
    let mut oversized_header = Vec::with_capacity(4);
    oversized_header.extend_from_slice(&((MAX_FRAME_BYTES + 1) as u32).to_le_bytes());
    assert!(matches!(
        ipc::decode_request_frame(&oversized_header),
        Err(IpcError::FrameTooLarge(_))
    ));

    // Reject protocol version mismatch BEFORE full command decode (unknown v2 command variant).
    let future_v2_json = br#"{"v":2,"id":9,"cmd":{"type":"future_command_v2"}}"#;
    let mut future_frame = Vec::with_capacity(4 + future_v2_json.len());
    future_frame.extend_from_slice(&(future_v2_json.len() as u32).to_le_bytes());
    future_frame.extend_from_slice(future_v2_json);
    assert!(matches!(
        ipc::decode_request_frame(&future_frame),
        Err(IpcError::VersionMismatch(2))
    ));
    let future_resp_json = br#"{"v":2,"id":9,"result":{"status":"future_ok"}}"#;
    let mut future_resp_frame = Vec::with_capacity(4 + future_resp_json.len());
    future_resp_frame.extend_from_slice(&(future_resp_json.len() as u32).to_le_bytes());
    future_resp_frame.extend_from_slice(future_resp_json);
    assert!(matches!(
        ipc::decode_response_frame(&future_resp_frame),
        Err(IpcError::VersionMismatch(2))
    ));

    // Ensure port traits are object-safe.
    fn _assert_object_safe(
        _: &dyn PlatformAdapter,
        _: Box<dyn ProcessExitWaiter>,
        _: &mut dyn MetricsBackend,
    ) {
    }
}

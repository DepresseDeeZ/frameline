// SPDX-License-Identifier: Apache-2.0

//! Integration tests for `frameline-daemon`: IPC v1 framing, all 14 command handlers,
//! version/size guards, `Apply & Exit` enforcement, simulated `SIGKILL` recovery,
//! zero-write idle contract, TTL-scoped metrics subscriptions, and peer UID authorization.

use std::collections::BTreeMap;
use std::fs;
use std::io::Cursor;
use std::path::Path;
use std::time::{Duration, Instant, SystemTime};

use frameline_core::ipc::{
    IPC_VERSION, IpcCommand, IpcError, IpcResponseBody, MAX_FRAME_BYTES, RequestEnvelope,
    ResponseEnvelope, decode_response_frame, encode_frame,
};
use frameline_core::{
    CapabilityTier, ConflictCode, ConflictSnapshot, CpuTopology, DualGpuLinkRequest, FrameSample,
    FrameType, GameProfile, HostCapabilities, OsKind, PcieVerdict, PlatformAdapter,
    SafetyClassification, SettingKey, SettingValue,
};
use frameline_daemon::{
    DaemonPaths, DaemonService, ServerError, authorize_peer_uid, handle_stream,
    macos_socket_path_from_home, sanitize_pipe_user, unix_socket_path_from_runtime,
    windows_pipe_name_for_user,
};
use frameline_metrics::AbBenchmarkReport;
use frameline_platform::{FakeExitBehavior, FakeExitWaiter, FakePlatformAdapter};
use tempfile::TempDir;

const BALANCED_GUID: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";
const HIGH_PERF_GUID: &str = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";

fn windows_caps() -> HostCapabilities {
    HostCapabilities {
        os: OsKind::Windows,
        is_immutable_root: false,
        on_battery: false,
        is_handheld: false,
        cpu: CpuTopology {
            logical_cores: 16,
            physical_cores: 8,
            is_hybrid_pe: false,
            is_dual_ccd_x3d: false,
        },
        gpus: Vec::new(),
        kernel_version: None,
        has_ntsync: false,
        has_gamescope: false,
        has_mangohud: false,
        has_etw_access: true,
        elevated_broker_available: false,
        max_os_tier: CapabilityTier::Tier3OptInGameLayer,
    }
}

fn make_paths(tmp: &TempDir) -> DaemonPaths {
    let state_dir = tmp.path().join("state");
    let config_dir = tmp.path().join("profiles");
    let runtime_dir = tmp.path().join("run");
    let ipc_endpoint = runtime_dir.join("v1.sock").to_string_lossy().into_owned();
    DaemonPaths {
        state_dir,
        config_dir,
        runtime_dir,
        ipc_endpoint,
    }
}

fn make_high_perf_profile(id: &str) -> GameProfile {
    let mut profile = GameProfile::minimal(id, "Test Single Player");
    profile.safety.classification = SafetyClassification::OfflineSinglePlayer;
    profile.power_and_scheduler.windows_power_plan = "high_performance".to_string();
    profile
}

fn round_trip_requests(
    service: &mut DaemonService,
    requests: &[RequestEnvelope],
) -> Vec<ResponseEnvelope> {
    let mut in_bytes = Vec::new();
    for req in requests {
        let frame = encode_frame(req).expect("encode request");
        in_bytes.extend_from_slice(&frame);
    }

    let mut reader = Cursor::new(in_bytes);
    let mut out_bytes = Vec::new();
    let handled = handle_stream(service, &mut reader, &mut out_bytes).expect("handle_stream");
    assert_eq!(handled, requests.len());

    let mut responses = Vec::new();
    let mut offset = 0usize;
    while offset < out_bytes.len() {
        let len = u32::from_le_bytes([
            out_bytes[offset],
            out_bytes[offset + 1],
            out_bytes[offset + 2],
            out_bytes[offset + 3],
        ]) as usize;
        let end = offset + 4 + len;
        let resp = decode_response_frame(&out_bytes[offset..end]).expect("decode response");
        responses.push(resp);
        offset = end;
    }
    responses
}

fn snapshot_dir(root: &Path) -> BTreeMap<String, (u64, Option<SystemTime>)> {
    let mut out = BTreeMap::new();
    if !root.exists() {
        return out;
    }
    for entry in fs::read_dir(root).expect("read_dir") {
        let entry = entry.expect("dir entry");
        let path = entry.path();
        let rel = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            for (sub_k, sub_v) in snapshot_dir(&path) {
                out.insert(format!("{rel}/{sub_k}"), sub_v);
            }
        } else {
            let meta = entry.metadata().expect("metadata");
            out.insert(rel, (meta.len(), meta.modified().ok()));
        }
    }
    out
}

fn synthetic_frames(count: usize, frame_ms: f64) -> Vec<FrameSample> {
    let mut ts = 0u64;
    let delta_ns = (frame_ms * 1_000_000.0).round() as u64;
    (0..count)
        .map(|_| {
            ts += delta_ns;
            FrameSample {
                present_ts_ns: ts,
                frame_ms,
                display_ms: frame_ms,
                gpu_busy_ms: frame_ms * 0.85,
                cpu_busy_ms: frame_ms * 0.45,
                pc_latency_ms: Some(25.0),
                frame_type: FrameType::Application,
                ..FrameSample::default()
            }
        })
        .collect()
}

#[test]
fn round_trip_all_core_ipc_commands() {
    let tmp = TempDir::new().expect("tempdir");
    let fake = FakePlatformAdapter::new(windows_caps());
    fake.set_setting(
        SettingKey::PowerSchemeGuid,
        SettingValue::PowerSchemeGuid(BALANCED_GUID.to_string()),
    );

    let mut service = DaemonService::open(make_paths(&tmp), Box::new(fake.clone()))
        .expect("open service")
        .with_benchmark_fixture(synthetic_frames(64, 16.67));

    let profile = make_high_perf_profile("test:sp-game");
    let requests = vec![
        RequestEnvelope::new(1, IpcCommand::GetStatus),
        RequestEnvelope::new(2, IpcCommand::Healthcheck),
        RequestEnvelope::new(
            3,
            IpcCommand::CalcDualGpu {
                request: DualGpuLinkRequest::new(3, 4, 3840, 2160, 8, 60.0),
            },
        ),
        RequestEnvelope::new(
            4,
            IpcCommand::SaveProfile {
                profile: Box::new(profile.clone()),
            },
        ),
        RequestEnvelope::new(5, IpcCommand::ListProfiles),
        RequestEnvelope::new(
            6,
            IpcCommand::PreviewPlan {
                profile_id: profile.id.clone(),
                apply_and_exit: false,
            },
        ),
        RequestEnvelope::new(
            7,
            IpcCommand::StartSession {
                profile_id: profile.id.clone(),
                dry_run: false,
                apply_and_exit: false,
            },
        ),
        RequestEnvelope::new(8, IpcCommand::GetDiff),
        RequestEnvelope::new(
            9,
            IpcCommand::StopSession { session_id: None },
        ),
        RequestEnvelope::new(10, IpcCommand::RevertAll),
        RequestEnvelope::new(
            11,
            IpcCommand::AuditConflicts {
                snapshot: Some(ConflictSnapshot {
                    nvidia_game_filters_enabled: true,
                    driver_fg_active: true,
                    native_or_external_fg_active: true,
                    ..ConflictSnapshot::default()
                }),
            },
        ),
        RequestEnvelope::new(
            12,
            IpcCommand::RunBenchmark {
                profile_id: profile.id.clone(),
                runs: 3,
                warmup: 1,
                duration_secs: 30,
            },
        ),
        RequestEnvelope::new(
            13,
            IpcCommand::SubscribeMetrics {
                ttl_secs: 60,
                cancel: false,
            },
        ),
        RequestEnvelope::new(14, IpcCommand::Shutdown),
    ];

    let responses = round_trip_requests(&mut service, &requests);
    assert_eq!(responses.len(), 14);
    assert!(service.is_shutdown_requested());

    // 1: GetStatus
    match &responses[0].result {
        IpcResponseBody::Ok {
            effective_tier,
            payload,
            ..
        } => {
            assert_eq!(*effective_tier, Some(CapabilityTier::Tier0ReadOnly));
            assert_eq!(payload.as_ref().unwrap()["zero_write_idle"], true);
        }
        other => panic!("unexpected GetStatus response: {other:?}"),
    }

    // 2: Healthcheck
    match &responses[1].result {
        IpcResponseBody::Ok { payload, .. } => {
            assert_eq!(payload.as_ref().unwrap()["healthy"], true);
            assert_eq!(payload.as_ref().unwrap()["ipc_version"], IPC_VERSION);
        }
        other => panic!("unexpected Healthcheck response: {other:?}"),
    }

    // 3: CalcDualGpu (Gen 3 x4 4K HDR 60 FPS => ~19.15 ms HardOverflow)
    match &responses[2].result {
        IpcResponseBody::Ok { dual_gpu, .. } => {
            let report = dual_gpu.as_ref().expect("dual_gpu report");
            assert_eq!(report.verdict, PcieVerdict::HardOverflow);
            assert!(
                (report.serialization_ms - 19.15).abs() < 0.05,
                "expected ~19.15 ms, got {}",
                report.serialization_ms
            );
        }
        other => panic!("unexpected CalcDualGpu response: {other:?}"),
    }

    // 5: ListProfiles
    match &responses[4].result {
        IpcResponseBody::Ok { payload, .. } => {
            let profiles = payload.as_ref().unwrap()["profiles"].as_array().unwrap();
            assert_eq!(profiles.len(), 1);
            assert_eq!(profiles[0]["id"], "test:sp-game");
        }
        other => panic!("unexpected ListProfiles response: {other:?}"),
    }

    // 6: PreviewPlan
    match &responses[5].result {
        IpcResponseBody::Ok { plan, .. } => {
            let p = plan.as_ref().expect("plan");
            assert!(!p.actions.is_empty());
        }
        other => panic!("unexpected PreviewPlan response: {other:?}"),
    }

    // 7: StartSession
    match &responses[6].result {
        IpcResponseBody::Ok {
            session_id,
            applied,
            ..
        } => {
            assert!(session_id.is_some());
            assert_eq!(applied.len(), 1);
            assert_eq!(applied[0].key, SettingKey::PowerSchemeGuid);
        }
        other => panic!("unexpected StartSession response: {other:?}"),
    }

    // 8: GetDiff (1 dirty active setting before StopSession)
    match &responses[7].result {
        IpcResponseBody::Ok { payload, .. } => {
            assert_eq!(payload.as_ref().unwrap()["count"], 1);
        }
        other => panic!("unexpected GetDiff response: {other:?}"),
    }

    // 9: StopSession reverts PowerSchemeGuid back to Balanced
    assert_eq!(
        fake.read_setting(&SettingKey::PowerSchemeGuid).unwrap(),
        Some(SettingValue::PowerSchemeGuid(BALANCED_GUID.to_string()))
    );

    // 11: AuditConflicts
    match &responses[10].result {
        IpcResponseBody::Ok { conflicts, .. } => {
            assert!(
                conflicts
                    .iter()
                    .any(|f| f.code == ConflictCode::NvidiaGameFiltersOn)
            );
            assert!(
                conflicts
                    .iter()
                    .any(|f| f.code == ConflictCode::DoubleStackedFg)
            );
        }
        other => panic!("unexpected AuditConflicts response: {other:?}"),
    }

    // 12: RunBenchmark with deterministic replay fixture
    match &responses[11].result {
        IpcResponseBody::Ok { payload, .. } => {
            let report: AbBenchmarkReport =
                serde_json::from_value(payload.clone().expect("bench payload"))
                    .expect("parse AbBenchmarkReport");
            assert_eq!(report.runs_a.len(), 3);
            assert_eq!(report.runs_b.len(), 3);
            assert_eq!(report.warmup_discarded, 1);
        }
        other => panic!("unexpected RunBenchmark response: {other:?}"),
    }

    // 14: Shutdown cleared metrics subscription too
    assert!(!service.is_metrics_subscription_active());
}

#[test]
fn ipc_rejects_oversized_frame_and_wrong_version() {
    let tmp = TempDir::new().expect("tempdir");
    let fake = FakePlatformAdapter::new(windows_caps());
    let mut service = DaemonService::open(make_paths(&tmp), Box::new(fake)).expect("open service");

    // 1) Frame > MAX_FRAME_BYTES rejected before allocating payload buffer
    let oversized_len = (MAX_FRAME_BYTES as u32) + 1;
    let mut reader = Cursor::new(oversized_len.to_le_bytes().to_vec());
    let mut writer = Vec::new();
    let err = handle_stream(&mut service, &mut reader, &mut writer).expect_err("must reject >1MiB");
    assert!(matches!(err, ServerError::Ipc(IpcError::FrameTooLarge(_))));
    let err_resp = decode_response_frame(&writer).expect("decode error response");
    match err_resp.result {
        IpcResponseBody::Error { code, .. } => assert_eq!(code, "frame_too_large"),
        other => panic!("expected error response, got {other:?}"),
    }

    // 2) Protocol version mismatch ("v": 2) rejected with VersionMismatch(2)
    let bad_payload = br#"{"v":2,"id":99,"cmd":{"type":"get_status"}}"#;
    let mut bad_frame = (bad_payload.len() as u32).to_le_bytes().to_vec();
    bad_frame.extend_from_slice(bad_payload);
    let mut reader = Cursor::new(bad_frame);
    let mut writer = Vec::new();
    let err = handle_stream(&mut service, &mut reader, &mut writer).expect_err("must reject v=2");
    assert!(matches!(err, ServerError::Ipc(IpcError::VersionMismatch(2))));
    let err_resp = decode_response_frame(&writer).expect("decode error response");
    match err_resp.result {
        IpcResponseBody::Error { code, .. } => assert_eq!(code, "version_mismatch"),
        other => panic!("expected error response, got {other:?}"),
    }
}

#[test]
fn apply_and_exit_rejects_session_scoped_tier1_mutations() {
    let tmp = TempDir::new().expect("tempdir");
    let fake = FakePlatformAdapter::new(windows_caps());
    fake.set_setting(
        SettingKey::PowerSchemeGuid,
        SettingValue::PowerSchemeGuid(BALANCED_GUID.to_string()),
    );
    let mut service =
        DaemonService::open(make_paths(&tmp), Box::new(fake.clone())).expect("open service");

    let profile = make_high_perf_profile("test:apply-exit-reject");
    service.handle_request(RequestEnvelope::new(
        1,
        IpcCommand::SaveProfile {
            profile: Box::new(profile.clone()),
        },
    ));

    let resp = service.handle_request(RequestEnvelope::new(
        2,
        IpcCommand::StartSession {
            profile_id: profile.id,
            dry_run: false,
            apply_and_exit: true,
        },
    ));
    match resp.result {
        IpcResponseBody::Error { code, message } => {
            assert_eq!(code, "apply_and_exit_rejected");
            assert!(message.contains("win.power_scheme"));
        }
        other => panic!("expected apply_and_exit_rejected error, got {other:?}"),
    }
    assert_eq!(
        fake.read_setting(&SettingKey::PowerSchemeGuid).unwrap(),
        Some(SettingValue::PowerSchemeGuid(BALANCED_GUID.to_string()))
    );
    assert!(service.active_session().is_none());

    // Persistent, WAL-journaled WindowsGpuPreference (no session-scoped Tier 1) is allowed.
    let mut persistent_only = GameProfile::minimal("test:apply-exit-ok", "Persistent Only");
    persistent_only.safety.classification = SafetyClassification::OfflineSinglePlayer;
    persistent_only.power_and_scheduler.windows_power_plan = "keep".to_string();
    persistent_only.r#match.exe_path_suffixes = vec![r"C:\Games\Test.exe".to_string()];
    service.handle_request(RequestEnvelope::new(
        3,
        IpcCommand::SaveProfile {
            profile: Box::new(persistent_only.clone()),
        },
    ));
    let ok_resp = service.handle_request(RequestEnvelope::new(
        4,
        IpcCommand::StartSession {
            profile_id: persistent_only.id,
            dry_run: false,
            apply_and_exit: true,
        },
    ));
    assert!(matches!(ok_resp.result, IpcResponseBody::Ok { .. }));
}

#[test]
fn startup_recover_reverts_all_dirty_rows_after_simulated_sigkill() {
    let tmp = TempDir::new().expect("tempdir");
    let paths = make_paths(&tmp);
    let fake = FakePlatformAdapter::new(windows_caps());
    fake.set_setting(
        SettingKey::PowerSchemeGuid,
        SettingValue::PowerSchemeGuid(BALANCED_GUID.to_string()),
    );

    // Phase 1: start session and drop daemon without StopSession (simulates SIGKILL).
    {
        let mut service =
            DaemonService::open(paths.clone(), Box::new(fake.clone())).expect("open service");
        let profile = make_high_perf_profile("test:crash-recovery");
        service.handle_request(RequestEnvelope::new(
            1,
            IpcCommand::SaveProfile {
                profile: Box::new(profile.clone()),
            },
        ));
        let resp = service.handle_request(RequestEnvelope::new(
            2,
            IpcCommand::StartSession {
                profile_id: profile.id,
                dry_run: false,
                apply_and_exit: false,
            },
        ));
        assert!(matches!(resp.result, IpcResponseBody::Ok { .. }));
        assert_eq!(
            fake.read_setting(&SettingKey::PowerSchemeGuid).unwrap(),
            Some(SettingValue::PowerSchemeGuid(HIGH_PERF_GUID.to_string()))
        );
    }

    // Phase 2: restart daemon and verify startup_recover() reverts 100% of dirty entries.
    let mut recovered =
        DaemonService::open(paths, Box::new(fake.clone())).expect("reopen service");
    let report = recovered.startup_recover().expect("startup_recover");
    assert_eq!(report.reverted.len(), 1);
    assert!(report.drift_skipped.is_empty());
    assert!(report.failed_skipped.is_empty());
    assert_eq!(
        fake.read_setting(&SettingKey::PowerSchemeGuid).unwrap(),
        Some(SettingValue::PowerSchemeGuid(BALANCED_GUID.to_string()))
    );
}

#[test]
fn zero_write_idle_across_read_commands() {
    let tmp = TempDir::new().expect("tempdir");
    let paths = make_paths(&tmp);
    let fake = FakePlatformAdapter::new(windows_caps());
    let profile = make_high_perf_profile("test:idle");

    // Initialize journal and save one profile before entering steady-state idle.
    {
        let mut service =
            DaemonService::open(paths.clone(), Box::new(fake.clone())).expect("init service");
        service.handle_request(RequestEnvelope::new(
            1,
            IpcCommand::SaveProfile {
                profile: Box::new(profile.clone()),
            },
        ));
    }

    let mut service =
        DaemonService::open(paths.clone(), Box::new(fake)).expect("reopen idle service");
    let before_state = snapshot_dir(&paths.state_dir);
    let before_config = snapshot_dir(&paths.config_dir);

    let read_cmds = vec![
        RequestEnvelope::new(1, IpcCommand::GetStatus),
        RequestEnvelope::new(2, IpcCommand::Healthcheck),
        RequestEnvelope::new(3, IpcCommand::AuditConflicts { snapshot: None }),
        RequestEnvelope::new(
            4,
            IpcCommand::CalcDualGpu {
                request: DualGpuLinkRequest::new(4, 8, 2560, 1440, 4, 120.0),
            },
        ),
        RequestEnvelope::new(5, IpcCommand::ListProfiles),
        RequestEnvelope::new(
            6,
            IpcCommand::PreviewPlan {
                profile_id: profile.id,
                apply_and_exit: false,
            },
        ),
        RequestEnvelope::new(7, IpcCommand::GetDiff),
    ];
    let responses = round_trip_requests(&mut service, &read_cmds);
    assert!(
        responses
            .iter()
            .all(|r| matches!(r.result, IpcResponseBody::Ok { .. }))
    );

    let after_state = snapshot_dir(&paths.state_dir);
    let after_config = snapshot_dir(&paths.config_dir);
    assert_eq!(before_state, after_state, "state_dir mutated during idle reads");
    assert_eq!(
        before_config, after_config,
        "config_dir mutated during idle reads"
    );
}

#[test]
fn metrics_subscription_respects_ttl_expiry_and_cancel() {
    let tmp = TempDir::new().expect("tempdir");
    let fake = FakePlatformAdapter::new(windows_caps());
    let mut service = DaemonService::open(make_paths(&tmp), Box::new(fake)).expect("open service");

    assert!(!service.is_metrics_subscription_active());

    let resp = service.handle_request(RequestEnvelope::new(
        1,
        IpcCommand::SubscribeMetrics {
            ttl_secs: 60,
            cancel: false,
        },
    ));
    assert!(matches!(resp.result, IpcResponseBody::Ok { .. }));
    assert!(service.is_metrics_subscription_active());

    // After TTL elapses, subscription expires automatically so polling halts.
    let after_ttl = Instant::now() + Duration::from_secs(61);
    assert!(!service.check_metrics_subscription_at(after_ttl));

    // Re-subscribe and explicitly cancel.
    service.handle_request(RequestEnvelope::new(
        2,
        IpcCommand::SubscribeMetrics {
            ttl_secs: 60,
            cancel: false,
        },
    ));
    assert!(service.is_metrics_subscription_active());
    service.handle_request(RequestEnvelope::new(
        3,
        IpcCommand::SubscribeMetrics {
            ttl_secs: 0,
            cancel: true,
        },
    ));
    assert!(!service.is_metrics_subscription_active());
}

#[test]
fn skipped_protected_is_never_retried_and_process_exit_reverts() {
    let tmp = TempDir::new().expect("tempdir");
    let fake = FakePlatformAdapter::new(windows_caps());
    fake.set_setting(
        SettingKey::PowerSchemeGuid,
        SettingValue::PowerSchemeGuid(BALANCED_GUID.to_string()),
    );
    fake.inject_protected(SettingKey::PowerSchemeGuid, "ERROR_ACCESS_DENIED (5)");

    let mut service =
        DaemonService::open(make_paths(&tmp), Box::new(fake.clone())).expect("open service");
    let profile = make_high_perf_profile("test:protected");
    service.handle_request(RequestEnvelope::new(
        1,
        IpcCommand::SaveProfile {
            profile: Box::new(profile.clone()),
        },
    ));

    let resp = service.handle_request(RequestEnvelope::new(
        2,
        IpcCommand::StartSession {
            profile_id: profile.id,
            dry_run: false,
            apply_and_exit: false,
        },
    ));
    match resp.result {
        IpcResponseBody::Ok { skipped, .. } => {
            assert_eq!(skipped.len(), 1);
            assert_eq!(skipped[0].key, "win.power_scheme");
        }
        other => panic!("unexpected response: {other:?}"),
    }
    assert_eq!(fake.apply_attempt_count(&SettingKey::PowerSchemeGuid), 1);

    let mut waiter = FakeExitWaiter::new(
        frameline_core::ProcessIdentity {
            pid: 4242,
            start_time_ns: 1000,
        },
        FakeExitBehavior::ExitImmediately(0),
    );
    let exit_report = service
        .poll_active_process_exit(&mut waiter, Duration::from_millis(5))
        .expect("poll_active_process_exit");
    assert!(exit_report.is_some());
    assert!(service.active_session().is_none());
}

#[test]
fn peer_uid_authorization_and_path_helpers() {
    assert!(authorize_peer_uid(1000, 1000).is_ok());
    let err = authorize_peer_uid(1000, 1001).expect_err("wrong uid must fail");
    assert!(matches!(
        err,
        ServerError::UnauthorizedPeer {
            expected_uid: 1000,
            actual_uid: 1001
        }
    ));

    assert_eq!(sanitize_pipe_user("user\\name:1"), "username1");
    assert_eq!(sanitize_pipe_user("///"), "local");
    assert_eq!(
        windows_pipe_name_for_user("alice_1"),
        r"\\.\pipe\frameline-v1-alice_1"
    );
    assert_eq!(
        unix_socket_path_from_runtime(Path::new("/run/user/1000/frameline")),
        Path::new("/run/user/1000/frameline/v1.sock")
    );
    assert_eq!(
        macos_socket_path_from_home(Path::new("/Users/alice")),
        Path::new("/Users/alice/Library/Application Support/Frameline/v1.sock")
    );
}

#[test]
fn run_benchmark_without_fixture_returns_typed_error() {
    let tmp = TempDir::new().expect("tempdir");
    let fake = FakePlatformAdapter::new(windows_caps());
    let mut service = DaemonService::open(make_paths(&tmp), Box::new(fake)).expect("open service");
    let profile = make_high_perf_profile("test:no-fixture");
    service.handle_request(RequestEnvelope::new(
        1,
        IpcCommand::SaveProfile {
            profile: Box::new(profile.clone()),
        },
    ));
    let resp = service.handle_request(RequestEnvelope::new(
        2,
        IpcCommand::RunBenchmark {
            profile_id: profile.id,
            runs: 3,
            warmup: 1,
            duration_secs: 30,
        },
    ));
    match resp.result {
        IpcResponseBody::Error { code, .. } => {
            assert_eq!(code, "benchmark_backend_unavailable");
        }
        other => panic!("expected benchmark_backend_unavailable, got {other:?}"),
    }
}

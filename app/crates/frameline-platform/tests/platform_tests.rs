// SPDX-License-Identifier: Apache-2.0

//! Integration tests for `frameline-platform`.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use frameline_core::{
    AntiCheatSignalSource, AntiCheatStatus, ApplyOutcome, CapabilityTier, GpuPref, IoPrioLevel,
    OsKind, PlatformAdapter, PlatformError, PriorityClass, ProcessIdentity, RuntimePmState,
    SettingKey, SettingTarget, SettingValue,
};
use frameline_platform::{
    AntiCheatDb, AntiCheatDbError, BROKER_PROTOCOL_VERSION, BrokerAction, BrokerError,
    BrokerExecutor, BrokerPolicy, BrokerRequest, ERRNO_EACCES, ERRNO_EPERM, FakeExitBehavior,
    FakeOp, FakePlatformAdapter, LinuxAdapter, LinuxProbeInputs, LinuxSessionKind, MacMemoryPressure,
    MacThermalLevel, MacosAdapter, PassiveGameQuery, ValidatingDryRunBroker,
    WIN32_ERROR_ACCESS_DENIED, assess_game, assess_game_with_db, fingerprint_from_sources,
    format_user_gpu_pref, io_priority_payload, is_amdgpu_power1_cap_safe, is_safe_absolute_path,
    map_errno_to_outcome, map_win32_error_to_outcome, parse_memory_pressure_level,
    parse_powercfg_active_guid, parse_runtime_pm_status, parse_thermal_level, parse_user_gpu_pref,
    sha256_hex, split_lock_mitigate_payload, validate_display_mode_token, validate_request,
};

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(prefix: &str) -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let path = std::env::temp_dir().join(format!("frameline_plat_test_{prefix}_{pid}_{id}"));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("create temp dir");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[test]
fn fake_adapter_capability_probe_and_protected_skip_once() {
    let fake = FakePlatformAdapter::default();
    let caps = fake.probe_capabilities().expect("probe caps");
    assert_eq!(caps.os, OsKind::LinuxMutable);
    assert_eq!(caps.max_os_tier, CapabilityTier::Tier3OptInGameLayer);

    let key = SettingKey::ProcessPriority {
        pid: 4242,
        start_time_ns: 999,
    };
    fake.inject_protected(key.clone(), "ERROR_ACCESS_DENIED");

    let target = SettingTarget::ProcessPriority {
        pid: 4242,
        start_time_ns: 999,
        class: PriorityClass::High,
    };
    let outcome = fake.apply_setting(&target).expect("apply outcome");
    assert_eq!(
        outcome,
        ApplyOutcome::SkippedProtected {
            reason: "ERROR_ACCESS_DENIED".to_string()
        }
    );
    // Must attempt exactly ONCE (no retry loop).
    assert_eq!(fake.apply_attempt_count(&key), 1);
    assert_eq!(fake.read_setting(&key).expect("read"), None);
}

#[test]
fn fake_adapter_d3cold_skips_gpu_power_read_and_write() {
    let fake = FakePlatformAdapter::default();
    let bdf = "0000:01:00.0";
    fake.set_runtime_pm(bdf, RuntimePmState::Suspended);
    fake.set_gpu_power_mw(bdf, 150_000);

    let reading = fake.read_gpu_power_guarded(bdf).expect("guarded read");
    assert_eq!(reading, None);
    assert!(
        fake.ops()
            .contains(&FakeOp::GpuPowerReadSkippedD3Cold(bdf.to_string()))
    );
    assert!(
        !fake
            .ops()
            .contains(&FakeOp::GpuPowerReadExecuted(bdf.to_string()))
    );

    let err = fake
        .apply_setting(&SettingTarget::GpuPowerLimitMw {
            pci_bdf: bdf.to_string(),
            driver_hash: "abc123".to_string(),
            limit_mw: 120_000,
        })
        .expect_err("D3cold must block GPU power limit write");
    assert_eq!(err, PlatformError::DeviceSuspended(bdf.to_string()));

    // Wake to Active -> read proceeds.
    fake.clear_ops();
    fake.set_runtime_pm(bdf, RuntimePmState::Active);
    let reading = fake.read_gpu_power_guarded(bdf).expect("active read");
    assert_eq!(reading, Some(150_000));
    assert!(
        fake.ops()
            .contains(&FakeOp::GpuPowerReadExecuted(bdf.to_string()))
    );
}

#[test]
fn fake_adapter_process_exit_waiter_lifecycle() {
    let fake = FakePlatformAdapter::default();
    let id = ProcessIdentity {
        pid: 1337,
        start_time_ns: 55_000,
    };
    fake.set_exit_behavior(
        id,
        FakeExitBehavior::ExitAfterTimeouts {
            polls_before_exit: 2,
            exit_code: 0,
        },
    );

    let mut waiter = fake.watch_process_exit(id).expect("watch");
    assert_eq!(waiter.wait(Duration::from_millis(5)).unwrap(), None);
    assert_eq!(waiter.wait(Duration::from_millis(5)).unwrap(), None);
    assert_eq!(waiter.wait(Duration::from_millis(5)).unwrap(), Some(0));
    assert_eq!(
        waiter.wait(Duration::from_millis(5)),
        Err(PlatformError::ProcessExited(id))
    );

    fake.mark_process_exited(id);
    assert_eq!(
        fake.watch_process_exit(id).err(),
        Some(PlatformError::ProcessExited(id))
    );
}

#[test]
fn fake_adapter_immutable_blocks_usr_managed_file_replace() {
    let fake = FakePlatformAdapter::immutable_linux();
    let err = fake
        .apply_setting(&SettingTarget::ManagedFileReplace {
            path: PathBuf::from("/usr/share/vulkan/implicit_layer.d/bad.json"),
            original_sha256: [0u8; 32],
            new_bytes_ref: PathBuf::from("/tmp/new.json"),
        })
        .expect_err("must block /usr write on immutable OS");
    assert!(matches!(err, PlatformError::ImmutableRoot(_)));
}

#[test]
fn anticheat_bundled_db_lookup_known_sp_and_unknown() {
    let cs2 = assess_game(&PassiveGameQuery {
        steam_app_id: Some(730),
        title: None,
        install_dir: None,
    });
    assert!(matches!(
        cs2.status,
        AntiCheatStatus::Detected {
            source: AntiCheatSignalSource::AreWeAntiCheatYetDb,
            ..
        }
    ));
    assert!(!cs2.offline_sp_user_override);

    let cp2077 = assess_game(&PassiveGameQuery {
        steam_app_id: Some(1_091_500),
        title: None,
        install_dir: None,
    });
    assert_eq!(cp2077.status, AntiCheatStatus::NoneDetected);
    assert!(!cp2077.offline_sp_user_override);

    let unknown = assess_game(&PassiveGameQuery {
        steam_app_id: Some(999_999_999),
        title: Some("Totally Unknown Indie Title"),
        install_dir: None,
    });
    assert_eq!(unknown.status, AntiCheatStatus::Unknown);
}

#[test]
fn anticheat_install_dir_markers_stat_only() {
    for (dir_name, expected_ac) in [
        ("EasyAntiCheat", "Easy Anti-Cheat"),
        ("BattlEye", "BattlEye"),
        ("PunkBuster", "PunkBuster"),
    ] {
        let tmp = TempDir::new(dir_name);
        fs::create_dir_all(tmp.path().join(dir_name)).expect("create marker");
        let assessment = assess_game(&PassiveGameQuery {
            steam_app_id: None,
            title: Some("Unknown Game"),
            install_dir: Some(tmp.path()),
        });
        assert_eq!(
            assessment.status,
            AntiCheatStatus::Detected {
                name: expected_ac.to_string(),
                source: AntiCheatSignalSource::FolderMarkerStat,
            }
        );
    }
}

#[test]
fn anticheat_external_db_sha256_verification() {
    let tmp = TempDir::new("ac_db");
    let db_path = tmp.path().join("games.json");
    let payload = r#"[
        {"name":"Test AC Game","status":"Running","anticheats":["BattlEye"],"storeIds":{"steam":"424242"}}
    ]"#;
    fs::write(&db_path, payload).expect("write db");
    let valid_sha = sha256_hex(payload.as_bytes());

    let db = AntiCheatDb::load_verified_file(&db_path, &valid_sha).expect("valid sha loads");
    let hit = assess_game_with_db(
        &PassiveGameQuery {
            steam_app_id: Some(424_242),
            title: None,
            install_dir: None,
        },
        &db,
    );
    assert!(matches!(
        hit.status,
        AntiCheatStatus::Detected {
            source: AntiCheatSignalSource::AreWeAntiCheatYetDb,
            ..
        }
    ));

    // Tamper with one byte and verify load fails closed.
    let tampered = payload.replace("BattlEye", "Tampered");
    fs::write(&db_path, tampered).expect("write tampered db");
    let err = AntiCheatDb::load_verified_file(&db_path, &valid_sha)
        .expect_err("tampered DB must be rejected");
    assert!(matches!(err, AntiCheatDbError::HashMismatch { .. }));
}

#[test]
fn broker_validator_rejects_bad_uid_bounds_shell_and_traversal() {
    let policy = BrokerPolicy::new(1000, false);

    // Wrong peer UID
    let bad_uid = BrokerRequest {
        protocol_version: BROKER_PROTOCOL_VERSION,
        peer_uid: 1001,
        session_id: "sess-1".to_string(),
        actions: vec![BrokerAction::SetLinuxPlatformProfile {
            profile: "performance".to_string(),
        }],
    };
    assert_eq!(
        validate_request(&bad_uid, &policy),
        Err(BrokerError::PeerUidMismatch {
            actual: 1001,
            expected: 1000
        })
    );

    // Out-of-bounds GPU power limit (0 and exceeding driver max)
    for bad_mw in [0, 350_000] {
        let bad_power = BrokerRequest {
            protocol_version: BROKER_PROTOCOL_VERSION,
            peer_uid: 1000,
            session_id: "sess-2".to_string(),
            actions: vec![BrokerAction::SetGpuPowerLimitMw {
                pci_bdf: "0000:01:00.0".to_string(),
                driver_hash: "deadbeef".to_string(),
                limit_mw: bad_mw,
                min_mw: 100_000,
                max_mw: 250_000,
            }],
        };
        assert!(matches!(
            validate_request(&bad_power, &policy),
            Err(BrokerError::RejectedValue {
                field: "limit_mw",
                ..
            })
        ));
    }

    // Shell-like injection strings
    let shell_req = BrokerRequest {
        protocol_version: BROKER_PROTOCOL_VERSION,
        peer_uid: 1000,
        session_id: "sess-3".to_string(),
        actions: vec![BrokerAction::SetLinuxCpuGovernor {
            governor: "performance; rm -rf /".to_string(),
        }],
    };
    assert!(matches!(
        validate_request(&shell_req, &policy),
        Err(BrokerError::RejectedValue {
            field: "governor",
            ..
        })
    ));

    // Path traversal / relative paths
    assert!(!is_safe_absolute_path(Path::new("../etc/passwd")));
    assert!(!is_safe_absolute_path(Path::new("relative/file")));

    // Valid typed batch executes atomically via dry-run broker
    let good_req = BrokerRequest {
        protocol_version: BROKER_PROTOCOL_VERSION,
        peer_uid: 1000,
        session_id: "sess-ok".to_string(),
        actions: vec![
            BrokerAction::SetLinuxPlatformProfile {
                profile: "performance".to_string(),
            },
            BrokerAction::SetLinuxCpuGovernor {
                governor: "performance".to_string(),
            },
            BrokerAction::SetSplitLockMitigate {
                disable_mitigation: true,
            },
            BrokerAction::SetGpuPowerLimitMw {
                pci_bdf: "0000:01:00.0".to_string(),
                driver_hash: "abcdef01".to_string(),
                limit_mw: 200_000,
                min_mw: 100_000,
                max_mw: 250_000,
            },
        ],
    };
    let result = ValidatingDryRunBroker
        .execute_batch(&good_req, &policy)
        .expect("valid batch executes");
    assert_eq!(result.results.len(), 4);
    assert!(result.results[2].detail.ends_with("-> 0"));
}

#[test]
fn distro_fingerprint_steamos_bazzite_cachyos_nobara() {
    let steamos = fingerprint_from_sources(&LinuxProbeInputs {
        os_release: "ID=steamos\nPRETTY_NAME=\"SteamOS\"\nVERSION_ID=3.7.8\n",
        proc_version: Some("Linux version 6.11.11-valve12"),
        root_mount_readonly: true,
        has_dev_ntsync: true,
        has_gamescope: true,
        has_mangohud: true,
        env_gamescope_wayland_display: Some("gamescope-0"),
        env_steam_deck: true,
        env_steamos_gamepad_ui: true,
        active_daemons: &["steamos-manager"],
        ..Default::default()
    });
    assert!(steamos.is_immutable_root);
    assert!(steamos.is_handheld);
    assert_eq!(steamos.session, LinuxSessionKind::Gamescope);
    assert!(steamos.daemons.steamos_qam_active);
    assert_eq!(steamos.kernel_version, Some((6, 11)));
    assert!(steamos.has_ntsync);

    let bazzite = fingerprint_from_sources(&LinuxProbeInputs {
        os_release: "ID=bazzite\nID_LIKE=fedora\nVARIANT_ID=bazzite-deck\n",
        has_ostree_booted: true,
        env_xdg_session_type: Some("wayland"),
        active_daemons: &["hhd", "power-profiles-daemon"],
        ..Default::default()
    });
    assert!(bazzite.is_immutable_root);
    assert!(bazzite.is_handheld);
    assert_eq!(bazzite.session, LinuxSessionKind::Wayland);
    assert!(bazzite.daemons.hhd_active);
    assert!(bazzite.daemons.power_profiles_daemon);

    let cachyos = fingerprint_from_sources(&LinuxProbeInputs {
        os_release: "ID=cachyos\nID_LIKE=arch\nPRETTY_NAME=\"CachyOS Linux\"\n",
        proc_version: Some("Linux version 6.13.4-2-cachyos"),
        has_dev_ntsync: true,
        env_xdg_session_type: Some("wayland"),
        active_daemons: &["scx_loader", "lactd"],
        ..Default::default()
    });
    assert!(!cachyos.is_immutable_root);
    assert_eq!(cachyos.os_kind(), OsKind::LinuxMutable);
    assert_eq!(cachyos.kernel_version, Some((6, 13)));
    assert!(cachyos.daemons.scx_loader_active);
    assert!(cachyos.daemons.lactd_active);

    let nobara = fingerprint_from_sources(&LinuxProbeInputs {
        os_release: "ID=nobara\nID_LIKE=fedora\nVERSION_ID=41\n",
        env_xdg_session_type: Some("x11"),
        active_daemons: &["gamemoded", "tuned"],
        ..Default::default()
    });
    assert!(!nobara.is_immutable_root);
    assert_eq!(nobara.session, LinuxSessionKind::X11);
    assert!(nobara.daemons.gamemoded_active);
    assert!(nobara.daemons.tuned_active);
}

#[test]
fn linux_split_lock_io_priority_and_sysroot_guards() {
    // Exact GameMode regression guards.
    assert_eq!(split_lock_mitigate_payload(true), "0");
    assert_eq!(split_lock_mitigate_payload(false), "1");
    assert_eq!(io_priority_payload(None).unwrap(), None);
    assert!(io_priority_payload(Some(IoPrioLevel::BestEffort(8))).is_err());

    assert_eq!(
        map_errno_to_outcome(ERRNO_EPERM, "test"),
        Some(ApplyOutcome::SkippedProtected {
            reason: "errno 1 (test)".to_string()
        })
    );
    assert_eq!(
        map_errno_to_outcome(ERRNO_EACCES, "test"),
        Some(ApplyOutcome::SkippedProtected {
            reason: "errno 13 (test)".to_string()
        })
    );
    assert_eq!(parse_runtime_pm_status("suspended\n"), RuntimePmState::Suspended);
    assert!(!is_amdgpu_power1_cap_safe("0x744c", Some((5, 10)), false));
    assert!(!is_amdgpu_power1_cap_safe("0x744c", Some((6, 12)), true));
    assert!(is_amdgpu_power1_cap_safe("0x744c", Some((6, 12)), false));

    // Mutable sysroot writes "0" for LinuxSplitLockMitigate(true) and leaves None untouched.
    let tmp = TempDir::new("linux_sysroot");
    let etc = tmp.path().join("etc");
    let proc_sys = tmp.path().join("proc/sys/kernel");
    fs::create_dir_all(&etc).unwrap();
    fs::create_dir_all(&proc_sys).unwrap();
    fs::write(etc.join("os-release"), "ID=cachyos\n").unwrap();
    fs::write(proc_sys.join("split_lock_mitigate"), "1").unwrap();

    let adapter = LinuxAdapter::with_sysroot(tmp.path().to_path_buf());
    // `:` in `0000:01:00.0` is invalid in NTFS directory names, so gate sysfs BDF creation on unix.
    #[cfg(unix)]
    {
        let pci = tmp.path().join("sys/bus/pci/devices/0000:01:00.0/power");
        fs::create_dir_all(&pci).unwrap();
        fs::write(pci.join("runtime_status"), "suspended\n").unwrap();
        assert_eq!(
            adapter.detect_dgpu_runtime_pm("0000:01:00.0"),
            RuntimePmState::Suspended
        );
    }
    assert_eq!(
        adapter
            .apply_setting(&SettingTarget::LinuxIoPriority(None))
            .unwrap(),
        ApplyOutcome::Unchanged
    );
    let outcome = adapter
        .apply_setting(&SettingTarget::LinuxSplitLockMitigate(true))
        .unwrap();
    assert_eq!(
        outcome,
        ApplyOutcome::Applied {
            previous: Some(SettingValue::LinuxSplitLockMitigateDisabled(false)),
            applied: SettingValue::LinuxSplitLockMitigateDisabled(true),
        }
    );
    assert_eq!(
        fs::read_to_string(proc_sys.join("split_lock_mitigate")).unwrap(),
        "0"
    );

    // Immutable sysroot refuses /usr writes and split_lock_mitigate.
    let imm = TempDir::new("linux_imm");
    fs::create_dir_all(imm.path().join("etc")).unwrap();
    fs::write(imm.path().join("etc/os-release"), "ID=steamos\n").unwrap();
    let imm_adapter = LinuxAdapter::with_sysroot(imm.path().to_path_buf());
    assert!(matches!(
        imm_adapter.ensure_writable_path(Path::new("/usr/lib/foo")),
        Err(PlatformError::ImmutableRoot(_))
    ));
    assert!(matches!(
        imm_adapter.apply_setting(&SettingTarget::LinuxSplitLockMitigate(true)),
        Err(PlatformError::ImmutableRoot(_))
    ));
}

#[test]
fn windows_and_macos_pure_helpers_and_honest_capabilities() {
    assert_eq!(
        map_win32_error_to_outcome(WIN32_ERROR_ACCESS_DENIED, "proc"),
        Some(ApplyOutcome::SkippedProtected {
            reason: "ERROR_ACCESS_DENIED (5): proc".to_string()
        })
    );
    assert_eq!(
        parse_powercfg_active_guid("Power Scheme GUID: 381B4222-F694-41F0-9685-FF5BB260DF2E  (Balanced)"),
        Some("381b4222-f694-41f0-9685-ff5bb260df2e".to_string())
    );
    assert_eq!(
        parse_user_gpu_pref(format_user_gpu_pref(GpuPref::HighPerformance)),
        Some(GpuPref::HighPerformance)
    );
    assert_eq!(
        parse_user_gpu_pref("    C:\\Games\\Game.exe    REG_SZ    GpuPreference=2;"),
        Some(GpuPref::HighPerformance)
    );
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );

    let mac = MacosAdapter::new();
    let matrix = mac.capability_matrix();
    assert!(!matrix.p_core_pinning);
    assert!(!matrix.clock_control);
    assert!(!matrix.voltage_control);
    assert!(!matrix.tdp_control);
    assert_eq!(
        mac.apply_setting(&SettingTarget::LinuxCpuGovernor("performance".to_string()))
            .unwrap(),
        ApplyOutcome::SkippedUnavailable {
            reason: "blocked or unsupported on macOS Apple Silicon (honest scoped mode)"
                .to_string()
        }
    );
    assert!(validate_display_mode_token("2560x1440@120").is_ok());
    assert!(validate_display_mode_token("invalid").is_err());
    assert_eq!(parse_memory_pressure_level("2"), MacMemoryPressure::Warn);
    assert_eq!(parse_thermal_level("Serious"), MacThermalLevel::Serious);
}

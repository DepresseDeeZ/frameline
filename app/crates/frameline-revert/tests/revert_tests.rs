// SPDX-License-Identifier: Apache-2.0

//! Integration tests for `frameline-revert` using a local `MockPlatform` adapter.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use frameline_core::{
    ApplyOutcome, CapabilityTier, CpuTopology, GpuInfo, GpuVendor, HostCapabilities,
    HostDaemonState, IoPrioLevel, OsKind, PlatformAdapter, PlatformError, PriorityClass,
    ProcessExitWaiter, ProcessIdentity, RuntimePmState, SessionId, SettingKey, SettingTarget,
    SettingValue,
};
use frameline_revert::{
    Journal, JournalEntry, JournalState, RevertEngine, hex_encode, sha256_bytes, sha256_file,
};
use rusqlite::Connection;
use tempfile::TempDir;

struct NoopWaiter;

impl ProcessExitWaiter for NoopWaiter {
    fn wait(&mut self, _timeout: Duration) -> Result<Option<i32>, PlatformError> {
        Ok(Some(0))
    }
}

type ApplyHook = Box<dyn Fn(&SettingTarget) + Send + Sync>;

#[derive(Default)]
struct MockState {
    settings: HashMap<SettingKey, SettingValue>,
    protected_keys: HashSet<SettingKey>,
    live_processes: HashMap<u32, u64>,
    gpus: Vec<GpuInfo>,
    events: Vec<String>,
    apply_log: Vec<SettingTarget>,
    on_apply_hook: Option<ApplyHook>,
}

#[derive(Clone, Default)]
struct MockPlatform {
    state: Arc<Mutex<MockState>>,
}

impl MockPlatform {
    fn new() -> Self {
        Self::default()
    }

    fn set_setting(&self, key: SettingKey, val: SettingValue) {
        self.state.lock().unwrap().settings.insert(key, val);
    }

    fn get_setting(&self, key: &SettingKey) -> Option<SettingValue> {
        self.state.lock().unwrap().settings.get(key).cloned()
    }

    fn protect_key(&self, key: SettingKey) {
        self.state.lock().unwrap().protected_keys.insert(key);
    }

    fn set_live_process(&self, pid: u32, start_time_ns: u64) {
        self.state
            .lock()
            .unwrap()
            .live_processes
            .insert(pid, start_time_ns);
    }

    fn set_gpus(&self, gpus: Vec<GpuInfo>) {
        self.state.lock().unwrap().gpus = gpus;
    }

    fn events(&self) -> Vec<String> {
        self.state.lock().unwrap().events.clone()
    }

    fn apply_log(&self) -> Vec<SettingTarget> {
        self.state.lock().unwrap().apply_log.clone()
    }

    fn set_on_apply_hook<F>(&self, f: F)
    where
        F: Fn(&SettingTarget) + Send + Sync + 'static,
    {
        self.state.lock().unwrap().on_apply_hook = Some(Box::new(f));
    }

    fn check_process_identity(
        st: &MockState,
        key: &SettingKey,
    ) -> Result<(), PlatformError> {
        let (pid, start_ns) = match key {
            SettingKey::ProcessPriority { pid, start_time_ns }
            | SettingKey::ProcessCpuSets { pid, start_time_ns }
            | SettingKey::BackgroundEcoQos { pid, start_time_ns } => (*pid, *start_time_ns),
            _ => return Ok(()),
        };
        match st.live_processes.get(&pid) {
            Some(&live_start) if live_start == start_ns => Ok(()),
            _ => Err(PlatformError::ProcessExited(ProcessIdentity {
                pid,
                start_time_ns: start_ns,
            })),
        }
    }
}

impl PlatformAdapter for MockPlatform {
    fn probe_capabilities(&self) -> Result<HostCapabilities, PlatformError> {
        let gpus = self.state.lock().unwrap().gpus.clone();
        Ok(HostCapabilities {
            os: OsKind::LinuxMutable,
            is_immutable_root: false,
            on_battery: false,
            is_handheld: false,
            cpu: CpuTopology::default(),
            gpus,
            kernel_version: Some((6, 12)),
            has_ntsync: true,
            has_gamescope: false,
            has_mangohud: false,
            has_etw_access: false,
            elevated_broker_available: false,
            max_os_tier: CapabilityTier::Tier3OptInGameLayer,
        })
    }

    fn probe_host_daemons(&self) -> HostDaemonState {
        HostDaemonState::default()
    }

    fn read_setting(&self, key: &SettingKey) -> Result<Option<SettingValue>, PlatformError> {
        let mut st = self.state.lock().unwrap();
        st.events.push(format!("read:{key:?}"));
        Self::check_process_identity(&st, key)?;
        Ok(st.settings.get(key).cloned())
    }

    fn apply_setting(&self, target: &SettingTarget) -> Result<ApplyOutcome, PlatformError> {
        let mut st = self.state.lock().unwrap();
        let key = target.key();
        st.events.push(format!("apply:{key:?}"));
        st.apply_log.push(target.clone());
        if let Some(cb) = &st.on_apply_hook {
            cb(target);
        }
        Self::check_process_identity(&st, &key)?;
        if st.protected_keys.contains(&key) {
            return Ok(ApplyOutcome::SkippedProtected {
                reason: "ERROR_ACCESS_DENIED".to_string(),
            });
        }
        match target {
            SettingTarget::ManagedFileReplace {
                path,
                new_bytes_ref,
                ..
            } => {
                let previous = sha256_file(path).ok().map(SettingValue::FileSha256);
                let new_bytes =
                    fs::read(new_bytes_ref).map_err(|e| PlatformError::Io(e.to_string()))?;
                fs::write(path, &new_bytes).map_err(|e| PlatformError::Io(e.to_string()))?;
                let applied = SettingValue::FileSha256(sha256_bytes(&new_bytes));
                st.settings.insert(key, applied.clone());
                Ok(ApplyOutcome::Applied { previous, applied })
            }
            SettingTarget::LinuxIoPriority(None) => Ok(ApplyOutcome::Unchanged),
            _ => {
                let previous = st.settings.get(&key).cloned();
                let applied = target
                    .as_value()
                    .ok_or_else(|| PlatformError::InvalidTarget(format!("{target:?}")))?;
                if previous.as_ref() == Some(&applied) {
                    return Ok(ApplyOutcome::Unchanged);
                }
                st.settings.insert(key, applied.clone());
                Ok(ApplyOutcome::Applied { previous, applied })
            }
        }
    }

    fn watch_process_exit(
        &self,
        _identity: ProcessIdentity,
    ) -> Result<Box<dyn ProcessExitWaiter>, PlatformError> {
        Ok(Box::new(NoopWaiter))
    }

    fn detect_dgpu_runtime_pm(&self, _pci_bdf: &str) -> RuntimePmState {
        RuntimePmState::Active
    }
}

fn sample_gpu(pci_bdf: &str, driver_hash: &str) -> GpuInfo {
    GpuInfo {
        pci_bdf: pci_bdf.to_string(),
        vendor: GpuVendor::Nvidia,
        device_id: "0x25a2".to_string(),
        subsystem_id: "0x1234".to_string(),
        driver_hash: driver_hash.to_string(),
        driver_version: "581.08".to_string(),
        name: "Test GPU".to_string(),
        vram_mb: 8192,
        is_discrete: true,
        is_rtx_20_or_30: false,
        supports_fp8_upscaling: true,
    }
}

#[test]
fn sqlite_pragmas_wal_and_synchronous_full() {
    let dir = TempDir::new().unwrap();
    let engine = RevertEngine::open(dir.path()).unwrap();
    let db_path = engine.journal_path().to_path_buf();
    assert!(engine.pending_dirty_entries().unwrap().is_empty());

    let conn = Connection::open(&db_path).unwrap();
    let mode: String = conn
        .query_row("PRAGMA journal_mode;", [], |r| r.get(0))
        .unwrap();
    let sync_mode: i64 = conn
        .query_row("PRAGMA synchronous;", [], |r| r.get(0))
        .unwrap();
    assert_eq!(mode.to_ascii_lowercase(), "wal");
    assert_eq!(sync_mode, 2, "expected synchronous = FULL (2)");
    // Reopening an existing WAL journal returns clean state with no dirty entries.
    drop(engine);
    let reopened = RevertEngine::open(dir.path()).unwrap();
    assert!(reopened.pending_dirty_entries().unwrap().is_empty());
}

#[test]
fn pending_row_is_committed_before_apply_setting_runs() {
    let dir = TempDir::new().unwrap();
    let mut engine = RevertEngine::open(dir.path()).unwrap();
    let db_path = engine.journal_path().to_path_buf();

    let platform = MockPlatform::new();
    platform.set_setting(
        SettingKey::PowerSchemeGuid,
        SettingValue::PowerSchemeGuid("balanced-guid".to_string()),
    );

    let observed_states = Arc::new(Mutex::new(Vec::<String>::new()));
    let observed_clone = Arc::clone(&observed_states);
    platform.set_on_apply_hook(move |_target| {
        // Open a completely independent SQLite connection to prove the PENDING row
        // is already durably committed on disk BEFORE apply_setting mutates anything.
        let observer = Connection::open(&db_path).unwrap();
        let mut stmt = observer
            .prepare("SELECT state FROM tx_journal ORDER BY seq ASC;")
            .unwrap();
        let rows: Vec<String> = stmt
            .query_map([], |r| r.get(0))
            .unwrap()
            .map(|r| r.unwrap())
            .collect();
        observed_clone.lock().unwrap().extend(rows);
    });

    let report = engine
        .apply_transaction(
            SessionId("sess-order".to_string()),
            &[SettingTarget::PowerSchemeGuid("perf-guid".to_string())],
            &platform,
        )
        .unwrap();

    assert_eq!(report.applied.len(), 1);
    assert_eq!(*observed_states.lock().unwrap(), vec!["PENDING".to_string()]);

    let events = platform.events();
    assert!(events[0].starts_with("read:"));
    assert!(events[1].starts_with("apply:"));
}

#[test]
fn sigkill_recovery_reverts_pending_and_applied_in_reverse_seq_order() {
    let dir = TempDir::new().unwrap();
    let platform = MockPlatform::new();

    // Seed baseline OS state as if crash occurred after both mutations happened.
    platform.set_setting(
        SettingKey::LinuxPlatformProfile,
        SettingValue::LinuxPlatformProfile("performance".to_string()),
    );
    platform.set_setting(
        SettingKey::LinuxCpuGovernor,
        SettingValue::LinuxCpuGovernor("performance".to_string()),
    );

    {
        let mut journal = Journal::open(dir.path()).unwrap();
        journal
            .insert_entry(&JournalEntry {
                tx_id: "tx-1".to_string(),
                session_id: SessionId("crashed".to_string()),
                seq: 1,
                created_at_ns: 100,
                state: JournalState::Applied,
                setting_key: serde_json::to_string(&SettingKey::LinuxPlatformProfile).unwrap(),
                owner_pid: None,
                owner_start_ns: None,
                driver_hash: None,
                original_json: Some(
                    serde_json::to_string(&SettingValue::LinuxPlatformProfile(
                        "balanced".to_string(),
                    ))
                    .unwrap(),
                ),
                target_json: serde_json::to_string(&SettingTarget::LinuxPlatformProfile(
                    "performance".to_string(),
                ))
                .unwrap(),
                backup_sha256: None,
                error_detail: None,
            })
            .unwrap();
        journal
            .insert_entry(&JournalEntry {
                tx_id: "tx-2".to_string(),
                session_id: SessionId("crashed".to_string()),
                seq: 2,
                created_at_ns: 200,
                state: JournalState::Pending,
                setting_key: serde_json::to_string(&SettingKey::LinuxCpuGovernor).unwrap(),
                owner_pid: None,
                owner_start_ns: None,
                driver_hash: None,
                original_json: Some(
                    serde_json::to_string(&SettingValue::LinuxCpuGovernor(
                        "powersave".to_string(),
                    ))
                    .unwrap(),
                ),
                target_json: serde_json::to_string(&SettingTarget::LinuxCpuGovernor(
                    "performance".to_string(),
                ))
                .unwrap(),
                backup_sha256: None,
                error_detail: None,
            })
            .unwrap();
        // Drop without calling revert_session (simulating SIGKILL).
    }

    let mut recovered = RevertEngine::open(dir.path()).unwrap();
    let dirty = recovered.pending_dirty_entries().unwrap();
    assert_eq!(dirty.len(), 2);

    let revert = recovered.revert_all(&platform).unwrap();
    assert_eq!(revert.reverted.len(), 2);
    assert!(revert.drift_skipped.is_empty());
    assert!(revert.failed_skipped.is_empty());

    // Must revert in reverse seq order: governor (seq 2) BEFORE platform_profile (seq 1).
    let applied = platform.apply_log();
    assert_eq!(applied.len(), 2);
    assert_eq!(
        applied[0],
        SettingTarget::LinuxCpuGovernor("powersave".to_string())
    );
    assert_eq!(
        applied[1],
        SettingTarget::LinuxPlatformProfile("balanced".to_string())
    );

    assert_eq!(
        platform.get_setting(&SettingKey::LinuxPlatformProfile),
        Some(SettingValue::LinuxPlatformProfile("balanced".to_string()))
    );
    assert_eq!(
        platform.get_setting(&SettingKey::LinuxCpuGovernor),
        Some(SettingValue::LinuxCpuGovernor("powersave".to_string()))
    );
    assert!(recovered.pending_dirty_entries().unwrap().is_empty());
}

#[test]
fn drift_skipped_preserves_external_modification() {
    let dir = TempDir::new().unwrap();
    let mut engine = RevertEngine::open(dir.path()).unwrap();
    let platform = MockPlatform::new();

    platform.set_setting(
        SettingKey::PowerSchemeGuid,
        SettingValue::PowerSchemeGuid("balanced".to_string()),
    );

    engine
        .apply_transaction(
            SessionId("sess-drift".to_string()),
            &[SettingTarget::PowerSchemeGuid("high-perf".to_string())],
            &platform,
        )
        .unwrap();

    // User externally changes power scheme after Frameline applied high-perf.
    platform.set_setting(
        SettingKey::PowerSchemeGuid,
        SettingValue::PowerSchemeGuid("user-custom".to_string()),
    );

    let diffs = engine.diff_active_changes(&platform).unwrap();
    assert_eq!(diffs.len(), 1);
    assert!(diffs[0].drifted);

    let revert = engine
        .revert_session(SessionId("sess-drift".to_string()), &platform)
        .unwrap();
    assert_eq!(revert.reverted.len(), 0);
    assert_eq!(revert.drift_skipped.len(), 1);
    assert_eq!(revert.drift_skipped[0].state, JournalState::DriftSkipped);

    // External value must NOT be clobbered.
    assert_eq!(
        platform.get_setting(&SettingKey::PowerSchemeGuid),
        Some(SettingValue::PowerSchemeGuid("user-custom".to_string()))
    );
}

#[test]
fn gamemode_regressions_split_lock_and_ioprio_none() {
    let dir = TempDir::new().unwrap();
    let mut engine = RevertEngine::open(dir.path()).unwrap();
    let platform = MockPlatform::new();

    // split_lock_mitigate starts enabled ("1" => disabled=false).
    platform.set_setting(
        SettingKey::LinuxSplitLockMitigate,
        SettingValue::LinuxSplitLockMitigateDisabled(false),
    );
    // ioprio starts unset (IOPRIO_DONT_SET / None).
    let io_key = SettingKey::LinuxIoPriority {
        pid: 0,
        start_time_ns: 0,
    };
    platform.set_setting(io_key.clone(), SettingValue::LinuxIoPriority(None));

    let report = engine
        .apply_transaction(
            SessionId("sess-gm".to_string()),
            &[
                SettingTarget::LinuxSplitLockMitigate(true),
                SettingTarget::LinuxIoPriority(None),
            ],
            &platform,
        )
        .unwrap();

    assert_eq!(report.applied.len(), 1);
    assert_eq!(report.unchanged.len(), 1);
    // Mitigation is now disabled ("0").
    assert_eq!(
        platform.get_setting(&SettingKey::LinuxSplitLockMitigate),
        Some(SettingValue::LinuxSplitLockMitigateDisabled(true))
    );
    // ioprio was never passed to apply_setting!
    assert_eq!(
        platform.apply_log(),
        vec![SettingTarget::LinuxSplitLockMitigate(true)]
    );

    let revert = engine
        .revert_session(SessionId("sess-gm".to_string()), &platform)
        .unwrap();
    assert_eq!(revert.reverted.len(), 1);
    // Exact original baseline restored (disabled=false => sysctl "1").
    assert_eq!(
        platform.get_setting(&SettingKey::LinuxSplitLockMitigate),
        Some(SettingValue::LinuxSplitLockMitigateDisabled(false))
    );
    // ioprio remained None and was never mutated to BestEffort(0).
    assert_eq!(
        platform.get_setting(&io_key),
        Some(SettingValue::LinuxIoPriority(None))
    );

    // Also verify applying Some(BestEffort(4)) over original None refuses to clamp -2 -> 0 on revert.
    let report2 = engine
        .apply_transaction(
            SessionId("sess-io".to_string()),
            &[SettingTarget::LinuxIoPriority(Some(
                IoPrioLevel::BestEffort(4),
            ))],
            &platform,
        )
        .unwrap();
    assert_eq!(report2.applied.len(), 1);
    let log_len_before = platform.apply_log().len();

    let revert2 = engine
        .revert_session(SessionId("sess-io".to_string()), &platform)
        .unwrap();
    assert_eq!(revert2.failed_skipped.len(), 1);
    assert_eq!(platform.apply_log().len(), log_len_before);
}

#[test]
fn managed_file_backup_restore_and_external_edit_drift_skip() {
    let dir = TempDir::new().unwrap();
    let mut engine = RevertEngine::open(dir.path()).unwrap();
    let platform = MockPlatform::new();

    let config_path: PathBuf = dir.path().join("game.ini");
    let new_path: PathBuf = dir.path().join("game.new.ini");
    let original_bytes = b"vsync=true\nmax_fps=60\n";
    let new_bytes = b"vsync=false\nmax_fps=144\n";
    fs::write(&config_path, original_bytes).unwrap();
    fs::write(&new_path, new_bytes).unwrap();
    let orig_sha = sha256_bytes(original_bytes);

    let target = SettingTarget::ManagedFileReplace {
        path: config_path.clone(),
        original_sha256: orig_sha,
        new_bytes_ref: new_path.clone(),
    };

    let report = engine
        .apply_transaction(
            SessionId("sess-file".to_string()),
            std::slice::from_ref(&target),
            &platform,
        )
        .unwrap();
    assert_eq!(report.applied.len(), 1);
    assert_eq!(fs::read(&config_path).unwrap(), new_bytes);

    // Verify backup blob exists at <state_dir>/backups/<sha256_hex>.bak.
    let backup_path = engine
        .backup_dir()
        .join(format!("{}.bak", hex_encode(&orig_sha)));
    assert!(backup_path.exists());
    assert_eq!(fs::read(&backup_path).unwrap(), original_bytes);

    // Revert restores exact original bytes.
    let revert = engine
        .revert_session(SessionId("sess-file".to_string()), &platform)
        .unwrap();
    assert_eq!(revert.reverted.len(), 1);
    assert_eq!(fs::read(&config_path).unwrap(), original_bytes);

    // Now test external edit drift-skip on revert.
    engine
        .apply_transaction(
            SessionId("sess-file-drift".to_string()),
            &[target],
            &platform,
        )
        .unwrap();
    let user_edit = b"vsync=false\nmax_fps=120\n# user edit\n";
    fs::write(&config_path, user_edit).unwrap();

    let revert_drift = engine
        .revert_session(SessionId("sess-file-drift".to_string()), &platform)
        .unwrap();
    assert_eq!(revert_drift.drift_skipped.len(), 1);
    assert_eq!(fs::read(&config_path).unwrap(), user_edit);
}

#[test]
fn managed_file_pre_apply_mismatch_skips_without_mutating() {
    let dir = TempDir::new().unwrap();
    let mut engine = RevertEngine::open(dir.path()).unwrap();
    let platform = MockPlatform::new();

    let config_path = dir.path().join("game.ini");
    let new_path = dir.path().join("game.new.ini");
    fs::write(&config_path, b"modified-before-apply").unwrap();
    fs::write(&new_path, b"new-content").unwrap();
    let stale_expected_sha = sha256_bytes(b"original-content");

    let report = engine
        .apply_transaction(
            SessionId("sess-pre-drift".to_string()),
            &[SettingTarget::ManagedFileReplace {
                path: config_path.clone(),
                original_sha256: stale_expected_sha,
                new_bytes_ref: new_path,
            }],
            &platform,
        )
        .unwrap();

    assert!(report.applied.is_empty());
    assert_eq!(report.skipped.len(), 1);
    assert_eq!(report.skipped[0].state, JournalState::DriftSkipped);
    assert_eq!(fs::read(&config_path).unwrap(), b"modified-before-apply");
    assert!(platform.apply_log().is_empty());
}

#[test]
fn skipped_protected_recorded_as_failed_skipped_and_never_retried() {
    let dir = TempDir::new().unwrap();
    let mut engine = RevertEngine::open(dir.path()).unwrap();
    let platform = MockPlatform::new();

    let pid = 4242;
    let start_ns = 987_654_321;
    platform.set_live_process(pid, start_ns);
    let key = SettingKey::ProcessPriority {
        pid,
        start_time_ns: start_ns,
    };
    platform.set_setting(
        key.clone(),
        SettingValue::ProcessPriority(PriorityClass::Normal),
    );
    platform.protect_key(key);

    let report = engine
        .apply_transaction(
            SessionId("sess-prot".to_string()),
            &[SettingTarget::ProcessPriority {
                pid,
                start_time_ns: start_ns,
                class: PriorityClass::High,
            }],
            &platform,
        )
        .unwrap();

    assert!(report.applied.is_empty());
    assert_eq!(report.skipped.len(), 1);
    assert_eq!(report.skipped[0].state, JournalState::FailedSkipped);
    assert_eq!(platform.apply_log().len(), 1, "must not retry in a loop");
    assert!(engine.pending_dirty_entries().unwrap().is_empty());
}

#[test]
fn pid_reuse_guard_skips_restore_when_start_time_changes() {
    let dir = TempDir::new().unwrap();
    let mut engine = RevertEngine::open(dir.path()).unwrap();
    let platform = MockPlatform::new();

    let pid = 5150;
    let original_start = 100_000_000;
    let recycled_start = 200_000_000;
    platform.set_live_process(pid, original_start);
    let key = SettingKey::BackgroundEcoQos {
        pid,
        start_time_ns: original_start,
    };
    platform.set_setting(key, SettingValue::BackgroundEcoQos(false));

    engine
        .apply_transaction(
            SessionId("sess-pid".to_string()),
            &[SettingTarget::BackgroundEcoQos {
                pid,
                start_time_ns: original_start,
                enabled: true,
            }],
            &platform,
        )
        .unwrap();

    // Simulate OS recycling PID 5150 with a different start_time_ns.
    platform.set_live_process(pid, recycled_start);
    let applies_before_revert = platform.apply_log().len();

    let revert = engine
        .revert_session(SessionId("sess-pid".to_string()), &platform)
        .unwrap();
    assert!(revert.reverted.is_empty());
    assert_eq!(revert.failed_skipped.len(), 1);
    assert_eq!(
        platform.apply_log().len(),
        applies_before_revert,
        "must not mutate recycled PID"
    );
}

#[test]
fn driver_hash_mismatch_skips_gpu_power_limit_restore() {
    let dir = TempDir::new().unwrap();
    let mut engine = RevertEngine::open(dir.path()).unwrap();
    let platform = MockPlatform::new();

    let bdf = "0000:01:00.0";
    let old_driver_hash = "driver-hash-581-08";
    let new_driver_hash = "driver-hash-590-26";
    platform.set_gpus(vec![sample_gpu(bdf, old_driver_hash)]);

    let key = SettingKey::GpuPowerLimitMw {
        pci_bdf: bdf.to_string(),
        driver_hash: old_driver_hash.to_string(),
    };
    platform.set_setting(key.clone(), SettingValue::GpuPowerLimitMw(115_000));

    engine
        .apply_transaction(
            SessionId("sess-gpu".to_string()),
            &[SettingTarget::GpuPowerLimitMw {
                pci_bdf: bdf.to_string(),
                driver_hash: old_driver_hash.to_string(),
                limit_mw: 95_000,
            }],
            &platform,
        )
        .unwrap();

    // Driver upgraded before revert!
    platform.set_gpus(vec![sample_gpu(bdf, new_driver_hash)]);
    let applies_before_revert = platform.apply_log().len();

    let diffs = engine.diff_active_changes(&platform).unwrap();
    assert_eq!(diffs.len(), 1);
    assert!(diffs[0].drifted);

    let revert = engine
        .revert_session(SessionId("sess-gpu".to_string()), &platform)
        .unwrap();
    assert!(revert.reverted.is_empty());
    assert_eq!(revert.drift_skipped.len(), 1);
    assert_eq!(platform.apply_log().len(), applies_before_revert);
    assert_eq!(
        platform.get_setting(&key),
        Some(SettingValue::GpuPowerLimitMw(95_000))
    );
}

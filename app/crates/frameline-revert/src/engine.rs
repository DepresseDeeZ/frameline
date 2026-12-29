// SPDX-License-Identifier: Apache-2.0

//! Deep-module transactional revert engine owning SQLite-WAL persistence, SHA-256 backups,
//! PID-reuse checks, driver-hash drift guards, drift-safe rollback, and crash replay.

use std::fmt::Write as _;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use frameline_core::{
    ApplyOutcome, PlatformAdapter, PlatformError, SessionId, SettingKey, SettingTarget,
    SettingValue,
};
use serde::{Deserialize, Serialize};

use crate::backup::{BackupManager, hex_encode, sha256_file};
use crate::error::RevertError;
use crate::journal::{Journal, JournalEntry, JournalState};

static UUID_SEQ: AtomicU64 = AtomicU64::new(0);

/// Per-setting result item returned from [`RevertEngine::apply_transaction`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransactionOutcomeItem {
    pub tx_id: String,
    pub setting_key: SettingKey,
    pub state: JournalState,
    pub reason: Option<String>,
}

/// Summary returned from [`RevertEngine::apply_transaction`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransactionReport {
    pub session_id: SessionId,
    pub applied: Vec<TransactionOutcomeItem>,
    pub unchanged: Vec<TransactionOutcomeItem>,
    pub skipped: Vec<TransactionOutcomeItem>,
}

/// Per-entry result item returned from [`RevertEngine::revert_session`] / [`RevertEngine::revert_all`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevertOutcomeItem {
    pub tx_id: String,
    pub setting_key: SettingKey,
    pub state: JournalState,
    pub reason: Option<String>,
}

/// Summary returned from [`RevertEngine::revert_session`] / [`RevertEngine::revert_all`].
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RevertReport {
    pub reverted: Vec<RevertOutcomeItem>,
    pub drift_skipped: Vec<RevertOutcomeItem>,
    pub failed_skipped: Vec<RevertOutcomeItem>,
}

/// Live diff entry comparing a dirty journal row against current OS/file state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingDiff {
    pub tx_id: String,
    pub session_id: SessionId,
    pub seq: i64,
    pub state: JournalState,
    pub setting_key: SettingKey,
    pub original: Option<SettingValue>,
    pub target: SettingTarget,
    pub current: Option<SettingValue>,
    pub drifted: bool,
}

/// Owns SQLite-WAL persistence, SHA-256 file backups, drift detection, and crash replay.
///
/// Ordering invariant: `PENDING` commits with `PRAGMA synchronous = FULL` BEFORE
/// `PlatformAdapter::apply_setting` is ever called.
#[derive(Debug)]
pub struct RevertEngine {
    journal: Journal,
    backups: BackupManager,
}

impl RevertEngine {
    /// Opens (or initializes) `journal.db` and backup manager rooted at `state_dir`.
    pub fn open(state_dir: &Path) -> Result<Self, RevertError> {
        let journal = Journal::open(state_dir)?;
        let backups = BackupManager::new(state_dir);
        Ok(Self { journal, backups })
    }

    /// Returns the filesystem path of the backing SQLite-WAL journal database.
    pub fn journal_path(&self) -> &Path {
        self.journal.path()
    }

    /// Returns the backup storage directory path (`<state_dir>/backups`).
    pub fn backup_dir(&self) -> &Path {
        self.backups.backup_dir()
    }

    /// Applies `targets` transactionally under `session_id`.
    ///
    /// For each target:
    /// 1. Leaves `SettingTarget::LinuxIoPriority(None)` completely untouched.
    /// 2. Reads baseline via `platform.read_setting(&key)` (or verifies + backs up SHA-256
    ///    bytes for `ManagedFileReplace`).
    /// 3. Commits a `PENDING` row (`synchronous = FULL`) BEFORE calling `platform.apply_setting`.
    /// 4. Transitions to `APPLIED`, `REVERTED` (for `Unchanged`), or `FAILED_SKIPPED`
    ///    (for protected/unavailable/error outcomes — never retried).
    pub fn apply_transaction(
        &mut self,
        session_id: SessionId,
        targets: &[SettingTarget],
        platform: &dyn PlatformAdapter,
    ) -> Result<TransactionReport, RevertError> {
        let mut report = TransactionReport {
            session_id: session_id.clone(),
            applied: Vec::new(),
            unchanged: Vec::new(),
            skipped: Vec::new(),
        };

        for target in targets {
            // Never touch, journal as dirty, or clamp IOPRIO_DONT_SET (-2) to 0.
            if matches!(target, SettingTarget::LinuxIoPriority(None)) {
                report.unchanged.push(TransactionOutcomeItem {
                    tx_id: String::new(),
                    setting_key: target.key(),
                    state: JournalState::Reverted,
                    reason: Some("LinuxIoPriority(None) left untouched".to_string()),
                });
                continue;
            }

            let key = target.key();
            let (owner_pid, owner_start_ns) = target_owner(target);
            let driver_hash = target_driver_hash(target);
            let setting_key_json = serde_json::to_string(&key)?;
            let target_json = serde_json::to_string(target)?;

            let (original_value, backup_sha256) = match target {
                SettingTarget::ManagedFileReplace {
                    path,
                    original_sha256,
                    ..
                } => match self.backups.backup_file(path, original_sha256) {
                    Ok(hex) => (Some(SettingValue::FileSha256(*original_sha256)), Some(hex)),
                    Err(RevertError::BackupHashMismatch {
                        expected, actual, ..
                    }) => {
                        let tx_id = generate_uuidv7();
                        let reason = format!(
                            "pre-apply file hash mismatch: expected {expected}, found {actual}"
                        );
                        let entry = JournalEntry {
                            tx_id: tx_id.clone(),
                            session_id: session_id.clone(),
                            seq: self.journal.next_seq()?,
                            created_at_ns: now_ns(),
                            state: JournalState::DriftSkipped,
                            setting_key: setting_key_json,
                            owner_pid,
                            owner_start_ns,
                            driver_hash,
                            original_json: None,
                            target_json,
                            backup_sha256: None,
                            error_detail: Some(reason.clone()),
                        };
                        self.journal.insert_entry(&entry)?;
                        report.skipped.push(TransactionOutcomeItem {
                            tx_id,
                            setting_key: key,
                            state: JournalState::DriftSkipped,
                            reason: Some(reason),
                        });
                        continue;
                    }
                    Err(err) => return Err(err),
                },
                _ => match platform.read_setting(&key) {
                    Ok(val) => (val, None),
                    Err(err) if is_skippable_platform_error(&err) => {
                        let tx_id = generate_uuidv7();
                        let reason = err.to_string();
                        let entry = JournalEntry {
                            tx_id: tx_id.clone(),
                            session_id: session_id.clone(),
                            seq: self.journal.next_seq()?,
                            created_at_ns: now_ns(),
                            state: JournalState::FailedSkipped,
                            setting_key: setting_key_json,
                            owner_pid,
                            owner_start_ns,
                            driver_hash,
                            original_json: None,
                            target_json,
                            backup_sha256: None,
                            error_detail: Some(reason.clone()),
                        };
                        self.journal.insert_entry(&entry)?;
                        report.skipped.push(TransactionOutcomeItem {
                            tx_id,
                            setting_key: key,
                            state: JournalState::FailedSkipped,
                            reason: Some(reason),
                        });
                        continue;
                    }
                    Err(err) => return Err(RevertError::Platform(err)),
                },
            };

            // CRITICAL ORDERING INVARIANT: commit PENDING row BEFORE mutating OS/file state.
            let tx_id = generate_uuidv7();
            let original_json = original_value
                .as_ref()
                .map(serde_json::to_string)
                .transpose()?;
            let pending = JournalEntry {
                tx_id: tx_id.clone(),
                session_id: session_id.clone(),
                seq: self.journal.next_seq()?,
                created_at_ns: now_ns(),
                state: JournalState::Pending,
                setting_key: setting_key_json,
                owner_pid,
                owner_start_ns,
                driver_hash,
                original_json,
                target_json,
                backup_sha256,
                error_detail: None,
            };
            self.journal.insert_entry(&pending)?;

            match platform.apply_setting(target) {
                Ok(ApplyOutcome::Applied { previous, .. }) => {
                    let backfill = previous.as_ref().map(serde_json::to_string).transpose()?;
                    self.journal.mark_applied(&tx_id, backfill.as_deref())?;
                    report.applied.push(TransactionOutcomeItem {
                        tx_id,
                        setting_key: key,
                        state: JournalState::Applied,
                        reason: None,
                    });
                }
                Ok(ApplyOutcome::Unchanged) => {
                    let reason = "unchanged".to_string();
                    self.journal
                        .update_state(&tx_id, JournalState::Reverted, Some(&reason))?;
                    report.unchanged.push(TransactionOutcomeItem {
                        tx_id,
                        setting_key: key,
                        state: JournalState::Reverted,
                        reason: Some(reason),
                    });
                }
                Ok(ApplyOutcome::SkippedProtected { reason })
                | Ok(ApplyOutcome::SkippedUnavailable { reason }) => {
                    self.journal.update_state(
                        &tx_id,
                        JournalState::FailedSkipped,
                        Some(&reason),
                    )?;
                    report.skipped.push(TransactionOutcomeItem {
                        tx_id,
                        setting_key: key,
                        state: JournalState::FailedSkipped,
                        reason: Some(reason),
                    });
                }
                Err(err) => {
                    let reason = err.to_string();
                    self.journal.update_state(
                        &tx_id,
                        JournalState::FailedSkipped,
                        Some(&reason),
                    )?;
                    report.skipped.push(TransactionOutcomeItem {
                        tx_id,
                        setting_key: key,
                        state: JournalState::FailedSkipped,
                        reason: Some(reason),
                    });
                }
            }
        }

        Ok(report)
    }

    /// Reverts all dirty rows belonging to `session_id` in reverse `seq` order.
    pub fn revert_session(
        &mut self,
        session_id: SessionId,
        platform: &dyn PlatformAdapter,
    ) -> Result<RevertReport, RevertError> {
        let entries = self.journal.dirty_entries_for_session_desc(&session_id)?;
        self.revert_entries(entries, platform)
    }

    /// Reverts all dirty rows across all sessions in reverse `seq` order.
    pub fn revert_all(&mut self, platform: &dyn PlatformAdapter) -> Result<RevertReport, RevertError> {
        let entries = self.journal.all_dirty_entries_desc()?;
        self.revert_entries(entries, platform)
    }

    /// Returns all dirty journal rows (`PENDING`, `APPLIED`, `REVERT_PENDING`) ordered by `seq ASC`.
    /// Performs zero writes.
    pub fn pending_dirty_entries(&self) -> Result<Vec<JournalEntry>, RevertError> {
        self.journal.pending_dirty_entries()
    }

    /// Compares every dirty journal row against live OS/file state without modifying anything.
    pub fn diff_active_changes(
        &self,
        platform: &dyn PlatformAdapter,
    ) -> Result<Vec<SettingDiff>, RevertError> {
        let entries = self.journal.pending_dirty_entries()?;
        let mut diffs = Vec::with_capacity(entries.len());

        for entry in entries {
            let key: SettingKey = serde_json::from_str(&entry.setting_key)?;
            let target: SettingTarget = serde_json::from_str(&entry.target_json)?;
            let original: Option<SettingValue> = entry
                .original_json
                .as_deref()
                .map(serde_json::from_str)
                .transpose()?;

            let (current, drifted) = match &target {
                SettingTarget::ManagedFileReplace {
                    path,
                    new_bytes_ref,
                    ..
                } => {
                    let cur_hash = sha256_file(path).ok().map(SettingValue::FileSha256);
                    let expected_hash = sha256_file(new_bytes_ref)
                        .ok()
                        .map(SettingValue::FileSha256);
                    let drifted = cur_hash.is_none() || cur_hash != expected_hash;
                    (cur_hash, drifted)
                }
                SettingTarget::GpuPowerLimitMw {
                    pci_bdf,
                    driver_hash,
                    ..
                } => {
                    let recorded_hash = entry.driver_hash.as_deref().unwrap_or(driver_hash);
                    let driver_mismatch =
                        check_driver_hash_mismatch(platform, pci_bdf, recorded_hash);
                    let cur = platform.read_setting(&key).ok().flatten();
                    let drifted = driver_mismatch || cur != target.as_value();
                    (cur, drifted)
                }
                _ => {
                    let cur = platform.read_setting(&key).ok().flatten();
                    let drifted = cur != target.as_value();
                    (cur, drifted)
                }
            };

            diffs.push(SettingDiff {
                tx_id: entry.tx_id,
                session_id: entry.session_id,
                seq: entry.seq,
                state: entry.state,
                setting_key: key,
                original,
                target,
                current,
                drifted,
            });
        }

        Ok(diffs)
    }

    fn revert_entries(
        &mut self,
        entries: Vec<JournalEntry>,
        platform: &dyn PlatformAdapter,
    ) -> Result<RevertReport, RevertError> {
        let mut report = RevertReport::default();

        for entry in entries {
            let key: SettingKey = serde_json::from_str(&entry.setting_key)?;
            let target: SettingTarget = serde_json::from_str(&entry.target_json)?;
            let original: Option<SettingValue> = entry
                .original_json
                .as_deref()
                .map(serde_json::from_str)
                .transpose()?;

            let outcome = self.revert_single(&entry, &key, &target, original.as_ref(), platform)?;
            match outcome.state {
                JournalState::Reverted => report.reverted.push(outcome),
                JournalState::DriftSkipped => report.drift_skipped.push(outcome),
                _ => report.failed_skipped.push(outcome),
            }
        }

        Ok(report)
    }

    fn revert_single(
        &mut self,
        entry: &JournalEntry,
        key: &SettingKey,
        target: &SettingTarget,
        original: Option<&SettingValue>,
        platform: &dyn PlatformAdapter,
    ) -> Result<RevertOutcomeItem, RevertError> {
        // Verify process identity consistency before querying/mutating process-scoped targets.
        if let (Some(t_pid), Some(t_start)) = target_owner(target)
            && (entry.owner_pid != Some(t_pid) || entry.owner_start_ns != Some(t_start))
        {
            return self.finish_skip(
                &entry.tx_id,
                key.clone(),
                JournalState::FailedSkipped,
                format!(
                    "owner identity mismatch: journal=({:?}, {:?}), target=({t_pid}, {t_start})",
                    entry.owner_pid, entry.owner_start_ns
                ),
            );
        }

        // Verify GPU driver hash has not shifted since apply.
        if let SettingTarget::GpuPowerLimitMw {
            pci_bdf,
            driver_hash,
            ..
        } = target
        {
            if let Some(recorded) = entry.driver_hash.as_deref()
                && recorded != driver_hash
            {
                return self.finish_skip(
                    &entry.tx_id,
                    key.clone(),
                    JournalState::DriftSkipped,
                    format!(
                        "recorded driver_hash mismatch for {pci_bdf}: journal={recorded}, target={driver_hash}"
                    ),
                );
            }
            let recorded_hash = entry.driver_hash.as_deref().unwrap_or(driver_hash);
            if check_driver_hash_mismatch(platform, pci_bdf, recorded_hash) {
                return self.finish_skip(
                    &entry.tx_id,
                    key.clone(),
                    JournalState::DriftSkipped,
                    format!(
                        "GPU driver hash changed for {pci_bdf} since recorded baseline ({recorded_hash})"
                    ),
                );
            }
        }

        let Some(orig_value) = original else {
            return self.finish_skip(
                &entry.tx_id,
                key.clone(),
                JournalState::FailedSkipped,
                "no original baseline recorded".to_string(),
            );
        };

        // Special case: managed file backup/restore with SHA-256 verification.
        if let SettingTarget::ManagedFileReplace {
            path,
            original_sha256,
            new_bytes_ref,
        } = target
        {
            return self.revert_managed_file(
                entry,
                key,
                path,
                original_sha256,
                new_bytes_ref,
                platform,
            );
        }

        // Refuse to clamp or fake-restore IOPRIO_DONT_SET (-2) to 0.
        let restore_target = match build_restore_target(target, orig_value) {
            Some(rt) => rt,
            None => {
                if matches!(
                    (target, orig_value),
                    (
                        SettingTarget::LinuxIoPriority(_),
                        SettingValue::LinuxIoPriority(None)
                    )
                ) {
                    // For a PENDING row where current is still None (crash before apply), mark REVERTED cleanly.
                    if matches!(entry.state, JournalState::Pending | JournalState::RevertPending)
                        && let Ok(Some(SettingValue::LinuxIoPriority(None))) =
                            platform.read_setting(key)
                    {
                        return self.finish_reverted(
                            &entry.tx_id,
                            key.clone(),
                            Some("pending LinuxIoPriority still at original None".to_string()),
                        );
                    }
                    return self.finish_skip(
                        &entry.tx_id,
                        key.clone(),
                        JournalState::FailedSkipped,
                        "original LinuxIoPriority was None (IOPRIO_DONT_SET); refusing to clamp to 0"
                            .to_string(),
                    );
                }
                return self.finish_skip(
                    &entry.tx_id,
                    key.clone(),
                    JournalState::FailedSkipped,
                    format!("incompatible original value for target: {orig_value:?}"),
                );
            }
        };

        let expected_target_value = target.as_value();
        let current_opt = match platform.read_setting(key) {
            Ok(val) => val,
            Err(PlatformError::ProcessExited(id)) => {
                return self.finish_skip(
                    &entry.tx_id,
                    key.clone(),
                    JournalState::FailedSkipped,
                    format!("process exited or PID recycled: {id:?}"),
                );
            }
            Err(err) => {
                return self.finish_skip(
                    &entry.tx_id,
                    key.clone(),
                    JournalState::FailedSkipped,
                    err.to_string(),
                );
            }
        };

        let Some(current) = current_opt else {
            let (state, reason) = if is_process_scoped(target) {
                (
                    JournalState::FailedSkipped,
                    format!(
                        "process exited or PID recycled: pid={:?}, start_time_ns={:?}",
                        entry.owner_pid, entry.owner_start_ns
                    ),
                )
            } else {
                (
                    JournalState::DriftSkipped,
                    "setting no longer readable or removed externally".to_string(),
                )
            };
            return self.finish_skip(&entry.tx_id, key.clone(), state, reason);
        };

        // Crash recovery for PENDING / REVERT_PENDING: already at original baseline.
        if matches!(entry.state, JournalState::Pending | JournalState::RevertPending)
            && &current == orig_value
        {
            return self.finish_reverted(
                &entry.tx_id,
                key.clone(),
                Some("already at original baseline".to_string()),
            );
        }

        // Drift-safe rollback: only overwrite if live state still matches target_json.
        if expected_target_value.as_ref() != Some(&current) {
            return self.finish_skip(
                &entry.tx_id,
                key.clone(),
                JournalState::DriftSkipped,
                format!(
                    "external modification detected: expected {expected_target_value:?}, found {current:?}"
                ),
            );
        }

        // Persist REVERT_PENDING before applying restore.
        self.journal
            .update_state(&entry.tx_id, JournalState::RevertPending, None)?;

        match platform.apply_setting(&restore_target) {
            Ok(ApplyOutcome::Applied { .. }) | Ok(ApplyOutcome::Unchanged) => {
                self.finish_reverted(&entry.tx_id, key.clone(), None)
            }
            Ok(ApplyOutcome::SkippedProtected { reason }) => self.finish_skip(
                &entry.tx_id,
                key.clone(),
                JournalState::FailedSkipped,
                reason,
            ),
            Ok(ApplyOutcome::SkippedUnavailable { reason }) => self.finish_skip(
                &entry.tx_id,
                key.clone(),
                JournalState::FailedSkipped,
                reason,
            ),
            Err(err) => self.finish_skip(
                &entry.tx_id,
                key.clone(),
                JournalState::FailedSkipped,
                err.to_string(),
            ),
        }
    }

    fn revert_managed_file(
        &mut self,
        entry: &JournalEntry,
        key: &SettingKey,
        path: &Path,
        original_sha256: &[u8; 32],
        new_bytes_ref: &Path,
        _platform: &dyn PlatformAdapter,
    ) -> Result<RevertOutcomeItem, RevertError> {
        let orig_hex = hex_encode(original_sha256);
        let backup_hex = match entry.backup_sha256.as_deref() {
            Some(hex) => hex,
            None => orig_hex.as_str(),
        };

        let current_hash = match sha256_file(path) {
            Ok(h) => h,
            Err(err) => {
                return self.finish_skip(
                    &entry.tx_id,
                    key.clone(),
                    JournalState::DriftSkipped,
                    format!("managed file unreadable or deleted externally: {err}"),
                );
            }
        };

        // Crash recovery for PENDING / REVERT_PENDING when file already matches original.
        if matches!(entry.state, JournalState::Pending | JournalState::RevertPending)
            && &current_hash == original_sha256
        {
            return self.finish_reverted(
                &entry.tx_id,
                key.clone(),
                Some("managed file already at original SHA-256".to_string()),
            );
        }

        let expected_new_hash = match sha256_file(new_bytes_ref) {
            Ok(h) => h,
            Err(err) => {
                return self.finish_skip(
                    &entry.tx_id,
                    key.clone(),
                    JournalState::DriftSkipped,
                    format!("cannot verify post-apply hash (new_bytes_ref unavailable): {err}"),
                );
            }
        };

        if current_hash != expected_new_hash {
            return self.finish_skip(
                &entry.tx_id,
                key.clone(),
                JournalState::DriftSkipped,
                format!(
                    "managed file modified externally: expected {}, found {}",
                    hex_encode(&expected_new_hash),
                    hex_encode(&current_hash)
                ),
            );
        }

        self.journal
            .update_state(&entry.tx_id, JournalState::RevertPending, None)?;

        match self.backups.restore_file(path, backup_hex) {
            Ok(()) => self.finish_reverted(&entry.tx_id, key.clone(), None),
            Err(err) => self.finish_skip(
                &entry.tx_id,
                key.clone(),
                JournalState::FailedSkipped,
                err.to_string(),
            ),
        }
    }

    fn finish_reverted(
        &mut self,
        tx_id: &str,
        setting_key: SettingKey,
        reason: Option<String>,
    ) -> Result<RevertOutcomeItem, RevertError> {
        self.journal
            .update_state(tx_id, JournalState::Reverted, reason.as_deref())?;
        Ok(RevertOutcomeItem {
            tx_id: tx_id.to_string(),
            setting_key,
            state: JournalState::Reverted,
            reason,
        })
    }

    fn finish_skip(
        &mut self,
        tx_id: &str,
        setting_key: SettingKey,
        state: JournalState,
        reason: String,
    ) -> Result<RevertOutcomeItem, RevertError> {
        self.journal
            .update_state(tx_id, state, Some(&reason))?;
        Ok(RevertOutcomeItem {
            tx_id: tx_id.to_string(),
            setting_key,
            state,
            reason: Some(reason),
        })
    }
}

fn check_driver_hash_mismatch(
    platform: &dyn PlatformAdapter,
    pci_bdf: &str,
    recorded_driver_hash: &str,
) -> bool {
    let Ok(caps) = platform.probe_capabilities() else {
        return false;
    };
    if let Some(gpu) = caps.gpus.iter().find(|g| g.pci_bdf == pci_bdf) {
        return gpu.driver_hash != recorded_driver_hash;
    }
    false
}

fn target_owner(target: &SettingTarget) -> (Option<u32>, Option<u64>) {
    match target {
        SettingTarget::ProcessPriority {
            pid, start_time_ns, ..
        }
        | SettingTarget::ProcessCpuSets {
            pid, start_time_ns, ..
        }
        | SettingTarget::BackgroundEcoQos {
            pid, start_time_ns, ..
        } => (Some(*pid), Some(*start_time_ns)),
        _ => (None, None),
    }
}

fn is_process_scoped(target: &SettingTarget) -> bool {
    matches!(
        target,
        SettingTarget::ProcessPriority { .. }
            | SettingTarget::ProcessCpuSets { .. }
            | SettingTarget::BackgroundEcoQos { .. }
    )
}

fn target_driver_hash(target: &SettingTarget) -> Option<String> {
    match target {
        SettingTarget::GpuPowerLimitMw { driver_hash, .. } => Some(driver_hash.clone()),
        _ => None,
    }
}

fn is_skippable_platform_error(err: &PlatformError) -> bool {
    matches!(
        err,
        PlatformError::AccessDenied(_)
            | PlatformError::Unsupported(_)
            | PlatformError::ProcessExited(_)
            | PlatformError::DeviceSuspended(_)
    )
}

fn build_restore_target(
    original_target: &SettingTarget,
    original_value: &SettingValue,
) -> Option<SettingTarget> {
    match (original_target, original_value) {
        (SettingTarget::PowerSchemeGuid(_), SettingValue::PowerSchemeGuid(g)) => {
            Some(SettingTarget::PowerSchemeGuid(g.clone()))
        }
        (SettingTarget::LinuxPlatformProfile(_), SettingValue::LinuxPlatformProfile(p)) => {
            Some(SettingTarget::LinuxPlatformProfile(p.clone()))
        }
        (SettingTarget::LinuxCpuGovernor(_), SettingValue::LinuxCpuGovernor(g)) => {
            Some(SettingTarget::LinuxCpuGovernor(g.clone()))
        }
        // SettingTarget::LinuxSplitLockMitigate(disable) matches SettingValue::LinuxSplitLockMitigateDisabled(disabled).
        (
            SettingTarget::LinuxSplitLockMitigate(_),
            SettingValue::LinuxSplitLockMitigateDisabled(was_disabled),
        ) => Some(SettingTarget::LinuxSplitLockMitigate(*was_disabled)),
        // Only restore explicit Some(level); never clamp IOPRIO_DONT_SET (-2) to 0.
        (
            SettingTarget::LinuxIoPriority(_),
            SettingValue::LinuxIoPriority(Some(orig_level)),
        ) => Some(SettingTarget::LinuxIoPriority(Some(*orig_level))),
        (
            SettingTarget::ProcessPriority {
                pid, start_time_ns, ..
            },
            SettingValue::ProcessPriority(class),
        ) => Some(SettingTarget::ProcessPriority {
            pid: *pid,
            start_time_ns: *start_time_ns,
            class: *class,
        }),
        (
            SettingTarget::ProcessCpuSets {
                pid, start_time_ns, ..
            },
            SettingValue::ProcessCpuSets(set_ids),
        ) => Some(SettingTarget::ProcessCpuSets {
            pid: *pid,
            start_time_ns: *start_time_ns,
            set_ids: set_ids.clone(),
        }),
        (
            SettingTarget::BackgroundEcoQos {
                pid, start_time_ns, ..
            },
            SettingValue::BackgroundEcoQos(enabled),
        ) => Some(SettingTarget::BackgroundEcoQos {
            pid: *pid,
            start_time_ns: *start_time_ns,
            enabled: *enabled,
        }),
        (
            SettingTarget::GpuPowerLimitMw {
                pci_bdf,
                driver_hash,
                ..
            },
            SettingValue::GpuPowerLimitMw(limit_mw),
        ) => Some(SettingTarget::GpuPowerLimitMw {
            pci_bdf: pci_bdf.clone(),
            driver_hash: driver_hash.clone(),
            limit_mw: *limit_mw,
        }),
        (
            SettingTarget::WindowsGpuPreference { exe_path, .. },
            SettingValue::WindowsGpuPreference(pref),
        ) => Some(SettingTarget::WindowsGpuPreference {
            exe_path: exe_path.clone(),
            pref: *pref,
        }),
        (
            SettingTarget::MacDisplayMode { display_id, .. },
            SettingValue::MacDisplayMode(mode_token),
        ) => Some(SettingTarget::MacDisplayMode {
            display_id: *display_id,
            mode_token: mode_token.clone(),
        }),
        _ => None,
    }
}

fn now_ns() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos().min(u128::from(u64::MAX)) as u64)
        .unwrap_or(0)
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis().min(u128::from(u64::MAX)) as u64)
        .unwrap_or(0)
}

/// Generates a monotonic RFC 9562 UUIDv7 string without external crate dependencies.
fn generate_uuidv7() -> String {
    let ts_ms = now_ms() & 0x0000_FFFF_FFFF_FFFF;
    let seq = UUID_SEQ.fetch_add(1, Ordering::Relaxed);
    let rand_a = (seq & 0x0FFF) as u16;
    let pid = u64::from(std::process::id());
    let mixed = mix64(now_ns() ^ seq.rotate_left(17) ^ pid.rotate_left(31));
    let rand_b = mixed & 0x3FFF_FFFF_FFFF_FFFF;

    let mut bytes = [0u8; 16];
    bytes[0] = (ts_ms >> 40) as u8;
    bytes[1] = (ts_ms >> 32) as u8;
    bytes[2] = (ts_ms >> 24) as u8;
    bytes[3] = (ts_ms >> 16) as u8;
    bytes[4] = (ts_ms >> 8) as u8;
    bytes[5] = ts_ms as u8;
    bytes[6] = 0x70 | ((rand_a >> 8) as u8 & 0x0F);
    bytes[7] = rand_a as u8;
    bytes[8] = 0x80 | ((rand_b >> 56) as u8 & 0x3F);
    bytes[9] = (rand_b >> 48) as u8;
    bytes[10] = (rand_b >> 40) as u8;
    bytes[11] = (rand_b >> 32) as u8;
    bytes[12] = (rand_b >> 24) as u8;
    bytes[13] = (rand_b >> 16) as u8;
    bytes[14] = (rand_b >> 8) as u8;
    bytes[15] = rand_b as u8;

    let mut s = String::with_capacity(36);
    for (i, b) in bytes.iter().enumerate() {
        if matches!(i, 4 | 6 | 8 | 10) {
            s.push('-');
        }
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

const fn mix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

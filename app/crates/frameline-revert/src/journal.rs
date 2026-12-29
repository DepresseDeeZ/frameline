// SPDX-License-Identifier: Apache-2.0

//! SQLite-WAL write-ahead intent journal (`tx_journal`).
//!
//! Configured with `PRAGMA journal_mode = WAL; PRAGMA synchronous = FULL; PRAGMA foreign_keys = ON;`.
//! Opening an already-initialized journal and querying [`Journal::pending_dirty_entries`] performs
//! zero writes to disk.

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use frameline_core::SessionId;
use rusqlite::{Connection, OptionalExtension, Row, TransactionBehavior, params};
use serde::{Deserialize, Serialize};

use crate::error::RevertError;

const CREATE_TABLE_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS tx_journal (
    tx_id          TEXT PRIMARY KEY,
    session_id     TEXT NOT NULL,
    seq            INTEGER NOT NULL,
    created_at_ns  INTEGER NOT NULL,
    state          TEXT NOT NULL CHECK (state IN (
                       'PENDING','APPLIED','REVERT_PENDING',
                       'REVERTED','FAILED_SKIPPED','DRIFT_SKIPPED')),
    setting_key    TEXT NOT NULL,
    owner_pid      INTEGER,
    owner_start_ns INTEGER,
    driver_hash    TEXT,
    original_json  TEXT,
    target_json    TEXT NOT NULL,
    backup_sha256  TEXT,
    error_detail   TEXT
);
"#;

const CREATE_IDX_SESSION_SEQ_SQL: &str =
    "CREATE INDEX IF NOT EXISTS idx_tx_journal_session_seq ON tx_journal (session_id, seq);";

const CREATE_IDX_STATE_SQL: &str =
    "CREATE INDEX IF NOT EXISTS idx_tx_journal_state ON tx_journal (state);";

/// Lifecycle state persisted inside `tx_journal.state`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum JournalState {
    Pending,
    Applied,
    RevertPending,
    Reverted,
    FailedSkipped,
    DriftSkipped,
}

impl JournalState {
    /// Canonical uppercase SQLite CHECK string.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "PENDING",
            Self::Applied => "APPLIED",
            Self::RevertPending => "REVERT_PENDING",
            Self::Reverted => "REVERTED",
            Self::FailedSkipped => "FAILED_SKIPPED",
            Self::DriftSkipped => "DRIFT_SKIPPED",
        }
    }

    /// Parses a stored SQLite state token.
    pub fn parse(raw: &str) -> Result<Self, RevertError> {
        match raw {
            "PENDING" => Ok(Self::Pending),
            "APPLIED" => Ok(Self::Applied),
            "REVERT_PENDING" => Ok(Self::RevertPending),
            "REVERTED" => Ok(Self::Reverted),
            "FAILED_SKIPPED" => Ok(Self::FailedSkipped),
            "DRIFT_SKIPPED" => Ok(Self::DriftSkipped),
            other => Err(RevertError::UnknownJournalState(other.to_string())),
        }
    }

    /// Returns `true` for states requiring inspection or rollback on recovery.
    pub const fn is_dirty(self) -> bool {
        matches!(self, Self::Pending | Self::Applied | Self::RevertPending)
    }
}

impl fmt::Display for JournalState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Complete row representation of `tx_journal`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JournalEntry {
    pub tx_id: String,
    pub session_id: SessionId,
    pub seq: i64,
    pub created_at_ns: u64,
    pub state: JournalState,
    pub setting_key: String,
    pub owner_pid: Option<u32>,
    pub owner_start_ns: Option<u64>,
    pub driver_hash: Option<String>,
    pub original_json: Option<String>,
    pub target_json: String,
    pub backup_sha256: Option<String>,
    pub error_detail: Option<String>,
}

/// Owns the SQLite-WAL connection for `journal.db`.
#[derive(Debug)]
pub struct Journal {
    conn: Connection,
    path: PathBuf,
}

impl Journal {
    /// Opens (or initializes) `<state_dir>/journal.db` in WAL + `synchronous = FULL` mode.
    ///
    /// When the database is already initialized in WAL mode with all schema objects present,
    /// opening performs zero writes.
    pub fn open(state_dir: &Path) -> Result<Self, RevertError> {
        fs::create_dir_all(state_dir)?;
        let path = state_dir.join("journal.db");
        let conn = Connection::open(&path)?;
        conn.busy_timeout(Duration::from_secs(5))?;

        let current_mode: String = conn.query_row("PRAGMA journal_mode;", [], |r| r.get(0))?;
        if !current_mode.eq_ignore_ascii_case("wal") {
            let _: String = conn.query_row("PRAGMA journal_mode = WAL;", [], |r| r.get(0))?;
        }
        conn.execute_batch("PRAGMA synchronous = FULL; PRAGMA foreign_keys = ON;")?;

        ensure_schema(&conn)?;
        Ok(Self { conn, path })
    }

    /// Returns the filesystem path of `journal.db`.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Allocates the next globally monotonic `seq` value.
    pub fn next_seq(&self) -> Result<i64, RevertError> {
        let next: i64 = self.conn.query_row(
            "SELECT COALESCE(MAX(seq), 0) + 1 FROM tx_journal;",
            [],
            |r| r.get(0),
        )?;
        Ok(next)
    }

    /// Inserts a row and commits immediately under `synchronous = FULL`.
    pub fn insert_entry(&mut self, entry: &JournalEntry) -> Result<(), RevertError> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "INSERT INTO tx_journal (
                tx_id, session_id, seq, created_at_ns, state,
                setting_key, owner_pid, owner_start_ns, driver_hash,
                original_json, target_json, backup_sha256, error_detail
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13);",
            params![
                entry.tx_id,
                entry.session_id.as_str(),
                entry.seq,
                entry.created_at_ns as i64,
                entry.state.as_str(),
                entry.setting_key,
                entry.owner_pid.map(i64::from),
                entry.owner_start_ns.map(|v| v as i64),
                entry.driver_hash,
                entry.original_json,
                entry.target_json,
                entry.backup_sha256,
                entry.error_detail,
            ],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Updates a row's state and optional error detail, committing immediately.
    pub fn update_state(
        &mut self,
        tx_id: &str,
        state: JournalState,
        error_detail: Option<&str>,
    ) -> Result<(), RevertError> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "UPDATE tx_journal SET state = ?1, error_detail = ?2 WHERE tx_id = ?3;",
            params![state.as_str(), error_detail, tx_id],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Updates state, error detail, and backfills `original_json` only if currently NULL.
    pub fn mark_applied(
        &mut self,
        tx_id: &str,
        original_json_if_missing: Option<&str>,
    ) -> Result<(), RevertError> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "UPDATE tx_journal
             SET state = ?1,
                 error_detail = NULL,
                 original_json = COALESCE(original_json, ?2)
             WHERE tx_id = ?3;",
            params![
                JournalState::Applied.as_str(),
                original_json_if_missing,
                tx_id
            ],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Looks up a single entry by `tx_id`.
    pub fn get_entry(&self, tx_id: &str) -> Result<Option<JournalEntry>, RevertError> {
        self.conn
            .query_row(
                "SELECT tx_id, session_id, seq, created_at_ns, state,
                        setting_key, owner_pid, owner_start_ns, driver_hash,
                        original_json, target_json, backup_sha256, error_detail
                 FROM tx_journal
                 WHERE tx_id = ?1;",
                params![tx_id],
                row_to_entry,
            )
            .optional()
            .map_err(RevertError::from)
    }

    /// Queries all dirty rows (`PENDING`, `APPLIED`, `REVERT_PENDING`) ordered by `seq ASC`.
    /// Performs zero writes.
    pub fn pending_dirty_entries(&self) -> Result<Vec<JournalEntry>, RevertError> {
        let mut stmt = self.conn.prepare(
            "SELECT tx_id, session_id, seq, created_at_ns, state,
                    setting_key, owner_pid, owner_start_ns, driver_hash,
                    original_json, target_json, backup_sha256, error_detail
             FROM tx_journal
             WHERE state IN ('PENDING', 'APPLIED', 'REVERT_PENDING')
             ORDER BY seq ASC;",
        )?;
        let rows = stmt.query_map([], row_to_entry)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    /// Queries all dirty rows for a single session in reverse `seq` order for rollback.
    pub fn dirty_entries_for_session_desc(
        &self,
        session_id: &SessionId,
    ) -> Result<Vec<JournalEntry>, RevertError> {
        let mut stmt = self.conn.prepare(
            "SELECT tx_id, session_id, seq, created_at_ns, state,
                    setting_key, owner_pid, owner_start_ns, driver_hash,
                    original_json, target_json, backup_sha256, error_detail
             FROM tx_journal
             WHERE session_id = ?1
               AND state IN ('PENDING', 'APPLIED', 'REVERT_PENDING')
             ORDER BY seq DESC;",
        )?;
        let rows = stmt.query_map(params![session_id.as_str()], row_to_entry)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    /// Queries all dirty rows across all sessions in reverse `seq` order for rollback.
    pub fn all_dirty_entries_desc(&self) -> Result<Vec<JournalEntry>, RevertError> {
        let mut stmt = self.conn.prepare(
            "SELECT tx_id, session_id, seq, created_at_ns, state,
                    setting_key, owner_pid, owner_start_ns, driver_hash,
                    original_json, target_json, backup_sha256, error_detail
             FROM tx_journal
             WHERE state IN ('PENDING', 'APPLIED', 'REVERT_PENDING')
             ORDER BY seq DESC;",
        )?;
        let rows = stmt.query_map([], row_to_entry)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }
}

fn ensure_schema(conn: &Connection) -> Result<(), RevertError> {
    let has_table: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'tx_journal');",
        [],
        |r| r.get(0),
    )?;
    if !has_table {
        conn.execute_batch(CREATE_TABLE_SQL)?;
    }

    let has_session_idx: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'index' AND name = 'idx_tx_journal_session_seq');",
        [],
        |r| r.get(0),
    )?;
    if !has_session_idx {
        conn.execute_batch(CREATE_IDX_SESSION_SEQ_SQL)?;
    }

    let has_state_idx: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'index' AND name = 'idx_tx_journal_state');",
        [],
        |r| r.get(0),
    )?;
    if !has_state_idx {
        conn.execute_batch(CREATE_IDX_STATE_SQL)?;
    }

    Ok(())
}

fn row_to_entry(row: &Row<'_>) -> rusqlite::Result<JournalEntry> {
    let state_raw: String = row.get(4)?;
    let state = JournalState::parse(&state_raw).map_err(|err| {
        rusqlite::Error::FromSqlConversionFailure(4, rusqlite::types::Type::Text, Box::new(err))
    })?;
    let owner_pid_i64: Option<i64> = row.get(6)?;
    let owner_pid = match owner_pid_i64 {
        Some(v) => Some(u32::try_from(v).map_err(|err| {
            rusqlite::Error::FromSqlConversionFailure(
                6,
                rusqlite::types::Type::Integer,
                Box::new(err),
            )
        })?),
        None => None,
    };
    let owner_start_ns: Option<u64> = row.get::<_, Option<i64>>(7)?.map(|v| v as u64);
    let created_at_ns: u64 = row.get::<_, i64>(3)? as u64;

    Ok(JournalEntry {
        tx_id: row.get(0)?,
        session_id: SessionId(row.get(1)?),
        seq: row.get(2)?,
        created_at_ns,
        state,
        setting_key: row.get(5)?,
        owner_pid,
        owner_start_ns,
        driver_hash: row.get(8)?,
        original_json: row.get(9)?,
        target_json: row.get(10)?,
        backup_sha256: row.get(11)?,
        error_detail: row.get(12)?,
    })
}

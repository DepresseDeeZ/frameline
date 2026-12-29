// SPDX-License-Identifier: Apache-2.0

//! Error types for `frameline-revert`.

use std::path::PathBuf;

use frameline_core::PlatformError;
use thiserror::Error;

/// Errors produced by [`crate::RevertEngine`], [`crate::Journal`], or [`crate::BackupManager`].
#[derive(Debug, Error)]
pub enum RevertError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),

    #[error("JSON serialization error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("platform error: {0}")]
    Platform(#[from] PlatformError),

    #[error(
        "pre-apply SHA-256 mismatch for {path}: expected {expected}, found {actual}"
    )]
    BackupHashMismatch {
        path: PathBuf,
        expected: String,
        actual: String,
    },

    #[error("backup missing for SHA-256 {sha256} at {path}")]
    BackupMissing { sha256: String, path: PathBuf },

    #[error("backup integrity check failed at {path}: expected {expected}, found {actual}")]
    BackupCorrupt {
        path: PathBuf,
        expected: String,
        actual: String,
    },

    #[error("invalid SHA-256 hex digest: {0}")]
    InvalidDigest(String),

    #[error("unknown journal state: {0}")]
    UnknownJournalState(String),

    #[error("cannot restore managed file {path}: missing parent directory")]
    MissingParentDir { path: PathBuf },
}

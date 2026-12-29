// SPDX-License-Identifier: Apache-2.0

//! Typed error definitions for profile parsing, validation, storage, and Steam VDF handling.

use std::io;
use std::path::PathBuf;

use thiserror::Error;

use crate::launch_env::RuntimeTarget;

/// Error returned by `frameline-profiles` operations.
#[derive(Debug, Error)]
pub enum ProfileError {
    #[error("TOML parse error: {0}")]
    TomlParse(String),
    #[error("TOML serialization error: {0}")]
    TomlSerialize(String),
    #[error("unsupported profile schema_version {found} (expected {expected})")]
    UnsupportedSchemaVersion { found: u32, expected: u32 },
    #[error("profile validation failed: {}", .0.join("; "))]
    Validation(Vec<String>),
    #[error("invalid profile id: {0}")]
    InvalidProfileId(String),
    #[error("I/O error at {path}: {source}")]
    Io { path: PathBuf, source: io::Error },
    #[error("profile not found: {0}")]
    NotFound(String),
    #[error("read-back verification failed for {path}: {reason}")]
    ReadBackVerificationFailed { path: PathBuf, reason: String },
    #[error("VDF parse error at line {line}: {message}")]
    VdfParse { line: usize, message: String },
    #[error("refusing to edit localconfig.vdf while Steam is running")]
    SteamRunning,
    #[error("forbidden launch env variable {key} for runtime {runtime:?}")]
    ForbiddenLaunchEnv { key: String, runtime: RuntimeTarget },
    #[error("Steam app {0} not found in localconfig.vdf")]
    SteamAppNotFound(u64),
}

impl ProfileError {
    pub(crate) fn io(path: impl Into<PathBuf>, source: io::Error) -> Self {
        Self::Io {
            path: path.into(),
            source,
        }
    }
}

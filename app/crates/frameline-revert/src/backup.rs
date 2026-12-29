// SPDX-License-Identifier: Apache-2.0

//! Content-addressed SHA-256 backup manager for `SettingTarget::ManagedFileReplace`.
//!
//! Original file bytes are stored under `<state_dir>/backups/<sha256_hex>.bak` using
//! temp-file write + `sync_all` + atomic rename, and verified by SHA-256 on both
//! backup creation and restore.

use std::fmt::Write as _;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use sha2::{Digest, Sha256};

use crate::error::RevertError;

static TMP_COUNTER: AtomicU64 = AtomicU64::new(1);

/// Computes the SHA-256 digest of an in-memory byte slice.
pub fn sha256_bytes(bytes: &[u8]) -> [u8; 32] {
    let digest = Sha256::digest(bytes);
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

/// Reads a file from disk and returns its SHA-256 digest.
pub fn sha256_file(path: &Path) -> Result<[u8; 32], RevertError> {
    let bytes = fs::read(path)?;
    Ok(sha256_bytes(&bytes))
}

/// Formats a 32-byte digest as a 64-character lowercase hexadecimal string.
pub fn hex_encode(bytes: &[u8; 32]) -> String {
    let mut out = String::with_capacity(64);
    for b in bytes {
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

fn is_valid_sha256_hex(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

#[cfg(unix)]
fn sync_parent_dir(dir: &Path) {
    if let Ok(handle) = File::open(dir) {
        let _ = handle.sync_all();
    }
}

#[cfg(not(unix))]
fn sync_parent_dir(_dir: &Path) {}

fn atomic_write_file(dest: &Path, bytes: &[u8]) -> Result<(), RevertError> {
    let parent = dest
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or_else(|| RevertError::MissingParentDir {
            path: dest.to_path_buf(),
        })?;
    let file_name = dest
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".to_string());
    let nonce = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let tmp_path = parent.join(format!(".{file_name}.tmp.{pid}.{nonce}"));

    let write_res = (|| -> Result<(), RevertError> {
        let mut tmp = File::create(&tmp_path)?;
        tmp.write_all(bytes)?;
        tmp.sync_all()?;
        drop(tmp);
        fs::rename(&tmp_path, dest)?;
        sync_parent_dir(parent);
        Ok(())
    })();

    if write_res.is_err() {
        let _ = fs::remove_file(&tmp_path);
    }
    write_res
}

/// Manages content-addressed SHA-256 backups under `<state_dir>/backups/`.
///
/// The directory is created lazily on the first backup write so opening
/// [`crate::RevertEngine`] remains zero-write when idle.
#[derive(Debug, Clone)]
pub struct BackupManager {
    backup_dir: PathBuf,
}

impl BackupManager {
    /// Creates a manager rooted at `<state_dir>/backups` without touching the filesystem.
    pub fn new(state_dir: &Path) -> Self {
        Self {
            backup_dir: state_dir.join("backups"),
        }
    }

    /// Returns the backup storage directory path (`<state_dir>/backups`).
    pub fn backup_dir(&self) -> &Path {
        &self.backup_dir
    }

    /// Returns the `.bak` path for a validated 64-char SHA-256 hex digest.
    pub fn backup_path(&self, sha256_hex: &str) -> Result<PathBuf, RevertError> {
        if !is_valid_sha256_hex(sha256_hex) {
            return Err(RevertError::InvalidDigest(sha256_hex.to_string()));
        }
        Ok(self
            .backup_dir
            .join(format!("{}.bak", sha256_hex.to_ascii_lowercase())))
    }

    /// Verifies `path` currently hashes to `expected_original_sha256` and persists its exact
    /// bytes atomically to `<state_dir>/backups/<sha256_hex>.bak`.
    ///
    /// Returns the lowercase hex SHA-256 key on success.
    pub fn backup_file(
        &self,
        path: &Path,
        expected_original_sha256: &[u8; 32],
    ) -> Result<String, RevertError> {
        let bytes = fs::read(path)?;
        let actual = sha256_bytes(&bytes);
        if &actual != expected_original_sha256 {
            return Err(RevertError::BackupHashMismatch {
                path: path.to_path_buf(),
                expected: hex_encode(expected_original_sha256),
                actual: hex_encode(&actual),
            });
        }

        let hex = hex_encode(&actual);
        let dest = self.backup_path(&hex)?;

        if dest.exists()
            && let Ok(existing) = fs::read(&dest)
            && hex_encode(&sha256_bytes(&existing)) == hex
        {
            return Ok(hex);
        }

        fs::create_dir_all(&self.backup_dir)?;
        atomic_write_file(&dest, &bytes)?;
        Ok(hex)
    }

    /// Loads and verifies the SHA-256 integrity of a stored backup blob.
    pub fn verify_backup(&self, sha256_hex: &str) -> Result<Vec<u8>, RevertError> {
        let path = self.backup_path(sha256_hex)?;
        let expected = sha256_hex.to_ascii_lowercase();
        let bytes = fs::read(&path).map_err(|err| {
            if err.kind() == std::io::ErrorKind::NotFound {
                RevertError::BackupMissing {
                    sha256: expected.clone(),
                    path: path.clone(),
                }
            } else {
                RevertError::Io(err)
            }
        })?;
        let actual = hex_encode(&sha256_bytes(&bytes));
        if actual != expected {
            return Err(RevertError::BackupCorrupt {
                path,
                expected,
                actual,
            });
        }
        Ok(bytes)
    }

    /// Verifies the backup identified by `sha256_hex` and atomically restores it to `target_path`.
    pub fn restore_file(&self, target_path: &Path, sha256_hex: &str) -> Result<(), RevertError> {
        let bytes = self.verify_backup(sha256_hex)?;
        atomic_write_file(target_path, &bytes)?;
        let restored = hex_encode(&sha256_file(target_path)?);
        let expected = sha256_hex.to_ascii_lowercase();
        if restored != expected {
            return Err(RevertError::BackupCorrupt {
                path: target_path.to_path_buf(),
                expected,
                actual: restored,
            });
        }
        Ok(())
    }
}

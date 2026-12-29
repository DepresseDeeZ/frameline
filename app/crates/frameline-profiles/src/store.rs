// SPDX-License-Identifier: Apache-2.0

//! Comment- and unknown-field-preserving atomic profile storage.
//!
//! Writes use a unique temp file in the same directory, `sync_all()`, atomic `rename()`,
//! and full read-back verification so interrupted saves never truncate user profiles.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use frameline_core::types::GameProfile;
use toml_edit::DocumentMut;

use crate::error::ProfileError;
use crate::schema::{
    merge_profile_into_document, parse_profile, profile_id_to_filename, serialize_profile,
    validate_profile,
};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Directory-backed store for per-game TOML v1 profiles.
#[derive(Debug, Clone)]
pub struct ProfileStore {
    root: PathBuf,
}

impl ProfileStore {
    /// Creates a store rooted at `root` without creating the directory on disk.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// Returns the store directory path.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Ensures the store directory exists.
    pub fn ensure_dir(&self) -> Result<(), ProfileError> {
        fs::create_dir_all(&self.root).map_err(|e| ProfileError::io(&self.root, e))
    }

    /// Computes the canonical cross-platform path for `id`.
    pub fn path_for_id(&self, id: &str) -> Result<PathBuf, ProfileError> {
        let filename = profile_id_to_filename(id)?;
        Ok(self.root.join(filename))
    }

    /// Loads and validates a profile by ID (checks canonical path first, then scans `*.toml`).
    pub fn load(&self, id: &str) -> Result<GameProfile, ProfileError> {
        let path = self
            .find_path_for_id(id)?
            .ok_or_else(|| ProfileError::NotFound(id.to_string()))?;
        self.load_from_path(&path)
    }

    /// Loads and validates a profile from an explicit file path.
    pub fn load_from_path(&self, path: &Path) -> Result<GameProfile, ProfileError> {
        let raw = fs::read_to_string(path).map_err(|e| ProfileError::io(path, e))?;
        parse_profile(&raw)
    }

    /// Saves `profile` atomically with `toml_edit` comment and unknown-field preservation.
    ///
    /// If a file for `profile.id` already exists, its comments and unknown future fields
    /// are preserved across the update. Verifies read-back after rename.
    pub fn save(&self, profile: &GameProfile) -> Result<PathBuf, ProfileError> {
        validate_profile(profile)?;
        self.ensure_dir()?;

        let target = match self.find_path_for_id(&profile.id)? {
            Some(existing) => existing,
            None => self.path_for_id(&profile.id)?,
        };

        let rendered = if target.exists() {
            let existing_raw =
                fs::read_to_string(&target).map_err(|e| ProfileError::io(&target, e))?;
            let mut doc: DocumentMut = existing_raw
                .parse()
                .map_err(|e: toml_edit::TomlError| ProfileError::TomlParse(e.to_string()))?;
            merge_profile_into_document(&mut doc, profile)?;
            doc.to_string()
        } else {
            serialize_profile(profile)?
        };

        atomic_write_and_verify(&target, rendered.as_bytes())?;

        // Semantic read-back verification ensures the persisted TOML parses back identically.
        let read_back = self.load_from_path(&target)?;
        if read_back != *profile {
            return Err(ProfileError::ReadBackVerificationFailed {
                path: target,
                reason: "parsed profile after save does not match input".to_string(),
            });
        }

        Ok(target)
    }

    /// Loads an existing profile, applies `mutator`, validates, and saves atomically while
    /// preserving all comments and unknown future fields in the backing document.
    pub fn update_with<F>(&self, id: &str, mutator: F) -> Result<GameProfile, ProfileError>
    where
        F: FnOnce(&mut GameProfile),
    {
        let mut profile = self.load(id)?;
        mutator(&mut profile);
        self.save(&profile)?;
        Ok(profile)
    }

    /// Lists all valid profiles in the store directory, sorted by `id`.
    ///
    /// Returns an empty list if the directory does not exist (zero writes on read).
    pub fn list(&self) -> Result<Vec<GameProfile>, ProfileError> {
        if !self.root.exists() {
            return Ok(Vec::new());
        }

        let mut paths = Vec::new();
        for entry in fs::read_dir(&self.root).map_err(|e| ProfileError::io(&self.root, e))? {
            let entry = entry.map_err(|e| ProfileError::io(&self.root, e))?;
            let path = entry.path();
            if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("toml") {
                paths.push(path);
            }
        }
        paths.sort();

        let mut profiles = Vec::with_capacity(paths.len());
        for path in paths {
            profiles.push(self.load_from_path(&path)?);
        }
        profiles.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(profiles)
    }

    /// Deletes the file for `id` if present. Returns `true` if a file was removed.
    pub fn delete(&self, id: &str) -> Result<bool, ProfileError> {
        let Some(path) = self.find_path_for_id(id)? else {
            return Ok(false);
        };
        match fs::remove_file(&path) {
            Ok(()) => Ok(true),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(ProfileError::io(&path, e)),
        }
    }

    /// Returns the raw TOML content for `id`, preserving comments and unknown fields.
    pub fn export_toml(&self, id: &str) -> Result<String, ProfileError> {
        let path = self
            .find_path_for_id(id)?
            .ok_or_else(|| ProfileError::NotFound(id.to_string()))?;
        fs::read_to_string(&path).map_err(|e| ProfileError::io(&path, e))
    }

    /// Exports the raw TOML for `id` atomically to `dest` with read-back verification.
    pub fn export_to_path(&self, id: &str, dest: &Path) -> Result<(), ProfileError> {
        let raw = self.export_toml(id)?;
        if let Some(parent) = dest.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(parent).map_err(|e| ProfileError::io(parent, e))?;
        }
        atomic_write_and_verify(dest, raw.as_bytes())
    }

    fn find_path_for_id(&self, id: &str) -> Result<Option<PathBuf>, ProfileError> {
        let canonical = self.path_for_id(id)?;
        if canonical.is_file() {
            return Ok(Some(canonical));
        }
        if !self.root.exists() {
            return Ok(None);
        }

        let mut paths = Vec::new();
        for entry in fs::read_dir(&self.root).map_err(|e| ProfileError::io(&self.root, e))? {
            let entry = entry.map_err(|e| ProfileError::io(&self.root, e))?;
            let path = entry.path();
            if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("toml") {
                paths.push(path);
            }
        }
        paths.sort();

        for path in paths {
            let raw = fs::read_to_string(&path).map_err(|e| ProfileError::io(&path, e))?;
            if parse_profile(&raw).is_ok_and(|profile| profile.id == id) {
                return Ok(Some(path));
            }
        }
        Ok(None)
    }
}

/// Atomically writes `bytes` to `path` via a same-directory temp file, `sync_all()`,
/// `rename()`, and full byte-for-byte read-back verification.
pub fn atomic_write_and_verify(path: &Path, bytes: &[u8]) -> Result<(), ProfileError> {
    let parent = match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("frameline");

    let (tmp_path, mut tmp_file) = create_unique_temp(parent, file_name)?;
    let write_res = tmp_file.write_all(bytes).and_then(|()| tmp_file.sync_all());
    drop(tmp_file);

    if let Err(err) = write_res {
        let _ = fs::remove_file(&tmp_path);
        return Err(ProfileError::io(&tmp_path, err));
    }

    if let Err(err) = fs::rename(&tmp_path, path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(ProfileError::io(path, err));
    }

    #[cfg(unix)]
    {
        let _ = fs::File::open(parent).and_then(|d| d.sync_all());
    }

    let read_back = fs::read(path).map_err(|e| ProfileError::io(path, e))?;
    if read_back != bytes {
        return Err(ProfileError::ReadBackVerificationFailed {
            path: path.to_path_buf(),
            reason: format!(
                "expected {} bytes, read back {} bytes with differing contents",
                bytes.len(),
                read_back.len()
            ),
        });
    }

    Ok(())
}

fn create_unique_temp(dir: &Path, base_name: &str) -> Result<(PathBuf, fs::File), ProfileError> {
    let pid = std::process::id();
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);

    for _ in 0..32 {
        let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let candidate = dir.join(format!(".{base_name}.{pid}.{nanos}.{seq}.tmp"));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(file) => return Ok((candidate, file)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(ProfileError::io(&candidate, e)),
        }
    }

    Err(ProfileError::io(
        dir,
        io::Error::new(
            io::ErrorKind::AlreadyExists,
            "failed to allocate unique temporary file name",
        ),
    ))
}

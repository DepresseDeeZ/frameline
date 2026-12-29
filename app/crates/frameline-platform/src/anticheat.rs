// SPDX-License-Identifier: Apache-2.0

//! Passive static anti-cheat detector.
//!
//! Strictly read-only:
//! - Uses a bundled MIT-licensed `AreWeAntiCheatYet` JSON subset (or a user-refreshed file
//!   verified by SHA-256).
//! - Uses read-only filesystem `stat()` checks for shipped folder markers inside a game
//!   install directory.
//! - Performs ZERO `OpenProcess`, driver enumeration, service handle opening, or runtime probing.
//! - Fails closed: unknown titles return [`AntiCheatStatus::Unknown`].

use std::fs;
use std::path::Path;

use frameline_core::{AntiCheatAssessment, AntiCheatSignalSource, AntiCheatStatus};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::sha256::{decode_hex_32, sha256_bytes};

/// Bundled MIT-licensed subset snapshot attributed to `AreWeAntiCheatYet`.
pub const BUNDLED_DB_JSON: &str = include_str!("../data/are_we_anti_cheat_yet_subset.json");

/// Attribution notice for the bundled static snapshot.
pub const BUNDLED_DB_ATTRIBUTION: &str =
    "Static subset attributed to AreWeAntiCheatYet (MIT License)";

/// Shipped anti-cheat folder markers checked strictly via read-only `stat()`.
const FOLDER_MARKERS: &[(&str, &str)] = &[
    ("EasyAntiCheat", "Easy Anti-Cheat"),
    ("EasyAntiCheat_EOS", "Easy Anti-Cheat"),
    ("BattlEye", "BattlEye"),
    ("PunkBuster", "PunkBuster"),
    ("pb", "PunkBuster"),
    ("EAAntiCheat", "EA AntiCheat"),
    ("Riot Vanguard", "Vanguard"),
    ("GameGuard", "nProtect GameGuard"),
    ("XIGNCODE", "XIGNCODE3"),
    ("XIGNCODE3", "XIGNCODE3"),
    ("RICOCHET", "RICOCHET"),
];

/// Errors returned when loading or verifying an external anti-cheat database JSON file.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AntiCheatDbError {
    #[error("failed to read anti-cheat database: {0}")]
    Io(String),
    #[error("invalid expected SHA-256 digest hex: {0}")]
    InvalidDigestHex(String),
    #[error("anti-cheat database SHA-256 verification failed: expected {expected}, got {actual}")]
    HashMismatch { expected: String, actual: String },
    #[error("failed to parse anti-cheat database JSON: {0}")]
    Parse(String),
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
struct StoreIds {
    #[serde(default)]
    steam: Option<serde_json::Value>,
}

/// Single entry matching the `AreWeAntiCheatYet` `games.json` schema subset.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AntiCheatDbEntry {
    pub name: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub anticheats: Vec<String>,
    #[serde(default, rename = "storeIds")]
    store_ids: StoreIds,
}

impl AntiCheatDbEntry {
    /// Parses the optional Steam App ID from either `"730"` or `730`.
    pub fn steam_app_id(&self) -> Option<u64> {
        match self.store_ids.steam.as_ref()? {
            serde_json::Value::Number(n) => n.as_u64(),
            serde_json::Value::String(s) => s.trim().parse::<u64>().ok(),
            _ => None,
        }
    }
}

/// Parsed in-memory passive anti-cheat database.
#[derive(Debug, Clone)]
pub struct AntiCheatDb {
    entries: Vec<AntiCheatDbEntry>,
    source_label: String,
}

impl AntiCheatDb {
    /// Loads the bundled MIT-licensed `AreWeAntiCheatYet` JSON subset.
    pub fn bundled() -> Result<Self, AntiCheatDbError> {
        Self::from_json_str(BUNDLED_DB_JSON, BUNDLED_DB_ATTRIBUTION)
    }

    /// Parses an `AreWeAntiCheatYet`-compatible JSON payload.
    pub fn from_json_str(
        json: &str,
        source_label: impl Into<String>,
    ) -> Result<Self, AntiCheatDbError> {
        let entries: Vec<AntiCheatDbEntry> =
            serde_json::from_str(json).map_err(|e| AntiCheatDbError::Parse(e.to_string()))?;
        Ok(Self {
            entries,
            source_label: source_label.into(),
        })
    }

    /// Loads a user-refreshed external JSON database file **only** after verifying its SHA-256.
    pub fn load_verified_file(
        path: &Path,
        expected_sha256_hex: &str,
    ) -> Result<Self, AntiCheatDbError> {
        let expected_bytes = decode_hex_32(expected_sha256_hex)
            .ok_or_else(|| AntiCheatDbError::InvalidDigestHex(expected_sha256_hex.to_string()))?;
        let raw = fs::read(path).map_err(|e| AntiCheatDbError::Io(e.to_string()))?;
        let actual_bytes = sha256_bytes(&raw);
        if actual_bytes != expected_bytes {
            return Err(AntiCheatDbError::HashMismatch {
                expected: crate::sha256::encode_hex(&expected_bytes),
                actual: crate::sha256::encode_hex(&actual_bytes),
            });
        }
        let text = std::str::from_utf8(&raw).map_err(|e| AntiCheatDbError::Parse(e.to_string()))?;
        Self::from_json_str(text, format!("verified external DB ({})", path.display()))
    }

    /// Returns the number of entries in this database.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns `true` if this database contains no entries.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Returns the human-readable source attribution label.
    pub fn source_label(&self) -> &str {
        &self.source_label
    }

    /// Looks up a title by Steam App ID.
    pub fn find_by_steam_app_id(&self, app_id: u64) -> Option<&AntiCheatDbEntry> {
        self.entries
            .iter()
            .find(|e| e.steam_app_id() == Some(app_id))
    }

    /// Looks up a title by case-insensitive exact name.
    pub fn find_by_name(&self, name: &str) -> Option<&AntiCheatDbEntry> {
        let needle = name.trim();
        if needle.is_empty() {
            return None;
        }
        self.entries
            .iter()
            .find(|e| e.name.eq_ignore_ascii_case(needle))
    }
}

/// Passive query input describing a game without opening any process handles.
#[derive(Debug, Clone, Default)]
pub struct PassiveGameQuery<'a> {
    pub steam_app_id: Option<u64>,
    pub title: Option<&'a str>,
    pub install_dir: Option<&'a Path>,
}

/// Scans a game install directory strictly via read-only `stat()` (`symlink_metadata` / `metadata`)
/// for known shipped anti-cheat subdirectories or marker files.
pub fn scan_install_dir_markers(install_dir: &Path) -> Vec<(String, String)> {
    let mut hits = Vec::new();
    let Ok(dir_meta) = fs::metadata(install_dir) else {
        return hits;
    };
    if !dir_meta.is_dir() {
        return hits;
    }

    for &(folder, ac_name) in FOLDER_MARKERS {
        let candidate = install_dir.join(folder);
        if fs::symlink_metadata(&candidate).is_ok() {
            hits.push((ac_name.to_string(), format!("marker:{folder}")));
        }
    }

    // Check one level deep under common subdirectories like `Binaries/` or `Game/`.
    if let Ok(entries) = fs::read_dir(install_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(meta) = entry.file_type() else {
                continue;
            };
            if !meta.is_dir() {
                continue;
            }
            for &(folder, ac_name) in FOLDER_MARKERS {
                let nested = path.join(folder);
                if fs::symlink_metadata(&nested).is_ok() {
                    let rel = nested
                        .strip_prefix(install_dir)
                        .unwrap_or(&nested)
                        .display()
                        .to_string();
                    hits.push((ac_name.to_string(), format!("marker:{rel}")));
                }
            }
        }
    }

    hits.dedup();
    hits
}

/// Runs passive static anti-cheat detection using the bundled database.
pub fn assess_game(query: &PassiveGameQuery<'_>) -> AntiCheatAssessment {
    match AntiCheatDb::bundled() {
        Ok(db) => assess_game_with_db(query, &db),
        Err(err) => {
            let mut unknown = AntiCheatAssessment::unknown();
            unknown
                .signals
                .push(format!("bundled_db_unavailable:{err}"));
            unknown
        }
    }
}

/// Runs passive static anti-cheat detection against a caller-supplied [`AntiCheatDb`].
///
/// Order of precedence (fail-closed):
/// 1. Read-only folder marker `stat()` match -> `Detected { source: FolderMarkerStat }`.
/// 2. Database match with non-empty `anticheats` -> `Detected { source: AreWeAntiCheatYetDb }`.
/// 3. Database match with empty `anticheats` -> `NoneDetected` (still leaves
///    `offline_sp_user_override = false` so callers explicitly gate Tier 3).
/// 4. No match -> `Unknown` (fail-closed).
pub fn assess_game_with_db(query: &PassiveGameQuery<'_>, db: &AntiCheatDb) -> AntiCheatAssessment {
    let mut signals = Vec::new();

    if let Some(dir) = query.install_dir {
        let marker_hits = scan_install_dir_markers(dir);
        if let Some((ac_name, _)) = marker_hits.first() {
            let primary = ac_name.clone();
            for (name, signal) in marker_hits {
                signals.push(format!("{signal} ({name})"));
            }
            return AntiCheatAssessment {
                status: AntiCheatStatus::Detected {
                    name: primary,
                    source: AntiCheatSignalSource::FolderMarkerStat,
                },
                signals,
                offline_sp_user_override: false,
            };
        }
    }

    let db_entry = query
        .steam_app_id
        .and_then(|id| db.find_by_steam_app_id(id))
        .or_else(|| query.title.and_then(|name| db.find_by_name(name)));

    if let Some(entry) = db_entry {
        if let Some(primary) = entry.anticheats.first() {
            signals.push(format!(
                "db:{} status={} anticheats={}",
                entry.name,
                entry.status,
                entry.anticheats.join(",")
            ));
            return AntiCheatAssessment {
                status: AntiCheatStatus::Detected {
                    name: primary.clone(),
                    source: AntiCheatSignalSource::AreWeAntiCheatYetDb,
                },
                signals,
                offline_sp_user_override: false,
            };
        }
        signals.push(format!(
            "db:{} status={} anticheats=none",
            entry.name, entry.status
        ));
        return AntiCheatAssessment {
            status: AntiCheatStatus::NoneDetected,
            signals,
            offline_sp_user_override: false,
        };
    }

    AntiCheatAssessment {
        status: AntiCheatStatus::Unknown,
        signals,
        offline_sp_user_override: false,
    }
}

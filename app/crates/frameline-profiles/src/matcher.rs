// SPDX-License-Identifier: Apache-2.0

//! Deterministic profile matcher with precedence:
//! `steam_app_id` > `exe_path_suffixes` (longest normalized suffix) > `exe_names`.

use std::cmp::Reverse;
use std::path::PathBuf;

use frameline_core::types::{GameProfile, OsKind};

/// Query describing a running or launching game process.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GameQuery {
    pub steam_app_id: Option<u64>,
    pub exe_path: Option<PathBuf>,
    pub exe_name: Option<String>,
    /// When `true`, `exe_names` and `exe_path_suffixes` compare ASCII case-insensitively.
    pub case_insensitive: bool,
}

impl GameQuery {
    /// Creates an empty query configured with platform-appropriate path casing.
    #[must_use]
    pub fn for_os(os: OsKind) -> Self {
        Self {
            case_insensitive: matches!(os, OsKind::Windows),
            ..Self::default()
        }
    }
}

/// Strength of a profile match, ordered from weakest to strongest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MatchReason {
    ExeName,
    ExePathSuffix { normalized_len: usize },
    SteamAppId,
}

/// Winning profile together with the rule that matched it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileMatchResult<'a> {
    pub profile: &'a GameProfile,
    pub reason: MatchReason,
}

/// Finds the best-matching profile for `query`.
///
/// Precedence: `steam_app_id` > most specific `exe_path_suffixes` > exact `exe_names`.
/// Ties break deterministically by lexicographically smallest `profile.id`.
#[must_use]
pub fn match_profile<'a>(
    profiles: &'a [GameProfile],
    query: &GameQuery,
) -> Option<ProfileMatchResult<'a>> {
    let mut best: Option<(MatchReason, Reverse<&'a str>, &'a GameProfile)> = None;

    for profile in profiles {
        let Some(reason) = evaluate_profile(profile, query) else {
            continue;
        };
        let key = (reason, Reverse(profile.id.as_str()));
        let replace = match &best {
            None => true,
            Some((best_reason, best_id, _)) => key > (*best_reason, *best_id),
        };
        if replace {
            best = Some((reason, Reverse(profile.id.as_str()), profile));
        }
    }

    best.map(|(reason, _, profile)| ProfileMatchResult { profile, reason })
}

fn evaluate_profile(profile: &GameProfile, query: &GameQuery) -> Option<MatchReason> {
    if query.steam_app_id.is_some() && query.steam_app_id == profile.r#match.steam_app_id {
        return Some(MatchReason::SteamAppId);
    }

    let mut best_suffix: Option<usize> = None;
    if let Some(exe_path) = query.exe_path.as_deref() {
        let full = normalize_path(&exe_path.to_string_lossy(), query.case_insensitive);
        for suffix in &profile.r#match.exe_path_suffixes {
            let norm_suffix = normalize_suffix(suffix, query.case_insensitive);
            if norm_suffix.is_empty() {
                continue;
            }
            if path_ends_with_boundary(&full, &norm_suffix) {
                let len = norm_suffix.len();
                if best_suffix.is_none_or(|cur| len > cur) {
                    best_suffix = Some(len);
                }
            }
        }
    }
    if let Some(normalized_len) = best_suffix {
        return Some(MatchReason::ExePathSuffix { normalized_len });
    }

    if let Some(candidate_name) = query_exe_name(query) {
        for name in &profile.r#match.exe_names {
            let norm_name = apply_case(name.trim(), query.case_insensitive);
            if !norm_name.is_empty() && norm_name == candidate_name {
                return Some(MatchReason::ExeName);
            }
        }
    }

    None
}

fn query_exe_name(query: &GameQuery) -> Option<String> {
    if let Some(name) = query.exe_name.as_deref() {
        let trimmed = name.trim();
        if !trimmed.is_empty() {
            return Some(apply_case(trimmed, query.case_insensitive));
        }
    }
    let path = query.exe_path.as_deref()?;
    let raw = path.to_string_lossy();
    let basename = raw.rsplit(['/', '\\']).next()?.trim();
    if basename.is_empty() {
        None
    } else {
        Some(apply_case(basename, query.case_insensitive))
    }
}

fn normalize_path(raw: &str, case_insensitive: bool) -> String {
    let replaced = raw.trim().replace('\\', "/");
    let mut collapsed = String::with_capacity(replaced.len());
    let mut prev_slash = false;
    for ch in replaced.chars() {
        if ch == '/' {
            if !prev_slash {
                collapsed.push('/');
            }
            prev_slash = true;
        } else {
            collapsed.push(ch);
            prev_slash = false;
        }
    }
    apply_case(&collapsed, case_insensitive)
}

fn normalize_suffix(raw: &str, case_insensitive: bool) -> String {
    let norm = normalize_path(raw, case_insensitive);
    let mut trimmed = norm.as_str();
    while let Some(rest) = trimmed.strip_prefix("./") {
        trimmed = rest;
    }
    trimmed.trim_start_matches('/').to_string()
}

fn path_ends_with_boundary(path: &str, suffix: &str) -> bool {
    if !path.ends_with(suffix) {
        return false;
    }
    if path.len() == suffix.len() {
        return true;
    }
    let prefix_len = path.len() - suffix.len();
    path.as_bytes().get(prefix_len - 1) == Some(&b'/')
}

fn apply_case(s: &str, case_insensitive: bool) -> String {
    if case_insensitive {
        s.to_ascii_lowercase()
    } else {
        s.to_string()
    }
}

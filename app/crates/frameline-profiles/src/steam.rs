// SPDX-License-Identifier: Apache-2.0

//! Steam Valve KeyValues (VDF / ACF) parser, library scanner, Proton/Native runtime
//! detector, and safe position-aware `localconfig.vdf` LaunchOptions editor.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use frameline_core::types::OsKind;
use serde::{Deserialize, Serialize};

use crate::error::ProfileError;
use crate::launch_env::RuntimeTarget;
use crate::store::atomic_write_and_verify;

const MAX_VDF_DEPTH: usize = 64;

/// A node in a parsed Valve KeyValues (VDF / ACF) document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VdfNode {
    String(String),
    Object(VdfObject),
}

/// Ordered key-value object preserving original key casing and insertion order.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VdfObject {
    entries: Vec<(String, VdfNode)>,
}

impl VdfObject {
    /// Returns an iterator over `(key, value)` pairs.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &VdfNode)> {
        self.entries.iter().map(|(k, v)| (k.as_str(), v))
    }

    /// Exact-case lookup.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&VdfNode> {
        self.entries.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    /// Case-insensitive lookup (matching Valve's VDF convention).
    #[must_use]
    pub fn get_ci(&self, key: &str) -> Option<&VdfNode> {
        self.entries
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .map(|(_, v)| v)
    }

    /// Exact-case string lookup.
    #[must_use]
    pub fn get_str(&self, key: &str) -> Option<&str> {
        match self.get(key) {
            Some(VdfNode::String(s)) => Some(s.as_str()),
            _ => None,
        }
    }

    /// Case-insensitive string lookup.
    #[must_use]
    pub fn get_str_ci(&self, key: &str) -> Option<&str> {
        match self.get_ci(key) {
            Some(VdfNode::String(s)) => Some(s.as_str()),
            _ => None,
        }
    }

    /// Exact-case nested object lookup.
    #[must_use]
    pub fn get_obj(&self, key: &str) -> Option<&VdfObject> {
        match self.get(key) {
            Some(VdfNode::Object(obj)) => Some(obj),
            _ => None,
        }
    }

    /// Case-insensitive nested object lookup.
    #[must_use]
    pub fn get_obj_ci(&self, key: &str) -> Option<&VdfObject> {
        match self.get_ci(key) {
            Some(VdfNode::Object(obj)) => Some(obj),
            _ => None,
        }
    }
}

/// Discovered Steam library folder from `libraryfolders.vdf`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SteamLibrary {
    pub path: PathBuf,
    pub apps: Vec<u64>,
}

/// Parsed metadata from `appmanifest_<APPID>.acf`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SteamAppManifest {
    pub app_id: u64,
    pub name: String,
    pub install_dir_name: String,
    pub install_path: PathBuf,
    pub library_root: PathBuf,
    pub compatdata_path: Option<PathBuf>,
    pub state_flags: Option<u64>,
}

/// Parses a Valve KeyValues (VDF / ACF) document into a [`VdfObject`].
///
/// Supports quoted strings with escapes, unquoted tokens, nested `{ ... }` blocks,
/// and `//` single-line comments.
pub fn parse_vdf(text: &str) -> Result<VdfObject, ProfileError> {
    let tokens = tokenize_vdf(text)?;
    let mut cursor = 0;
    let obj = parse_object(&tokens, &mut cursor, false, 0)?;
    if cursor != tokens.len() {
        let tok = &tokens[cursor];
        return Err(ProfileError::VdfParse {
            line: tok.line,
            message: "unexpected trailing token".to_string(),
        });
    }
    Ok(obj)
}

/// Parses Steam's `libraryfolders.vdf` (modern object entries and legacy string entries).
pub fn parse_library_folders(vdf_text: &str) -> Result<Vec<SteamLibrary>, ProfileError> {
    let root = parse_vdf(vdf_text)?;
    let section = root.get_obj_ci("libraryfolders").ok_or_else(|| {
        ProfileError::VdfParse {
            line: 1,
            message: "missing root 'libraryfolders' object".to_string(),
        }
    })?;

    let mut libraries = Vec::new();
    for (key, node) in section.iter() {
        if !key.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        match node {
            VdfNode::Object(obj) => {
                if let Some(path_str) = obj.get_str_ci("path") {
                    let mut apps = Vec::new();
                    if let Some(apps_obj) = obj.get_obj_ci("apps") {
                        for (app_key, _) in apps_obj.iter() {
                            if let Ok(app_id) = app_key.parse::<u64>() {
                                apps.push(app_id);
                            }
                        }
                    }
                    apps.sort_unstable();
                    libraries.push(SteamLibrary {
                        path: PathBuf::from(path_str),
                        apps,
                    });
                }
            }
            // Legacy Steam format: "1" "/mnt/games/SteamLibrary"
            VdfNode::String(path_str) => {
                libraries.push(SteamLibrary {
                    path: PathBuf::from(path_str),
                    apps: Vec::new(),
                });
            }
        }
    }

    Ok(libraries)
}

/// Parses a Steam `appmanifest_<APPID>.acf` file relative to `library_root`.
///
/// Checks `library_root/steamapps/compatdata/<APPID>` on disk to detect Proton compatdata.
pub fn parse_app_manifest(
    acf_text: &str,
    library_root: &Path,
) -> Result<SteamAppManifest, ProfileError> {
    let root = parse_vdf(acf_text)?;
    let state = root.get_obj_ci("AppState").ok_or_else(|| ProfileError::VdfParse {
        line: 1,
        message: "missing root 'AppState' object".to_string(),
    })?;

    let app_id_str = state.get_str_ci("appid").ok_or_else(|| ProfileError::VdfParse {
        line: 1,
        message: "missing 'appid' field in AppState".to_string(),
    })?;
    let app_id = app_id_str.parse::<u64>().map_err(|_| ProfileError::VdfParse {
        line: 1,
        message: format!("invalid numeric appid {app_id_str:?}"),
    })?;

    let name = state
        .get_str_ci("name")
        .unwrap_or_default()
        .to_string();
    let install_dir_name = state
        .get_str_ci("installdir")
        .ok_or_else(|| ProfileError::VdfParse {
            line: 1,
            message: "missing 'installdir' field in AppState".to_string(),
        })?
        .to_string();
    let state_flags = state
        .get_str_ci("StateFlags")
        .and_then(|s| s.parse::<u64>().ok());

    let steamapps = library_root.join("steamapps");
    let install_path = steamapps.join("common").join(&install_dir_name);
    let compat_dir = steamapps.join("compatdata").join(app_id.to_string());
    let compatdata_path = if compat_dir.is_dir() {
        Some(compat_dir)
    } else {
        None
    };

    Ok(SteamAppManifest {
        app_id,
        name,
        install_dir_name,
        install_path,
        library_root: library_root.to_path_buf(),
        compatdata_path,
        state_flags,
    })
}

/// Pure helper mapping OS class and Proton signals to a [`RuntimeTarget`].
#[must_use]
pub fn detect_runtime_target(
    os: OsKind,
    has_compatdata: bool,
    has_windows_exe: bool,
) -> RuntimeTarget {
    match os {
        OsKind::Windows => RuntimeTarget::Windows,
        OsKind::MacOs => RuntimeTarget::Macos,
        OsKind::LinuxMutable | OsKind::LinuxImmutable => {
            if has_compatdata || has_windows_exe {
                RuntimeTarget::ProtonOnly
            } else {
                RuntimeTarget::LinuxNative
            }
        }
    }
}

/// Detects the [`RuntimeTarget`] for an installed Steam app using its `compatdata` presence.
#[must_use]
pub fn detect_app_runtime(manifest: &SteamAppManifest, os: OsKind) -> RuntimeTarget {
    let has_compatdata = manifest.compatdata_path.is_some();
    detect_runtime_target(os, has_compatdata, false)
}

/// Discovers installed Steam games across `steam_root` and all libraries listed in
/// `steam_root/steamapps/libraryfolders.vdf`.
pub fn discover_steam_games(
    steam_root: &Path,
    os: OsKind,
) -> Result<Vec<(SteamAppManifest, RuntimeTarget)>, ProfileError> {
    let mut libraries = vec![steam_root.to_path_buf()];
    let lib_vdf_path = steam_root.join("steamapps").join("libraryfolders.vdf");
    if lib_vdf_path.is_file() {
        let text =
            fs::read_to_string(&lib_vdf_path).map_err(|e| ProfileError::io(&lib_vdf_path, e))?;
        for lib in parse_library_folders(&text)? {
            if !libraries.contains(&lib.path) {
                libraries.push(lib.path);
            }
        }
    }

    let mut seen_apps = BTreeSet::new();
    let mut discovered = Vec::new();

    for lib_root in libraries {
        let steamapps = lib_root.join("steamapps");
        if !steamapps.is_dir() {
            continue;
        }
        let mut manifests = Vec::new();
        for entry in fs::read_dir(&steamapps).map_err(|e| ProfileError::io(&steamapps, e))? {
            let entry = entry.map_err(|e| ProfileError::io(&steamapps, e))?;
            let path = entry.path();
            if path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|name| {
                    name.starts_with("appmanifest_") && name.ends_with(".acf") && path.is_file()
                })
            {
                manifests.push(path);
            }
        }
        manifests.sort();

        for acf_path in manifests {
            let acf_text =
                fs::read_to_string(&acf_path).map_err(|e| ProfileError::io(&acf_path, e))?;
            let manifest = parse_app_manifest(&acf_text, &lib_root)?;
            if seen_apps.insert(manifest.app_id) {
                let runtime = detect_app_runtime(&manifest, os);
                discovered.push((manifest, runtime));
            }
        }
    }

    discovered.sort_by_key(|(m, _)| m.app_id);
    Ok(discovered)
}

/// Refuses Steam configuration mutations while Steam is running.
pub fn assert_steam_not_running(steam_running: bool) -> Result<(), ProfileError> {
    if steam_running {
        Err(ProfileError::SteamRunning)
    } else {
        Ok(())
    }
}

/// Reads `LaunchOptions` for `app_id` from a `localconfig.vdf` string.
pub fn read_steam_launch_options(vdf_text: &str, app_id: u64) -> Result<Option<String>, ProfileError> {
    let root = parse_vdf(vdf_text)?;
    let app_key = app_id.to_string();
    let val = root
        .get_obj_ci("UserLocalConfigStore")
        .and_then(|o| o.get_obj_ci("Software"))
        .and_then(|o| o.get_obj_ci("Valve"))
        .and_then(|o| o.get_obj_ci("Steam"))
        .and_then(|o| o.get_obj_ci("apps"))
        .and_then(|o| o.get_obj_ci(&app_key))
        .and_then(|o| o.get_str_ci("LaunchOptions"))
        .map(ToOwned::to_owned);
    Ok(val)
}

/// Performs a surgical, position-aware update of `LaunchOptions` for `app_id` inside
/// `localconfig.vdf` text without touching unrelated app entries or comments.
pub fn set_launch_options_in_vdf(
    vdf_text: &str,
    app_id: u64,
    launch_options: &str,
) -> Result<String, ProfileError> {
    let tokens = tokenize_vdf(vdf_text)?;
    let mut cursor = 0;
    let root = parse_spanned_object(&tokens, &mut cursor, false, 0)?;
    if cursor != tokens.len() {
        return Err(ProfileError::VdfParse {
            line: tokens[cursor].line,
            message: "unexpected trailing token".to_string(),
        });
    }

    let apps_obj = root
        .get_obj_ci("UserLocalConfigStore")
        .and_then(|o| o.get_obj_ci("Software"))
        .and_then(|o| o.get_obj_ci("Valve"))
        .and_then(|o| o.get_obj_ci("Steam"))
        .and_then(|o| o.get_obj_ci("apps"))
        .ok_or_else(|| ProfileError::VdfParse {
            line: 1,
            message: "missing UserLocalConfigStore/Software/Valve/Steam/apps path".to_string(),
        })?;

    let nl = if vdf_text.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let escaped = escape_vdf_string(launch_options);
    let app_key = app_id.to_string();

    let updated = if let Some(app_obj) = apps_obj.get_obj_ci(&app_key) {
        if let Some(val_span) = app_obj.get_str_span_ci("LaunchOptions") {
            let mut out = String::with_capacity(vdf_text.len() + escaped.len());
            out.push_str(&vdf_text[..val_span.0]);
            out.push('"');
            out.push_str(&escaped);
            out.push('"');
            out.push_str(&vdf_text[val_span.1..]);
            out
        } else {
            let close_pos = app_obj.close_brace_start.ok_or_else(|| ProfileError::VdfParse {
                line: 1,
                message: "app object missing closing brace".to_string(),
            })?;
            let close_indent = line_indent_before(vdf_text, close_pos);
            let child_indent = app_obj
                .first_entry_indent(vdf_text)
                .unwrap_or_else(|| format!("{close_indent}\t"));
            let insert_at = line_start_if_indent_only(vdf_text, close_pos);
            let prefix = if insert_at == close_pos && !vdf_text[..close_pos].ends_with('\n') {
                nl
            } else {
                ""
            };
            let insertion = if insert_at < close_pos {
                format!("{child_indent}\"LaunchOptions\"\t\t\"{escaped}\"{nl}")
            } else {
                format!("{prefix}{child_indent}\"LaunchOptions\"\t\t\"{escaped}\"{nl}{close_indent}")
            };

            let mut out = String::with_capacity(vdf_text.len() + insertion.len());
            out.push_str(&vdf_text[..insert_at]);
            out.push_str(&insertion);
            out.push_str(&vdf_text[insert_at..]);
            out
        }
    } else {
        let close_pos = apps_obj.close_brace_start.ok_or_else(|| ProfileError::VdfParse {
            line: 1,
            message: "apps object missing closing brace".to_string(),
        })?;
        let close_indent = line_indent_before(vdf_text, close_pos);
        let app_indent = apps_obj
            .first_entry_indent(vdf_text)
            .unwrap_or_else(|| format!("{close_indent}\t"));
        let field_indent = format!("{app_indent}\t");
        let insert_at = line_start_if_indent_only(vdf_text, close_pos);
        let prefix = if insert_at == close_pos && !vdf_text[..close_pos].ends_with('\n') {
            nl
        } else {
            ""
        };
        let suffix_indent = if insert_at < close_pos {
            ""
        } else {
            close_indent.as_str()
        };
        let insertion = format!(
            "{prefix}{app_indent}\"{app_id}\"{nl}{app_indent}{{{nl}{field_indent}\"LaunchOptions\"\t\t\"{escaped}\"{nl}{app_indent}}}{nl}{suffix_indent}"
        );

        let mut out = String::with_capacity(vdf_text.len() + insertion.len());
        out.push_str(&vdf_text[..insert_at]);
        out.push_str(&insertion);
        out.push_str(&vdf_text[insert_at..]);
        out
    };

    // Semantic re-parse check ensures we never emit corrupt VDF.
    let verified = read_steam_launch_options(&updated, app_id)?;
    if verified.as_deref() != Some(launch_options) {
        return Err(ProfileError::VdfParse {
            line: 1,
            message: format!("failed to verify updated LaunchOptions for app {app_id}"),
        });
    }

    Ok(updated)
}

/// Safely edits `localconfig.vdf` on disk for `app_id`.
///
/// Refuses any mutation when `steam_running` is `true`. Writes atomically via temp file +
/// `sync_all()` + `rename()` and performs both byte-level and semantic VDF read-back checks.
pub fn write_steam_launch_options(
    localconfig_path: &Path,
    app_id: u64,
    launch_options: &str,
    steam_running: bool,
) -> Result<String, ProfileError> {
    assert_steam_not_running(steam_running)?;

    let original =
        fs::read_to_string(localconfig_path).map_err(|e| ProfileError::io(localconfig_path, e))?;
    let updated = set_launch_options_in_vdf(&original, app_id, launch_options)?;

    atomic_write_and_verify(localconfig_path, updated.as_bytes())?;

    let disk_text =
        fs::read_to_string(localconfig_path).map_err(|e| ProfileError::io(localconfig_path, e))?;
    let verified = read_steam_launch_options(&disk_text, app_id)?;
    if verified.as_deref() != Some(launch_options) {
        return Err(ProfileError::ReadBackVerificationFailed {
            path: localconfig_path.to_path_buf(),
            reason: format!(
                "LaunchOptions for app {app_id} did not match after write ({verified:?})"
            ),
        });
    }

    Ok(updated)
}

/// Escapes special characters for a quoted Valve KeyValues string.
#[must_use]
pub fn escape_vdf_string(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out
}

#[derive(Debug, Clone)]
enum TokenKind {
    Text(String),
    LBrace,
    RBrace,
}

#[derive(Debug, Clone)]
struct VdfToken {
    kind: TokenKind,
    start: usize,
    end: usize,
    line: usize,
}

fn tokenize_vdf(text: &str) -> Result<Vec<VdfToken>, ProfileError> {
    let mut tokens = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    let mut line = 1usize;

    while i < bytes.len() {
        let b = bytes[i];

        if b == b'\n' {
            line += 1;
            i += 1;
            continue;
        }
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        // Single-line // comment.
        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
            i += 2;
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if b == b'{' {
            tokens.push(VdfToken {
                kind: TokenKind::LBrace,
                start: i,
                end: i + 1,
                line,
            });
            i += 1;
            continue;
        }
        if b == b'}' {
            tokens.push(VdfToken {
                kind: TokenKind::RBrace,
                start: i,
                end: i + 1,
                line,
            });
            i += 1;
            continue;
        }
        if b == b'"' {
            let start = i;
            let start_line = line;
            i += 1;
            let mut decoded = String::new();
            let mut closed = false;

            while i < bytes.len() {
                let ch_byte = bytes[i];
                if ch_byte == b'"' {
                    i += 1;
                    closed = true;
                    break;
                }
                if ch_byte == b'\\' {
                    if i + 1 >= bytes.len() {
                        return Err(ProfileError::VdfParse {
                            line,
                            message: "trailing backslash in quoted string".to_string(),
                        });
                    }
                    let next = text[i + 1..].chars().next().ok_or_else(|| {
                        ProfileError::VdfParse {
                            line,
                            message: "trailing backslash in quoted string".to_string(),
                        }
                    })?;
                    match next {
                        '"' => decoded.push('"'),
                        '\\' => decoded.push('\\'),
                        'n' => decoded.push('\n'),
                        'r' => decoded.push('\r'),
                        't' => decoded.push('\t'),
                        other => {
                            // Preserve literal backslash for legacy unescaped Windows paths.
                            decoded.push('\\');
                            decoded.push(other);
                        }
                    }
                    if next == '\n' {
                        line += 1;
                    }
                    i += 1 + next.len_utf8();
                    continue;
                }
                let ch = text[i..].chars().next().ok_or_else(|| ProfileError::VdfParse {
                    line,
                    message: "unexpected EOF inside quoted string".to_string(),
                })?;
                if ch == '\n' {
                    line += 1;
                }
                decoded.push(ch);
                i += ch.len_utf8();
            }

            if !closed {
                return Err(ProfileError::VdfParse {
                    line: start_line,
                    message: "unterminated quoted string".to_string(),
                });
            }

            tokens.push(VdfToken {
                kind: TokenKind::Text(decoded),
                start,
                end: i,
                line: start_line,
            });
            continue;
        }

        // Unquoted token.
        let start = i;
        let start_line = line;
        while i < bytes.len() {
            let c = bytes[i];
            if c.is_ascii_whitespace() || c == b'{' || c == b'}' || c == b'"' {
                break;
            }
            if c == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
                break;
            }
            i += 1;
        }
        tokens.push(VdfToken {
            kind: TokenKind::Text(text[start..i].to_string()),
            start,
            end: i,
            line: start_line,
        });
    }

    Ok(tokens)
}

fn parse_object(
    tokens: &[VdfToken],
    cursor: &mut usize,
    expect_rbrace: bool,
    depth: usize,
) -> Result<VdfObject, ProfileError> {
    if depth > MAX_VDF_DEPTH {
        return Err(ProfileError::VdfParse {
            line: tokens.get(*cursor).map_or(1, |t| t.line),
            message: format!("exceeded max VDF nesting depth ({MAX_VDF_DEPTH})"),
        });
    }

    let mut entries = Vec::new();
    while *cursor < tokens.len() {
        let key_tok = &tokens[*cursor];
        match &key_tok.kind {
            TokenKind::RBrace => {
                if expect_rbrace {
                    *cursor += 1;
                    return Ok(VdfObject { entries });
                }
                return Err(ProfileError::VdfParse {
                    line: key_tok.line,
                    message: "unexpected closing brace '}'".to_string(),
                });
            }
            TokenKind::LBrace => {
                return Err(ProfileError::VdfParse {
                    line: key_tok.line,
                    message: "unexpected opening brace '{' where key was expected".to_string(),
                });
            }
            TokenKind::Text(key) => {
                *cursor += 1;
                let val_tok = tokens.get(*cursor).ok_or_else(|| ProfileError::VdfParse {
                    line: key_tok.line,
                    message: format!("missing value for key {key:?}"),
                })?;
                match &val_tok.kind {
                    TokenKind::Text(val) => {
                        *cursor += 1;
                        entries.push((key.clone(), VdfNode::String(val.clone())));
                    }
                    TokenKind::LBrace => {
                        *cursor += 1;
                        let child = parse_object(tokens, cursor, true, depth + 1)?;
                        entries.push((key.clone(), VdfNode::Object(child)));
                    }
                    TokenKind::RBrace => {
                        return Err(ProfileError::VdfParse {
                            line: val_tok.line,
                            message: format!("unexpected '}}' while expecting value for {key:?}"),
                        });
                    }
                }
            }
        }
    }

    if expect_rbrace {
        return Err(ProfileError::VdfParse {
            line: tokens.last().map_or(1, |t| t.line),
            message: "unclosed brace '{'".to_string(),
        });
    }

    Ok(VdfObject { entries })
}

#[derive(Debug)]
struct SpannedEntry {
    key: String,
    key_start: usize,
    value: SpannedValue,
}

#[derive(Debug)]
enum SpannedValue {
    String { start: usize, end: usize },
    Object(SpannedObject),
}

#[derive(Debug)]
struct SpannedObject {
    entries: Vec<SpannedEntry>,
    close_brace_start: Option<usize>,
}

impl SpannedObject {
    fn get_obj_ci(&self, key: &str) -> Option<&SpannedObject> {
        self.entries.iter().find_map(|e| {
            if e.key.eq_ignore_ascii_case(key) {
                match &e.value {
                    SpannedValue::Object(obj) => Some(obj),
                    SpannedValue::String { .. } => None,
                }
            } else {
                None
            }
        })
    }

    fn get_str_span_ci(&self, key: &str) -> Option<(usize, usize)> {
        self.entries.iter().find_map(|e| {
            if e.key.eq_ignore_ascii_case(key) {
                match e.value {
                    SpannedValue::String { start, end } => Some((start, end)),
                    SpannedValue::Object(_) => None,
                }
            } else {
                None
            }
        })
    }

    fn first_entry_indent(&self, text: &str) -> Option<String> {
        let first = self.entries.first()?;
        let line_start = text[..first.key_start].rfind('\n').map_or(0, |p| p + 1);
        let prefix = &text[line_start..first.key_start];
        if prefix.bytes().all(|b| b == b' ' || b == b'\t') {
            Some(prefix.to_string())
        } else {
            None
        }
    }
}

fn parse_spanned_object(
    tokens: &[VdfToken],
    cursor: &mut usize,
    expect_rbrace: bool,
    depth: usize,
) -> Result<SpannedObject, ProfileError> {
    if depth > MAX_VDF_DEPTH {
        return Err(ProfileError::VdfParse {
            line: tokens.get(*cursor).map_or(1, |t| t.line),
            message: format!("exceeded max VDF nesting depth ({MAX_VDF_DEPTH})"),
        });
    }

    let mut entries = Vec::new();
    while *cursor < tokens.len() {
        let key_tok = &tokens[*cursor];
        match &key_tok.kind {
            TokenKind::RBrace => {
                if expect_rbrace {
                    let close_brace_start = Some(key_tok.start);
                    *cursor += 1;
                    return Ok(SpannedObject {
                        entries,
                        close_brace_start,
                    });
                }
                return Err(ProfileError::VdfParse {
                    line: key_tok.line,
                    message: "unexpected closing brace '}'".to_string(),
                });
            }
            TokenKind::LBrace => {
                return Err(ProfileError::VdfParse {
                    line: key_tok.line,
                    message: "unexpected opening brace '{' where key was expected".to_string(),
                });
            }
            TokenKind::Text(key) => {
                let key_start = key_tok.start;
                *cursor += 1;
                let val_tok = tokens.get(*cursor).ok_or_else(|| ProfileError::VdfParse {
                    line: key_tok.line,
                    message: format!("missing value for key {key:?}"),
                })?;
                match &val_tok.kind {
                    TokenKind::Text(_) => {
                        let start = val_tok.start;
                        let end = val_tok.end;
                        *cursor += 1;
                        entries.push(SpannedEntry {
                            key: key.clone(),
                            key_start,
                            value: SpannedValue::String { start, end },
                        });
                    }
                    TokenKind::LBrace => {
                        *cursor += 1;
                        let child = parse_spanned_object(tokens, cursor, true, depth + 1)?;
                        entries.push(SpannedEntry {
                            key: key.clone(),
                            key_start,
                            value: SpannedValue::Object(child),
                        });
                    }
                    TokenKind::RBrace => {
                        return Err(ProfileError::VdfParse {
                            line: val_tok.line,
                            message: format!("unexpected '}}' while expecting value for {key:?}"),
                        });
                    }
                }
            }
        }
    }

    if expect_rbrace {
        return Err(ProfileError::VdfParse {
            line: tokens.last().map_or(1, |t| t.line),
            message: "unclosed brace '{'".to_string(),
        });
    }

    Ok(SpannedObject {
        entries,
        close_brace_start: None,
    })
}

fn line_indent_before(text: &str, pos: usize) -> String {
    let line_start = text[..pos].rfind('\n').map_or(0, |p| p + 1);
    text[line_start..pos]
        .bytes()
        .take_while(|b| *b == b' ' || *b == b'\t')
        .map(|b| b as char)
        .collect()
}

fn line_start_if_indent_only(text: &str, pos: usize) -> usize {
    let line_start = text[..pos].rfind('\n').map_or(0, |p| p + 1);
    if text[line_start..pos]
        .bytes()
        .all(|b| b == b' ' || b == b'\t')
    {
        line_start
    } else {
        pos
    }
}

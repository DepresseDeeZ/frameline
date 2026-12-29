// SPDX-License-Identifier: Apache-2.0

//! Minimal dependency-free TOML v1 structural validator for `frameline profile validate`.
//!
//! Keeps `frameline-cli` strictly dependent only on `frameline-core` among workspace crates
//! and avoids pulling in extra parser crates. Full schema round-tripping and atomic writes
//! live in `frameline-daemon` / `frameline-profiles`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::client::CliError;

/// Structured result of validating a TOML v1 profile file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileValidationReport {
    pub path: PathBuf,
    pub valid: bool,
    pub schema_version: Option<u64>,
    pub profile_id: Option<String>,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

/// Reads and validates a TOML v1 profile file from disk.
pub fn validate_profile_file(path: &Path) -> Result<ProfileValidationReport, CliError> {
    let contents = std::fs::read_to_string(path)?;
    Ok(validate_profile_toml(path.to_path_buf(), &contents))
}

/// Validates TOML v1 profile syntax and required schema v1 fields purely in memory.
pub fn validate_profile_toml(path: PathBuf, content: &str) -> ProfileValidationReport {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let mut seen_tables: BTreeSet<String> = BTreeSet::new();
    let mut section_keys: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut current_section = String::new();

    let mut schema_version: Option<u64> = None;
    let mut profile_id: Option<String> = None;
    let mut display_name: Option<String> = None;

    let mut bracket_depth: i32 = 0;
    let mut multiline_key: Option<(usize, String)> = None;
    let mut multiline_buf = String::new();

    for (idx, raw_line) in content.lines().enumerate() {
        let line_no = idx + 1;
        let stripped = strip_toml_comment(raw_line);
        let trimmed = stripped.trim();

        if let Some((start_line, ref key)) = multiline_key {
            multiline_buf.push(' ');
            multiline_buf.push_str(trimmed);
            bracket_depth += bracket_delta(trimmed, &mut errors, line_no);
            if bracket_depth <= 0 {
                let completed = std::mem::take(&mut multiline_buf);
                if let Err(msg) = validate_toml_value(&completed) {
                    errors.push(format!("line {start_line} ({key}): {msg}"));
                }
                multiline_key = None;
                bracket_depth = 0;
            }
            continue;
        }

        if trimmed.is_empty() {
            continue;
        }

        // Table header: [section] or [[array_section]]
        if trimmed.starts_with('[') {
            let (is_array, inner) = if let Some(rest) = trimmed.strip_prefix("[[") {
                match rest.strip_suffix("]]") {
                    Some(name) => (true, name.trim()),
                    None => {
                        errors.push(format!("line {line_no}: unclosed array table header"));
                        continue;
                    }
                }
            } else {
                match trimmed
                    .strip_prefix('[')
                    .and_then(|rest| rest.strip_suffix(']'))
                {
                    Some(name) => (false, name.trim()),
                    None => {
                        errors.push(format!("line {line_no}: unclosed table header"));
                        continue;
                    }
                }
            };
            if inner.is_empty() || !is_valid_dotted_key(inner) {
                errors.push(format!("line {line_no}: invalid table name '{inner}'"));
                continue;
            }
            if !is_array && !seen_tables.insert(inner.to_string()) {
                errors.push(format!("line {line_no}: duplicate table [{inner}]"));
            }
            current_section = inner.to_string();
            continue;
        }

        // Key-value pair: key = value
        let Some((raw_key, raw_val)) = split_key_value(trimmed) else {
            errors.push(format!("line {line_no}: expected 'key = value' or [section]"));
            continue;
        };
        let key = raw_key.trim();
        let val = raw_val.trim();
        if key.is_empty() || !is_valid_dotted_key(key) {
            errors.push(format!("line {line_no}: invalid key '{key}'"));
            continue;
        }
        if val.is_empty() {
            errors.push(format!("line {line_no}: missing value for key '{key}'"));
            continue;
        }

        let keys_in_sec = section_keys.entry(current_section.clone()).or_default();
        if !keys_in_sec.insert(key.to_string()) {
            let scope = if current_section.is_empty() {
                "root".to_string()
            } else {
                format!("[{current_section}]")
            };
            errors.push(format!(
                "line {line_no}: duplicate key '{key}' in {scope}"
            ));
        }

        let delta = bracket_delta(val, &mut errors, line_no);
        if val.starts_with('[') && delta > 0 {
            multiline_key = Some((line_no, key.to_string()));
            multiline_buf = val.to_string();
            bracket_depth = delta;
            continue;
        }
        if delta != 0 {
            errors.push(format!("line {line_no} ({key}): unbalanced brackets/braces"));
            continue;
        }

        if let Err(msg) = validate_toml_value(val) {
            errors.push(format!("line {line_no} ({key}): {msg}"));
            continue;
        }

        // Check core TOML v1 profile fields.
        if current_section.is_empty() {
            match key {
                "schema_version" => match val.parse::<u64>() {
                    Ok(v) => schema_version = Some(v),
                    Err(_) => errors.push(format!(
                        "line {line_no}: schema_version must be integer 1, got '{val}'"
                    )),
                },
                "id" => match parse_toml_string(val) {
                    Some(s) => profile_id = Some(s),
                    None => errors.push(format!("line {line_no}: id must be a quoted string")),
                },
                "display_name" => match parse_toml_string(val) {
                    Some(s) => display_name = Some(s),
                    None => errors.push(format!(
                        "line {line_no}: display_name must be a quoted string"
                    )),
                },
                _ => {}
            }
        } else if current_section == "display" && key == "sharpness_pct" {
            if let Ok(pct) = val.parse::<u64>() {
                if pct > 100 {
                    errors.push(format!(
                        "line {line_no}: display.sharpness_pct must be in 0..=100, got {pct}"
                    ));
                }
            } else {
                errors.push(format!(
                    "line {line_no}: display.sharpness_pct must be an integer 0..=100"
                ));
            }
        } else if current_section == "safety" && key == "max_tier" {
            let ok = match parse_toml_string(val) {
                Some(ref s) => matches!(
                    s.as_str(),
                    "tier0"
                        | "tier1"
                        | "tier2"
                        | "tier3"
                        | "tier0_read_only"
                        | "tier1_os_scheduler_power"
                        | "tier2_external_overlay"
                        | "tier3_opt_in_game_layer"
                        | "Tier0ReadOnly"
                        | "Tier1OsSchedulerPower"
                        | "Tier2ExternalOverlay"
                        | "Tier3OptInGameLayer"
                ),
                None => false,
            };
            if !ok {
                warnings.push(format!(
                    "line {line_no}: unrecognized safety.max_tier value '{val}'"
                ));
            }
        }
    }

    if let Some((start_line, key)) = multiline_key {
        errors.push(format!(
            "line {start_line} ({key}): unclosed multiline array"
        ));
    }

    match schema_version {
        Some(1) => {}
        Some(other) => errors.push(format!("unsupported schema_version {other} (expected 1)")),
        None => errors.push("missing required field 'schema_version = 1'".to_string()),
    }
    match &profile_id {
        Some(id) if !id.trim().is_empty() => {}
        Some(_) => errors.push("required field 'id' must not be empty".to_string()),
        None => errors.push("missing required field 'id'".to_string()),
    }
    match &display_name {
        Some(name) if !name.trim().is_empty() => {}
        Some(_) => errors.push("required field 'display_name' must not be empty".to_string()),
        None => errors.push("missing required field 'display_name'".to_string()),
    }

    ProfileValidationReport {
        path,
        valid: errors.is_empty(),
        schema_version,
        profile_id,
        errors,
        warnings,
    }
}

fn strip_toml_comment(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut in_basic = false;
    let mut in_literal = false;
    let mut escaped = false;
    for (i, &b) in bytes.iter().enumerate() {
        if in_basic {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_basic = false;
            }
        } else if in_literal {
            if b == b'\'' {
                in_literal = false;
            }
        } else if b == b'"' {
            in_basic = true;
        } else if b == b'\'' {
            in_literal = true;
        } else if b == b'#' {
            return &line[..i];
        }
    }
    line
}

fn split_key_value(line: &str) -> Option<(&str, &str)> {
    let bytes = line.as_bytes();
    let mut in_basic = false;
    let mut in_literal = false;
    let mut escaped = false;
    for (i, &b) in bytes.iter().enumerate() {
        if in_basic {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_basic = false;
            }
        } else if in_literal {
            if b == b'\'' {
                in_literal = false;
            }
        } else if b == b'"' {
            in_basic = true;
        } else if b == b'\'' {
            in_literal = true;
        } else if b == b'=' {
            return Some((&line[..i], &line[i + 1..]));
        }
    }
    None
}

fn is_valid_dotted_key(raw: &str) -> bool {
    let mut parts = 0usize;
    for seg in raw.split('.') {
        let s = seg.trim();
        if s.is_empty() {
            return false;
        }
        parts += 1;
        let quoted = (s.starts_with('"') && s.ends_with('"') && s.len() >= 2)
            || (s.starts_with('\'') && s.ends_with('\'') && s.len() >= 2);
        let bare = s
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        if !quoted && !bare {
            return false;
        }
    }
    parts > 0
}

fn bracket_delta(s: &str, errors: &mut Vec<String>, line_no: usize) -> i32 {
    let mut depth = 0i32;
    let mut in_basic = false;
    let mut in_literal = false;
    let mut escaped = false;
    for c in s.chars() {
        if in_basic {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_basic = false;
            }
        } else if in_literal {
            if c == '\'' {
                in_literal = false;
            }
        } else {
            match c {
                '"' => in_basic = true,
                '\'' => in_literal = true,
                '[' | '{' => depth += 1,
                ']' | '}' => depth -= 1,
                _ => {}
            }
        }
    }
    if in_basic || in_literal {
        errors.push(format!("line {line_no}: unclosed string quote"));
    }
    depth
}

fn validate_toml_value(val: &str) -> Result<(), String> {
    let v = val.trim();
    if v.is_empty() {
        return Err("empty value".to_string());
    }
    if v == "true" || v == "false" {
        return Ok(());
    }
    if v.starts_with('"') {
        return if parse_basic_string(v).is_some() {
            Ok(())
        } else {
            Err("unclosed or invalid basic string".to_string())
        };
    }
    if v.starts_with('\'') {
        return if v.len() >= 2 && v.ends_with('\'') && !v[1..v.len() - 1].contains('\'') {
            Ok(())
        } else {
            Err("unclosed or invalid literal string".to_string())
        };
    }
    if v.starts_with('[') && v.ends_with(']') {
        return Ok(());
    }
    if v.starts_with('{') && v.ends_with('}') {
        return Ok(());
    }
    let clean = v.replace('_', "");
    if clean.parse::<i64>().is_ok() || clean.parse::<f64>().is_ok() {
        return Ok(());
    }
    Err(format!("invalid TOML value '{v}'"))
}

fn parse_toml_string(val: &str) -> Option<String> {
    let v = val.trim();
    if v.starts_with('"') {
        parse_basic_string(v)
    } else if v.starts_with('\'') && v.len() >= 2 && v.ends_with('\'') {
        let inner = &v[1..v.len() - 1];
        if inner.contains('\'') {
            None
        } else {
            Some(inner.to_string())
        }
    } else {
        None
    }
}

fn parse_basic_string(val: &str) -> Option<String> {
    if !val.starts_with('"') || val.len() < 2 {
        return None;
    }
    let mut out = String::new();
    let mut chars = val[1..].chars();
    let mut closed = false;
    while let Some(c) = chars.next() {
        if c == '\\' {
            let next = chars.next()?;
            match next {
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                '\\' => out.push('\\'),
                '"' => out.push('"'),
                _ => out.push(next),
            }
        } else if c == '"' {
            closed = true;
            break;
        } else {
            out.push(c);
        }
    }
    if closed && chars.as_str().trim().is_empty() {
        Some(out)
    } else {
        None
    }
}

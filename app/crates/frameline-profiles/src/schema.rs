// SPDX-License-Identifier: Apache-2.0

//! TOML v1 profile parser, strict validator, serializer, and comment-/unknown-field-preserving
//! `toml_edit` merger.

use frameline_core::types::{GameProfile, IoPrioLevel};
use toml_edit::{DocumentMut, InlineTable, Item, Table, Value};

use crate::error::ProfileError;
use crate::launch_env::RuntimeTarget;

/// Current supported TOML profile schema version.
pub const PROFILE_SCHEMA_VERSION: u32 = 1;
/// Maximum canonical sharpness percentage (`0..=100`).
pub const MAX_SHARPNESS_PCT: u8 = 100;
/// Sanity upper bound for `frame_cap.target_fps`.
pub const MAX_TARGET_FPS: u32 = 1000;
/// Minimum allowed overlay refresh/chart cadence (Hz).
pub const MIN_OVERLAY_HZ: u8 = 1;
/// Maximum allowed overlay text refresh cadence (Hz).
pub const MAX_OVERLAY_REFRESH_HZ: u8 = 10;
/// Maximum allowed overlay chart refresh cadence (Hz).
pub const MAX_OVERLAY_CHART_HZ: u8 = 60;

const ALLOWED_WINDOWS_POWER_PLANS: &[&str] = &["keep", "balanced", "high_performance"];
const ALLOWED_LINUX_PLATFORM_PROFILES: &[&str] = &[
    "auto",
    "balanced",
    "performance",
    "low-power",
    "quiet",
    "balanced-performance",
];

/// System/critical/anti-cheat processes rejected from `throttle_background_apps`.
const PROTECTED_SYSTEM_APPS: &[&str] = &[
    // Windows core & security
    "system",
    "idle",
    "smss.exe",
    "csrss.exe",
    "wininit.exe",
    "winlogon.exe",
    "services.exe",
    "lsass.exe",
    "svchost.exe",
    "dwm.exe",
    "explorer.exe",
    "audiodg.exe",
    "fontdrvhost.exe",
    "taskmgr.exe",
    "msmpeng.exe",
    "securityhealthservice.exe",
    "vgc.exe",
    "vgk.sys",
    "beservice.exe",
    "easyanticheat.exe",
    "easyanticheat_eos.exe",
    // Linux / SteamOS core & compositors
    "init",
    "systemd",
    "kthreadd",
    "dbus-daemon",
    "systemd-journald",
    "systemd-udevd",
    "kwin_wayland",
    "mutter",
    "gnome-shell",
    "sway",
    "hyprland",
    "gamescope",
    "pipewire",
    "wireplumber",
    "pulseaudio",
    "sshd",
    // macOS core
    "launchd",
    "windowserver",
    "kernel_task",
];

/// Known optional scalar/table keys per section (removed when profile sets them to `None`).
const MATCH_OPTIONAL_KEYS: &[&str] = &["steam_app_id"];
const SAFETY_OPTIONAL_KEYS: &[&str] = &["driver_profile_pin"];
const DISPLAY_OPTIONAL_KEYS: &[&str] = &["render_resolution", "output_resolution"];
const FRAME_CAP_OPTIONAL_KEYS: &[&str] = &["target_fps"];
const UPSCALING_OPTIONAL_KEYS: &[&str] = &[
    "recommended_upscaler",
    "recommended_model_hint",
    "recommended_fg",
    "low_latency_stack",
    "rt_preset_advice",
];
const LAUNCH_ENV_MAP_KEYS: &[&str] = &["proton_only", "linux_native", "macos", "windows"];

/// Parses and validates a TOML v1 profile string.
pub fn parse_profile(input: &str) -> Result<GameProfile, ProfileError> {
    let doc: DocumentMut = input
        .parse()
        .map_err(|e: toml_edit::TomlError| ProfileError::TomlParse(e.to_string()))?;

    // Check schema_version before serde deserialization so future v2+ schemas
    // report UnsupportedSchemaVersion instead of a confusing unknown-variant error.
    if let Some(item) = doc.get("schema_version") {
        let Some(raw) = item.as_integer() else {
            return Err(ProfileError::Validation(vec![
                "schema_version must be an integer".to_string(),
            ]));
        };
        let found = u32::try_from(raw).map_err(|_| {
            ProfileError::Validation(vec![format!(
                "schema_version {raw} is out of valid u32 range"
            )])
        })?;
        if found != PROFILE_SCHEMA_VERSION {
            return Err(ProfileError::UnsupportedSchemaVersion {
                found,
                expected: PROFILE_SCHEMA_VERSION,
            });
        }
    }

    let profile: GameProfile = toml_edit::de::from_document(doc)
        .map_err(|e| ProfileError::TomlParse(e.to_string()))?;
    validate_profile(&profile)?;
    Ok(profile)
}

/// Validates a [`GameProfile`] against all TOML v1 schema invariants.
pub fn validate_profile(profile: &GameProfile) -> Result<(), ProfileError> {
    if profile.schema_version != PROFILE_SCHEMA_VERSION {
        return Err(ProfileError::UnsupportedSchemaVersion {
            found: profile.schema_version,
            expected: PROFILE_SCHEMA_VERSION,
        });
    }

    let mut errors = Vec::new();

    if !is_valid_profile_id(&profile.id) {
        errors.push(format!("invalid profile id {:?}", profile.id));
    }

    if profile.display_name.trim().is_empty() {
        errors.push("display_name must not be empty".to_string());
    }

    if profile.r#match.steam_app_id == Some(0) {
        errors.push("match.steam_app_id must be greater than 0".to_string());
    }
    for exe in &profile.r#match.exe_names {
        let trimmed = exe.trim();
        if trimmed.is_empty() {
            errors.push("match.exe_names entries must not be empty".to_string());
        } else if trimmed.contains('/') || trimmed.contains('\\') {
            errors.push(format!(
                "match.exe_names entry {exe:?} must be a filename without path separators (use exe_path_suffixes)"
            ));
        }
    }
    for suffix in &profile.r#match.exe_path_suffixes {
        if suffix.trim().is_empty() {
            errors.push("match.exe_path_suffixes entries must not be empty".to_string());
        }
    }

    if profile.safety.driver_profile_pin.as_ref().is_some_and(|pin| {
        pin.vendor.trim().is_empty()
            || pin.device_id.trim().is_empty()
            || pin.driver_version.trim().is_empty()
    }) {
        errors.push(
            "safety.driver_profile_pin fields (vendor, device_id, driver_version) must not be empty"
                .to_string(),
        );
    }

    if profile.display.sharpness_pct > MAX_SHARPNESS_PCT {
        errors.push(format!(
            "display.sharpness_pct must be in 0..={MAX_SHARPNESS_PCT}, got {}",
            profile.display.sharpness_pct
        ));
    }
    match profile.display.render_resolution.as_deref() {
        Some(res) if parse_resolution(res).is_none() => {
            errors.push(format!(
                "display.render_resolution {res:?} must be '<width>x<height>'"
            ));
        }
        _ => {}
    }
    match profile.display.output_resolution.as_deref() {
        Some(res) if parse_resolution(res).is_none() => {
            errors.push(format!(
                "display.output_resolution {res:?} must be '<width>x<height>'"
            ));
        }
        _ => {}
    }

    match profile.frame_cap.target_fps {
        Some(fps) if fps == 0 || fps > MAX_TARGET_FPS => {
            errors.push(format!(
                "frame_cap.target_fps must be in 1..={MAX_TARGET_FPS}, got {fps}"
            ));
        }
        _ => {}
    }

    check_optional_non_empty(
        "upscaling_and_fg.recommended_upscaler",
        profile.upscaling_and_fg.recommended_upscaler.as_deref(),
        &mut errors,
    );
    check_optional_non_empty(
        "upscaling_and_fg.recommended_model_hint",
        profile.upscaling_and_fg.recommended_model_hint.as_deref(),
        &mut errors,
    );
    check_optional_non_empty(
        "upscaling_and_fg.recommended_fg",
        profile.upscaling_and_fg.recommended_fg.as_deref(),
        &mut errors,
    );
    check_optional_non_empty(
        "upscaling_and_fg.low_latency_stack",
        profile.upscaling_and_fg.low_latency_stack.as_deref(),
        &mut errors,
    );
    check_optional_non_empty(
        "upscaling_and_fg.rt_preset_advice",
        profile.upscaling_and_fg.rt_preset_advice.as_deref(),
        &mut errors,
    );

    let win_plan = profile.power_and_scheduler.windows_power_plan.as_str();
    if !ALLOWED_WINDOWS_POWER_PLANS.contains(&win_plan) && !is_guid(win_plan) {
        errors.push(format!(
            "power_and_scheduler.windows_power_plan {win_plan:?} must be keep, balanced, high_performance, or a GUID"
        ));
    }

    let linux_prof = profile.power_and_scheduler.linux_platform_profile.as_str();
    if !ALLOWED_LINUX_PLATFORM_PROFILES.contains(&linux_prof) {
        errors.push(format!(
            "power_and_scheduler.linux_platform_profile {linux_prof:?} is not a recognized platform profile"
        ));
    }

    if let Err(msg) = parse_linux_io_priority(&profile.power_and_scheduler.linux_io_priority) {
        errors.push(format!("power_and_scheduler.linux_io_priority: {msg}"));
    }

    for app in &profile.power_and_scheduler.throttle_background_apps {
        let trimmed = app.trim();
        if trimmed.is_empty() {
            errors.push("power_and_scheduler.throttle_background_apps entries must not be empty".to_string());
            continue;
        }
        let base = trimmed
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or(trimmed)
            .to_ascii_lowercase();
        if PROTECTED_SYSTEM_APPS.contains(&base.as_str()) {
            errors.push(format!(
                "power_and_scheduler.throttle_background_apps must not target protected system process {app:?}"
            ));
        }
    }

    if profile.overlay.refresh_hz < MIN_OVERLAY_HZ
        || profile.overlay.refresh_hz > MAX_OVERLAY_REFRESH_HZ
    {
        errors.push(format!(
            "overlay.refresh_hz must be in {MIN_OVERLAY_HZ}..={MAX_OVERLAY_REFRESH_HZ}, got {}",
            profile.overlay.refresh_hz
        ));
    }
    if profile.overlay.chart_max_hz < MIN_OVERLAY_HZ
        || profile.overlay.chart_max_hz > MAX_OVERLAY_CHART_HZ
    {
        errors.push(format!(
            "overlay.chart_max_hz must be in {MIN_OVERLAY_HZ}..={MAX_OVERLAY_CHART_HZ}, got {}",
            profile.overlay.chart_max_hz
        ));
    }
    if profile.overlay.chart_max_hz < profile.overlay.refresh_hz {
        errors.push(format!(
            "overlay.chart_max_hz ({}) must be >= overlay.refresh_hz ({})",
            profile.overlay.chart_max_hz, profile.overlay.refresh_hz
        ));
    }

    validate_env_map(
        "proton_only",
        &profile.launch_env.proton_only,
        RuntimeTarget::ProtonOnly,
        &mut errors,
    );
    validate_env_map(
        "linux_native",
        &profile.launch_env.linux_native,
        RuntimeTarget::LinuxNative,
        &mut errors,
    );
    validate_env_map(
        "macos",
        &profile.launch_env.macos,
        RuntimeTarget::Macos,
        &mut errors,
    );
    validate_env_map(
        "windows",
        &profile.launch_env.windows,
        RuntimeTarget::Windows,
        &mut errors,
    );

    if errors.is_empty() {
        Ok(())
    } else {
        Err(ProfileError::Validation(errors))
    }
}

/// Validates and serializes a [`GameProfile`] to a TOML string.
pub fn serialize_profile(profile: &GameProfile) -> Result<String, ProfileError> {
    validate_profile(profile)?;
    toml_edit::ser::to_string(profile).map_err(|e| ProfileError::TomlSerialize(e.to_string()))
}

/// Merges `profile` into an existing `toml_edit::DocumentMut` while preserving all
/// existing comments, inline formatting, and unknown future fields/sections.
pub fn merge_profile_into_document(
    doc: &mut DocumentMut,
    profile: &GameProfile,
) -> Result<(), ProfileError> {
    validate_profile(profile)?;
    let rendered = toml_edit::ser::to_string(profile)
        .map_err(|e| ProfileError::TomlSerialize(e.to_string()))?;
    let updated: DocumentMut = rendered
        .parse()
        .map_err(|e: toml_edit::TomlError| ProfileError::TomlSerialize(e.to_string()))?;

    let src = updated.as_table();
    let dst = doc.as_table_mut();

    for key in ["schema_version", "id", "display_name"] {
        if let Some(item) = src.get(key) {
            upsert_item(dst, key, item.clone());
        }
    }

    merge_section(dst, src, "match", MATCH_OPTIONAL_KEYS, &[]);
    merge_section(dst, src, "safety", SAFETY_OPTIONAL_KEYS, &[]);
    merge_section(dst, src, "display", DISPLAY_OPTIONAL_KEYS, &[]);
    merge_section(dst, src, "frame_cap", FRAME_CAP_OPTIONAL_KEYS, &[]);
    merge_section(dst, src, "upscaling_and_fg", UPSCALING_OPTIONAL_KEYS, &[]);
    merge_section(dst, src, "power_and_scheduler", &[], &[]);
    merge_section(dst, src, "overlay", &[], &[]);
    merge_section(dst, src, "launch_env", &[], LAUNCH_ENV_MAP_KEYS);

    Ok(())
}

/// Parses `power_and_scheduler.linux_io_priority` without ever clamping `-2` to `0`.
///
/// Accepts `"unchanged"` (`None`), `"idle"`, or `"best_effort:<0..=7>"`.
pub fn parse_linux_io_priority(raw: &str) -> Result<Option<IoPrioLevel>, String> {
    let trimmed = raw.trim();
    if trimmed == "unchanged" {
        return Ok(None);
    }
    if trimmed == "idle" {
        return Ok(Some(IoPrioLevel::Idle));
    }
    if let Some(level_str) = trimmed.strip_prefix("best_effort:") {
        let level: u8 = level_str
            .parse()
            .map_err(|_| format!("invalid best_effort level {level_str:?} (expected 0..=7)"))?;
        return IoPrioLevel::best_effort(level)
            .map(Some)
            .ok_or_else(|| format!("best_effort level {level} out of range 0..=7"));
    }
    Err(format!(
        "unsupported value {raw:?} (expected \"unchanged\", \"idle\", or \"best_effort:0..7\")"
    ))
}

/// Parses a `<width>x<height>` resolution string (e.g., `"1920x1080"`).
#[must_use]
pub fn parse_resolution(raw: &str) -> Option<(u32, u32)> {
    let trimmed = raw.trim();
    let (w_str, h_str) = trimmed.split_once(['x', 'X'])?;
    let w: u32 = w_str.trim().parse().ok()?;
    let h: u32 = h_str.trim().parse().ok()?;
    if w == 0 || h == 0 || w > 16_384 || h > 16_384 {
        return None;
    }
    Some((w, h))
}

/// Validates a profile identifier (allows ASCII alphanumerics, `:`, `.`, `_`, `-`).
#[must_use]
pub fn is_valid_profile_id(id: &str) -> bool {
    if id.is_empty() || id.len() > 128 || id.trim() != id || id.contains("..") {
        return false;
    }
    id.bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b':' | b'.' | b'_' | b'-'))
}

/// Bijectively encodes a validated profile ID into a cross-platform filename ending in `.toml`.
///
/// For example, `"steam:1091500"` encodes to `"steam%3A1091500.toml"`, which is safe on
/// Windows, Linux, and macOS and avoids collisions with `"steam_1091500"`.
pub fn profile_id_to_filename(id: &str) -> Result<String, ProfileError> {
    if !is_valid_profile_id(id) {
        return Err(ProfileError::InvalidProfileId(id.to_string()));
    }
    let mut out = String::with_capacity(id.len() + 8);
    for b in id.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-') {
            out.push(b as char);
        } else {
            out.push('%');
            out.push(hex_upper(b >> 4));
            out.push(hex_upper(b & 0x0F));
        }
    }
    out.push_str(".toml");
    Ok(out)
}

/// Returns `true` for any `DXVK_*` or `VKD3D_*` environment variable (case-insensitive).
#[must_use]
pub fn is_dxvk_or_vkd3d_var(name: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    upper.starts_with("DXVK_") || upper.starts_with("VKD3D_")
}

fn hex_upper(nibble: u8) -> char {
    match nibble {
        0..=9 => (b'0' + nibble) as char,
        10..=15 => (b'A' + (nibble - 10)) as char,
        _ => '0',
    }
}

fn is_valid_env_var_name(name: &str) -> bool {
    let mut bytes = name.bytes();
    let Some(first) = bytes.next() else {
        return false;
    };
    if !first.is_ascii_alphabetic() && first != b'_' {
        return false;
    }
    bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn is_guid(s: &str) -> bool {
    let parts: Vec<&str> = s.split('-').collect();
    if parts.len() != 5 {
        return false;
    }
    let expected = [8, 4, 4, 4, 12];
    parts
        .iter()
        .zip(expected.iter())
        .all(|(p, &len)| p.len() == len && p.bytes().all(|b| b.is_ascii_hexdigit()))
}

fn check_optional_non_empty(field: &str, value: Option<&str>, errors: &mut Vec<String>) {
    if value.is_some_and(|s| s.trim().is_empty()) {
        errors.push(format!("{field} must not be empty when specified"));
    }
}

fn validate_env_map(
    section: &str,
    map: &std::collections::BTreeMap<String, String>,
    runtime: RuntimeTarget,
    errors: &mut Vec<String>,
) {
    for (k, v) in map {
        if !is_valid_env_var_name(k) {
            errors.push(format!(
                "launch_env.{section} contains invalid env var name {k:?}"
            ));
        }
        if v.contains('\0') {
            errors.push(format!(
                "launch_env.{section}.{k} value must not contain NUL bytes"
            ));
        }
        if runtime != RuntimeTarget::ProtonOnly && is_dxvk_or_vkd3d_var(k) {
            errors.push(format!(
                "launch_env.{section} must not contain Proton-only variable {k:?}"
            ));
        }
    }
}

fn item_to_owned_table(item: &Item) -> Option<Table> {
    if let Some(table) = item.as_table() {
        Some(table.clone())
    } else {
        item.as_inline_table()
            .map(|inline| inline.clone().into_table())
    }
}

fn merge_section(
    dst_root: &mut Table,
    src_root: &Table,
    section: &str,
    optional_keys: &[&str],
    replace_map_keys: &[&str],
) {
    let Some(src_table) = src_root.get(section).and_then(item_to_owned_table) else {
        return;
    };

    if !dst_root.contains_key(section) {
        dst_root.insert(section, Item::Table(src_table));
        return;
    }

    if let Some(dst_table) = dst_root.get_mut(section).and_then(Item::as_table_mut) {
        merge_table_in_place(dst_table, &src_table, optional_keys, replace_map_keys);
    } else if let Some(dst_inline) = dst_root
        .get_mut(section)
        .and_then(Item::as_inline_table_mut)
    {
        merge_table_into_inline(dst_inline, &src_table, optional_keys, replace_map_keys);
    } else {
        dst_root.insert(section, Item::Table(src_table));
    }
}

fn merge_table_in_place(
    dst: &mut Table,
    src: &Table,
    optional_keys: &[&str],
    replace_map_keys: &[&str],
) {
    // Remove known optional keys that are now absent (None).
    for opt_key in optional_keys {
        if !src.contains_key(opt_key) {
            dst.remove(opt_key);
        }
    }

    for (key, src_item) in src.iter() {
        if let Some(src_map) = item_to_owned_table(src_item)
            .filter(|_| replace_map_keys.contains(&key))
        {
            if let Some(dst_map) = dst.get_mut(key).and_then(Item::as_table_mut) {
                replace_string_map_table(dst_map, &src_map);
            } else if let Some(dst_inline) =
                dst.get_mut(key).and_then(Item::as_inline_table_mut)
            {
                replace_string_map_inline(dst_inline, &src_map);
            } else {
                dst.insert(key, Item::Table(src_map));
            }
            continue;
        }
        upsert_item(dst, key, src_item.clone());
    }
}

fn merge_table_into_inline(
    dst: &mut InlineTable,
    src: &Table,
    optional_keys: &[&str],
    replace_map_keys: &[&str],
) {
    for opt_key in optional_keys {
        if !src.contains_key(opt_key) {
            dst.remove(opt_key);
        }
    }

    for (key, src_item) in src.iter() {
        if let Some(src_map) = item_to_owned_table(src_item)
            .filter(|_| replace_map_keys.contains(&key))
        {
            if let Some(dst_inline) = dst.get_mut(key).and_then(Value::as_inline_table_mut) {
                replace_string_map_inline(dst_inline, &src_map);
            } else {
                dst.insert(key, Value::InlineTable(table_to_inline(&src_map)));
            }
            continue;
        }

        if let Some(src_sub) = item_to_owned_table(src_item) {
            if let Some(dst_sub) = dst.get_mut(key).and_then(Value::as_inline_table_mut) {
                merge_table_into_inline(dst_sub, &src_sub, &[], &[]);
            } else {
                dst.insert(key, Value::InlineTable(table_to_inline(&src_sub)));
            }
        } else if let Some(src_val) = src_item.as_value() {
            upsert_inline_value(dst, key, src_val.clone());
        }
    }
}

fn replace_string_map_table(dst: &mut Table, src: &Table) {
    let stale: Vec<String> = dst
        .iter()
        .filter(|(k, _)| !src.contains_key(k))
        .map(|(k, _)| k.to_string())
        .collect();
    for k in stale {
        dst.remove(&k);
    }
    for (k, v) in src.iter() {
        upsert_item(dst, k, v.clone());
    }
}

fn replace_string_map_inline(dst: &mut InlineTable, src: &Table) {
    let stale: Vec<String> = dst
        .iter()
        .filter(|(k, _)| !src.contains_key(k))
        .map(|(k, _)| k.to_string())
        .collect();
    for k in stale {
        dst.remove(&k);
    }
    for (k, v) in src.iter() {
        if let Some(sv) = v.as_value() {
            upsert_inline_value(dst, k, sv.clone());
        }
    }
}

fn upsert_item(dst: &mut Table, key: &str, new_item: Item) {
    if let Some(existing) = dst.get_mut(key) {
        if let Some(new_tbl) = item_to_owned_table(&new_item) {
            if let Some(existing_tbl) = existing.as_table_mut() {
                merge_table_in_place(existing_tbl, &new_tbl, &[], &[]);
                return;
            }
            if let Some(existing_inline) = existing.as_inline_table_mut() {
                merge_table_into_inline(existing_inline, &new_tbl, &[], &[]);
                return;
            }
        }
        if let Some(existing_val) = existing.as_value().cloned() {
            match new_item.into_value() {
                Ok(mut new_val) => {
                    if values_equal(&existing_val, &new_val) {
                        return;
                    }
                    copy_decor(&existing_val, &mut new_val);
                    dst.insert(key, Item::Value(new_val));
                    return;
                }
                Err(original_item) => {
                    dst.insert(key, original_item);
                    return;
                }
            }
        }
    }
    dst.insert(key, new_item);
}

fn upsert_inline_value(dst: &mut InlineTable, key: &str, mut new_val: Value) {
    if let Some(existing_val) = dst.get(key) {
        if values_equal(existing_val, &new_val) {
            return;
        }
        copy_decor(existing_val, &mut new_val);
    } else {
        new_val.decor_mut().clear();
    }
    dst.insert(key, new_val);
}

fn table_to_inline(table: &Table) -> InlineTable {
    let mut inline = InlineTable::new();
    for (k, item) in table.iter() {
        if let Some(sub) = item_to_owned_table(item) {
            inline.insert(k, Value::InlineTable(table_to_inline(&sub)));
        } else if let Some(v) = item.as_value() {
            let mut clean = v.clone();
            clean.decor_mut().clear();
            inline.insert(k, clean);
        }
    }
    inline
}

fn copy_decor(from: &Value, to: &mut Value) {
    let old_decor = from.decor();
    let new_decor = to.decor_mut();
    if let Some(prefix) = old_decor.prefix().cloned() {
        new_decor.set_prefix(prefix);
    }
    if let Some(suffix) = old_decor.suffix().cloned() {
        new_decor.set_suffix(suffix);
    }
}

fn values_equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::String(x), Value::String(y)) => x.value() == y.value(),
        (Value::Integer(x), Value::Integer(y)) => x.value() == y.value(),
        (Value::Float(x), Value::Float(y)) => x.value().to_bits() == y.value().to_bits(),
        (Value::Boolean(x), Value::Boolean(y)) => x.value() == y.value(),
        (Value::Datetime(x), Value::Datetime(y)) => {
            x.value().to_string() == y.value().to_string()
        }
        (Value::Array(x), Value::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y.iter()).all(|(l, r)| values_equal(l, r))
        }
        (Value::InlineTable(x), Value::InlineTable(y)) => {
            x.len() == y.len()
                && x.iter()
                    .all(|(k, v)| y.get(k).is_some_and(|yv| values_equal(v, yv)))
        }
        _ => false,
    }
}

// SPDX-License-Identifier: Apache-2.0

//! 4-axis Linux distribution fingerprint parser.
//!
//! Axes:
//! 1. OS identity & root immutability (SteamOS, Bazzite `rpm-ostree`, ChimeraOS, Silverblue, NixOS)
//! 2. Graphical session (`gamescope` / `wayland` / `x11`)
//! 3. Host power/game daemon coexistence flags (`gamemoded`, `power-profiles-daemon`, `tuned`,
//!    `scx_loader`, `hhd`, `lactd`, SteamOS QAM)
//! 4. Kernel & sandbox capabilities (`kernel_version`, `/dev/ntsync`, `gamescope`, `mangohud`, Flatpak)

use std::collections::BTreeMap;
use std::path::Path;

use frameline_core::{HostDaemonState, OsKind};
use serde::{Deserialize, Serialize};

/// Detected graphical session type on Linux.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LinuxSessionKind {
    Gamescope,
    Wayland,
    X11,
    #[default]
    Unknown,
}

/// Complete 4-axis Linux environment fingerprint.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct LinuxDistroFingerprint {
    // Axis 1: OS identity & immutability
    pub id: String,
    pub id_like: Vec<String>,
    pub pretty_name: String,
    pub version_id: Option<String>,
    pub variant_id: Option<String>,
    pub is_immutable_root: bool,
    pub immutability_reason: Option<String>,
    pub is_handheld: bool,
    // Axis 2: Session
    pub session: LinuxSessionKind,
    // Axis 3: Host daemons
    pub daemons: HostDaemonState,
    // Axis 4: Sandbox & kernel capabilities
    pub kernel_version: Option<(u32, u32)>,
    pub has_ntsync: bool,
    pub has_gamescope: bool,
    pub has_mangohud: bool,
    pub is_flatpak_sandbox: bool,
}

impl LinuxDistroFingerprint {
    /// Returns [`OsKind::LinuxImmutable`] when the root filesystem is immutable, else [`OsKind::LinuxMutable`].
    pub const fn os_kind(&self) -> OsKind {
        if self.is_immutable_root {
            OsKind::LinuxImmutable
        } else {
            OsKind::LinuxMutable
        }
    }
}

/// Explicit environment/filesystem inputs for pure deterministic fingerprinting.
#[derive(Debug, Clone, Default)]
pub struct LinuxProbeInputs<'a> {
    pub os_release: &'a str,
    pub proc_version: Option<&'a str>,
    pub has_ostree_booted: bool,
    pub root_mount_readonly: bool,
    pub has_dev_ntsync: bool,
    pub has_gamescope: bool,
    pub has_mangohud: bool,
    pub has_flatpak_info: bool,
    pub env_xdg_session_type: Option<&'a str>,
    pub env_wayland_display: Option<&'a str>,
    pub env_display: Option<&'a str>,
    pub env_gamescope_wayland_display: Option<&'a str>,
    pub env_steam_deck: bool,
    pub env_steamos_gamepad_ui: bool,
    pub active_daemons: &'a [&'a str],
}

/// Parses `/etc/os-release` key/value pairs without executing shell commands.
pub fn parse_os_release(content: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((k, v)) = trimmed.split_once('=') else {
            continue;
        };
        let key = k.trim().to_ascii_uppercase();
        let val = unquote_os_release_value(v.trim());
        map.insert(key, val);
    }
    map
}

fn unquote_os_release_value(raw: &str) -> String {
    if raw.len() >= 2
        && ((raw.starts_with('"') && raw.ends_with('"'))
            || (raw.starts_with('\'') && raw.ends_with('\'')))
    {
        let inner = &raw[1..raw.len() - 1];
        let mut out = String::with_capacity(inner.len());
        let mut chars = inner.chars();
        while let Some(c) = chars.next() {
            if c == '\\' {
                if let Some(escaped) = chars.next() {
                    out.push(escaped);
                }
            } else {
                out.push(c);
            }
        }
        out
    } else {
        raw.to_string()
    }
}

/// Extracts `(major, minor)` from a Linux kernel release string such as `"6.12.1-cachyos"` or
/// `"Linux version 6.8.12-valve1 ..."`.
pub fn parse_kernel_version(raw: &str) -> Option<(u32, u32)> {
    for token in raw.split_whitespace() {
        let mut parts = token.split('.');
        let major_str = parts.next()?;
        if major_str.is_empty() || !major_str.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let Some(minor_part) = parts.next() else {
            continue;
        };
        let minor_digits: String = minor_part
            .chars()
            .take_while(char::is_ascii_digit)
            .collect();
        if minor_digits.is_empty() {
            continue;
        }
        if let (Ok(major), Ok(minor)) = (major_str.parse::<u32>(), minor_digits.parse::<u32>()) {
            return Some((major, minor));
        }
    }
    None
}

/// Builds a [`LinuxDistroFingerprint`] purely from supplied inputs.
pub fn fingerprint_from_sources(inputs: &LinuxProbeInputs<'_>) -> LinuxDistroFingerprint {
    let kv = parse_os_release(inputs.os_release);
    let id = kv
        .get("ID")
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_else(|| "unknown".to_string());
    let id_like: Vec<String> = kv
        .get("ID_LIKE")
        .map(|s| {
            s.split_whitespace()
                .map(str::to_ascii_lowercase)
                .collect()
        })
        .unwrap_or_default();
    let pretty_name = kv
        .get("PRETTY_NAME")
        .or_else(|| kv.get("NAME"))
        .cloned()
        .unwrap_or_else(|| id.clone());
    let version_id = kv.get("VERSION_ID").cloned();
    let variant_id = kv.get("VARIANT_ID").map(|s| s.to_ascii_lowercase());

    let immutability_reason = detect_immutability_reason(
        &id,
        variant_id.as_deref(),
        inputs.has_ostree_booted,
        inputs.root_mount_readonly,
    );
    let is_immutable_root = immutability_reason.is_some();

    let session = detect_session(
        inputs.env_gamescope_wayland_display,
        inputs.env_xdg_session_type,
        inputs.env_wayland_display,
        inputs.env_display,
    );

    let mut daemons = HostDaemonState::default();
    for &daemon in inputs.active_daemons {
        let lower = daemon.trim().to_ascii_lowercase();
        match lower.as_str() {
            "gamemoded" | "gamemode" => daemons.gamemoded_active = true,
            "power-profiles-daemon" | "ppd" => daemons.power_profiles_daemon = true,
            "tuned" | "tuned-ppd" => daemons.tuned_active = true,
            "scx_loader" | "scx" => daemons.scx_loader_active = true,
            "hhd" | "handheld-daemon" => daemons.hhd_active = true,
            "lactd" | "lact" => daemons.lactd_active = true,
            "steamos-qam" | "gamescope-session" | "steamos-manager" => {
                daemons.steamos_qam_active = true;
            }
            _ => {}
        }
    }
    if inputs.env_steamos_gamepad_ui {
        daemons.steamos_qam_active = true;
    }

    let is_handheld = inputs.env_steam_deck
        || daemons.hhd_active
        || matches!(id.as_str(), "steamos" | "chimeraos")
        || variant_id
            .as_deref()
            .is_some_and(|v| v.contains("deck") || v.contains("ally") || v.contains("handheld"));

    let kernel_version = inputs.proc_version.and_then(parse_kernel_version);

    LinuxDistroFingerprint {
        id,
        id_like,
        pretty_name,
        version_id,
        variant_id,
        is_immutable_root,
        immutability_reason,
        is_handheld,
        session,
        daemons,
        kernel_version,
        has_ntsync: inputs.has_dev_ntsync,
        has_gamescope: inputs.has_gamescope,
        has_mangohud: inputs.has_mangohud,
        is_flatpak_sandbox: inputs.has_flatpak_info,
    }
}

fn detect_immutability_reason(
    id: &str,
    variant_id: Option<&str>,
    has_ostree_booted: bool,
    root_mount_readonly: bool,
) -> Option<String> {
    if has_ostree_booted {
        return Some("rpm-ostree (/run/ostree-booted present)".to_string());
    }
    if root_mount_readonly {
        return Some("root filesystem mounted read-only".to_string());
    }
    if matches!(id, "steamos" | "bazzite" | "chimeraos") {
        return Some(format!("immutable image distro ({id})"));
    }
    match variant_id {
        Some(v)
            if matches!(v, "silverblue" | "kinoite" | "sericea" | "onyx" | "bazzite")
                || v.contains("ostree")
                || v.contains("atomic") =>
        {
            return Some(format!("immutable OS variant ({v})"));
        }
        _ => {}
    }
    None
}

fn detect_session(
    gamescope_wayland_display: Option<&str>,
    xdg_session_type: Option<&str>,
    wayland_display: Option<&str>,
    display: Option<&str>,
) -> LinuxSessionKind {
    if gamescope_wayland_display.is_some_and(|s| !s.trim().is_empty()) {
        return LinuxSessionKind::Gamescope;
    }
    if let Some(xdg) = xdg_session_type {
        let lower = xdg.trim().to_ascii_lowercase();
        if lower.contains("gamescope") {
            return LinuxSessionKind::Gamescope;
        }
        if lower == "wayland" {
            return LinuxSessionKind::Wayland;
        }
        if lower == "x11" {
            return LinuxSessionKind::X11;
        }
    }
    if wayland_display.is_some_and(|s| !s.trim().is_empty()) {
        return LinuxSessionKind::Wayland;
    }
    if display.is_some_and(|s| !s.trim().is_empty()) {
        return LinuxSessionKind::X11;
    }
    LinuxSessionKind::Unknown
}

/// Parses `/proc/mounts` to detect whether `/` is mounted read-only (`ro`).
pub fn is_root_mount_readonly(proc_mounts: &str) -> bool {
    for line in proc_mounts.lines() {
        let mut fields = line.split_whitespace();
        let _dev = fields.next();
        let Some(mount_point) = fields.next() else {
            continue;
        };
        let _fstype = fields.next();
        let Some(opts) = fields.next() else {
            continue;
        };
        if mount_point == "/" && opts.split(',').any(|o| o == "ro") {
            return true;
        }
    }
    false
}

/// Probes the live Linux host filesystem under `sysroot` (typically `Path::new("/")`).
pub fn probe_linux_distro_at(sysroot: &Path) -> LinuxDistroFingerprint {
    let os_release = std::fs::read_to_string(sysroot.join("etc/os-release"))
        .or_else(|_| std::fs::read_to_string(sysroot.join("usr/lib/os-release")))
        .unwrap_or_default();
    let proc_version = std::fs::read_to_string(sysroot.join("proc/version")).ok();
    let proc_mounts = std::fs::read_to_string(sysroot.join("proc/mounts")).unwrap_or_default();
    let has_ostree_booted = sysroot.join("run/ostree-booted").exists();
    let root_mount_readonly = is_root_mount_readonly(&proc_mounts);
    let has_dev_ntsync = sysroot.join("dev/ntsync").exists();
    let has_flatpak_info = sysroot.join(".flatpak-info").exists();
    let has_gamescope = sysroot.join("usr/bin/gamescope").exists();
    let has_mangohud = sysroot.join("usr/bin/mangohud").exists();

    let env_xdg_session_type = std::env::var("XDG_SESSION_TYPE").ok();
    let env_wayland_display = std::env::var("WAYLAND_DISPLAY").ok();
    let env_display = std::env::var("DISPLAY").ok();
    let env_gamescope = std::env::var("GAMESCOPE_WAYLAND_DISPLAY").ok();
    let env_steam_deck = std::env::var("SteamDeck").is_ok_and(|v| v == "1");
    let env_steamos_gamepad_ui = std::env::var("SteamGamepadUI").is_ok_and(|v| v == "1");

    let mut daemons = Vec::new();
    for (unit, name) in [
        ("run/gamemoded.pid", "gamemoded"),
        ("run/power-profiles-daemon.pid", "power-profiles-daemon"),
        ("run/tuned/tuned.pid", "tuned"),
        ("run/scx_loader.pid", "scx_loader"),
        ("run/hhd.pid", "hhd"),
        ("run/lactd.sock", "lactd"),
    ] {
        if sysroot.join(unit).exists() {
            daemons.push(name);
        }
    }

    let inputs = LinuxProbeInputs {
        os_release: &os_release,
        proc_version: proc_version.as_deref(),
        has_ostree_booted,
        root_mount_readonly,
        has_dev_ntsync,
        has_gamescope,
        has_mangohud,
        has_flatpak_info,
        env_xdg_session_type: env_xdg_session_type.as_deref(),
        env_wayland_display: env_wayland_display.as_deref(),
        env_display: env_display.as_deref(),
        env_gamescope_wayland_display: env_gamescope.as_deref(),
        env_steam_deck,
        env_steamos_gamepad_ui,
        active_daemons: &daemons,
    };

    fingerprint_from_sources(&inputs)
}

/// Probes the live Linux host filesystem at `/`.
pub fn probe_linux_distro() -> LinuxDistroFingerprint {
    probe_linux_distro_at(Path::new("/"))
}

// SPDX-License-Identifier: Apache-2.0

//! Pure read-only conflict & misconfiguration auditor (zero auto-killing or silent mutation).

use serde::{Deserialize, Serialize};

use crate::types::{GpuVendor, HostDaemonState};

/// Stable conflict finding codes surfaced in IPC, CLI, and UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ConflictCode {
    NvidiaGameFiltersOn,
    UgcTrackerCrcThrash,
    DoubleStackedFg,
    Reflex2WithDlssFg,
    StackedFrameLimiters,
    CompetingSmbusPollers,
    HostDaemonOverlap,
    RebarOff,
    SingleChannelRam,
    PagefileDisabled,
    ShaderCacheCapLow,
    HagsOffForDlssFg,
    MacosLowPowerModeOnAc,
    HybridLaptopIgpuMisroute,
    Rtx20Or30Dlss45ModelK,
}

/// Severity of a conflict finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConflictSeverity {
    Info,
    Warn,
    Critical,
}

/// Actionable read-only conflict finding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConflictFinding {
    pub code: ConflictCode,
    pub severity: ConflictSeverity,
    pub hint: String,
}

/// Immutable snapshot of host/app state inspected by [`audit_conflicts`].
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ConflictSnapshot {
    pub nvidia_game_filters_enabled: bool,
    pub ugc_tracker_crc_thrash: bool,
    pub driver_fg_active: bool,
    pub native_or_external_fg_active: bool,
    pub reflex_2_enabled: bool,
    pub dlss_fg_enabled: bool,
    /// Names of currently active frame-rate limiters (e.g., `["in_game", "rtss"]`).
    pub active_frame_limiters: Vec<String>,
    /// Names of running SMBus/I2C hardware pollers (e.g., `["afterburner", "hwinfo"]`).
    pub active_smbus_pollers: Vec<String>,
    pub host_daemons: HostDaemonState,
    pub rebar_enabled: Option<bool>,
    pub gpu_vendor: Option<GpuVendor>,
    pub single_channel_ram: bool,
    pub pagefile_disabled: bool,
    pub nvidia_shader_cache_gb: Option<u32>,
    pub hags_enabled: Option<bool>,
    pub dlss_fg_requested: bool,
    pub macos_low_power_mode_on_ac: bool,
    pub hybrid_laptop: bool,
    pub game_running_on_igpu: bool,
    pub is_rtx_20_or_30: bool,
    pub dlss_45_requested: bool,
}

/// Audits host and game state for known conflicts and misconfigurations.
pub fn audit_conflicts(snapshot: &ConflictSnapshot) -> Vec<ConflictFinding> {
    let mut findings = Vec::new();

    if snapshot.nvidia_game_filters_enabled {
        findings.push(ConflictFinding {
            code: ConflictCode::NvidiaGameFiltersOn,
            severity: ConflictSeverity::Warn,
            hint: "Disable Game Filters / Photo Mode in NVIDIA App (up to 15% idle FPS hit reported in v11.0.0).".to_string(),
        });
    }

    if snapshot.ugc_tracker_crc_thrash {
        findings.push(ConflictFinding {
            code: ConflictCode::UgcTrackerCrcThrash,
            severity: ConflictSeverity::Warn,
            hint: "NVIDIA Overlay UGCTracker.json CRC thrash detected in log; disable unused NVIDIA Overlay gallery indexing.".to_string(),
        });
    }

    if snapshot.driver_fg_active && snapshot.native_or_external_fg_active {
        findings.push(ConflictFinding {
            code: ConflictCode::DoubleStackedFg,
            severity: ConflictSeverity::Critical,
            hint: "Double-stacked Frame Generation detected (driver Smooth Motion/AFMF + native or external FG). Keep only one active.".to_string(),
        });
    }

    if snapshot.reflex_2_enabled && snapshot.dlss_fg_enabled {
        findings.push(ConflictFinding {
            code: ConflictCode::Reflex2WithDlssFg,
            severity: ConflictSeverity::Warn,
            hint: "Reflex 2 Frame Warp + DLSS Frame Generation launch incompatibility; disable one of the two.".to_string(),
        });
    }

    if snapshot.active_frame_limiters.len() >= 2 {
        findings.push(ConflictFinding {
            code: ConflictCode::StackedFrameLimiters,
            severity: ConflictSeverity::Warn,
            hint: format!(
                "Stacked frame limiters active ({}); keep exactly one limiter to avoid pacing distortion.",
                snapshot.active_frame_limiters.join(" + ")
            ),
        });
    }

    if snapshot.active_smbus_pollers.len() >= 2 {
        findings.push(ConflictFinding {
            code: ConflictCode::CompetingSmbusPollers,
            severity: ConflictSeverity::Warn,
            hint: format!(
                "Competing SMBus/I2C pollers detected ({}); close duplicates to prevent periodic DPC/frametime spikes.",
                snapshot.active_smbus_pollers.join(", ")
            ),
        });
    }

    let d = &snapshot.host_daemons;
    let active_daemons: Vec<&str> = [
        (d.steamos_qam_active, "SteamOS QAM"),
        (d.hhd_active, "hhd"),
        (d.gamemoded_active, "gamemoded"),
        (d.power_profiles_daemon, "power-profiles-daemon"),
        (d.tuned_active, "tuned"),
        (d.scx_loader_active, "scx_loader"),
    ]
    .into_iter()
    .filter_map(|(active, name)| active.then_some(name))
    .collect();
    if active_daemons.len() >= 2
        || d.steamos_qam_active
        || d.gamemoded_active
        || d.power_profiles_daemon
        || d.tuned_active
    {
        findings.push(ConflictFinding {
            code: ConflictCode::HostDaemonOverlap,
            severity: ConflictSeverity::Info,
            hint: format!(
                "Host power/game daemon active ({}); Frameline will coexist rather than fight it.",
                active_daemons.join(", ")
            ),
        });
    }

    if snapshot.rebar_enabled == Some(false) {
        let severity = if snapshot.gpu_vendor == Some(GpuVendor::Intel) {
            ConflictSeverity::Critical
        } else {
            ConflictSeverity::Warn
        };
        let detail = if snapshot.gpu_vendor == Some(GpuVendor::Intel) {
            "Resizable BAR is OFF (critical performance loss on Intel Arc). Enable in BIOS/UEFI manually."
        } else {
            "Resizable BAR is OFF. Enable in BIOS/UEFI manually for better VRAM access."
        };
        findings.push(ConflictFinding {
            code: ConflictCode::RebarOff,
            severity,
            hint: detail.to_string(),
        });
    }

    if snapshot.single_channel_ram {
        findings.push(ConflictFinding {
            code: ConflictCode::SingleChannelRam,
            severity: ConflictSeverity::Warn,
            hint: "Single-channel RAM detected; limits memory bandwidth and 1% lows (hardware upgrade required).".to_string(),
        });
    }

    if snapshot.pagefile_disabled {
        findings.push(ConflictFinding {
            code: ConflictCode::PagefileDisabled,
            severity: ConflictSeverity::Warn,
            hint: "OS pagefile is disabled; can cause crashes or VRAM paging stalls in modern titles.".to_string(),
        });
    }

    if let Some(cap_gb) = snapshot.nvidia_shader_cache_gb
        && cap_gb < 16
    {
        findings.push(ConflictFinding {
            code: ConflictCode::ShaderCacheCapLow,
            severity: ConflictSeverity::Warn,
            hint: format!(
                "NVIDIA shader cache cap is {cap_gb} GB (<16 GB); raise it in driver settings to reduce recompilation stutters."
            ),
        });
    }

    if snapshot.dlss_fg_requested && snapshot.hags_enabled == Some(false) {
        findings.push(ConflictFinding {
            code: ConflictCode::HagsOffForDlssFg,
            severity: ConflictSeverity::Warn,
            hint: "Hardware-Accelerated GPU Scheduling (HAGS) is OFF, which is required for DLSS Frame Generation (manual Windows toggle).".to_string(),
        });
    }

    if snapshot.macos_low_power_mode_on_ac {
        findings.push(ConflictFinding {
            code: ConflictCode::MacosLowPowerModeOnAc,
            severity: ConflictSeverity::Warn,
            hint: "macOS Low Power Mode is enabled while on AC power; disable it in System Settings for full clocks.".to_string(),
        });
    }

    if snapshot.hybrid_laptop && snapshot.game_running_on_igpu {
        findings.push(ConflictFinding {
            code: ConflictCode::HybridLaptopIgpuMisroute,
            severity: ConflictSeverity::Critical,
            hint: "Hybrid laptop game is running on the integrated GPU instead of the discrete GPU. Set High Performance GPU preference.".to_string(),
        });
    }

    if snapshot.is_rtx_20_or_30 && snapshot.dlss_45_requested {
        findings.push(ConflictFinding {
            code: ConflictCode::Rtx20Or30Dlss45ModelK,
            severity: ConflictSeverity::Info,
            hint: "RTX 20/30 lacks native FP8; recommend DLSS 4 Model K over DLSS 4.5 to avoid the ~12% non-FP8 performance tax.".to_string(),
        });
    }

    findings
}

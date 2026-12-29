// SPDX-License-Identifier: Apache-2.0

//! Pure, side-effect-free session planner enforcing the 4-tier fail-closed anti-cheat gate.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::types::{
    AntiCheatAssessment, AntiCheatStatus, CapabilityTier, DriverState, GameProfile,
    HostCapabilities, HostDaemonState, IoPrioLevel, OsKind, OverlayMode, SafetyClassification,
    SettingTarget,
};

/// Input bundle for [`plan_session`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanInput {
    pub profile: GameProfile,
    pub caps: HostCapabilities,
    /// Passive static anti-cheat assessment only (zero runtime probing).
    pub anti_cheat: AntiCheatAssessment,
    pub host_daemons: HostDaemonState,
    pub driver_state: DriverState,
    /// When `true`, session-scoped Tier 1 OS changes are disallowed (no resident owner).
    #[serde(default)]
    pub apply_and_exit: bool,
    /// Optional resolved process executable path for Windows GPU preference.
    #[serde(default)]
    pub resolved_exe_path: Option<PathBuf>,
}

/// Single declarative mutation proposed by [`plan_session`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedAction {
    pub tier: CapabilityTier,
    pub target: SettingTarget,
    pub rationale: String,
    pub requires_elevated_broker: bool,
}

/// Structured explanation for a skipped setting or planner warning.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanDecisionNote {
    pub code: String,
    pub message: String,
}

/// Pure output of [`plan_session`].
///
/// Invariant: every item in `actions` satisfies `action.tier <= effective_tier`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OptimizationPlan {
    pub effective_tier: CapabilityTier,
    pub tier3_hard_blocked: bool,
    pub coexist_advisory_only: bool,
    /// Conditional Tier 2 external/compositor overlay allowed alongside `effective_tier`.
    pub allowed_overlay: OverlayMode,
    pub actions: Vec<PlannedAction>,
    pub skipped: Vec<PlanDecisionNote>,
    pub warnings: Vec<PlanDecisionNote>,
}

/// Maps `LinuxSplitLockMitigate(disable_mitigation)` to the exact Linux sysctl string.
///
/// `true` writes `"0"` (disable split-lock mitigation for gaming).
/// `false` writes `"1"` (keep mitigation enabled).
/// Never echoes the initial sysctl value.
pub const fn split_lock_sysctl_value(disable_mitigation: bool) -> &'static str {
    if disable_mitigation { "0" } else { "1" }
}

/// Parses `"unchanged"` or `"best_effort:0..=7"` into `Option<Option<IoPrioLevel>>`.
/// Returns `Ok(None)` when `"unchanged"` (leave untouched), `Ok(Some(Some(level)))` when valid,
/// or `Err(...)` for invalid strings.
pub fn parse_linux_io_priority(raw: &str) -> Result<Option<IoPrioLevel>, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("unchanged") {
        return Ok(None);
    }
    if trimmed.eq_ignore_ascii_case("idle") {
        return Ok(Some(IoPrioLevel::Idle));
    }
    if let Some(rest) = trimmed.strip_prefix("best_effort:") {
        let level: u8 = rest
            .trim()
            .parse()
            .map_err(|_| format!("invalid linux_io_priority level: {raw}"))?;
        let ioprio = IoPrioLevel::best_effort(level)
            .ok_or_else(|| format!("best_effort level out of range (0..=7): {level}"))?;
        return Ok(Some(ioprio));
    }
    Err(format!("unsupported linux_io_priority value: {raw}"))
}

/// Computes a safe, deterministic, fail-closed optimization plan with zero OS side effects.
pub fn plan_session(input: &PlanInput) -> OptimizationPlan {
    let mut skipped = Vec::new();
    let mut warnings = Vec::new();
    let mut actions = Vec::new();

    let requested = input.profile.safety.max_tier.min(input.caps.max_os_tier);
    let known_ac_match = matches!(input.anti_cheat.status, AntiCheatStatus::Detected { .. });
    let is_unknown_status = matches!(input.anti_cheat.status, AntiCheatStatus::Unknown);
    let profile_marks_offline_sp =
        input.profile.safety.classification == SafetyClassification::OfflineSinglePlayer;
    let user_marked_offline_sp = input.anti_cheat.offline_sp_user_override;
    let profile_protected_or_online = matches!(
        input.profile.safety.classification,
        SafetyClassification::Protected | SafetyClassification::OnlineUnknown
    );

    let explicitly_offline_sp = profile_marks_offline_sp || user_marked_offline_sp;

    // Fail-closed anti-cheat gate:
    // - Known AC match ALWAYS hard-blocks Tier 3 and caps OS mutations at Tier 1,
    //   even if the user manually toggled Offline SP.
    // - Unknown status (without explicit Offline SP assertion) caps at Tier 1 & blocks Tier 3.
    // - Tier 3 always requires explicit Offline SP classification or user assertion.
    let (effective_tier, tier3_hard_blocked) = if known_ac_match {
        if user_marked_offline_sp {
            warnings.push(PlanDecisionNote {
                code: "ac_override_rejected".to_string(),
                message: "Known anti-cheat match overrides manual Offline SP toggle; Tier 3 remains hard-blocked.".to_string(),
            });
        }
        (
            requested.min(CapabilityTier::Tier1OsSchedulerPower),
            true,
        )
    } else if profile_protected_or_online {
        (
            requested.min(CapabilityTier::Tier1OsSchedulerPower),
            true,
        )
    } else if is_unknown_status && !explicitly_offline_sp {
        warnings.push(PlanDecisionNote {
            code: "unknown_ac_fail_closed".to_string(),
            message: "Game anti-cheat status is Unknown; fail-closed cap applied at Tier 1 (Tier 3 hard-blocked).".to_string(),
        });
        (
            requested.min(CapabilityTier::Tier1OsSchedulerPower),
            true,
        )
    } else if explicitly_offline_sp
        && input.profile.safety.allow_tier3_ini_edits
        && requested >= CapabilityTier::Tier3OptInGameLayer
    {
        (CapabilityTier::Tier3OptInGameLayer, false)
    } else {
        (
            requested.min(CapabilityTier::Tier2ExternalOverlay),
            !explicitly_offline_sp,
        )
    };

    // Overlay selection: default Off; Tier 2 external/compositor HUD requires
    // `requested >= Tier2ExternalOverlay` plus OS/capability compatibility.
    let allow_tier2_hud = requested >= CapabilityTier::Tier2ExternalOverlay;
    let allowed_overlay = match input.profile.overlay.mode {
        OverlayMode::Off => OverlayMode::Off,
        OverlayMode::Tier2External => {
            if !allow_tier2_hud {
                skipped.push(PlanDecisionNote {
                    code: "overlay_tier_capped".to_string(),
                    message: "Tier 2 external overlay skipped: max_tier/os_tier below Tier 2."
                        .to_string(),
                });
                OverlayMode::Off
            } else if input.caps.os != OsKind::Windows {
                skipped.push(PlanDecisionNote {
                    code: "overlay_os_unsupported".to_string(),
                    message: "Tier 2 DirectComposition external overlay requires Windows."
                        .to_string(),
                });
                OverlayMode::Off
            } else {
                OverlayMode::Tier2External
            }
        }
        OverlayMode::GamescopeMangoapp => {
            if !allow_tier2_hud {
                skipped.push(PlanDecisionNote {
                    code: "overlay_tier_capped".to_string(),
                    message: "gamescope --mangoapp skipped: max_tier/os_tier below Tier 2."
                        .to_string(),
                });
                OverlayMode::Off
            } else if !matches!(
                input.caps.os,
                OsKind::LinuxMutable | OsKind::LinuxImmutable
            ) || !input.caps.has_gamescope
            {
                skipped.push(PlanDecisionNote {
                    code: "overlay_os_unsupported".to_string(),
                    message: "gamescope --mangoapp requires Linux with gamescope available."
                        .to_string(),
                });
                OverlayMode::Off
            } else {
                OverlayMode::GamescopeMangoapp
            }
        }
        OverlayMode::MetalHud => {
            if !allow_tier2_hud {
                skipped.push(PlanDecisionNote {
                    code: "overlay_tier_capped".to_string(),
                    message: "Metal Performance HUD skipped: max_tier/os_tier below Tier 2."
                        .to_string(),
                });
                OverlayMode::Off
            } else if input.caps.os != OsKind::MacOs {
                skipped.push(PlanDecisionNote {
                    code: "overlay_os_unsupported".to_string(),
                    message: "Metal Performance HUD is only supported on macOS.".to_string(),
                });
                OverlayMode::Off
            } else {
                OverlayMode::MetalHud
            }
        }
        OverlayMode::Tier3ExplicitMangohud => {
            if tier3_hard_blocked || effective_tier < CapabilityTier::Tier3OptInGameLayer {
                skipped.push(PlanDecisionNote {
                    code: "tier3_overlay_blocked".to_string(),
                    message: "Explicit Tier 3 MangoHud layer blocked by anti-cheat / tier policy.".to_string(),
                });
                OverlayMode::Off
            } else if !matches!(
                input.caps.os,
                OsKind::LinuxMutable | OsKind::LinuxImmutable
            ) || !input.caps.has_mangohud
            {
                skipped.push(PlanDecisionNote {
                    code: "overlay_os_unsupported".to_string(),
                    message: "Explicit Tier 3 MangoHud requires Linux with MangoHud installed."
                        .to_string(),
                });
                OverlayMode::Off
            } else {
                OverlayMode::Tier3ExplicitMangohud
            }
        }
    };

    // Host coexistence mode (immutable SteamOS Gaming Mode, etc.).
    let coexist_advisory_only = input.caps.os == OsKind::MacOs
        || (input.caps.is_immutable_root && input.host_daemons.steamos_qam_active);
    if coexist_advisory_only {
        warnings.push(PlanDecisionNote {
            code: "coexist_advisory_mode".to_string(),
            message: "Coexist/Advisory mode active: yielding TDP/clock/gamescope controls to host OS daemon.".to_string(),
        });
    }

    if input.driver_state.pinned_hash_mismatch {
        warnings.push(PlanDecisionNote {
            code: "driver_hash_changed".to_string(),
            message: "GPU driver version/hash changed since profile was saved; re-verify settings.".to_string(),
        });
    }

    if input.driver_state.smooth_motion_active || input.driver_state.afmf_active {
        warnings.push(PlanDecisionNote {
            code: "driver_fg_active".to_string(),
            message: "Driver-level frame generation active; PresentMon FPS reflects Base/Native Present FPS only.".to_string(),
        });
    }

    let power_cfg = &input.profile.power_and_scheduler;
    let can_mutate_tier1 = effective_tier >= CapabilityTier::Tier1OsSchedulerPower;

    let push_action = |actions: &mut Vec<PlannedAction>,
                       skipped: &mut Vec<PlanDecisionNote>,
                       tier: CapabilityTier,
                       target: SettingTarget,
                       rationale: &str,
                       elevated: bool| {
        if tier > effective_tier {
            skipped.push(PlanDecisionNote {
                code: "tier_capped".to_string(),
                message: format!(
                    "Skipped {rationale}: requires {tier:?} > effective {effective_tier:?}."
                ),
            });
            return;
        }
        if input.apply_and_exit && target.is_session_scoped() {
            skipped.push(PlanDecisionNote {
                code: "apply_and_exit_blocks_session_tier1".to_string(),
                message: format!(
                    "Skipped {rationale}: session-scoped Tier 1 OS changes are blocked in Apply & Exit mode."
                ),
            });
            return;
        }
        actions.push(PlannedAction {
            tier,
            target,
            rationale: rationale.to_string(),
            requires_elevated_broker: elevated,
        });
    };

    if can_mutate_tier1 {
        match input.caps.os {
            OsKind::Windows => {
                // Windows GPU preference (persistent, user-scoped registry key).
                if let Some(exe_path) = input.resolved_exe_path.clone().or_else(|| {
                    input
                        .profile
                        .r#match
                        .exe_path_suffixes
                        .first()
                        .map(PathBuf::from)
                }) {
                    push_action(
                        &mut actions,
                        &mut skipped,
                        CapabilityTier::Tier1OsSchedulerPower,
                        SettingTarget::WindowsGpuPreference {
                            exe_path,
                            pref: power_cfg.gpu_preference,
                        },
                        "Windows UserGpuPreferences route",
                        false,
                    );
                }

                // Windows power plan with battery & dual-CCD X3D guards.
                match power_cfg.windows_power_plan.as_str() {
                    "keep" | "" => {}
                    "balanced" => {
                        push_action(
                            &mut actions,
                            &mut skipped,
                            CapabilityTier::Tier1OsSchedulerPower,
                            SettingTarget::PowerSchemeGuid(
                                "381b4222-f694-41f0-9685-ff5bb260df2e".to_string(),
                            ),
                            "Windows Balanced power scheme",
                            false,
                        );
                    }
                    "high_performance" => {
                        if input.caps.on_battery {
                            skipped.push(PlanDecisionNote {
                                code: "battery_power_plan_guard".to_string(),
                                message: "Skipped High Performance power plan while on battery.".to_string(),
                            });
                        } else if input.caps.cpu.is_dual_ccd_x3d {
                            skipped.push(PlanDecisionNote {
                                code: "x3d_dual_ccd_guard".to_string(),
                                message: "Skipped High Performance power plan on dual-CCD X3D CPU (use Balanced for proper CCD parking).".to_string(),
                            });
                        } else {
                            push_action(
                                &mut actions,
                                &mut skipped,
                                CapabilityTier::Tier1OsSchedulerPower,
                                SettingTarget::PowerSchemeGuid(
                                    "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c".to_string(),
                                ),
                                "Windows High Performance power scheme",
                                false,
                            );
                        }
                    }
                    other => {
                        warnings.push(PlanDecisionNote {
                            code: "unknown_power_plan".to_string(),
                            message: format!("Ignored unrecognized windows_power_plan '{other}'."),
                        });
                    }
                }
            }
            OsKind::LinuxMutable | OsKind::LinuxImmutable => {
                let is_immutable =
                    input.caps.is_immutable_root || input.caps.os == OsKind::LinuxImmutable;

                if is_immutable {
                    // Never write /usr or root sysctl/broker paths on immutable OS.
                    if power_cfg.linux_disable_split_lock {
                        skipped.push(PlanDecisionNote {
                            code: "immutable_root_skip".to_string(),
                            message: "Skipped split_lock_mitigate write on immutable root OS."
                                .to_string(),
                        });
                    }
                    if power_cfg.linux_platform_profile != "auto"
                        && !power_cfg.linux_platform_profile.is_empty()
                    {
                        skipped.push(PlanDecisionNote {
                            code: "immutable_root_skip".to_string(),
                            message: "Skipped platform_profile mutation on immutable root OS (managed by host QAM)."
                                .to_string(),
                        });
                    }
                } else {
                    // GameMode ordering lesson: apply platform_profile BEFORE CPU governor.
                    if power_cfg.linux_platform_profile != "auto"
                        && !power_cfg.linux_platform_profile.is_empty()
                    {
                        if input.host_daemons.power_profiles_daemon
                            || input.host_daemons.tuned_active
                        {
                            warnings.push(PlanDecisionNote {
                                code: "host_power_daemon_overlap".to_string(),
                                message: "Host power-profiles-daemon/tuned active; coordinate profile changes to avoid fighting.".to_string(),
                            });
                        }
                        if input.caps.on_battery
                            && power_cfg.linux_platform_profile == "performance"
                        {
                            skipped.push(PlanDecisionNote {
                                code: "battery_profile_guard".to_string(),
                                message: "Skipped performance platform_profile while on battery."
                                    .to_string(),
                            });
                        } else {
                            push_action(
                                &mut actions,
                                &mut skipped,
                                CapabilityTier::Tier1OsSchedulerPower,
                                SettingTarget::LinuxPlatformProfile(
                                    power_cfg.linux_platform_profile.clone(),
                                ),
                                "Linux ACPI platform_profile (before governor)",
                                true,
                            );
                        }
                    }

                    // Split-lock mitigation: true maps strictly to writing "0".
                    if power_cfg.linux_disable_split_lock {
                        let _sysctl_val = split_lock_sysctl_value(true);
                        push_action(
                            &mut actions,
                            &mut skipped,
                            CapabilityTier::Tier1OsSchedulerPower,
                            SettingTarget::LinuxSplitLockMitigate(true),
                            "Linux split_lock_mitigate = 0 (disable mitigation)",
                            true,
                        );
                    }
                }

                // I/O priority: leave untouched when "unchanged" (never clamp -2 to 0).
                match parse_linux_io_priority(&power_cfg.linux_io_priority) {
                    Ok(None) => {}
                    Ok(Some(level)) => {
                        push_action(
                            &mut actions,
                            &mut skipped,
                            CapabilityTier::Tier1OsSchedulerPower,
                            SettingTarget::LinuxIoPriority(Some(level)),
                            "Linux typed ioprio adjustment",
                            false,
                        );
                    }
                    Err(err) => {
                        warnings.push(PlanDecisionNote {
                            code: "invalid_linux_io_priority".to_string(),
                            message: err,
                        });
                    }
                }
            }
            OsKind::MacOs => {
                // Honest read-only scope: macOS avoids fake OS boosters.
            }
        }

        // Optional GPU power limit clamp (strictly opt-in via elevated broker, not on immutable/battery).
        if power_cfg.gpu_power_limit_mw > 0 {
            if input.caps.is_immutable_root || input.caps.os == OsKind::LinuxImmutable {
                skipped.push(PlanDecisionNote {
                    code: "immutable_root_skip".to_string(),
                    message: "Skipped GPU power limit clamp on immutable root OS.".to_string(),
                });
            } else if input.caps.on_battery {
                skipped.push(PlanDecisionNote {
                    code: "battery_tdp_guard".to_string(),
                    message: "Skipped GPU power limit clamp while on battery.".to_string(),
                });
            } else if !input.caps.elevated_broker_available {
                skipped.push(PlanDecisionNote {
                    code: "broker_unavailable".to_string(),
                    message: "Skipped GPU power limit clamp: elevated broker unavailable."
                        .to_string(),
                });
            } else if let (Some(pci_bdf), Some(driver_hash)) = (
                input.driver_state.active_gpu_pci_bdf.clone(),
                input.driver_state.driver_hash.clone(),
            ) {
                push_action(
                    &mut actions,
                    &mut skipped,
                    CapabilityTier::Tier1OsSchedulerPower,
                    SettingTarget::GpuPowerLimitMw {
                        pci_bdf,
                        driver_hash,
                        limit_mw: power_cfg.gpu_power_limit_mw,
                    },
                    "Bounded VBIOS GPU power limit clamp",
                    true,
                );
            } else {
                skipped.push(PlanDecisionNote {
                    code: "missing_gpu_identity".to_string(),
                    message: "Skipped GPU power limit clamp: active GPU BDF/driver hash missing."
                        .to_string(),
                });
            }
        }
    }

    // Hard defensive invariant: never emit any action exceeding effective_tier.
    actions.retain(|a| a.tier <= effective_tier);

    OptimizationPlan {
        effective_tier,
        tier3_hard_blocked,
        coexist_advisory_only,
        allowed_overlay,
        actions,
        skipped,
        warnings,
    }
}

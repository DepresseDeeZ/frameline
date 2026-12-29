// SPDX-License-Identifier: Apache-2.0

//! Human-readable, zero-hype table formatters and JSON serialization helpers.

use std::fmt::Write as _;

use frameline_core::conflicts::{ConflictFinding, ConflictSeverity};
use frameline_core::ipc::{AppliedEntry, IpcResponseBody, SkippedEntry};
use frameline_core::pcie::{DualGpuFeasibility, DualGpuLinkRequest, PcieVerdict};
use frameline_core::planner::OptimizationPlan;
use frameline_core::stats::{
    BenchmarkStats, ComparisonVerdict, FgColumnSummary, LatencySource, PairedComparisonReport,
    RawAndFiltered,
};
use frameline_core::types::{
    CapabilityTier, GameProfile, IoPrioLevel, OverlayMode, SettingKey, SettingTarget, SettingValue,
};
use serde::Serialize;

use crate::client::CliError;
use crate::selftest::SelfTestReport;
use crate::validate::ProfileValidationReport;

/// Serializes any value as pretty JSON.
pub fn format_json<T: Serialize>(value: &T) -> Result<String, CliError> {
    Ok(serde_json::to_string_pretty(value)?)
}

/// Formats a [`CapabilityTier`] label.
pub const fn tier_label(tier: CapabilityTier) -> &'static str {
    tier.as_str()
}

/// Formats a [`ConflictSeverity`] label.
pub const fn severity_label(sev: ConflictSeverity) -> &'static str {
    match sev {
        ConflictSeverity::Info => "INFO",
        ConflictSeverity::Warn => "WARN",
        ConflictSeverity::Critical => "CRITICAL",
    }
}

/// Formats an [`OverlayMode`] label.
pub const fn overlay_label(mode: OverlayMode) -> &'static str {
    match mode {
        OverlayMode::Off => "off",
        OverlayMode::Tier2External => "tier2_external",
        OverlayMode::GamescopeMangoapp => "gamescope_mangoapp",
        OverlayMode::MetalHud => "metal_hud",
        OverlayMode::Tier3ExplicitMangohud => "tier3_explicit_mangohud",
    }
}

/// Formats a [`PcieVerdict`] label.
pub const fn pcie_verdict_label(verdict: PcieVerdict) -> &'static str {
    match verdict {
        PcieVerdict::Ok => "OK",
        PcieVerdict::SaturationWarning => "SATURATION WARNING (Estimate)",
        PcieVerdict::HardOverflow => "HARD OVERFLOW",
        PcieVerdict::InvalidInput => "INVALID INPUT",
    }
}

/// Formats a [`LatencySource`] label distinguishing software vs hardware measurements.
pub const fn latency_source_label(source: LatencySource) -> &'static str {
    match source {
        LatencySource::SoftwarePclPresentMon => "software (PCL/PresentMon)",
        LatencySource::HardwarePhotodiodeReflexAnalyzer => "hardware (photodiode/Reflex Analyzer)",
        LatencySource::Unavailable => "unavailable",
    }
}

/// Formats a [`ComparisonVerdict`] label conservatively.
pub const fn comparison_verdict_label(verdict: ComparisonVerdict) -> &'static str {
    match verdict {
        ComparisonVerdict::Tie => "Tie (< +/-2% or 95% CI crosses 0)",
        ComparisonVerdict::Minor => "Minor (+2% to +5%)",
        ComparisonVerdict::Verified => "Verified (>= +5%, 95% CI > 0, N >= 5)",
        ComparisonVerdict::MixedTradeOff => "Mixed/Trade-off (1% low drop or added latency)",
    }
}

/// Formats an exhaustive human-readable description of a [`SettingKey`].
pub fn format_setting_key(key: &SettingKey) -> String {
    match key {
        SettingKey::PowerSchemeGuid => "power_scheme_guid".to_string(),
        SettingKey::LinuxPlatformProfile => "linux_platform_profile".to_string(),
        SettingKey::LinuxCpuGovernor => "linux_cpu_governor".to_string(),
        SettingKey::LinuxSplitLockMitigate => "linux_split_lock_mitigate".to_string(),
        SettingKey::LinuxIoPriority { pid, start_time_ns } => {
            format!("linux_io_priority(pid={pid}, start={start_time_ns})")
        }
        SettingKey::ProcessPriority { pid, start_time_ns } => {
            format!("process_priority(pid={pid}, start={start_time_ns})")
        }
        SettingKey::ProcessCpuSets { pid, start_time_ns } => {
            format!("process_cpu_sets(pid={pid}, start={start_time_ns})")
        }
        SettingKey::BackgroundEcoQos { pid, start_time_ns } => {
            format!("background_eco_qos(pid={pid}, start={start_time_ns})")
        }
        SettingKey::GpuPowerLimitMw {
            pci_bdf,
            driver_hash,
        } => format!("gpu_power_limit_mw(bdf={pci_bdf}, drv={driver_hash})"),
        SettingKey::WindowsGpuPreference { exe_path } => {
            format!("windows_gpu_preference({})", exe_path.display())
        }
        SettingKey::MacDisplayMode { display_id } => format!("mac_display_mode(id={display_id})"),
        SettingKey::ManagedFile { path } => format!("managed_file({})", path.display()),
    }
}

/// Formats an exhaustive human-readable description of a [`SettingValue`].
pub fn format_setting_value(value: &SettingValue) -> String {
    match value {
        SettingValue::PowerSchemeGuid(g) => g.clone(),
        SettingValue::LinuxPlatformProfile(p) => p.clone(),
        SettingValue::LinuxCpuGovernor(g) => g.clone(),
        SettingValue::LinuxSplitLockMitigateDisabled(disabled) => {
            if *disabled {
                "disabled (sysctl=0)".to_string()
            } else {
                "enabled (sysctl=1)".to_string()
            }
        }
        SettingValue::LinuxIoPriority(None) => "unchanged".to_string(),
        SettingValue::LinuxIoPriority(Some(IoPrioLevel::Idle)) => "idle".to_string(),
        SettingValue::LinuxIoPriority(Some(IoPrioLevel::BestEffort(lvl))) => {
            format!("best_effort:{lvl}")
        }
        SettingValue::ProcessPriority(class) => format!("{class:?}"),
        SettingValue::ProcessCpuSets(ids) => format!("{ids:?}"),
        SettingValue::BackgroundEcoQos(enabled) => format!("eco_qos={enabled}"),
        SettingValue::GpuPowerLimitMw(mw) => format!("{mw} mW"),
        SettingValue::WindowsGpuPreference(pref) => format!("{pref:?}"),
        SettingValue::MacDisplayMode(tok) => tok.clone(),
        SettingValue::FileSha256(bytes) => {
            let mut hex = String::with_capacity(16);
            for b in bytes.iter().take(8) {
                let _ = write!(hex, "{b:02x}");
            }
            format!("sha256:{hex}...")
        }
    }
}

/// Formats an exhaustive human-readable description of a [`SettingTarget`].
pub fn format_setting_target(target: &SettingTarget) -> String {
    match target {
        SettingTarget::PowerSchemeGuid(g) => format!("power_scheme_guid -> {g}"),
        SettingTarget::LinuxPlatformProfile(p) => format!("linux_platform_profile -> {p}"),
        SettingTarget::LinuxCpuGovernor(g) => format!("linux_cpu_governor -> {g}"),
        SettingTarget::LinuxSplitLockMitigate(disable) => {
            let sysctl = if *disable { "0" } else { "1" };
            format!("linux_split_lock_mitigate -> {sysctl}")
        }
        SettingTarget::LinuxIoPriority(None) => "linux_io_priority -> unchanged".to_string(),
        SettingTarget::LinuxIoPriority(Some(IoPrioLevel::Idle)) => {
            "linux_io_priority -> idle".to_string()
        }
        SettingTarget::LinuxIoPriority(Some(IoPrioLevel::BestEffort(lvl))) => {
            format!("linux_io_priority -> best_effort:{lvl}")
        }
        SettingTarget::ProcessPriority {
            pid,
            start_time_ns,
            class,
        } => format!("process_priority(pid={pid}, start={start_time_ns}) -> {class:?}"),
        SettingTarget::ProcessCpuSets {
            pid,
            start_time_ns,
            set_ids,
        } => format!("process_cpu_sets(pid={pid}, start={start_time_ns}) -> {set_ids:?}"),
        SettingTarget::BackgroundEcoQos {
            pid,
            start_time_ns,
            enabled,
        } => format!("background_eco_qos(pid={pid}, start={start_time_ns}) -> {enabled}"),
        SettingTarget::GpuPowerLimitMw {
            pci_bdf,
            driver_hash,
            limit_mw,
        } => format!("gpu_power_limit_mw(bdf={pci_bdf}, drv={driver_hash}) -> {limit_mw} mW"),
        SettingTarget::WindowsGpuPreference { exe_path, pref } => {
            format!("windows_gpu_preference({}) -> {pref:?}", exe_path.display())
        }
        SettingTarget::MacDisplayMode {
            display_id,
            mode_token,
        } => format!("mac_display_mode(id={display_id}) -> {mode_token}"),
        SettingTarget::ManagedFileReplace { path, .. } => {
            format!("managed_file_replace({})", path.display())
        }
    }
}

/// Formats `frameline status`, including the 4-axis Linux distro fingerprint when returned.
pub fn format_status(body: &IpcResponseBody) -> String {
    match body {
        IpcResponseBody::Error { code, message } => format!("Error [{code}]: {message}"),
        IpcResponseBody::Ok {
            session_id,
            effective_tier,
            applied,
            skipped,
            conflicts,
            payload,
            ..
        } => {
            let mut out = String::new();
            let _ = writeln!(out, "Frameline Status");
            let _ = writeln!(out, "----------------");
            let _ = writeln!(
                out,
                "Active Session : {}",
                session_id
                    .as_ref()
                    .map(|s| s.as_str())
                    .unwrap_or("none")
            );
            let _ = writeln!(
                out,
                "Effective Tier : {}",
                effective_tier
                    .map(tier_label)
                    .unwrap_or("unknown")
            );
            let _ = writeln!(out, "Applied Edits  : {}", applied.len());
            let _ = writeln!(out, "Skipped Items  : {}", skipped.len());
            let _ = writeln!(out, "Active Alerts  : {}", conflicts.len());

            if let Some(val) = payload {
                if let Some(fp) = val.get("distro_fingerprint") {
                    let _ = writeln!(out, "\nLinux Distro Fingerprint (4-axis):");
                    if let Some(obj) = fp.as_object() {
                        for (k, v) in obj {
                            let display_v = v
                                .as_str()
                                .map(str::to_string)
                                .unwrap_or_else(|| v.to_string());
                            let _ = writeln!(out, "  {k:<24}: {display_v}");
                        }
                    } else {
                        let _ = writeln!(out, "  {fp}");
                    }
                }
                for key in [
                    "os",
                    "daemon_version",
                    "coexist_advisory_only",
                    "idle_disk_writes_bps",
                    "active_profile_id",
                    "metrics_subscribed",
                ] {
                    if let Some(v) = val.get(key) {
                        let display_v = v
                            .as_str()
                            .map(str::to_string)
                            .unwrap_or_else(|| v.to_string());
                        let _ = writeln!(out, "{key:<15}: {display_v}");
                    }
                }
            }
            if !conflicts.is_empty() {
                let _ = writeln!(out);
                out.push_str(&format_conflicts(conflicts));
            }
            out.trim_end().to_string()
        }
    }
}

/// Formats a planned optimization session (`start --dry-run` or `start`).
pub fn format_plan(plan: &OptimizationPlan, heading: &str) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "{heading}");
    let _ = writeln!(out, "{}", "-".repeat(heading.len()));
    let _ = writeln!(out, "Effective Tier       : {}", tier_label(plan.effective_tier));
    let _ = writeln!(
        out,
        "Tier 3 Hard-Blocked  : {}",
        if plan.tier3_hard_blocked { "yes" } else { "no" }
    );
    let _ = writeln!(
        out,
        "Coexist/Advisory Only: {}",
        if plan.coexist_advisory_only {
            "yes"
        } else {
            "no"
        }
    );
    let _ = writeln!(out, "Allowed Overlay      : {}", overlay_label(plan.allowed_overlay));

    let _ = writeln!(out, "\nPlanned Actions ({}):", plan.actions.len());
    if plan.actions.is_empty() {
        let _ = writeln!(out, "  (none)");
    } else {
        for act in &plan.actions {
            let elev = if act.requires_elevated_broker {
                " [broker]"
            } else {
                ""
            };
            let _ = writeln!(
                out,
                "  - [{}]{elev} {} ({})",
                tier_label(act.tier),
                format_setting_target(&act.target),
                act.rationale
            );
        }
    }

    if !plan.skipped.is_empty() {
        let _ = writeln!(out, "\nSkipped ({}):", plan.skipped.len());
        for note in &plan.skipped {
            let _ = writeln!(out, "  - [{}] {}", note.code, note.message);
        }
    }
    if !plan.warnings.is_empty() {
        let _ = writeln!(out, "\nWarnings ({}):", plan.warnings.len());
        for note in &plan.warnings {
            let _ = writeln!(out, "  - [{}] {}", note.code, note.message);
        }
    }
    let _ = writeln!(
        out,
        "\nDisclosure: No third-party tool can guarantee 0% anti-cheat ban risk; Frameline stays fail-closed in user mode."
    );
    out.trim_end().to_string()
}

/// Formats applied entries and skipped items (`diff`, `start`, `stop`, `revert --all`).
pub fn format_changes(
    heading: &str,
    applied: &[AppliedEntry],
    skipped: &[SkippedEntry],
) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "{heading}");
    let _ = writeln!(out, "{}", "-".repeat(heading.len()));

    if applied.is_empty() {
        let _ = writeln!(out, "Applied Changes: (none)");
    } else {
        let _ = writeln!(out, "{:<40} | {:<24} | Current", "Key", "Previous");
        let _ = writeln!(out, "{:-<40}-+-{:-<24}-+-{:-<24}", "", "", "");
        for entry in applied {
            let prev = entry
                .from
                .as_ref()
                .map(format_setting_value)
                .unwrap_or_else(|| "<unset>".to_string());
            let _ = writeln!(
                out,
                "{:<40} | {:<24} | {}",
                format_setting_key(&entry.key),
                prev,
                format_setting_value(&entry.to)
            );
        }
    }

    if !skipped.is_empty() {
        let _ = writeln!(out, "\nSkipped / Drifted ({}):", skipped.len());
        for s in skipped {
            let _ = writeln!(out, "  - {}: {}", s.key, s.reason);
        }
    }
    out.trim_end().to_string()
}

/// Formats a session response (`start`, `stop`, `revert`, `diff`).
pub fn format_session_response(body: &IpcResponseBody, heading: &str) -> String {
    match body {
        IpcResponseBody::Error { code, message } => format!("Error [{code}]: {message}"),
        IpcResponseBody::Ok {
            session_id,
            effective_tier,
            applied,
            skipped,
            conflicts,
            plan,
            ..
        } => {
            let mut parts = Vec::new();
            let mut header = String::new();
            if let Some(sid) = session_id {
                let _ = writeln!(header, "Session ID     : {}", sid.as_str());
            }
            if let Some(tier) = effective_tier {
                let _ = writeln!(header, "Effective Tier : {}", tier_label(*tier));
            }
            if !header.is_empty() {
                parts.push(header.trim_end().to_string());
            }
            if let Some(p) = plan {
                parts.push(format_plan(p, heading));
            }
            if !applied.is_empty() || !skipped.is_empty() || plan.is_none() {
                parts.push(format_changes(heading, applied, skipped));
            }
            if !conflicts.is_empty() {
                parts.push(format_conflicts(conflicts));
            }
            parts.join("\n\n")
        }
    }
}

/// Formats read-only conflict audit findings.
pub fn format_conflicts(findings: &[ConflictFinding]) -> String {
    if findings.is_empty() {
        return "Conflict Audit: No conflicts detected.".to_string();
    }
    let mut out = String::new();
    let _ = writeln!(out, "Conflict Audit ({} finding(s))", findings.len());
    let _ = writeln!(out, "{:<8} | {:<28} | Guidance", "Severity", "Code");
    let _ = writeln!(out, "{:-<8}-+-{:-<28}-+-{:-<40}", "", "", "");
    for f in findings {
        let _ = writeln!(
            out,
            "{:<8} | {:<28} | {}",
            severity_label(f.severity),
            format!("{:?}", f.code),
            f.hint
        );
    }
    out.trim_end().to_string()
}

/// Formats dual-GPU PCIe bandwidth feasibility with explicit **Estimate** labeling on `warn_ratio`.
pub fn format_dual_gpu(req: &DualGpuLinkRequest, report: &DualGpuFeasibility) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "Dual-GPU PCIe Link Feasibility");
    let _ = writeln!(out, "------------------------------");
    let _ = writeln!(
        out,
        "Link           : PCIe Gen{} x{}",
        req.pcie_gen, req.lane_width
    );
    let _ = writeln!(
        out,
        "Frame          : {}x{} @ {} B/px ({:.2} MiB / {} bytes)",
        req.width_px,
        req.height_px,
        req.bytes_per_pixel,
        report.frame_bytes as f64 / (1024.0 * 1024.0),
        report.frame_bytes
    );
    let _ = writeln!(out, "Base FPS       : {:.2} FPS", req.base_fps);
    let _ = writeln!(out, "Frame Budget   : {:.2} ms", report.frame_budget_ms);
    let _ = writeln!(out, "Required Rate  : {:.2} GB/s (decimal 10^9 B/s)", report.required_gbps);
    let _ = writeln!(out, "Raw Link Rate  : {:.2} GB/s (post line-encoding)", report.raw_link_gbps);
    let _ = writeln!(
        out,
        "Effective DMA  : {:.2} GB/s (~88% payload Estimate)",
        report.effective_link_gbps
    );
    let _ = writeln!(out, "Serialization  : {:.2} ms / frame", report.serialization_ms);
    let _ = writeln!(
        out,
        "Warn Ratio     : {:.2} (Estimate — configurable heuristic, not a vendor limit)",
        report.warn_ratio
    );
    let _ = writeln!(out, "Verdict        : {}", pcie_verdict_label(report.verdict));

    if !report.notes.is_empty() {
        let _ = writeln!(out, "\nNotes:");
        for note in &report.notes {
            let _ = writeln!(out, "  - {note}");
        }
    }
    out.trim_end().to_string()
}

/// Formats the mandatory 3-column Frame Generation summary.
///
/// Columns are kept strictly separate:
/// 1. **Base/Rendered FPS**
/// 2. **Displayed FPS**
/// 3. **End-to-End Input Latency ms** (labeled software vs hardware)
pub fn format_fg_columns(summary: &FgColumnSummary) -> String {
    let latency_cell = match summary.end_to_end_latency_ms {
        Some(ms) => format!("{ms:.2} ms [{}]", latency_source_label(summary.latency_source)),
        None => format!("N/A [{}]", latency_source_label(summary.latency_source)),
    };
    let mut out = String::new();
    let _ = writeln!(
        out,
        "{:<18} | {:<14} | End-to-End Input Latency (ms)",
        "Base/Rendered FPS", "Displayed FPS"
    );
    let _ = writeln!(out, "{:-<18}-+-{:-<14}-+-{:-<36}", "", "", "");
    let _ = writeln!(
        out,
        "{:<18.2} | {:<14.2} | {}",
        summary.base_rendered_fps, summary.displayed_fps, latency_cell
    );
    let _ = write!(
        out,
        "Note: Frame interpolation cannot eliminate causal wait floor (Delta L_wait >= T_base) or GPU/VRAM overhead."
    );
    out
}

/// Formats one [`BenchmarkStats`] block.
pub fn format_benchmark_stats(label: &str, stats: &BenchmarkStats) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "{label} (n={})", stats.count);
    let _ = writeln!(
        out,
        "  Harmonic Avg FPS     : {:.2} (mean {:.2} ms)",
        stats.harmonic_avg_fps, stats.mean_frame_ms
    );
    let _ = writeln!(
        out,
        "  R-8 P1 / P0.1 FPS    : {:.2} / {:.2}",
        stats.p1_fps, stats.p0_1_fps
    );
    let _ = writeln!(
        out,
        "  1% / 0.1% Low Avg    : {:.2} / {:.2}",
        stats.low_1pct_avg_fps, stats.low_0_1pct_avg_fps
    );
    let _ = writeln!(
        out,
        "  1% / 0.1% Low Integ. : {:.2} / {:.2}",
        stats.low_1pct_integral_fps, stats.low_0_1pct_integral_fps
    );
    let _ = writeln!(
        out,
        "  Adaptive Stutter     : {} ({:.2}%)",
        stats.adaptive_stutter_count, stats.adaptive_stutter_pct
    );
    let _ = writeln!(
        out,
        "  Fixed >16.67/33.3/50 : {} / {} / {}",
        stats.fixed_gt_16_67, stats.fixed_gt_33_3, stats.fixed_gt_50_0
    );
    let vb = &stats.variance_buckets;
    let _ = write!(
        out,
        "  Delta Buckets (ms)   : <2:{} | 2-4:{} | 4-8:{} | 8-12:{} | >=12:{}",
        vb.lt_2ms, vb.ms_2_to_4, vb.ms_4_to_8, vb.ms_8_to_12, vb.ge_12ms
    );
    out
}

/// Formats paired Student-t 95% CI comparison output.
pub fn format_paired_comparison(report: &PairedComparisonReport) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "Paired Student-t 95% CI (N={})", report.n_pairs);
    let _ = writeln!(
        out,
        "  Mean Delta : {:+.2}% +/- {:.2}% (CI [{:+.2}%, {:+.2}%], t={:.3}, sd={:.2}%)",
        report.mean_delta_pct,
        report.ci_half_width_pct,
        report.ci_low_pct,
        report.ci_high_pct,
        report.t_critical,
        report.sample_sd_pct
    );
    let _ = write!(
        out,
        "  Verdict    : {}",
        comparison_verdict_label(report.verdict)
    );
    out
}

/// Formats raw + filtered benchmark stats side by side.
pub fn format_raw_and_filtered(rf: &RawAndFiltered) -> String {
    format!(
        "{}\n\n{}\n(Outlier filter: {:?}, removed: {})",
        format_benchmark_stats("Raw Frametime Stats", &rf.raw),
        format_benchmark_stats("Filtered Frametime Stats", &rf.filtered),
        rf.filter,
        rf.removed_count
    )
}

/// Formats a `RunBenchmark` daemon response.
pub fn format_benchmark_response(body: &IpcResponseBody) -> String {
    match body {
        IpcResponseBody::Error { code, message } => format!("Error [{code}]: {message}"),
        IpcResponseBody::Ok { payload, .. } => {
            let Some(val) = payload else {
                return "Benchmark completed (no payload returned).".to_string();
            };
            let mut sections = Vec::new();
            if let Some(fg_val) = val.get("fg_summary")
                && let Ok(fg) = serde_json::from_value::<FgColumnSummary>(fg_val.clone())
            {
                sections.push(format_fg_columns(&fg));
            }
            if let Some(rf_val) = val.get("raw_and_filtered")
                && let Ok(rf) = serde_json::from_value::<RawAndFiltered>(rf_val.clone())
            {
                sections.push(format_raw_and_filtered(&rf));
            }
            if let Some(cmp_val) = val.get("paired_comparison")
                && let Ok(cmp) = serde_json::from_value::<PairedComparisonReport>(cmp_val.clone())
            {
                sections.push(format_paired_comparison(&cmp));
            }
            if sections.is_empty() {
                serde_json::to_string_pretty(val).unwrap_or_else(|_| val.to_string())
            } else {
                sections.join("\n\n")
            }
        }
    }
}

/// Formats a list of profiles from `ListProfiles` response payload.
pub fn format_profiles_list(payload: Option<&serde_json::Value>) -> String {
    let Some(val) = payload else {
        return "Profiles: (none)".to_string();
    };
    let arr = val
        .get("profiles")
        .and_then(serde_json::Value::as_array)
        .or_else(|| val.as_array());
    let Some(items) = arr else {
        return serde_json::to_string_pretty(val).unwrap_or_else(|_| val.to_string());
    };
    if items.is_empty() {
        return "Profiles: (none)".to_string();
    }
    let mut out = String::new();
    let _ = writeln!(
        out,
        "{:<24} | {:<28} | {:<20} | Max Tier",
        "ID", "Display Name", "Safety"
    );
    let _ = writeln!(out, "{:-<24}-+-{:-<28}-+-{:-<20}-+-{:-<16}", "", "", "", "");
    for item in items {
        if let Ok(p) = serde_json::from_value::<GameProfile>(item.clone()) {
            let _ = writeln!(
                out,
                "{:<24} | {:<28} | {:<20} | {}",
                p.id,
                p.display_name,
                format!("{:?}", p.safety.classification),
                tier_label(p.safety.max_tier)
            );
        } else {
            let id = item
                .get("id")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("?");
            let name = item
                .get("display_name")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("?");
            let _ = writeln!(out, "{id:<24} | {name:<28} | {:<20} | ?", "unknown");
        }
    }
    out.trim_end().to_string()
}

/// Formats a single profile detail view.
pub fn format_profile_detail(val: &serde_json::Value) -> String {
    if let Ok(p) = serde_json::from_value::<GameProfile>(val.clone()) {
        let mut out = String::new();
        let _ = writeln!(out, "Profile: {} ({})", p.display_name, p.id);
        let _ = writeln!(out, "Schema Version : {}", p.schema_version);
        let _ = writeln!(out, "Classification : {:?}", p.safety.classification);
        let _ = writeln!(out, "Max Tier       : {}", tier_label(p.safety.max_tier));
        let _ = writeln!(out, "Allow Tier3 INI: {}", p.safety.allow_tier3_ini_edits);
        let _ = writeln!(out, "Display Mode   : {:?}", p.display.mode);
        let _ = writeln!(out, "Sharpness (%)  : {}", p.display.sharpness_pct);
        let _ = writeln!(out, "Frame Cap      : {:?} ({:?})", p.frame_cap.strategy, p.frame_cap.target_fps);
        let _ = write!(out, "Overlay Mode   : {}", overlay_label(p.overlay.mode));
        out
    } else {
        serde_json::to_string_pretty(val).unwrap_or_else(|_| val.to_string())
    }
}

/// Formats daemon healthcheck diagnostics.
pub fn format_healthcheck(body: &IpcResponseBody) -> String {
    match body {
        IpcResponseBody::Error { code, message } => format!("UNHEALTHY [{code}]: {message}"),
        IpcResponseBody::Ok {
            effective_tier,
            payload,
            ..
        } => {
            let mut out = String::from("Healthcheck: OK\n");
            if let Some(tier) = effective_tier {
                let _ = writeln!(out, "Effective Tier : {}", tier_label(*tier));
            }
            if let Some(val) = payload {
                if let Some(obj) = val.as_object() {
                    for (k, v) in obj {
                        let dv = v
                            .as_str()
                            .map(str::to_string)
                            .unwrap_or_else(|| v.to_string());
                        let _ = writeln!(out, "{k:<22}: {dv}");
                    }
                } else {
                    let _ = writeln!(out, "{val}");
                }
            }
            out.trim_end().to_string()
        }
    }
}

/// Formats a [`ProfileValidationReport`].
pub fn format_validation_report(report: &ProfileValidationReport) -> String {
    let mut out = String::new();
    let status = if report.valid { "VALID" } else { "INVALID" };
    let _ = writeln!(out, "Profile Validation: {status} ({})", report.path.display());
    if let Some(v) = report.schema_version {
        let _ = writeln!(out, "Schema Version : {v}");
    }
    if let Some(id) = &report.profile_id {
        let _ = writeln!(out, "Profile ID     : {id}");
    }
    for w in &report.warnings {
        let _ = writeln!(out, "  WARN : {w}");
    }
    for e in &report.errors {
        let _ = writeln!(out, "  ERROR: {e}");
    }
    out.trim_end().to_string()
}

/// Formats a [`SelfTestReport`].
pub fn format_selftest_report(report: &SelfTestReport) -> String {
    let mut out = String::new();
    let overall = if report.passed { "PASS" } else { "FAIL" };
    let _ = writeln!(out, "Frameline Self-Test: {overall}");
    let _ = writeln!(out, "{:<6} | {:<28} | Detail", "Result", "Check");
    let _ = writeln!(out, "{:-<6}-+-{:-<28}-+-{:-<40}", "", "", "");
    for c in &report.checks {
        let r = if c.passed { "PASS" } else { "FAIL" };
        let _ = writeln!(out, "{r:<6} | {:<28} | {}", c.name, c.detail);
    }
    let _ = write!(out, "\nNote: {}", report.note);
    out
}

// SPDX-License-Identifier: Apache-2.0

//! Deterministic, zero-LLM pipeline bottleneck classifier.

use serde::{Deserialize, Serialize};

/// Normalized window of telemetry passed to [`classify_bottleneck`].
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct MetricWindow {
    pub frame_count: u64,
    pub mean_frame_ms: f64,
    pub mean_gpu_busy_ms: f64,
    pub mean_cpu_busy_ms: f64,
    pub mean_gpu_wait_ms: f64,
    pub mean_cpu_wait_ms: f64,
    /// Coefficient of variation of frametimes (`stddev / mean`).
    pub frame_ms_cv: f64,
    pub max_single_thread_pct: f64,
    /// Fraction of samples where vendor power-limit flag was asserted (`0.0..=1.0`).
    pub gpu_power_limited_ratio: f64,
    pub thermal_throttling: bool,
    pub vram_used_mb: Option<u64>,
    pub vram_budget_mb: Option<u64>,
    pub shared_gpu_mem_mb: Option<u64>,
    pub hard_page_faults_per_sec: f64,
    pub has_generated_frames: bool,
    pub shader_burst_detected: bool,
}

/// Environment context preventing false classifications (FPS caps, HAGS skew, FG).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CaptureContext {
    pub fps_cap_active: bool,
    pub cap_target_fps: Option<f64>,
    pub vsync_active: bool,
    pub is_windows: bool,
    pub hags_enabled: Option<bool>,
    pub driver_fg_active: bool,
    pub is_dual_ccd_x3d: bool,
}

/// Primary pipeline bottleneck regime.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BottleneckRegime {
    FpsCapped,
    PowerLimited,
    ThermalThrottling,
    GpuBound,
    CpuBound,
    VramOvercommit,
    RamExhaustion,
    ShaderStutter,
    FgActiveLabel,
    Balanced,
}

/// Classifier confidence tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BottleneckConfidence {
    Low,
    Medium,
    High,
}

/// Deterministic diagnosis report emitted by [`classify_bottleneck`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BottleneckReport {
    pub regime: BottleneckRegime,
    pub confidence: BottleneckConfidence,
    pub fg_active_label: bool,
    pub hags_skew_caveat: bool,
    pub evidence_summary: String,
    pub top_hints: Vec<String>,
}

/// Classifies the dominant bottleneck deterministically from pipeline timings.
///
/// Invariants:
/// 1. Active FPS caps / VSync are **always** evaluated before `cpu-bound`.
/// 2. Windows HAGS `msGPUActive` skew caveat is attached whenever `is_windows && hags_enabled == Some(true)`.
/// 3. Active frame generation sets `fg_active_label = true` and warns about Base vs Displayed FPS.
pub fn classify_bottleneck(window: &MetricWindow, ctx: &CaptureContext) -> BottleneckReport {
    let fg_active_label = window.has_generated_frames || ctx.driver_fg_active;
    let hags_skew_caveat = ctx.is_windows && ctx.hags_enabled == Some(true);

    let mean_ms = window.mean_frame_ms.max(0.001);
    let gpu_busy_ratio = (window.mean_gpu_busy_ms / mean_ms).clamp(0.0, 2.0);
    let current_fps = 1000.0 / mean_ms;

    let mut extra_notes = Vec::new();
    if fg_active_label {
        extra_notes.push(
            "Frame generation active: split Base/Rendered FPS, Displayed FPS, and Input Latency."
                .to_string(),
        );
    }
    if hags_skew_caveat {
        extra_notes.push(
            "Windows HAGS enabled: msGPUActive/MsGPUBusy can skew upward under scheduling overlap."
                .to_string(),
        );
    }

    let cap_hit = if ctx.vsync_active {
        true
    } else if ctx.fps_cap_active {
        match ctx.cap_target_fps {
            Some(target) if target > 0.0 => (current_fps - target).abs() / target <= 0.05,
            _ => window.frame_ms_cv < 0.05,
        }
    } else {
        false
    };

    // 1. ALWAYS check active FPS cap / VSync BEFORE cpu-bound.
    if cap_hit && gpu_busy_ratio < 0.85 {
        let mut hints = vec![
            "Limiter or VSync is holding frametime flat; uncap before running throughput A/B tests."
                .to_string(),
        ];
        hints.extend(extra_notes);
        return BottleneckReport {
            regime: BottleneckRegime::FpsCapped,
            confidence: BottleneckConfidence::High,
            fg_active_label,
            hags_skew_caveat,
            evidence_summary: format!(
                "FPS cap/VSync active ({current_fps:.1} FPS) with GPU busy ratio {:.0}%.",
                gpu_busy_ratio * 100.0
            ),
            top_hints: hints,
        };
    }

    // 2. Thermal throttling check.
    if window.thermal_throttling {
        let mut hints =
            vec!["Improve cooling, clean dust, or reduce sustained power target.".to_string()];
        hints.extend(extra_notes);
        return BottleneckReport {
            regime: BottleneckRegime::ThermalThrottling,
            confidence: BottleneckConfidence::High,
            fg_active_label,
            hags_skew_caveat,
            evidence_summary: "Thermal throttling flag asserted during capture window.".to_string(),
            top_hints: hints,
        };
    }

    // 3. Power-limited check (sustained >= 5%; high conf >= 25%).
    if window.gpu_power_limited_ratio >= 0.05 {
        let confidence = if window.gpu_power_limited_ratio >= 0.25 {
            BottleneckConfidence::High
        } else if window.gpu_power_limited_ratio >= 0.10 {
            BottleneckConfidence::Medium
        } else {
            BottleneckConfidence::Low
        };
        let mut hints = vec![
            "GPU hit board power limit; lowering render resolution or shadows reduces power spikes."
                .to_string(),
        ];
        hints.extend(extra_notes);
        return BottleneckReport {
            regime: BottleneckRegime::PowerLimited,
            confidence,
            fg_active_label,
            hags_skew_caveat,
            evidence_summary: format!(
                "GPU power-limit flag asserted in {:.1}% of samples.",
                window.gpu_power_limited_ratio * 100.0
            ),
            top_hints: hints,
        };
    }

    // 4. VRAM overcommit / paging check.
    let vram_near_cap = match (window.vram_used_mb, window.vram_budget_mb) {
        (Some(used), Some(budget)) if budget > 0 => (used as f64 / budget as f64) >= 0.95,
        _ => false,
    };
    let shared_mem_spiking = window.shared_gpu_mem_mb.unwrap_or(0) >= 256;
    if vram_near_cap && (shared_mem_spiking || window.mean_gpu_wait_ms >= 2.0) {
        let mut hints = vec![
            "Lower texture quality, disable ray tracing, or disable frame generation to reclaim VRAM."
                .to_string(),
        ];
        hints.extend(extra_notes);
        return BottleneckReport {
            regime: BottleneckRegime::VramOvercommit,
            confidence: BottleneckConfidence::High,
            fg_active_label,
            hags_skew_caveat,
            evidence_summary: format!(
                "VRAM near/over DXGI budget ({:?}/{:?} MiB, shared {:?} MiB).",
                window.vram_used_mb, window.vram_budget_mb, window.shared_gpu_mem_mb
            ),
            top_hints: hints,
        };
    }

    // 5. System RAM exhaustion check.
    if window.hard_page_faults_per_sec >= 100.0 {
        let mut hints = vec![
            "Close heavy background apps (Frameline never uses EmptyWorkingSet / RAM cleaners)."
                .to_string(),
        ];
        hints.extend(extra_notes);
        return BottleneckReport {
            regime: BottleneckRegime::RamExhaustion,
            confidence: BottleneckConfidence::Medium,
            fg_active_label,
            hags_skew_caveat,
            evidence_summary: format!(
                "Elevated hard page faults ({:.0}/s) causing paging stalls.",
                window.hard_page_faults_per_sec
            ),
            top_hints: hints,
        };
    }

    // 6. Suspected shader compilation stutter.
    if window.shader_burst_detected && !vram_near_cap {
        let mut hints = vec![
            "Suspected shader compile stutter (check post-driver-update cache); traversal stutter repeats at the same map boundary."
                .to_string(),
        ];
        hints.extend(extra_notes);
        return BottleneckReport {
            regime: BottleneckRegime::ShaderStutter,
            confidence: BottleneckConfidence::Low,
            fg_active_label,
            hags_skew_caveat,
            evidence_summary:
                "Isolated burst spikes with normal VRAM usage suggest shader/PSO compilation."
                    .to_string(),
            top_hints: hints,
        };
    }

    // 7. GPU-bound (heuristic Estimate: >= 0.85 gpu_busy / frame_ms).
    if gpu_busy_ratio >= 0.85 {
        let mut hints = vec![
            "Reduce render resolution, use temporal upscaling (DLSS/FSR/XeSS), or lower GPU-heavy presets."
                .to_string(),
        ];
        hints.extend(extra_notes);
        return BottleneckReport {
            regime: BottleneckRegime::GpuBound,
            confidence: if gpu_busy_ratio >= 0.90 && !hags_skew_caveat {
                BottleneckConfidence::High
            } else {
                BottleneckConfidence::Medium
            },
            fg_active_label,
            hags_skew_caveat,
            evidence_summary: format!(
                "GPU busy ratio {:.0}% (mean GPU busy {:.2} ms / frame {:.2} ms).",
                gpu_busy_ratio * 100.0,
                window.mean_gpu_busy_ms,
                window.mean_frame_ms
            ),
            top_hints: hints,
        };
    }

    // 8. CPU-bound (single-thread / main thread) — only after cap/VSync checked above!
    if gpu_busy_ratio < 0.70 && (window.max_single_thread_pct >= 85.0 || window.mean_gpu_wait_ms >= 2.0) {
        let mut hints = vec![
            "Lower draw-distance, crowd/physics, or RT BVH settings to reduce main-thread cost."
                .to_string(),
        ];
        if ctx.is_dual_ccd_x3d {
            hints.push(
                "Dual-CCD X3D detected: keep Windows Balanced power plan for proper V-Cache CCD parking."
                    .to_string(),
            );
        }
        hints.extend(extra_notes);
        return BottleneckReport {
            regime: BottleneckRegime::CpuBound,
            confidence: if window.max_single_thread_pct >= 90.0 {
                BottleneckConfidence::High
            } else {
                BottleneckConfidence::Medium
            },
            fg_active_label,
            hags_skew_caveat,
            evidence_summary: format!(
                "Uncapped GPU busy {:.0}%, peak single thread {:.0}%, GPU wait {:.2} ms.",
                gpu_busy_ratio * 100.0,
                window.max_single_thread_pct,
                window.mean_gpu_wait_ms
            ),
            top_hints: hints,
        };
    }

    // Fallback: if FG is active and nothing else dominates, surface FG label.
    if fg_active_label {
        return BottleneckReport {
            regime: BottleneckRegime::FgActiveLabel,
            confidence: BottleneckConfidence::Low,
            fg_active_label,
            hags_skew_caveat,
            evidence_summary: "Frame generation active with no single dominant bottleneck."
                .to_string(),
            top_hints: extra_notes,
        };
    }

    BottleneckReport {
        regime: BottleneckRegime::Balanced,
        confidence: BottleneckConfidence::Low,
        fg_active_label,
        hags_skew_caveat,
        evidence_summary: format!(
            "No dominant bottleneck (GPU busy {:.0}%, mean frame {:.2} ms).",
            gpu_busy_ratio * 100.0,
            window.mean_frame_ms
        ),
        top_hints: extra_notes,
    }
}

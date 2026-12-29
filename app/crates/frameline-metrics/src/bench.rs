// SPDX-License-Identifier: Apache-2.0

//! Benchmark orchestrator with pre-flight gates, interleaved A/B execution,
//! Frame Generation 3-column reporting, paired Student-t 95% CI evaluation,
//! and FFT periodic-spike self-test.

use frameline_core::{
    CaptureHealth, CaptureOpts, ComparisonInput, FgColumnSummary, FrameSample, FrameType,
    LatencySource, MetricsBackend, MetricsError, OutlierFilter, PairedComparisonReport,
    RawAndFiltered, SystemSnapshot, TargetFilter, compute_frame_stats_filtered,
    evaluate_paired_comparison,
};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::fft::{FftSpikeConfig, PeriodicSpikeResult, detect_periodic_spikes};

/// Minimum required warm-up runs discarded before measurement.
pub const MIN_WARMUP_RUNS: usize = 1;
/// Minimum allowed interleaved A/B pairs.
pub const MIN_BENCH_RUNS: usize = 3;
/// Recommended interleaved A/B pairs for tight CI gating (`design.md` §11).
pub const RECOMMENDED_BENCH_RUNS: usize = 5;
/// Minimum capture duration per run in seconds.
pub const MIN_DURATION_SECS: u64 = 30;

/// Host pre-flight gate checklist evaluated before starting any benchmark.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreflightState {
    pub on_ac_power: bool,
    pub drs_disabled: bool,
    pub cap_and_vsync_configured: bool,
    pub shader_cache_warm: bool,
    pub no_stacked_caps: bool,
    pub overlay_off: bool,
}

impl Default for PreflightState {
    fn default() -> Self {
        Self {
            on_ac_power: true,
            drs_disabled: true,
            cap_and_vsync_configured: true,
            shader_cache_warm: true,
            no_stacked_caps: true,
            overlay_off: true,
        }
    }
}

/// Specific pre-flight gate violations blocking a benchmark run.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PreflightFailure {
    NotOnAcPower,
    DrsEnabled,
    CapOrVsyncUnconfigured,
    ShaderCacheCold,
    StackedFrameCaps,
    OverlayNotOff,
    InsufficientWarmup { got: usize, min: usize },
    InsufficientRuns { got: usize, min: usize },
    InsufficientDuration { got_s: u64, min_s: u64 },
}

/// Configuration for an interleaved A/B benchmark run.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BenchConfig {
    pub warmup_runs: usize,
    pub runs: usize,
    pub duration_s: u64,
    pub outlier_filter: OutlierFilter,
    pub overlay_off: bool,
    pub frame_generation_active: bool,
    pub latency_source: LatencySource,
    pub fft_config: FftSpikeConfig,
    pub filter: TargetFilter,
    pub capture_opts: CaptureOpts,
}

impl Default for BenchConfig {
    fn default() -> Self {
        Self {
            warmup_runs: MIN_WARMUP_RUNS,
            runs: RECOMMENDED_BENCH_RUNS,
            duration_s: MIN_DURATION_SECS,
            outlier_filter: OutlierFilter::None,
            overlay_off: true,
            frame_generation_active: false,
            latency_source: LatencySource::SoftwarePclPresentMon,
            fft_config: FftSpikeConfig::default(),
            filter: TargetFilter::default(),
            capture_opts: CaptureOpts::default(),
        }
    }
}

/// Errors produced by benchmark validation or execution.
#[derive(Debug, Error)]
pub enum BenchError {
    #[error("benchmark pre-flight gates failed: {0:?}")]
    PreflightFailed(Vec<PreflightFailure>),
    #[error(transparent)]
    Metrics(#[from] MetricsError),
    #[error("no frames captured for variant {label} in pair {pair_index}")]
    NoFramesCaptured { label: String, pair_index: usize },
    #[error("insufficient benchmark data: {0}")]
    InsufficientData(String),
}

/// Alternating execution order for one interleaved pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PairOrder {
    AB,
    BA,
}

/// Per-run summary inside an [`AbBenchmarkReport`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RunSummary {
    pub label: String,
    pub pair_index: usize,
    pub stats: RawAndFiltered,
    pub health: CaptureHealth,
    pub fg_summary: Option<FgColumnSummary>,
    pub spike_check: PeriodicSpikeResult,
    pub mean_pc_latency_ms: Option<f64>,
    pub snapshots: Vec<SystemSnapshot>,
}

/// Complete interleaved A/B benchmark report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AbBenchmarkReport {
    pub config: BenchConfig,
    pub warmup_discarded: usize,
    pub pair_orders: Vec<PairOrder>,
    pub runs_a: Vec<RunSummary>,
    pub runs_b: Vec<RunSummary>,
    pub comparison: PairedComparisonReport,
    pub fg_summary_a: Option<FgColumnSummary>,
    pub fg_summary_b: Option<FgColumnSummary>,
    pub self_test_passed: bool,
    pub recommended_min_runs_met: bool,
}

/// Result of [`run_self_test_check`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SelfTestReport {
    pub passed: bool,
    pub spike_result: PeriodicSpikeResult,
    pub lost_events: u64,
    pub notes: Vec<String>,
}

/// Validates all pre-flight gates before running a benchmark.
pub fn validate_bench_preflight(
    config: &BenchConfig,
    preflight: &PreflightState,
) -> Result<(), Vec<PreflightFailure>> {
    let mut failures = Vec::new();
    if !preflight.on_ac_power {
        failures.push(PreflightFailure::NotOnAcPower);
    }
    if !preflight.drs_disabled {
        failures.push(PreflightFailure::DrsEnabled);
    }
    if !preflight.cap_and_vsync_configured {
        failures.push(PreflightFailure::CapOrVsyncUnconfigured);
    }
    if !preflight.shader_cache_warm {
        failures.push(PreflightFailure::ShaderCacheCold);
    }
    if !preflight.no_stacked_caps {
        failures.push(PreflightFailure::StackedFrameCaps);
    }
    if !config.overlay_off || !preflight.overlay_off {
        failures.push(PreflightFailure::OverlayNotOff);
    }
    if config.warmup_runs < MIN_WARMUP_RUNS {
        failures.push(PreflightFailure::InsufficientWarmup {
            got: config.warmup_runs,
            min: MIN_WARMUP_RUNS,
        });
    }
    if config.runs < MIN_BENCH_RUNS {
        failures.push(PreflightFailure::InsufficientRuns {
            got: config.runs,
            min: MIN_BENCH_RUNS,
        });
    }
    if config.duration_s < MIN_DURATION_SECS {
        failures.push(PreflightFailure::InsufficientDuration {
            got_s: config.duration_s,
            min_s: MIN_DURATION_SECS,
        });
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures)
    }
}

/// Computes the mandatory 3-column Frame Generation summary separating:
/// - **Base Rendered FPS** (`application_frame_count * 1000 / total_duration_ms`)
/// - **Displayed FPS** (`total_frame_count * 1000 / total_duration_ms`)
/// - **End-to-End Input Latency** (mean finite positive `pc_latency_ms`, honestly labeled).
pub fn compute_fg_summary(
    samples: &[FrameSample],
    latency_source: LatencySource,
) -> Option<FgColumnSummary> {
    let mut total_ms = 0.0f64;
    let mut total_count = 0usize;
    let mut app_count = 0usize;
    let mut lat_sum = 0.0f64;
    let mut lat_count = 0usize;

    for sample in samples {
        if sample.frame_ms.is_finite() && sample.frame_ms > 0.0 {
            total_ms += sample.frame_ms;
            total_count += 1;
            if sample.frame_type == FrameType::Application {
                app_count += 1;
            }
        }
        if let Some(lat) = sample.pc_latency_ms
            && lat.is_finite()
            && lat > 0.0
        {
            lat_sum += lat;
            lat_count += 1;
        }
    }

    if total_count == 0 || !total_ms.is_finite() || total_ms <= 0.0 {
        return None;
    }

    let displayed_fps = total_count as f64 * 1000.0 / total_ms;
    let base_rendered_fps = app_count as f64 * 1000.0 / total_ms;
    let (end_to_end_latency_ms, effective_source) = if lat_count > 0 {
        (Some(lat_sum / lat_count as f64), latency_source)
    } else {
        (None, LatencySource::Unavailable)
    };

    Some(FgColumnSummary {
        base_rendered_fps,
        displayed_fps,
        end_to_end_latency_ms,
        latency_source: effective_source,
    })
}

/// Checks a frametime series and capture health for periodic FFT spikes and lost events.
pub fn run_self_test_check(
    frame_times_ms: &[f64],
    health: &CaptureHealth,
    config: &FftSpikeConfig,
) -> SelfTestReport {
    let spike_result = detect_periodic_spikes(frame_times_ms, config);
    let mut notes = Vec::new();
    let mut passed = true;

    if health.lost_events > 0 {
        passed = false;
        notes.push(format!("capture reported {} lost events", health.lost_events));
    }
    if spike_result.has_periodic_spike {
        passed = false;
        let period = spike_result.dominant_period_ms.unwrap_or(0.0);
        notes.push(format!(
            "periodic stutter spike detected at ~{period:.1} ms (SNR {:.2})",
            spike_result.snr
        ));
    }

    SelfTestReport {
        passed,
        spike_result,
        lost_events: health.lost_events,
        notes,
    }
}

fn capture_single_run(
    backend: &mut dyn MetricsBackend,
    config: &BenchConfig,
    label: &str,
    pair_index: usize,
) -> Result<(RunSummary, Vec<FrameSample>), BenchError> {
    backend.start_capture(config.filter.clone(), config.capture_opts.clone())?;

    let mut samples = Vec::new();
    let mut batch = [FrameSample::default(); 256];
    loop {
        let n = backend.drain_batch(&mut batch);
        if n == 0 {
            break;
        }
        samples.extend_from_slice(&batch[..n]);
    }

    let mut snapshots = Vec::new();
    if let Ok(snap) = backend.poll_system_snapshot() {
        snapshots.push(snap);
    }

    let health = backend.stop_capture()?;
    if samples.is_empty() {
        return Err(BenchError::NoFramesCaptured {
            label: label.to_string(),
            pair_index,
        });
    }

    let frame_times_ms: Vec<f64> = samples.iter().map(|s| s.frame_ms).collect();
    let stats = compute_frame_stats_filtered(&frame_times_ms, config.outlier_filter).ok_or_else(
        || BenchError::NoFramesCaptured {
            label: label.to_string(),
            pair_index,
        },
    )?;

    let has_generated = samples
        .iter()
        .any(|s| s.frame_type == FrameType::Generated);
    let fg_summary = if config.frame_generation_active || has_generated {
        compute_fg_summary(&samples, config.latency_source)
    } else {
        None
    };

    let mut lat_sum = 0.0f64;
    let mut lat_count = 0usize;
    for s in &samples {
        if let Some(lat) = s.pc_latency_ms
            && lat.is_finite()
            && lat > 0.0
        {
            lat_sum += lat;
            lat_count += 1;
        }
    }
    let mean_pc_latency_ms = if lat_count > 0 {
        Some(lat_sum / lat_count as f64)
    } else {
        None
    };

    let spike_check = detect_periodic_spikes(&frame_times_ms, &config.fft_config);

    let summary = RunSummary {
        label: label.to_string(),
        pair_index,
        stats,
        health,
        fg_summary,
        spike_check,
        mean_pc_latency_ms,
        snapshots,
    };
    Ok((summary, samples))
}

fn discard_warmup(
    backend: &mut dyn MetricsBackend,
    config: &BenchConfig,
) -> Result<(), MetricsError> {
    backend.start_capture(config.filter.clone(), config.capture_opts.clone())?;
    let mut batch = [FrameSample::default(); 256];
    while backend.drain_batch(&mut batch) > 0 {}
    let _ = backend.stop_capture()?;
    Ok(())
}

/// Executes an interleaved A/B benchmark across any [`MetricsBackend`] factory pair.
///
/// Order alternates `AB`, `BA`, `AB`, ... across pairs to cancel thermal and session drift.
/// Exact statistics and paired Student-t 95% CI gating delegate to `frameline_core::stats`.
pub fn run_ab_benchmark<BA, BB, FA, FB>(
    config: &BenchConfig,
    preflight: &PreflightState,
    mut make_a: FA,
    mut make_b: FB,
) -> Result<AbBenchmarkReport, BenchError>
where
    BA: MetricsBackend,
    BB: MetricsBackend,
    FA: FnMut(usize) -> BA,
    FB: FnMut(usize) -> BB,
{
    if let Err(failures) = validate_bench_preflight(config, preflight) {
        return Err(BenchError::PreflightFailed(failures));
    }

    // Execute and discard warm-up runs.
    for w in 0..config.warmup_runs {
        let mut backend_w = make_a(w);
        discard_warmup(&mut backend_w, config)?;
    }

    let mut runs_a = Vec::with_capacity(config.runs);
    let mut runs_b = Vec::with_capacity(config.runs);
    let mut all_samples_a = Vec::new();
    let mut all_samples_b = Vec::new();
    let mut pair_orders = Vec::with_capacity(config.runs);

    for pair_idx in 0..config.runs {
        let order = if pair_idx % 2 == 0 {
            PairOrder::AB
        } else {
            PairOrder::BA
        };
        pair_orders.push(order);

        match order {
            PairOrder::AB => {
                let mut ba = make_a(pair_idx);
                let (sa, raw_a) = capture_single_run(&mut ba, config, "A", pair_idx)?;
                runs_a.push(sa);
                all_samples_a.extend(raw_a);

                let mut bb = make_b(pair_idx);
                let (sb, raw_b) = capture_single_run(&mut bb, config, "B", pair_idx)?;
                runs_b.push(sb);
                all_samples_b.extend(raw_b);
            }
            PairOrder::BA => {
                let mut bb = make_b(pair_idx);
                let (sb, raw_b) = capture_single_run(&mut bb, config, "B", pair_idx)?;
                runs_b.push(sb);
                all_samples_b.extend(raw_b);

                let mut ba = make_a(pair_idx);
                let (sa, raw_a) = capture_single_run(&mut ba, config, "A", pair_idx)?;
                runs_a.push(sa);
                all_samples_a.extend(raw_a);
            }
        }
    }

    let mut paired_avg_fps_delta_pct = Vec::with_capacity(config.runs);
    let mut low_1pct_deltas = Vec::with_capacity(config.runs);
    let mut lat_deltas = Vec::new();

    for (a, b) in runs_a.iter().zip(runs_b.iter()) {
        let a_avg = a.stats.filtered.harmonic_avg_fps;
        let b_avg = b.stats.filtered.harmonic_avg_fps;
        if a_avg <= 0.0 {
            return Err(BenchError::InsufficientData(
                "baseline harmonic average FPS is non-positive".into(),
            ));
        }
        paired_avg_fps_delta_pct.push(((b_avg - a_avg) / a_avg) * 100.0);

        let a_low = a.stats.filtered.low_1pct_avg_fps;
        let b_low = b.stats.filtered.low_1pct_avg_fps;
        if a_low > 0.0 {
            low_1pct_deltas.push(((b_low - a_low) / a_low) * 100.0);
        }

        if let (Some(la), Some(lb)) = (a.mean_pc_latency_ms, b.mean_pc_latency_ms) {
            lat_deltas.push(lb - la);
        }
    }

    let low_1pct_delta_pct = if low_1pct_deltas.is_empty() {
        0.0
    } else {
        low_1pct_deltas.iter().copied().sum::<f64>() / low_1pct_deltas.len() as f64
    };
    let added_latency_ms = if lat_deltas.is_empty() {
        0.0
    } else {
        lat_deltas.iter().copied().sum::<f64>() / lat_deltas.len() as f64
    };

    let comparison = evaluate_paired_comparison(&ComparisonInput {
        paired_avg_fps_delta_pct,
        low_1pct_delta_pct,
        added_latency_ms,
    })
    .ok_or_else(|| BenchError::InsufficientData("failed to compute paired Student-t CI".into()))?;

    let fg_active = config.frame_generation_active
        || all_samples_a
            .iter()
            .chain(all_samples_b.iter())
            .any(|s| s.frame_type == FrameType::Generated);
    let fg_summary_a = if fg_active {
        compute_fg_summary(&all_samples_a, config.latency_source)
    } else {
        None
    };
    let fg_summary_b = if fg_active {
        compute_fg_summary(&all_samples_b, config.latency_source)
    } else {
        None
    };

    let self_test_passed = runs_a
        .iter()
        .chain(runs_b.iter())
        .all(|r| !r.spike_check.has_periodic_spike && r.health.lost_events == 0);

    Ok(AbBenchmarkReport {
        config: config.clone(),
        warmup_discarded: config.warmup_runs,
        pair_orders,
        runs_a,
        runs_b,
        comparison,
        fg_summary_a,
        fg_summary_b,
        self_test_passed,
        recommended_min_runs_met: config.runs >= RECOMMENDED_BENCH_RUNS,
    })
}

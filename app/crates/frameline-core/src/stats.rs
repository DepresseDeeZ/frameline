// SPDX-License-Identifier: Apache-2.0

//! Exact frametime statistics, R-8 quantiles, outlier filters, paired Student-t 95% CI,
//! and mandatory 3-column Frame Generation reporting.

use serde::{Deserialize, Serialize};

/// Outlier-removal strategies — every declared variant is fully implemented.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OutlierFilter {
    #[default]
    None,
    /// Keeps values within `[Q_0.10, Q_0.90]` (R-8 deciles).
    DeciPercentile,
    /// Tukey fence: keeps values within `[Q1 - 1.5*IQR, Q3 + 1.5*IQR]`.
    Iqr,
    /// Keeps values within `mean ± 3.0 * sample_stddev`.
    ThreeSigma,
}

/// Consecutive inter-frame variance buckets (`|f_i - f_{i-1}|` in ms).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct VarianceBuckets {
    pub lt_2ms: u64,
    pub ms_2_to_4: u64,
    pub ms_4_to_8: u64,
    pub ms_8_to_12: u64,
    pub ge_12ms: u64,
}

/// Complete frametime summary using harmonic average FPS and R-8 quantiles.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct BenchmarkStats {
    pub count: usize,
    pub total_ms: f64,
    /// Exact harmonic mean of instantaneous FPS: `n * 1000.0 / sum(F)`.
    pub harmonic_avg_fps: f64,
    pub mean_frame_ms: f64,
    /// `1000.0 / Q_0.99(F)` (R-8 single-frame cutoff, MangoHud style).
    pub p1_fps: f64,
    /// `1000.0 / Q_0.999(F)` (R-8 single-frame cutoff, MangoHud style).
    pub p0_1_fps: f64,
    /// `1000.0 / mean({f : f >= Q_0.99(F)})` (Gamers Nexus / CapFrameX style).
    pub low_1pct_avg_fps: f64,
    /// `1000.0 / mean({f : f >= Q_0.999(F)})` (Gamers Nexus / CapFrameX style).
    pub low_0_1pct_avg_fps: f64,
    /// Time-based integral cutoff at `0.01 * total_ms` (RTSS style).
    pub low_1pct_integral_fps: f64,
    /// Time-based integral cutoff at `0.001 * total_ms` (RTSS style).
    pub low_0_1pct_integral_fps: f64,
    pub adaptive_stutter_count: u64,
    pub adaptive_stutter_pct: f64,
    pub fixed_gt_16_67: u64,
    pub fixed_gt_33_3: u64,
    pub fixed_gt_50_0: u64,
    pub variance_buckets: VarianceBuckets,
}

/// Transparent pairing of raw statistics alongside filtered statistics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RawAndFiltered {
    pub filter: OutlierFilter,
    pub raw: BenchmarkStats,
    pub filtered: BenchmarkStats,
    pub removed_count: usize,
}

/// Computes exact harmonic average FPS (`n * 1000.0 / sum(F)`).
pub fn harmonic_avg_fps(frame_times_ms: &[f64]) -> Option<f64> {
    if frame_times_ms.is_empty() {
        return None;
    }
    let sum: f64 = frame_times_ms.iter().copied().sum();
    if !sum.is_finite() || sum <= 0.0 {
        return None;
    }
    Some(frame_times_ms.len() as f64 * 1000.0 / sum)
}

/// Computes the Hyndman & Fan **R-8** quantile (`p_k = (k - 1/3) / (n + 1/3)`) on a
/// pre-sorted ascending slice.
pub fn quantile_r8(sorted: &[f64], p: f64) -> Option<f64> {
    let n = sorted.len();
    if n == 0 || !p.is_finite() {
        return None;
    }
    if n == 1 {
        return Some(sorted[0]);
    }
    let p_clamped = p.clamp(0.0, 1.0);
    // 1-indexed position: h = (n + 1/3) * p + 1/3
    let h = (n as f64 + 1.0 / 3.0) * p_clamped + 1.0 / 3.0;
    if h <= 1.0 {
        return Some(sorted[0]);
    }
    if h >= n as f64 {
        return Some(sorted[n - 1]);
    }
    let lower_1idx = h.floor() as usize;
    let frac = h - lower_1idx as f64;
    let lo = sorted[lower_1idx - 1];
    let hi = sorted[lower_1idx];
    Some(lo + frac * (hi - lo))
}

fn fps_from_ms(ms: f64) -> f64 {
    if ms.is_finite() && ms > 0.0 {
        1000.0 / ms
    } else {
        0.0
    }
}

fn low_avg_fps(sorted: &[f64], tail_quantile: f64) -> f64 {
    let Some(cutoff) = quantile_r8(sorted, tail_quantile) else {
        return 0.0;
    };
    let mut sum = 0.0;
    let mut count = 0usize;
    for &v in sorted.iter().rev() {
        if v >= cutoff {
            sum += v;
            count += 1;
        } else {
            break;
        }
    }
    if count == 0 {
        fps_from_ms(cutoff)
    } else {
        fps_from_ms(sum / count as f64)
    }
}

fn low_integral_fps(sorted: &[f64], total_ms: f64, fraction: f64) -> f64 {
    let threshold_ms = total_ms * fraction;
    let mut acc = 0.0;
    for &v in sorted.iter().rev() {
        acc += v;
        if acc >= threshold_ms {
            return fps_from_ms(v);
        }
    }
    sorted.first().copied().map(fps_from_ms).unwrap_or(0.0)
}

fn adaptive_stutter_metrics(frame_times_ms: &[f64], mean_frame_ms: f64) -> (u64, f64) {
    let n = frame_times_ms.len();
    if n == 0 || !mean_frame_ms.is_finite() || mean_frame_ms <= 0.0 {
        return (0, 0.0);
    }
    let k = 2.5;
    let window = (mean_frame_ms.sqrt() * 10.0).round().max(1.0) as usize;
    let mut clamped = Vec::with_capacity(n);
    clamped.push(frame_times_ms[0]);
    for i in 1..n {
        let prev = frame_times_ms[i - 1].max(0.001);
        let cur = frame_times_ms[i];
        // Spikes > 3x predecessor are clamped inside the moving-average sum.
        if cur > 3.0 * prev {
            clamped.push(3.0 * prev);
        } else {
            clamped.push(cur);
        }
    }

    let mut stutter_count = 0u64;
    let mut running_sum = 0.0;
    for (i, &raw_f) in frame_times_ms.iter().enumerate() {
        running_sum += clamped[i];
        if i >= window {
            running_sum -= clamped[i - window];
        }
        let win_len = (i + 1).min(window) as f64;
        let ma = running_sum / win_len;
        if raw_f > k * ma {
            stutter_count += 1;
        }
    }
    let pct = stutter_count as f64 / n as f64 * 100.0;
    (stutter_count, pct)
}

/// Computes all Frameline benchmark metrics on a raw slice of frametimes (in ms).
pub fn compute_benchmark_stats(frame_times_ms: &[f64]) -> Option<BenchmarkStats> {
    if frame_times_ms.is_empty() {
        return None;
    }
    let valid: Vec<f64> = frame_times_ms
        .iter()
        .copied()
        .filter(|v| v.is_finite() && *v > 0.0)
        .collect();
    if valid.is_empty() {
        return None;
    }

    let count = valid.len();
    let total_ms: f64 = valid.iter().copied().sum();
    let mean_frame_ms = total_ms / count as f64;
    let avg_fps = count as f64 * 1000.0 / total_ms;

    let mut sorted = valid.clone();
    sorted.sort_by(f64::total_cmp);

    let q99 = quantile_r8(&sorted, 0.99).unwrap_or(mean_frame_ms);
    let q999 = quantile_r8(&sorted, 0.999).unwrap_or(mean_frame_ms);
    let p1_fps = fps_from_ms(q99);
    let p0_1_fps = fps_from_ms(q999);
    let low_1pct_avg_fps = low_avg_fps(&sorted, 0.99);
    let low_0_1pct_avg_fps = low_avg_fps(&sorted, 0.999);
    let low_1pct_integral_fps = low_integral_fps(&sorted, total_ms, 0.01);
    let low_0_1pct_integral_fps = low_integral_fps(&sorted, total_ms, 0.001);

    let (adaptive_stutter_count, adaptive_stutter_pct) =
        adaptive_stutter_metrics(&valid, mean_frame_ms);

    let mut fixed_gt_16_67 = 0u64;
    let mut fixed_gt_33_3 = 0u64;
    let mut fixed_gt_50_0 = 0u64;
    for &f in &valid {
        if f > 16.67 {
            fixed_gt_16_67 += 1;
        }
        if f > 33.3 {
            fixed_gt_33_3 += 1;
        }
        if f > 50.0 {
            fixed_gt_50_0 += 1;
        }
    }

    let mut variance_buckets = VarianceBuckets::default();
    for pair in valid.windows(2) {
        let diff = (pair[1] - pair[0]).abs();
        if diff < 2.0 {
            variance_buckets.lt_2ms += 1;
        } else if diff < 4.0 {
            variance_buckets.ms_2_to_4 += 1;
        } else if diff < 8.0 {
            variance_buckets.ms_4_to_8 += 1;
        } else if diff < 12.0 {
            variance_buckets.ms_8_to_12 += 1;
        } else {
            variance_buckets.ge_12ms += 1;
        }
    }

    Some(BenchmarkStats {
        count,
        total_ms,
        harmonic_avg_fps: avg_fps,
        mean_frame_ms,
        p1_fps,
        p0_1_fps,
        low_1pct_avg_fps,
        low_0_1pct_avg_fps,
        low_1pct_integral_fps,
        low_0_1pct_integral_fps,
        adaptive_stutter_count,
        adaptive_stutter_pct,
        fixed_gt_16_67,
        fixed_gt_33_3,
        fixed_gt_50_0,
        variance_buckets,
    })
}

/// Applies the requested [`OutlierFilter`] and returns **both** raw and filtered stats.
pub fn compute_frame_stats_filtered(
    frame_times_ms: &[f64],
    filter: OutlierFilter,
) -> Option<RawAndFiltered> {
    let raw = compute_benchmark_stats(frame_times_ms)?;
    if filter == OutlierFilter::None {
        return Some(RawAndFiltered {
            filter,
            filtered: raw.clone(),
            raw,
            removed_count: 0,
        });
    }

    let valid: Vec<f64> = frame_times_ms
        .iter()
        .copied()
        .filter(|v| v.is_finite() && *v > 0.0)
        .collect();
    let mut sorted = valid.clone();
    sorted.sort_by(f64::total_cmp);

    let filtered_vals: Vec<f64> = match filter {
        OutlierFilter::None => valid.clone(),
        OutlierFilter::DeciPercentile => {
            let lo = quantile_r8(&sorted, 0.10)?;
            let hi = quantile_r8(&sorted, 0.90)?;
            valid.iter().copied().filter(|&v| v >= lo && v <= hi).collect()
        }
        OutlierFilter::Iqr => {
            let q1 = quantile_r8(&sorted, 0.25)?;
            let q3 = quantile_r8(&sorted, 0.75)?;
            let iqr = q3 - q1;
            let lo = q1 - 1.5 * iqr;
            let hi = q3 + 1.5 * iqr;
            valid.iter().copied().filter(|&v| v >= lo && v <= hi).collect()
        }
        OutlierFilter::ThreeSigma => {
            if valid.len() < 2 {
                valid.clone()
            } else {
                let mean = raw.mean_frame_ms;
                let var = valid
                    .iter()
                    .map(|&v| {
                        let d = v - mean;
                        d * d
                    })
                    .sum::<f64>()
                    / (valid.len() - 1) as f64;
                let sd = var.sqrt();
                let lo = mean - 3.0 * sd;
                let hi = mean + 3.0 * sd;
                valid.iter().copied().filter(|&v| v >= lo && v <= hi).collect()
            }
        }
    };

    let removed_count = valid.len().saturating_sub(filtered_vals.len());
    let filtered = compute_benchmark_stats(&filtered_vals).unwrap_or_else(|| raw.clone());
    Some(RawAndFiltered {
        filter,
        raw,
        filtered,
        removed_count,
    })
}

/// Two-sided 95% Student-t critical values (`t_{0.975, df}`).
pub fn student_t_crit_95(df: usize) -> f64 {
    const TABLE: [f64; 30] = [
        12.706, 4.303, 3.182, 2.776, 2.571, 2.447, 2.365, 2.306, 2.262, 2.228, 2.201, 2.179, 2.160,
        2.145, 2.131, 2.120, 2.110, 2.101, 2.093, 2.086, 2.080, 2.074, 2.069, 2.064, 2.060, 2.056,
        2.052, 2.048, 2.045, 2.042,
    ];
    if df == 0 {
        f64::INFINITY
    } else if df <= TABLE.len() {
        TABLE[df - 1]
    } else {
        1.96
    }
}

/// Input pairs for evaluating an interleaved A/B benchmark run.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComparisonInput {
    /// Percentage differences `((B_i - A_i) / A_i) * 100.0` for average FPS (length = N >= 2).
    pub paired_avg_fps_delta_pct: Vec<f64>,
    /// Mean percentage change in `1% Low` (negative = regression).
    pub low_1pct_delta_pct: f64,
    /// Mean added end-to-end latency in ms (positive = worse latency).
    pub added_latency_ms: f64,
}

/// Claim-gating verdict matching `design.md` §11.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComparisonVerdict {
    Tie,
    Minor,
    Verified,
    MixedTradeOff,
}

/// Alias matching task vocabulary.
pub type BenchmarkClaim = ComparisonVerdict;

/// Paired Student-t 95% confidence interval comparison report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PairedComparisonReport {
    pub n_pairs: usize,
    pub mean_delta_pct: f64,
    pub sample_sd_pct: f64,
    pub t_critical: f64,
    pub ci_half_width_pct: f64,
    pub ci_low_pct: f64,
    pub ci_high_pct: f64,
    pub verdict: ComparisonVerdict,
}

/// Computes paired two-sided 95% Student-t CI and gates benchmark claims conservatively.
pub fn evaluate_paired_comparison(input: &ComparisonInput) -> Option<PairedComparisonReport> {
    let n = input.paired_avg_fps_delta_pct.len();
    if n < 2 {
        return None;
    }
    let mean = input.paired_avg_fps_delta_pct.iter().copied().sum::<f64>() / n as f64;
    let var = input
        .paired_avg_fps_delta_pct
        .iter()
        .map(|&x| {
            let d = x - mean;
            d * d
        })
        .sum::<f64>()
        / (n - 1) as f64;
    let sd = var.sqrt();
    let t_critical = student_t_crit_95(n - 1);
    let ci_half_width_pct = t_critical * sd / (n as f64).sqrt();
    let ci_low_pct = mean - ci_half_width_pct;
    let ci_high_pct = mean + ci_half_width_pct;

    let has_tradeoff = input.low_1pct_delta_pct < -5.0 || input.added_latency_ms > 2.0;
    let verdict = if mean > 0.0 && ci_low_pct > 0.0 && has_tradeoff {
        ComparisonVerdict::MixedTradeOff
    } else if ci_low_pct <= 0.0 && ci_high_pct >= 0.0 || mean.abs() < 2.0 {
        ComparisonVerdict::Tie
    } else if mean >= 5.0 && ci_low_pct > 0.0 && n >= 5 {
        ComparisonVerdict::Verified
    } else if mean >= 2.0 && ci_low_pct > 0.0 && n >= 5 {
        ComparisonVerdict::Minor
    } else {
        ComparisonVerdict::Tie
    };

    Some(PairedComparisonReport {
        n_pairs: n,
        mean_delta_pct: mean,
        sample_sd_pct: sd,
        t_critical,
        ci_half_width_pct,
        ci_low_pct,
        ci_high_pct,
        verdict,
    })
}

/// Source labeling for end-to-end latency numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LatencySource {
    SoftwarePclPresentMon,
    HardwarePhotodiodeReflexAnalyzer,
    Unavailable,
}

/// Mandatory 3-column summary required whenever Frame Generation is active.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FgColumnSummary {
    pub base_rendered_fps: f64,
    pub displayed_fps: f64,
    pub end_to_end_latency_ms: Option<f64>,
    pub latency_source: LatencySource,
}

// SPDX-License-Identifier: Apache-2.0

//! Pure-Rust radix-2 Cooley-Tukey FFT periodic-spike detector for `bench self-test`.
//!
//! Detects recurring overlay/poller tick stutters (e.g., 1 Hz / 1000 ms or 500 ms spikes)
//! above a configurable peak-to-median SNR threshold.

use core::f64::consts::PI;

use frameline_core::MetricsError;
use serde::{Deserialize, Serialize};

/// Configuration for [`detect_periodic_spikes`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FftSpikeConfig {
    /// Minimum sample count required to run FFT analysis.
    pub min_samples: usize,
    /// Minimum peak-to-median magnitude ratio to flag a periodic spike.
    pub snr_threshold: f64,
    /// Shortest periodic spike interval to inspect (in ms).
    pub min_period_ms: f64,
    /// Longest periodic spike interval to inspect (in ms).
    pub max_period_ms: f64,
    /// Minimum single-sided spectral amplitude (in ms) required to avoid noise false alarms on flat data.
    pub min_peak_magnitude_ms: f64,
}

impl Default for FftSpikeConfig {
    fn default() -> Self {
        Self {
            min_samples: 64,
            snr_threshold: 8.0,
            min_period_ms: 100.0,
            max_period_ms: 5000.0,
            min_peak_magnitude_ms: 0.05,
        }
    }
}

/// Result of FFT periodic-spike detection on a frametime series.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct PeriodicSpikeResult {
    pub has_periodic_spike: bool,
    pub dominant_period_ms: Option<f64>,
    pub dominant_frequency_hz: Option<f64>,
    /// Single-sided Hann-compensated amplitude of the dominant bin (in ms).
    pub peak_magnitude_ms: f64,
    /// Median single-sided amplitude across positive-frequency bins (in ms).
    pub median_magnitude_ms: f64,
    /// Peak-to-median ratio (`peak_magnitude_ms / median_magnitude_ms`).
    pub snr: f64,
    pub fft_size: usize,
    pub sample_interval_ms: f64,
}

/// Iterative in-place radix-2 Cooley-Tukey forward FFT on power-of-2 slices.
pub fn fft_radix2_in_place(re: &mut [f64], im: &mut [f64]) -> Result<(), MetricsError> {
    let n = re.len();
    if n != im.len() {
        return Err(MetricsError::Backend(
            "FFT real and imaginary buffers must have equal length".into(),
        ));
    }
    if n == 0 || !n.is_power_of_two() {
        return Err(MetricsError::Backend(format!(
            "FFT length must be a non-zero power of two, got {n}"
        )));
    }
    if n == 1 {
        return Ok(());
    }

    // Bit-reversal permutation.
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }

    // Butterfly stages.
    let mut len = 2usize;
    while len <= n {
        let half = len >> 1;
        let angle_step = -2.0 * PI / len as f64;
        let wlen_re = angle_step.cos();
        let wlen_im = angle_step.sin();

        let mut start = 0usize;
        while start < n {
            let mut w_re = 1.0f64;
            let mut w_im = 0.0f64;
            for k in 0..half {
                let even = start + k;
                let odd = even + half;
                let t_re = w_re * re[odd] - w_im * im[odd];
                let t_im = w_re * im[odd] + w_im * re[odd];

                let u_re = re[even];
                let u_im = im[even];
                re[even] = u_re + t_re;
                im[even] = u_im + t_im;
                re[odd] = u_re - t_re;
                im[odd] = u_im - t_im;

                let next_w_re = w_re * wlen_re - w_im * wlen_im;
                w_im = w_re * wlen_im + w_im * wlen_re;
                w_re = next_w_re;
            }
            start += len;
        }
        len <<= 1;
    }

    Ok(())
}

/// Detects periodic stutter spikes in a frametime series (ms) via Hann-windowed radix-2 FFT.
///
/// Uses the largest power-of-2 window fitting in the valid finite positive samples, removes DC,
/// checks bins corresponding to `[min_period_ms, max_period_ms]`, and prefers the fundamental
/// (lowest-frequency strong peak) when harmonic impulse trains produce equal-height overtones.
pub fn detect_periodic_spikes(
    frame_times_ms: &[f64],
    config: &FftSpikeConfig,
) -> PeriodicSpikeResult {
    let valid: Vec<f64> = frame_times_ms
        .iter()
        .copied()
        .filter(|v| v.is_finite() && *v > 0.0)
        .collect();

    let min_req = config.min_samples.max(8);
    if valid.len() < min_req {
        return PeriodicSpikeResult::default();
    }

    // Largest power of two <= valid.len().
    let n = if valid.len().is_power_of_two() {
        valid.len()
    } else {
        valid.len().next_power_of_two() >> 1
    };
    if n < 8 {
        return PeriodicSpikeResult::default();
    }

    let window_slice = &valid[valid.len() - n..];
    let mean_ms = window_slice.iter().copied().sum::<f64>() / n as f64;
    if !mean_ms.is_finite() || mean_ms <= 0.0 {
        return PeriodicSpikeResult::default();
    }

    // DC-remove + Hann window (coherent gain = 0.5; single-sided scale = 4.0 / n).
    let denom = (n - 1) as f64;
    let mut re = Vec::with_capacity(n);
    let mut im = vec![0.0f64; n];
    for (i, &v) in window_slice.iter().enumerate() {
        let hann = 0.5 * (1.0 - (2.0 * PI * i as f64 / denom).cos());
        re.push((v - mean_ms) * hann);
    }

    if fft_radix2_in_place(&mut re, &mut im).is_err() {
        return PeriodicSpikeResult::default();
    }

    let half = n / 2;
    let scale = 4.0 / n as f64;
    let mut mags = Vec::with_capacity(half.saturating_sub(1));
    for k in 1..half {
        mags.push((re[k] * re[k] + im[k] * im[k]).sqrt() * scale);
    }
    if mags.is_empty() {
        return PeriodicSpikeResult::default();
    }

    let mut sorted_mags = mags.clone();
    sorted_mags.sort_by(f64::total_cmp);
    let mid = sorted_mags.len() / 2;
    let median_mag = if sorted_mags.len() % 2 == 0 {
        0.5 * (sorted_mags[mid - 1] + sorted_mags[mid])
    } else {
        sorted_mags[mid]
    };

    let sample_rate_hz = 1000.0 / mean_ms;
    let mut peak_idx: Option<usize> = None;
    let mut peak_mag = 0.0f64;

    for (idx, &mag) in mags.iter().enumerate() {
        let k = idx + 1;
        let freq_hz = k as f64 * sample_rate_hz / n as f64;
        if freq_hz <= 0.0 {
            continue;
        }
        let period_ms = 1000.0 / freq_hz;
        if period_ms < config.min_period_ms || period_ms > config.max_period_ms {
            continue;
        }
        if mag > peak_mag {
            peak_mag = mag;
            peak_idx = Some(idx);
        }
    }

    let Some(global_peak_idx) = peak_idx else {
        return PeriodicSpikeResult {
            has_periodic_spike: false,
            dominant_period_ms: None,
            dominant_frequency_hz: None,
            peak_magnitude_ms: 0.0,
            median_magnitude_ms: median_mag,
            snr: 0.0,
            fft_size: n,
            sample_interval_ms: mean_ms,
        };
    };

    let snr = if median_mag > 1e-12 {
        peak_mag / median_mag
    } else if peak_mag >= config.min_peak_magnitude_ms {
        f64::INFINITY
    } else {
        0.0
    };

    let has_periodic_spike =
        peak_mag >= config.min_peak_magnitude_ms && snr >= config.snr_threshold;

    // Prefer the lowest-frequency strong local maximum (fundamental) so periodic impulse trains
    // report e.g. 1000 ms rather than an equal-height harmonic (500 ms / 333 ms).
    let chosen_idx = if has_periodic_spike {
        let fundamental_floor = peak_mag * 0.70;
        let mut selected = global_peak_idx;
        for idx in 0..=global_peak_idx {
            let k = idx + 1;
            let freq_hz = k as f64 * sample_rate_hz / n as f64;
            let period_ms = 1000.0 / freq_hz;
            if period_ms < config.min_period_ms || period_ms > config.max_period_ms {
                continue;
            }
            let mag = mags[idx];
            if mag < fundamental_floor || mag < config.min_peak_magnitude_ms {
                continue;
            }
            let prev = if idx > 0 { mags[idx - 1] } else { 0.0 };
            let next = if idx + 1 < mags.len() {
                mags[idx + 1]
            } else {
                0.0
            };
            if mag >= prev && mag >= next {
                selected = idx;
                break;
            }
        }
        selected
    } else {
        global_peak_idx
    };

    let chosen_mag = mags[chosen_idx];
    let chosen_snr = if median_mag > 1e-12 {
        chosen_mag / median_mag
    } else if chosen_mag >= config.min_peak_magnitude_ms {
        f64::INFINITY
    } else {
        0.0
    };

    // Parabolic interpolation around chosen bin for sub-bin period accuracy.
    let refined_k = {
        let k = (chosen_idx + 1) as f64;
        if chosen_idx > 0 && chosen_idx + 1 < mags.len() {
            let alpha = mags[chosen_idx - 1];
            let beta = mags[chosen_idx];
            let gamma = mags[chosen_idx + 1];
            let denom = alpha - 2.0 * beta + gamma;
            if denom.abs() > 1e-12 {
                let delta = (0.5 * (alpha - gamma) / denom).clamp(-0.5, 0.5);
                (k + delta).max(1.0)
            } else {
                k
            }
        } else {
            k
        }
    };

    let dominant_frequency_hz = refined_k * sample_rate_hz / n as f64;
    let dominant_period_ms = 1000.0 / dominant_frequency_hz;

    PeriodicSpikeResult {
        has_periodic_spike,
        dominant_period_ms: has_periodic_spike.then_some(dominant_period_ms),
        dominant_frequency_hz: has_periodic_spike.then_some(dominant_frequency_hz),
        peak_magnitude_ms: chosen_mag,
        median_magnitude_ms: median_mag,
        snr: chosen_snr,
        fft_size: n,
        sample_interval_ms: mean_ms,
    }
}

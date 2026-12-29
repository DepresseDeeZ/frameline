// SPDX-License-Identifier: Apache-2.0

//! Pure PCIe dual-GPU serialization calculator and canonical sharpness mapper.

use serde::{Deserialize, Serialize};

/// Default heuristic warning ratio (40% of frame budget).
///
/// Explicitly documented as a configurable design **Estimate**, not derived from a
/// verified primary vendor specification.
pub const DEFAULT_WARN_RATIO: f64 = 0.4;

/// Effective DMA payload efficiency after PCIe encoding + TLP/protocol overhead.
const EFFECTIVE_DMA_EFFICIENCY: f64 = 0.88;

/// Input parameters for evaluating a secondary-GPU frame-generation PCIe link.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DualGpuLinkRequest {
    /// PCIe generation (`1`..=`6`).
    pub pcie_gen: u8,
    /// Active PCIe lane width (e.g., `4`, `8`, `16`).
    pub lane_width: u8,
    pub width_px: u32,
    pub height_px: u32,
    /// Bytes per pixel (`4` for 8-bit SDR / R10G10B10A2, `8` for 16-bit FP16 scRGB HDR).
    pub bytes_per_pixel: u8,
    /// Base application rendered frame rate (Hz / FPS).
    pub base_fps: f64,
    /// Configurable heuristic ratio for early saturation warning (defaults to `0.4`).
    #[serde(default = "default_warn_ratio")]
    pub warn_ratio: f64,
}

const fn default_warn_ratio() -> f64 {
    DEFAULT_WARN_RATIO
}

impl DualGpuLinkRequest {
    pub fn new(
        pcie_gen: u8,
        lane_width: u8,
        width_px: u32,
        height_px: u32,
        bytes_per_pixel: u8,
        base_fps: f64,
    ) -> Self {
        Self {
            pcie_gen,
            lane_width,
            width_px,
            height_px,
            bytes_per_pixel,
            base_fps,
            warn_ratio: DEFAULT_WARN_RATIO,
        }
    }
}

/// Link feasibility classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PcieVerdict {
    Ok,
    /// Serialization exceeds `warn_ratio * frame_budget_ms` (heuristic design Estimate).
    SaturationWarning,
    /// Serialization >= `frame_budget_ms`; guaranteed queuing stalls and frame-pacing collapse.
    HardOverflow,
    InvalidInput,
}

/// Computed bandwidth and single-frame serialization report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DualGpuFeasibility {
    pub frame_bytes: u64,
    /// Decimal GB/s (`10^9` bytes/s) required at `base_fps`.
    pub required_gbps: f64,
    /// Raw unidirectional link bandwidth after line encoding (decimal GB/s).
    pub raw_link_gbps: f64,
    /// Estimated effective DMA payload bandwidth (~88% of raw, decimal GB/s).
    pub effective_link_gbps: f64,
    /// Minimum time to serialize one uncompressed frame across the link (ms).
    pub serialization_ms: f64,
    /// Frame budget `1000.0 / base_fps` (ms).
    pub frame_budget_ms: f64,
    pub warn_ratio: f64,
    pub verdict: PcieVerdict,
    pub notes: Vec<String>,
}

/// Raw unidirectional bandwidth per PCIe lane in decimal bytes/sec (`10^9` B/s scale)
/// after line encoding (`8b/10b` for Gen 1/2, `128b/130b` for Gen 3/4/5, FLIT 242/256 for Gen 6).
fn raw_bytes_per_sec_per_lane(pcie_gen: u8) -> Option<f64> {
    match pcie_gen {
        1 => Some(2.5e9 * (8.0 / 10.0) / 8.0),
        2 => Some(5.0e9 * (8.0 / 10.0) / 8.0),
        3 => Some(8.0e9 * (128.0 / 130.0) / 8.0),
        4 => Some(16.0e9 * (128.0 / 130.0) / 8.0),
        5 => Some(32.0e9 * (128.0 / 130.0) / 8.0),
        6 => Some(64.0e9 * (242.0 / 256.0) / 8.0),
        _ => None,
    }
}

/// Evaluates whether a PCIe link can transfer uncompressed base frames for dual-GPU FG offload.
///
/// Uses decimal GB/s (`10^9` bytes/s) and ~88% effective DMA payload efficiency.
/// Note: `warn_ratio` (default `0.4`) is a configurable heuristic **Estimate**, not a
/// vendor-guaranteed limit.
pub fn evaluate_dual_gpu_link(req: &DualGpuLinkRequest) -> DualGpuFeasibility {
    let Some(per_lane_bps) = raw_bytes_per_sec_per_lane(req.pcie_gen) else {
        return DualGpuFeasibility {
            frame_bytes: 0,
            required_gbps: 0.0,
            raw_link_gbps: 0.0,
            effective_link_gbps: 0.0,
            serialization_ms: 0.0,
            frame_budget_ms: 0.0,
            warn_ratio: req.warn_ratio,
            verdict: PcieVerdict::InvalidInput,
            notes: vec![format!("Unsupported PCIe generation: {}", req.pcie_gen)],
        };
    };
    if req.lane_width == 0
        || req.width_px == 0
        || req.height_px == 0
        || req.bytes_per_pixel == 0
        || !req.base_fps.is_finite()
        || req.base_fps <= 0.0
    {
        return DualGpuFeasibility {
            frame_bytes: 0,
            required_gbps: 0.0,
            raw_link_gbps: 0.0,
            effective_link_gbps: 0.0,
            serialization_ms: 0.0,
            frame_budget_ms: 0.0,
            warn_ratio: req.warn_ratio,
            verdict: PcieVerdict::InvalidInput,
            notes: vec!["Dimensions, lane width, bpp, and base_fps must be positive.".to_string()],
        };
    }

    let frame_bytes = u64::from(req.width_px)
        .saturating_mul(u64::from(req.height_px))
        .saturating_mul(u64::from(req.bytes_per_pixel));
    let raw_link_bps = per_lane_bps * f64::from(req.lane_width);
    let effective_link_bps = raw_link_bps * EFFECTIVE_DMA_EFFICIENCY;

    let required_gbps = (frame_bytes as f64) * req.base_fps / 1e9;
    let raw_link_gbps = raw_link_bps / 1e9;
    let effective_link_gbps = effective_link_bps / 1e9;
    let serialization_ms = (frame_bytes as f64) / effective_link_bps * 1000.0;
    let frame_budget_ms = 1000.0 / req.base_fps;

    let warn_ratio = if req.warn_ratio.is_finite() && req.warn_ratio > 0.0 {
        req.warn_ratio
    } else {
        DEFAULT_WARN_RATIO
    };

    let mut notes = vec![
        "Estimate: assumes ~88% effective DMA payload efficiency; host-RAM bounce (no P2P DMA) adds memory contention.".to_string(),
    ];

    let verdict = if serialization_ms >= frame_budget_ms {
        notes.push(format!(
            "Hard overflow: 1-frame serialization ({serialization_ms:.2} ms) >= frame budget ({frame_budget_ms:.2} ms)."
        ));
        PcieVerdict::HardOverflow
    } else if serialization_ms > warn_ratio * frame_budget_ms {
        notes.push(format!(
            "Saturation warning (heuristic Estimate, warn_ratio={warn_ratio:.2}): serialization ({serialization_ms:.2} ms) exceeds {:.2} ms.",
            warn_ratio * frame_budget_ms
        ));
        PcieVerdict::SaturationWarning
    } else {
        PcieVerdict::Ok
    };

    DualGpuFeasibility {
        frame_bytes,
        required_gbps,
        raw_link_gbps,
        effective_link_gbps,
        serialization_ms,
        frame_budget_ms,
        warn_ratio,
        verdict,
        notes,
    }
}

/// Maps Frameline's canonical sharpness percentage (`0..=100`, higher = sharper)
/// to `gamescope`'s inverted scale (`20..=0`, lower = sharper).
pub fn sharpness_pct_to_gamescope(pct: u8) -> u8 {
    let clamped = pct.min(100);
    let scaled = (u32::from(100 - clamped) * 20 + 50) / 100;
    scaled as u8
}

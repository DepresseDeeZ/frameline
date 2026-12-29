// SPDX-License-Identifier: Apache-2.0

//! Deterministic fixture replay backend implementing [`MetricsBackend`].

use frameline_core::{
    CaptureHealth, CaptureOpts, FrameSample, FrameType, MetricsBackend, MetricsError,
    SystemSnapshot, TargetFilter,
};

use crate::parsers::{parse_mangohud_csv, parse_metal_hud_log, parse_presentmon_csv};
use crate::ring::FrameRingBuffer;

/// Deterministic replay backend fed from synthetic samples, PresentMon CSV, MangoHud CSV,
/// or macOS `MTL_HUD_LOG_ENABLED=1` logs.
///
/// Guarantees zero heap allocations inside [`MetricsBackend::drain_batch`].
#[derive(Debug, Clone)]
pub struct ReplayFixtureBackend {
    samples: Vec<FrameSample>,
    snapshots: Vec<SystemSnapshot>,
    cursor: usize,
    snapshot_cursor: usize,
    ring: FrameRingBuffer,
    running: bool,
    opts: CaptureOpts,
    captured: u64,
    injected_lost_events: u64,
    notes: Vec<String>,
}

impl ReplayFixtureBackend {
    /// Creates a replay backend from pre-built [`FrameSample`] records.
    pub fn from_samples(samples: Vec<FrameSample>) -> Self {
        Self {
            samples,
            snapshots: Vec::new(),
            cursor: 0,
            snapshot_cursor: 0,
            ring: FrameRingBuffer::new(1),
            running: false,
            opts: CaptureOpts::default(),
            captured: 0,
            injected_lost_events: 0,
            notes: Vec::new(),
        }
    }

    /// Creates a replay backend by parsing a PresentMon v2.6.1 CSV fixture.
    pub fn from_presentmon_csv(csv: &str) -> Result<Self, MetricsError> {
        let samples = parse_presentmon_csv(csv)?;
        Ok(Self::from_samples(samples))
    }

    /// Creates a replay backend by parsing a MangoHud CSV fixture.
    pub fn from_mangohud_csv(csv: &str) -> Result<Self, MetricsError> {
        let rows = parse_mangohud_csv(csv)?;
        let mut snapshots = Vec::with_capacity(rows.len());
        let mut samples = Vec::with_capacity(rows.len());
        for row in rows {
            snapshots.push(SystemSnapshot {
                timestamp_ns: row.sample.present_ts_ns,
                cpu_total_pct: row.cpu_load_pct.unwrap_or(0.0),
                max_single_thread_pct: 0.0,
                gpu_util_pct: row.gpu_load_pct,
                gpu_temp_c: row.gpu_temp_c,
                cpu_temp_c: row.cpu_temp_c,
                gpu_power_w: row.gpu_power_w,
                gpu_power_limited: false,
                thermal_throttling: false,
                vram_used_mb: row.vram_used_mb,
                vram_budget_mb: None,
                shared_gpu_mem_mb: None,
                hard_page_faults_per_sec: 0.0,
            });
            samples.push(row.sample);
        }
        Ok(Self::from_samples(samples).with_snapshots(snapshots))
    }

    /// Creates a replay backend by parsing a macOS `MTL_HUD_LOG_ENABLED=1` log fixture.
    pub fn from_metal_hud_log(log: &str) -> Self {
        let hud = parse_metal_hud_log(log);
        let mut running_ts = 0u64;
        let mut samples = Vec::with_capacity(hud.len());
        let mut snapshots = Vec::with_capacity(hud.len());
        for entry in hud {
            let delta = if entry.frame_ms.is_finite() && entry.frame_ms > 0.0 {
                (entry.frame_ms * 1_000_000.0).round() as u64
            } else {
                0
            };
            running_ts = running_ts.saturating_add(delta);
            let sample = entry.to_frame_sample(running_ts);
            running_ts = sample.present_ts_ns;
            snapshots.push(SystemSnapshot {
                timestamp_ns: sample.present_ts_ns,
                vram_used_mb: entry.memory_mb,
                ..SystemSnapshot::default()
            });
            samples.push(sample);
        }
        Self::from_samples(samples).with_snapshots(snapshots)
    }

    /// Supplies deterministic [`SystemSnapshot`] records returned by `poll_system_snapshot`.
    pub fn with_snapshots(mut self, snapshots: Vec<SystemSnapshot>) -> Self {
        self.snapshots = snapshots;
        self
    }

    /// Injects synthetic lost-event count reported in [`CaptureHealth::lost_events`].
    pub fn with_lost_events(mut self, lost_events: u64) -> Self {
        self.injected_lost_events = lost_events;
        self
    }

    /// Attaches health notes surfaced in [`CaptureHealth::notes`].
    pub fn with_notes(mut self, notes: Vec<String>) -> Self {
        self.notes = notes;
        self
    }

    /// Total number of fixture samples loaded.
    pub fn sample_count(&self) -> usize {
        self.samples.len()
    }

    #[inline]
    fn mask_sample(&self, mut sample: FrameSample) -> FrameSample {
        if !self.opts.track_gpu_busy {
            sample.gpu_busy_ms = 0.0;
            sample.gpu_wait_ms = 0.0;
        }
        if !self.opts.track_pc_latency {
            sample.pc_latency_ms = None;
        }
        if !self.opts.track_frame_type {
            sample.frame_type = FrameType::Application;
        }
        sample
    }

    #[inline]
    fn refill_ring(&mut self) {
        while !self.ring.is_full() && self.cursor < self.samples.len() {
            let sample = self.mask_sample(self.samples[self.cursor]);
            self.ring.try_push(sample);
            self.cursor += 1;
        }
    }
}

impl MetricsBackend for ReplayFixtureBackend {
    fn start_capture(
        &mut self,
        _filter: TargetFilter,
        opts: CaptureOpts,
    ) -> Result<(), MetricsError> {
        if self.running {
            return Err(MetricsError::AlreadyRunning);
        }
        self.ring = FrameRingBuffer::new(opts.ring_capacity.max(1));
        self.opts = opts;
        self.cursor = 0;
        self.snapshot_cursor = 0;
        self.captured = 0;
        self.running = true;
        self.refill_ring();
        Ok(())
    }

    fn drain_batch(&mut self, out: &mut [FrameSample]) -> usize {
        if !self.running || out.is_empty() {
            return 0;
        }
        let mut drained = self.ring.drain_into(out);
        while drained < out.len() && self.cursor < self.samples.len() {
            out[drained] = self.mask_sample(self.samples[self.cursor]);
            drained += 1;
            self.cursor += 1;
        }
        self.refill_ring();
        self.captured = self.captured.saturating_add(drained as u64);
        drained
    }

    fn poll_system_snapshot(&mut self) -> Result<SystemSnapshot, MetricsError> {
        if !self.running {
            return Err(MetricsError::NotRunning);
        }
        if self.snapshots.is_empty() {
            return Ok(SystemSnapshot::default());
        }
        let idx = self.snapshot_cursor.min(self.snapshots.len() - 1);
        self.snapshot_cursor = (self.snapshot_cursor + 1).min(self.snapshots.len() - 1);
        Ok(self.snapshots[idx].clone())
    }

    fn stop_capture(&mut self) -> Result<CaptureHealth, MetricsError> {
        if !self.running {
            return Err(MetricsError::NotRunning);
        }
        self.running = false;
        let lost_events = self
            .injected_lost_events
            .saturating_add(self.ring.dropped_total());
        Ok(CaptureHealth {
            frames_captured: self.captured,
            lost_events,
            notes: self.notes.clone(),
        })
    }
}

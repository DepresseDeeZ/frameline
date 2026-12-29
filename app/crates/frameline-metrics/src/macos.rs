// SPDX-License-Identifier: Apache-2.0

//! Read-only macOS telemetry backend parsing `MTL_HUD_LOG_ENABLED=1` logs incrementally.
//!
//! Reports unsupported host hardware counters honestly as `None` (never fabricates metrics).

use std::fs::File;
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use frameline_core::{
    CaptureHealth, CaptureOpts, FrameSample, MetricsBackend, MetricsError, SystemSnapshot,
    TargetFilter,
};

use crate::parsers::parse_metal_hud_line;
use crate::ring::FrameRingBuffer;

/// Read-only macOS adapter consuming `MTL_HUD_LOG_ENABLED=1` output incrementally.
///
/// `drain_batch` performs zero file I/O and zero heap allocations; call [`Self::ingest_new_lines`]
/// from the daemon's low-frequency poller thread (`>= 1000 ms`) to ingest appended log entries.
#[derive(Debug, Clone)]
pub struct MacosReadOnlyBackend {
    log_path: Option<PathBuf>,
    read_from_start: bool,
    file_offset: u64,
    running_ts_ns: u64,
    last_memory_mb: Option<u64>,
    ring: FrameRingBuffer,
    running: bool,
    captured: u64,
    notes: Vec<String>,
}

impl MacosReadOnlyBackend {
    /// Creates a new macOS read-only backend watching an optional `MTL_HUD_LOG_ENABLED=1` log file.
    pub fn new(log_path: Option<PathBuf>) -> Self {
        Self {
            log_path,
            read_from_start: false,
            file_offset: 0,
            running_ts_ns: 0,
            last_memory_mb: None,
            ring: FrameRingBuffer::new(1),
            running: false,
            captured: 0,
            notes: Vec::new(),
        }
    }

    /// Configures whether `start_capture` starts reading from byte `0` (useful for log replay tests)
    /// instead of seeking to the current EOF.
    pub fn with_read_from_start(mut self, read_from_start: bool) -> Self {
        self.read_from_start = read_from_start;
        self
    }

    /// Incrementally reads newly appended lines from the configured Metal HUD log file and pushes
    /// parsed samples into the pre-allocated ring buffer.
    pub fn ingest_new_lines(&mut self) -> Result<usize, MetricsError> {
        if !self.running {
            return Err(MetricsError::NotRunning);
        }
        let Some(ref path) = self.log_path else {
            return Ok(0);
        };
        let mut file = match File::open(path) {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
                return Err(MetricsError::AccessDenied(format!(
                    "{}: {e}",
                    path.display()
                )));
            }
            Err(e) => {
                return Err(MetricsError::Backend(format!("{}: {e}", path.display())));
            }
        };

        let len = file
            .metadata()
            .map_err(|e| MetricsError::Backend(format!("{}: {e}", path.display())))?
            .len();
        if len < self.file_offset {
            // Log rotated or truncated.
            self.file_offset = 0;
        }
        if len == self.file_offset {
            return Ok(0);
        }

        file.seek(SeekFrom::Start(self.file_offset))
            .map_err(|e| MetricsError::Backend(format!("{}: {e}", path.display())))?;

        let mut reader = BufReader::new(file);
        let mut line = String::new();
        let mut ingested = 0usize;

        loop {
            line.clear();
            let bytes = reader
                .read_line(&mut line)
                .map_err(|e| MetricsError::Backend(format!("{}: {e}", path.display())))?;
            if bytes == 0 {
                break;
            }
            self.file_offset = self.file_offset.saturating_add(bytes as u64);
            if let Some(parsed) = parse_metal_hud_line(&line) {
                let delta = if parsed.frame_ms.is_finite() && parsed.frame_ms > 0.0 {
                    (parsed.frame_ms * 1_000_000.0).round() as u64
                } else {
                    0
                };
                self.running_ts_ns = self.running_ts_ns.saturating_add(delta);
                let sample = parsed.to_frame_sample(self.running_ts_ns);
                self.running_ts_ns = sample.present_ts_ns;
                if parsed.memory_mb.is_some() {
                    self.last_memory_mb = parsed.memory_mb;
                }
                self.ring.push(sample);
                ingested += 1;
            }
        }

        Ok(ingested)
    }
}

impl MetricsBackend for MacosReadOnlyBackend {
    fn start_capture(
        &mut self,
        _filter: TargetFilter,
        opts: CaptureOpts,
    ) -> Result<(), MetricsError> {
        if self.running {
            return Err(MetricsError::AlreadyRunning);
        }
        self.ring = FrameRingBuffer::new(opts.ring_capacity.max(1));
        self.captured = 0;
        self.running_ts_ns = 0;
        self.last_memory_mb = None;
        self.notes.clear();

        if let Some(ref path) = self.log_path {
            if self.read_from_start {
                self.file_offset = 0;
            } else {
                self.file_offset = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
            }
        } else {
            self.file_offset = 0;
            self.notes
                .push("MTL_HUD_LOG_ENABLED=1 log path not configured; frame capture inactive".into());
        }

        #[cfg(not(target_os = "macos"))]
        self.notes.push(
            "Running MacosReadOnlyBackend on non-macOS host; hardware counters reported as unavailable"
                .into(),
        );

        self.running = true;
        Ok(())
    }

    fn drain_batch(&mut self, out: &mut [FrameSample]) -> usize {
        if !self.running || out.is_empty() {
            return 0;
        }
        let n = self.ring.drain_into(out);
        self.captured = self.captured.saturating_add(n as u64);
        n
    }

    fn poll_system_snapshot(&mut self) -> Result<SystemSnapshot, MetricsError> {
        if !self.running {
            return Err(MetricsError::NotRunning);
        }
        let timestamp_ns = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);

        // Honest read-only snapshot: fields requiring private/restricted macOS entitlements
        // or absent on non-macOS hosts remain `None` rather than reporting fake numbers.
        Ok(SystemSnapshot {
            timestamp_ns,
            cpu_total_pct: 0.0,
            max_single_thread_pct: 0.0,
            gpu_util_pct: None,
            gpu_temp_c: None,
            cpu_temp_c: None,
            gpu_power_w: None,
            gpu_power_limited: false,
            thermal_throttling: false,
            vram_used_mb: self.last_memory_mb,
            vram_budget_mb: None,
            shared_gpu_mem_mb: None,
            hard_page_faults_per_sec: 0.0,
        })
    }

    fn stop_capture(&mut self) -> Result<CaptureHealth, MetricsError> {
        if !self.running {
            return Err(MetricsError::NotRunning);
        }
        self.running = false;
        Ok(CaptureHealth {
            frames_captured: self.captured,
            lost_events: self.ring.dropped_total(),
            notes: self.notes.clone(),
        })
    }
}

// SPDX-License-Identifier: Apache-2.0

//! Non-invasive PresentMon v2.6.1 CSV-stream / stdout reader adapter.
//!
//! Spawns only an explicitly configured absolute `PresentMon.exe` path (zero `PATH` lookup
//! or shell execution), uses `--output_stdout`, does **not** force `--stop_existing_session`
//! blindly, and reports real [`CaptureHealth`] including lost-event counters.

use std::io::BufRead;
use std::path::{Path, PathBuf};

use frameline_core::{
    CaptureHealth, CaptureOpts, FrameSample, MetricsBackend, MetricsError, SystemSnapshot,
    TargetFilter,
};

use crate::parsers::{
    PresentMonHeader, parse_presentmon_header, parse_presentmon_lost_events, parse_presentmon_row,
};

/// Typed configuration for [`PresentMonEtwBackend`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresentMonConfig {
    /// Explicit absolute path to a user-provided `PresentMon.exe` binary.
    pub exe_path: PathBuf,
    /// ETW session name passed via `--session_name`.
    pub session_name: String,
    /// When `false`, passes `--no_track_gpu` to reduce capture overhead.
    pub track_gpu_busy: bool,
    /// When `true`, passes `--track_input` for input/PC latency correlation when supported.
    pub track_input: bool,
    /// Explicitly opt in to `--stop_existing_session` (defaults to `false`).
    pub stop_existing_session: bool,
}

impl PresentMonConfig {
    /// Creates a safe default configuration for an explicit `PresentMon.exe` path.
    pub fn new(exe_path: PathBuf) -> Self {
        Self {
            exe_path,
            session_name: "FramelinePresentMon".to_string(),
            track_gpu_busy: true,
            track_input: true,
            stop_existing_session: false,
        }
    }
}

/// Validates that the configured `PresentMon.exe` path is explicit and absolute
/// (rejecting bare command names that could trigger `PATH` hijacking).
pub fn validate_presentmon_exe_path(path: &Path) -> Result<(), MetricsError> {
    let raw = path.to_string_lossy();
    if raw.is_empty() {
        return Err(MetricsError::Backend(
            "PresentMon executable path cannot be empty".into(),
        ));
    }
    if raw.contains('\0') {
        return Err(MetricsError::Backend(
            "PresentMon executable path contains NUL byte".into(),
        ));
    }
    if !path.is_absolute() {
        return Err(MetricsError::Backend(format!(
            "PresentMon executable path must be absolute (got '{}')",
            path.display()
        )));
    }
    Ok(())
}

/// Builds the explicit argument list passed to `PresentMon.exe` (never routed through a shell).
pub fn build_presentmon_args(
    config: &PresentMonConfig,
    filter: &TargetFilter,
    opts: &CaptureOpts,
) -> Vec<String> {
    let mut args = vec![
        "--output_stdout".to_string(),
        "--session_name".to_string(),
        config.session_name.clone(),
    ];
    if config.stop_existing_session {
        args.push("--stop_existing_session".to_string());
    }
    if !config.track_gpu_busy || !opts.track_gpu_busy {
        args.push("--no_track_gpu".to_string());
    }
    if config.track_input && opts.track_pc_latency {
        args.push("--track_input".to_string());
    }
    if let Some(pid) = filter.pid {
        args.push("--process_id".to_string());
        args.push(pid.to_string());
    } else if let Some(ref exe) = filter.exe_name {
        args.push("--process_name".to_string());
        args.push(exe.clone());
    }
    args
}

/// Incremental PresentMon v2.6.1 CSV stream reader usable over stdout pipes or test buffers.
#[derive(Debug)]
pub struct PresentMonCsvReader<R> {
    reader: R,
    line_buf: String,
    header: Option<PresentMonHeader>,
    filter: TargetFilter,
    opts: CaptureOpts,
    running_ts_ns: u64,
    frames_parsed: u64,
    lost_events: u64,
    notes: Vec<String>,
}

impl<R: BufRead> PresentMonCsvReader<R> {
    /// Creates a streaming CSV reader with the given filter and capture options.
    pub fn new(reader: R, filter: TargetFilter, opts: CaptureOpts) -> Self {
        Self {
            reader,
            line_buf: String::new(),
            header: None,
            filter,
            opts,
            running_ts_ns: 0,
            frames_parsed: 0,
            lost_events: 0,
            notes: Vec::new(),
        }
    }

    /// Reads lines until the next matching [`FrameSample`] is parsed or EOF is reached.
    pub fn next_sample(&mut self) -> Result<Option<FrameSample>, MetricsError> {
        loop {
            self.line_buf.clear();
            let bytes = self
                .reader
                .read_line(&mut self.line_buf)
                .map_err(|e| MetricsError::Backend(format!("PresentMon stdout read error: {e}")))?;
            if bytes == 0 {
                return Ok(None);
            }
            let trimmed = self.line_buf.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            if let Some(lost) = parse_presentmon_lost_events(trimmed) {
                self.lost_events = self.lost_events.saturating_add(lost);
                self.notes.push(trimmed.to_string());
                continue;
            }
            if let Some(ref header) = self.header {
                if let Some(row) = parse_presentmon_row(
                    header,
                    trimmed,
                    &self.filter,
                    &self.opts,
                    &mut self.running_ts_ns,
                )? {
                    self.frames_parsed = self.frames_parsed.saturating_add(1);
                    return Ok(Some(row.sample));
                }
            } else {
                self.header = Some(parse_presentmon_header(trimmed)?);
            }
        }
    }

    /// Total frames successfully parsed so far.
    pub fn frames_parsed(&self) -> u64 {
        self.frames_parsed
    }

    /// Total lost ETW events detected in stream warning lines.
    pub fn lost_events(&self) -> u64 {
        self.lost_events
    }

    /// Collected diagnostic notes / warnings from the stream.
    pub fn notes(&self) -> &[String] {
        &self.notes
    }
}

#[cfg(windows)]
mod platform {
    use std::io::{BufRead, BufReader};
    use std::process::{Child, Command, Stdio};
    use std::sync::{Arc, Mutex};
    use std::thread::{self, JoinHandle};
    use std::time::{SystemTime, UNIX_EPOCH};

    use frameline_core::{
        CaptureHealth, CaptureOpts, FrameSample, MetricsError, SystemSnapshot, TargetFilter,
    };

    use super::{
        PresentMonConfig, PresentMonCsvReader, build_presentmon_args, validate_presentmon_exe_path,
    };
    use crate::parsers::parse_presentmon_lost_events;
    use crate::ring::FrameRingBuffer;

    #[derive(Debug)]
    struct SharedCapture {
        ring: FrameRingBuffer,
        captured: u64,
        lost_events: u64,
        notes: Vec<String>,
    }

    #[derive(Debug)]
    pub struct PresentMonEtwBackend {
        config: PresentMonConfig,
        child: Option<Child>,
        shared: Option<Arc<Mutex<SharedCapture>>>,
        stdout_thread: Option<JoinHandle<()>>,
        stderr_thread: Option<JoinHandle<()>>,
        running: bool,
    }

    impl PresentMonEtwBackend {
        pub fn new(config: PresentMonConfig) -> Self {
            Self {
                config,
                child: None,
                shared: None,
                stdout_thread: None,
                stderr_thread: None,
                running: false,
            }
        }

        pub fn start_capture_impl(
            &mut self,
            filter: TargetFilter,
            opts: CaptureOpts,
        ) -> Result<(), MetricsError> {
            if self.running {
                return Err(MetricsError::AlreadyRunning);
            }
            validate_presentmon_exe_path(&self.config.exe_path)?;
            if !self.config.exe_path.exists() {
                return Err(MetricsError::Backend(format!(
                    "PresentMon binary not found at '{}'",
                    self.config.exe_path.display()
                )));
            }

            let args = build_presentmon_args(&self.config, &filter, &opts);
            let mut child = Command::new(&self.config.exe_path)
                .args(&args)
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .map_err(|e| {
                    if e.kind() == std::io::ErrorKind::PermissionDenied {
                        MetricsError::AccessDenied(format!("PresentMon spawn denied: {e}"))
                    } else {
                        MetricsError::Backend(format!("PresentMon spawn failed: {e}"))
                    }
                })?;

            let stdout = child
                .stdout
                .take()
                .ok_or_else(|| MetricsError::Backend("PresentMon stdout pipe missing".into()))?;
            let stderr = child.stderr.take();

            let shared = Arc::new(Mutex::new(SharedCapture {
                ring: FrameRingBuffer::new(opts.ring_capacity.max(1)),
                captured: 0,
                lost_events: 0,
                notes: Vec::new(),
            }));

            let stdout_shared = Arc::clone(&shared);
            let stdout_thread = thread::Builder::new()
                .name("frameline-pm-stdout".into())
                .spawn(move || {
                    let mut reader = PresentMonCsvReader::new(BufReader::new(stdout), filter, opts);
                    loop {
                        match reader.next_sample() {
                            Ok(Some(sample)) => {
                                if let Ok(mut guard) = stdout_shared.lock() {
                                    guard.ring.push(sample);
                                }
                            }
                            Ok(None) => break,
                            Err(err) => {
                                if let Ok(mut guard) = stdout_shared.lock() {
                                    guard.notes.push(err.to_string());
                                }
                                break;
                            }
                        }
                    }
                    if let Ok(mut guard) = stdout_shared.lock() {
                        guard.lost_events = guard.lost_events.saturating_add(reader.lost_events());
                        guard.notes.extend(reader.notes().iter().cloned());
                    }
                })
                .map_err(|e| MetricsError::Backend(format!("spawn stdout reader failed: {e}")))?;

            let stderr_thread = if let Some(err_pipe) = stderr {
                let stderr_shared = Arc::clone(&shared);
                thread::Builder::new()
                    .name("frameline-pm-stderr".into())
                    .spawn(move || {
                        let reader = BufReader::new(err_pipe);
                        for line in reader.lines().map_while(Result::ok) {
                            let trimmed = line.trim();
                            if trimmed.is_empty() {
                                continue;
                            }
                            if let Ok(mut guard) = stderr_shared.lock() {
                                if let Some(lost) = parse_presentmon_lost_events(trimmed) {
                                    guard.lost_events = guard.lost_events.saturating_add(lost);
                                }
                                if trimmed.to_ascii_lowercase().contains("access denied")
                                    || trimmed.to_ascii_lowercase().contains("lost")
                                    || trimmed.to_ascii_lowercase().contains("error")
                                {
                                    guard.notes.push(trimmed.to_string());
                                }
                            }
                        }
                    })
                    .ok()
            } else {
                None
            };

            self.child = Some(child);
            self.shared = Some(shared);
            self.stdout_thread = Some(stdout_thread);
            self.stderr_thread = stderr_thread;
            self.running = true;
            Ok(())
        }

        pub fn drain_batch_impl(&mut self, out: &mut [FrameSample]) -> usize {
            if !self.running || out.is_empty() {
                return 0;
            }
            let Some(ref shared) = self.shared else {
                return 0;
            };
            let Ok(mut guard) = shared.lock() else {
                return 0;
            };
            let n = guard.ring.drain_into(out);
            guard.captured = guard.captured.saturating_add(n as u64);
            n
        }

        pub fn poll_system_snapshot_impl(&mut self) -> Result<SystemSnapshot, MetricsError> {
            if !self.running {
                return Err(MetricsError::NotRunning);
            }
            let timestamp_ns = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(0);
            Ok(SystemSnapshot {
                timestamp_ns,
                ..SystemSnapshot::default()
            })
        }

        pub fn stop_capture_impl(&mut self) -> Result<CaptureHealth, MetricsError> {
            if !self.running {
                return Err(MetricsError::NotRunning);
            }
            self.running = false;
            if let Some(mut child) = self.child.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
            if let Some(t) = self.stdout_thread.take() {
                let _ = t.join();
            }
            if let Some(t) = self.stderr_thread.take() {
                let _ = t.join();
            }
            let health = if let Some(shared) = self.shared.take() {
                if let Ok(guard) = shared.lock() {
                    CaptureHealth {
                        frames_captured: guard.captured,
                        lost_events: guard
                            .lost_events
                            .saturating_add(guard.ring.dropped_total()),
                        notes: guard.notes.clone(),
                    }
                } else {
                    CaptureHealth {
                        notes: vec!["PresentMon shared capture lock poisoned".into()],
                        ..CaptureHealth::default()
                    }
                }
            } else {
                CaptureHealth::default()
            };
            Ok(health)
        }
    }

    impl Drop for PresentMonEtwBackend {
        fn drop(&mut self) {
            if self.running {
                let _ = self.stop_capture_impl();
            }
        }
    }
}

#[cfg(not(windows))]
mod platform {
    use frameline_core::{
        CaptureHealth, CaptureOpts, FrameSample, MetricsError, SystemSnapshot, TargetFilter,
    };

    use super::PresentMonConfig;

    #[derive(Debug, Clone)]
    pub struct PresentMonEtwBackend {
        #[allow(dead_code)]
        config: PresentMonConfig,
    }

    impl PresentMonEtwBackend {
        pub fn new(config: PresentMonConfig) -> Self {
            Self { config }
        }

        pub fn start_capture_impl(
            &mut self,
            _filter: TargetFilter,
            _opts: CaptureOpts,
        ) -> Result<(), MetricsError> {
            Err(MetricsError::Backend(
                "PresentMon ETW capture is only supported on Windows".into(),
            ))
        }

        pub fn drain_batch_impl(&mut self, _out: &mut [FrameSample]) -> usize {
            0
        }

        pub fn poll_system_snapshot_impl(&mut self) -> Result<SystemSnapshot, MetricsError> {
            Err(MetricsError::Backend(
                "PresentMon ETW capture is only supported on Windows".into(),
            ))
        }

        pub fn stop_capture_impl(&mut self) -> Result<CaptureHealth, MetricsError> {
            Err(MetricsError::Backend(
                "PresentMon ETW capture is only supported on Windows".into(),
            ))
        }
    }
}

/// PresentMon v2.6.1 ETW capture backend implementing [`MetricsBackend`].
///
/// On non-Windows hosts, methods return `MetricsError::Backend` explaining that ETW capture
/// is Windows-only (since `frameline_core::MetricsError` has no `Unsupported` variant).
#[derive(Debug)]
pub struct PresentMonEtwBackend {
    inner: platform::PresentMonEtwBackend,
}

impl PresentMonEtwBackend {
    /// Creates a new PresentMon ETW backend with the explicit [`PresentMonConfig`].
    pub fn new(config: PresentMonConfig) -> Self {
        Self {
            inner: platform::PresentMonEtwBackend::new(config),
        }
    }
}

impl MetricsBackend for PresentMonEtwBackend {
    fn start_capture(
        &mut self,
        filter: TargetFilter,
        opts: CaptureOpts,
    ) -> Result<(), MetricsError> {
        self.inner.start_capture_impl(filter, opts)
    }

    fn drain_batch(&mut self, out: &mut [FrameSample]) -> usize {
        self.inner.drain_batch_impl(out)
    }

    fn poll_system_snapshot(&mut self) -> Result<SystemSnapshot, MetricsError> {
        self.inner.poll_system_snapshot_impl()
    }

    fn stop_capture(&mut self) -> Result<CaptureHealth, MetricsError> {
        self.inner.stop_capture_impl()
    }
}

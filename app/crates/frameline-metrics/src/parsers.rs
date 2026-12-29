// SPDX-License-Identifier: Apache-2.0

//! CSV and log parsers for PresentMon v2.6.1, MangoHud, and macOS `MTL_HUD_LOG_ENABLED=1`.

use frameline_core::{CaptureOpts, FrameSample, FrameType, MetricsError, TargetFilter};
use serde::{Deserialize, Serialize};

/// Splits a single CSV line per RFC 4180 (handles quotes, escaped `""`, and surrounding whitespace).
pub fn parse_csv_fields(line: &str) -> Vec<String> {
    let trimmed = line.trim_end_matches(['\r', '\n']);
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut chars = trimmed.chars().peekable();
    let mut in_quotes = false;

    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    current.push('"');
                    chars.next();
                } else {
                    in_quotes = false;
                }
            } else {
                current.push(ch);
            }
        } else {
            match ch {
                ',' => {
                    fields.push(current.trim().to_string());
                    current.clear();
                }
                '"' if current.trim().is_empty() => {
                    current.clear();
                    in_quotes = true;
                }
                _ => current.push(ch),
            }
        }
    }
    fields.push(current.trim().to_string());
    fields
}

fn parse_opt_f64(raw: Option<&str>) -> Option<f64> {
    let s = raw?.trim();
    if s.is_empty()
        || s.eq_ignore_ascii_case("na")
        || s.eq_ignore_ascii_case("n/a")
        || s.eq_ignore_ascii_case("nan")
        || s == "-"
    {
        return None;
    }
    let val = s.parse::<f64>().ok()?;
    if val.is_finite() { Some(val) } else { None }
}

fn parse_opt_positive_f64(raw: Option<&str>) -> Option<f64> {
    let val = parse_opt_f64(raw)?;
    if val > 0.0 { Some(val) } else { None }
}

fn parse_opt_u64(raw: Option<&str>) -> Option<u64> {
    let s = raw?.trim();
    if s.is_empty() || s.eq_ignore_ascii_case("na") || s.eq_ignore_ascii_case("n/a") {
        return None;
    }
    s.parse::<u64>().ok()
}

fn parse_opt_u32(raw: Option<&str>) -> Option<u32> {
    let s = raw?.trim();
    if s.is_empty() || s.eq_ignore_ascii_case("na") || s.eq_ignore_ascii_case("n/a") {
        return None;
    }
    s.parse::<u32>().ok()
}

fn parse_bool_flag(raw: Option<&str>) -> bool {
    match raw.map(str::trim) {
        Some(s) => {
            s == "1"
                || s.eq_ignore_ascii_case("true")
                || s.eq_ignore_ascii_case("yes")
                || s.eq_ignore_ascii_case("y")
        }
        None => false,
    }
}

/// Maps a PresentMon v2.6.1 `FrameType` cell to [`FrameType`].
pub fn parse_presentmon_frame_type(raw: &str) -> FrameType {
    let lower = raw.trim().to_ascii_lowercase();
    if lower.is_empty() {
        return FrameType::Application;
    }
    if matches!(
        lower.as_str(),
        "application" | "app" | "normal" | "rendered" | "0"
    ) {
        FrameType::Application
    } else if lower.contains("generated")
        || lower.contains("interpolat")
        || lower.contains("frame_gen")
        || lower.split(|c: char| !c.is_ascii_alphanumeric()).any(|tok| matches!(tok, "fg" | "afmf" | "lsfg" | "mfg"))
        || lower.contains("dlss_g")
        || lower.contains("fsr3")
        || lower.contains("xess")
        || lower == "1"
    {
        FrameType::Generated
    } else if lower.contains("repeat") || lower.contains("duplicate") || lower == "2" {
        FrameType::Repeated
    } else {
        FrameType::Unknown
    }
}

/// Column mapping parsed from a PresentMon v2.6.1 CSV header line.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PresentMonHeader {
    pub application: Option<usize>,
    pub process_id: Option<usize>,
    pub present_mode: Option<usize>,
    pub dropped: Option<usize>,
    pub frame_type: Option<usize>,
    pub time_in_seconds: Option<usize>,
    pub cpu_start_time_ms: Option<usize>,
    pub ms_between_presents: usize,
    pub ms_between_display_change: Option<usize>,
    pub ms_cpu_busy: Option<usize>,
    pub ms_cpu_wait: Option<usize>,
    pub ms_gpu_busy: Option<usize>,
    pub ms_gpu_active: Option<usize>,
    pub ms_gpu_wait: Option<usize>,
    pub ms_pc_latency: Option<usize>,
    pub layer_index: Option<usize>,
}

/// Full parsed PresentMon v2.6.1 CSV row retaining optional metadata alongside [`FrameSample`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PresentMonRow {
    pub sample: FrameSample,
    pub application: Option<String>,
    pub pid: Option<u32>,
    pub present_mode: Option<String>,
    pub gpu_active_ms: Option<f64>,
}

/// Parses a PresentMon v2.6.1 CSV header line into column indices.
///
/// Requires `MsBetweenPresents`; all other columns are optional and degrade gracefully.
pub fn parse_presentmon_header(line: &str) -> Result<PresentMonHeader, MetricsError> {
    let cols = parse_csv_fields(line);
    let find = |names: &[&str]| -> Option<usize> {
        cols.iter()
            .position(|c| names.iter().any(|n| c.eq_ignore_ascii_case(n)))
    };

    let ms_between_presents = find(&["MsBetweenPresents", "msBetweenPresents"])
        .ok_or_else(|| MetricsError::Parse("PresentMon CSV missing MsBetweenPresents column".into()))?;

    Ok(PresentMonHeader {
        application: find(&["Application"]),
        process_id: find(&["ProcessID", "PID"]),
        present_mode: find(&["PresentMode"]),
        dropped: find(&["Dropped"]),
        frame_type: find(&["FrameType"]),
        time_in_seconds: find(&["TimeInSeconds"]),
        cpu_start_time_ms: find(&["CPUStartTimeInMs", "MsInPresentStartTime"]),
        ms_between_presents,
        ms_between_display_change: find(&["MsBetweenDisplayChange", "msBetweenDisplayChange"]),
        ms_cpu_busy: find(&["MsCPUBusy", "msCPUBusy"]),
        ms_cpu_wait: find(&["MsCPUWait", "msCPUWait"]),
        ms_gpu_busy: find(&["MsGPUBusy", "msGPUBusy"]),
        ms_gpu_active: find(&["MsGPUActive", "msGPUActive"]),
        ms_gpu_wait: find(&["MsGPUWait", "msGPUWait"]),
        ms_pc_latency: find(&[
            "MsPCLatency",
            "MsClickToPhoton",
            "MsAllInputToPhoton",
            "MsInputLatency",
        ]),
        layer_index: find(&["LayerIndex"]),
    })
}

/// Parses a single PresentMon v2.6.1 data row into a [`PresentMonRow`].
///
/// Returns `Ok(None)` if filtered out by `filter` or if the line is blank/comment.
pub fn parse_presentmon_row(
    header: &PresentMonHeader,
    line: &str,
    filter: &TargetFilter,
    opts: &CaptureOpts,
    running_ts_ns: &mut u64,
) -> Result<Option<PresentMonRow>, MetricsError> {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return Ok(None);
    }

    let fields = parse_csv_fields(trimmed);
    let get = |idx: Option<usize>| -> Option<&str> { idx.and_then(|i| fields.get(i).map(String::as_str)) };

    let application = get(header.application)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let pid = parse_opt_u32(get(header.process_id));

    if let Some(target_pid) = filter.pid
        && pid != Some(target_pid)
    {
        return Ok(None);
    }
    if let Some(ref exe) = filter.exe_name {
        let matches = application
            .as_deref()
            .is_some_and(|app| app.eq_ignore_ascii_case(exe));
        if !matches {
            return Ok(None);
        }
    }

    let frame_ms = parse_opt_f64(fields.get(header.ms_between_presents).map(String::as_str))
        .ok_or_else(|| {
            MetricsError::Parse(format!(
                "invalid MsBetweenPresents value in row: {trimmed}"
            ))
        })?;

    let display_ms = parse_opt_f64(get(header.ms_between_display_change)).unwrap_or(frame_ms);
    let cpu_busy_ms = parse_opt_f64(get(header.ms_cpu_busy)).unwrap_or(0.0);
    let cpu_wait_ms = parse_opt_f64(get(header.ms_cpu_wait)).unwrap_or(0.0);
    let gpu_active_ms = parse_opt_f64(get(header.ms_gpu_active));
    let gpu_busy_ms = if opts.track_gpu_busy {
        parse_opt_f64(get(header.ms_gpu_busy))
            .or(gpu_active_ms)
            .unwrap_or(0.0)
    } else {
        0.0
    };
    let gpu_wait_ms = if opts.track_gpu_busy {
        parse_opt_f64(get(header.ms_gpu_wait)).unwrap_or(0.0)
    } else {
        0.0
    };
    let pc_latency_ms = if opts.track_pc_latency {
        parse_opt_positive_f64(get(header.ms_pc_latency))
    } else {
        None
    };
    let frame_type = if opts.track_frame_type {
        get(header.frame_type)
            .map(parse_presentmon_frame_type)
            .unwrap_or(FrameType::Application)
    } else {
        FrameType::Application
    };
    let dropped = parse_bool_flag(get(header.dropped));
    let layer_index = parse_opt_u32(get(header.layer_index)).unwrap_or(0);
    let present_mode = get(header.present_mode)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("na"))
        .map(str::to_string);

    let present_ts_ns = if let Some(sec) = parse_opt_f64(get(header.time_in_seconds)) {
        if sec >= 0.0 {
            let ts = (sec * 1_000_000_000.0).round() as u64;
            *running_ts_ns = ts;
            ts
        } else {
            advance_ts_ns(running_ts_ns, frame_ms)
        }
    } else if let Some(ms) = parse_opt_f64(get(header.cpu_start_time_ms)) {
        if ms >= 0.0 {
            let ts = (ms * 1_000_000.0).round() as u64;
            *running_ts_ns = ts;
            ts
        } else {
            advance_ts_ns(running_ts_ns, frame_ms)
        }
    } else {
        advance_ts_ns(running_ts_ns, frame_ms)
    };

    Ok(Some(PresentMonRow {
        sample: FrameSample {
            present_ts_ns,
            frame_ms,
            display_ms,
            gpu_busy_ms,
            cpu_busy_ms,
            cpu_wait_ms,
            gpu_wait_ms,
            pc_latency_ms,
            frame_type,
            dropped,
            layer_index,
        },
        application,
        pid,
        present_mode,
        gpu_active_ms,
    }))
}

fn advance_ts_ns(running_ts_ns: &mut u64, frame_ms: f64) -> u64 {
    if frame_ms.is_finite() && frame_ms > 0.0 {
        let delta = (frame_ms * 1_000_000.0).round() as u64;
        *running_ts_ns = running_ts_ns.saturating_add(delta);
    }
    *running_ts_ns
}

/// Parses a full PresentMon v2.6.1 CSV document into normalized [`FrameSample`] records.
pub fn parse_presentmon_csv(csv: &str) -> Result<Vec<FrameSample>, MetricsError> {
    parse_presentmon_csv_filtered(csv, &TargetFilter::default(), &CaptureOpts::default())
}

/// Parses a full PresentMon v2.6.1 CSV document applying `filter` and `opts`.
pub fn parse_presentmon_csv_filtered(
    csv: &str,
    filter: &TargetFilter,
    opts: &CaptureOpts,
) -> Result<Vec<FrameSample>, MetricsError> {
    let mut header: Option<PresentMonHeader> = None;
    let mut samples = Vec::new();
    let mut running_ts_ns = 0u64;

    for line in csv.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some(ref hdr) = header {
            if let Some(row) = parse_presentmon_row(hdr, trimmed, filter, opts, &mut running_ts_ns)?
            {
                samples.push(row.sample);
            }
        } else {
            header = Some(parse_presentmon_header(trimmed)?);
        }
    }

    if header.is_none() {
        return Err(MetricsError::Parse("PresentMon CSV is empty".into()));
    }
    Ok(samples)
}

/// Extracts a lost-event count from a PresentMon stderr/warning line, if present.
///
/// Requires explicit event-loss phrases (e.g., `"events lost"`, `"lost events"`, `"events were lost"`)
/// so application names containing `"lost"` (like `LostArk.exe`) never false-match.
pub fn parse_presentmon_lost_events(line: &str) -> Option<u64> {
    let lower = line.to_ascii_lowercase();
    let is_loss_msg = lower.contains("events lost")
        || lower.contains("event lost")
        || lower.contains("lost events")
        || lower.contains("lost event")
        || lower.contains("events were lost")
        || lower.contains("etw events lost");
    if !is_loss_msg {
        return None;
    }
    // Common forms:
    //   "warning: 12 events lost"
    //   "Lost events: 12"
    //   "12 ETW events were lost"
    let tokens: Vec<&str> = line
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .collect();
    if tokens.len() == 1 {
        return tokens[0].parse::<u64>().ok();
    }
    let words: Vec<&str> = lower.split_whitespace().collect();
    for (idx, word) in words.iter().enumerate() {
        if word.contains("lost") {
            if idx > 0
                && let Ok(n) = words[idx - 1]
                    .trim_matches(|c: char| !c.is_ascii_digit())
                    .parse()
            {
                return Some(n);
            }
            if idx > 1
                && matches!(words[idx - 1], "events" | "event" | "were")
                && let Ok(n) = words[idx - 2]
                    .trim_matches(|c: char| !c.is_ascii_digit())
                    .parse()
            {
                return Some(n);
            }
            if idx + 1 < words.len()
                && let Ok(n) = words[idx + 1]
                    .trim_matches(|c: char| !c.is_ascii_digit())
                    .parse()
            {
                return Some(n);
            }
            if idx + 2 < words.len()
                && words[idx + 1].starts_with("event")
                && let Ok(n) = words[idx + 2]
                    .trim_matches(|c: char| !c.is_ascii_digit())
                    .parse()
            {
                return Some(n);
            }
        }
    }
    None
}

/// Parsed MangoHud CSV row containing both [`FrameSample`] and auxiliary host metrics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MangoHudRow {
    pub sample: FrameSample,
    pub fps: Option<f64>,
    pub cpu_load_pct: Option<f64>,
    pub gpu_load_pct: Option<f64>,
    pub cpu_temp_c: Option<f64>,
    pub gpu_temp_c: Option<f64>,
    pub vram_used_mb: Option<u64>,
    pub gpu_power_w: Option<f64>,
    pub cpu_power_w: Option<f64>,
    pub ram_used_mb: Option<u64>,
    pub elapsed_ns: Option<u64>,
}

/// Parses a MangoHud CSV document (with or without its two-line hardware metadata preamble).
pub fn parse_mangohud_csv(csv: &str) -> Result<Vec<MangoHudRow>, MetricsError> {
    let lines: Vec<&str> = csv
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    if lines.is_empty() {
        return Err(MetricsError::Parse("MangoHud CSV is empty".into()));
    }

    // Locate the metrics header row (`frametime` or `fps`).
    let header_idx = lines
        .iter()
        .position(|l| {
            let cols = parse_csv_fields(l);
            cols.iter()
                .any(|c| c.eq_ignore_ascii_case("frametime") || c.eq_ignore_ascii_case("fps"))
        })
        .ok_or_else(|| {
            MetricsError::Parse("MangoHud CSV missing frametime/fps header row".into())
        })?;

    let cols = parse_csv_fields(lines[header_idx]);
    let find = |names: &[&str]| -> Option<usize> {
        cols.iter()
            .position(|c| names.iter().any(|n| c.eq_ignore_ascii_case(n)))
    };

    let idx_fps = find(&["fps"]);
    let idx_frametime = find(&["frametime"]);
    let idx_cpu_load = find(&["cpu_load"]);
    let idx_gpu_load = find(&["gpu_load"]);
    let idx_cpu_temp = find(&["cpu_temp"]);
    let idx_gpu_temp = find(&["gpu_temp"]);
    let idx_vram = find(&["gpu_vram_used", "vram_used", "gpu_vram_used_mb"]);
    let vram_is_mb = idx_vram.is_some_and(|i| cols[i].to_ascii_lowercase().ends_with("_mb"));
    let idx_gpu_power = find(&["gpu_power"]);
    let idx_cpu_power = find(&["cpu_power"]);
    let idx_ram = find(&["ram_used", "ram_used_mb"]);
    let ram_is_mb = idx_ram.is_some_and(|i| cols[i].to_ascii_lowercase().ends_with("_mb"));
    let idx_elapsed = find(&["elapsed"]);

    let mut rows = Vec::new();
    let mut running_ts_ns = 0u64;

    for line in &lines[header_idx + 1..] {
        let fields = parse_csv_fields(line);
        let get = |idx: Option<usize>| -> Option<&str> { idx.and_then(|i| fields.get(i).map(String::as_str)) };

        let fps = parse_opt_positive_f64(get(idx_fps));
        let frame_ms = parse_opt_positive_f64(get(idx_frametime))
            .or_else(|| fps.map(|f| 1000.0 / f))
            .ok_or_else(|| MetricsError::Parse(format!("invalid MangoHud frametime row: {line}")))?;

        let elapsed_ns = parse_opt_u64(get(idx_elapsed));
        let present_ts_ns = if let Some(el) = elapsed_ns {
            running_ts_ns = el;
            el
        } else {
            advance_ts_ns(&mut running_ts_ns, frame_ms)
        };

        let vram_used_mb = parse_opt_f64(get(idx_vram)).map(|v| {
            if vram_is_mb {
                v.max(0.0).round() as u64
            } else {
                (v.max(0.0) * 1024.0).round() as u64
            }
        });
        let ram_used_mb = parse_opt_f64(get(idx_ram)).map(|v| {
            if ram_is_mb {
                v.max(0.0).round() as u64
            } else {
                (v.max(0.0) * 1024.0).round() as u64
            }
        });

        let gpu_load_pct = parse_opt_f64(get(idx_gpu_load));
        let gpu_busy_ms = gpu_load_pct
            .map(|pct| (frame_ms * (pct / 100.0).clamp(0.0, 1.0)).max(0.0))
            .unwrap_or(0.0);

        rows.push(MangoHudRow {
            sample: FrameSample {
                present_ts_ns,
                frame_ms,
                display_ms: frame_ms,
                gpu_busy_ms,
                cpu_busy_ms: 0.0,
                cpu_wait_ms: 0.0,
                gpu_wait_ms: 0.0,
                pc_latency_ms: None,
                frame_type: FrameType::Application,
                dropped: false,
                layer_index: 0,
            },
            fps,
            cpu_load_pct: parse_opt_f64(get(idx_cpu_load)),
            gpu_load_pct,
            cpu_temp_c: parse_opt_f64(get(idx_cpu_temp)),
            gpu_temp_c: parse_opt_f64(get(idx_gpu_temp)),
            vram_used_mb,
            gpu_power_w: parse_opt_f64(get(idx_gpu_power)),
            cpu_power_w: parse_opt_f64(get(idx_cpu_power)),
            ram_used_mb,
            elapsed_ns,
        });
    }

    Ok(rows)
}

/// Parsed macOS `MTL_HUD_LOG_ENABLED=1` log entry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MetalHudSample {
    pub fps: Option<f64>,
    pub frame_ms: f64,
    pub gpu_busy_ms: Option<f64>,
    pub memory_mb: Option<u64>,
    pub present_ts_ns: Option<u64>,
}

impl MetalHudSample {
    /// Converts this Metal HUD log sample into a normalized [`FrameSample`].
    pub fn to_frame_sample(&self, fallback_ts_ns: u64) -> FrameSample {
        FrameSample {
            present_ts_ns: self.present_ts_ns.unwrap_or(fallback_ts_ns),
            frame_ms: self.frame_ms,
            display_ms: self.frame_ms,
            gpu_busy_ms: self.gpu_busy_ms.unwrap_or(0.0),
            cpu_busy_ms: 0.0,
            cpu_wait_ms: 0.0,
            gpu_wait_ms: 0.0,
            pc_latency_ms: None,
            frame_type: FrameType::Application,
            dropped: false,
            layer_index: 0,
        }
    }
}

/// Parses a single macOS `MTL_HUD_LOG_ENABLED=1` line, returning `None` for non-HUD log lines.
///
/// Accepts common formats such as:
/// - `MTL_HUD: fps=60.0 frame_time=16.67ms gpu=12.40ms mem=2048.5MB`
/// - `MetalHUD: 59.8 FPS, 16.72 ms, GPU 11.2 ms, Memory 1980 MB`
/// - `[Metal HUD] fps: 120.0, frame time: 8.33 ms, gpu time: 6.10 ms, allocated: 3.2 GB`
pub fn parse_metal_hud_line(line: &str) -> Option<MetalHudSample> {
    let lower = line.to_ascii_lowercase();
    let has_marker = lower.contains("mtl_hud")
        || lower.contains("metalhud")
        || lower.contains("metal hud");
    if !has_marker {
        return None;
    }

    let fps = extract_metric_number(&lower, &["fps"]);
    let frame_time_ms = extract_metric_number(&lower, &["frame_time", "frametime", "frame time"]);
    let gpu_busy_ms = extract_metric_number(&lower, &["gpu_time", "gpu time", "gpu"]);
    let memory_mb = extract_memory_mb(&lower, &["allocated", "memory", "mem"]);
    let present_ts_ns = extract_metric_number(&lower, &["timestamp", "ts"]).map(|v| {
        if v >= 1_000_000_000.0 {
            v.round() as u64
        } else {
            (v.max(0.0) * 1_000_000_000.0).round() as u64
        }
    });

    // Fallback: look for bare "<num> fps" or "<num> ms" tokens after stripping the marker.
    let fps = fps.or_else(|| extract_number_before_unit(&lower, "fps"));
    let frame_ms = frame_time_ms
        .or_else(|| {
            if gpu_busy_ms.is_none() {
                extract_number_before_unit(&lower, "ms")
            } else {
                // In comma-separated format "59.8 FPS, 16.72 ms, GPU 11.2 ms"
                for seg in lower.split([',', ';', '|']) {
                    if !seg.contains("gpu")
                        && !seg.contains("cpu")
                        && let Some(ms) = extract_number_before_unit(seg, "ms")
                    {
                        return Some(ms);
                    }
                }
                None
            }
        })
        .or_else(|| fps.filter(|&f| f > 0.0).map(|f| 1000.0 / f))?;

    if !frame_ms.is_finite() || frame_ms <= 0.0 {
        return None;
    }

    Some(MetalHudSample {
        fps,
        frame_ms,
        gpu_busy_ms,
        memory_mb,
        present_ts_ns,
    })
}

/// Parses all valid Metal HUD samples from a multi-line log string.
pub fn parse_metal_hud_log(log: &str) -> Vec<MetalHudSample> {
    log.lines().filter_map(parse_metal_hud_line).collect()
}

fn extract_leading_f64(s: &str) -> Option<(f64, &str)> {
    let trimmed = s.trim_start_matches(|c: char| c.is_whitespace() || c == '=' || c == ':');
    let end = trimmed
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == '+'))
        .unwrap_or(trimmed.len());
    if end == 0 {
        return None;
    }
    let val = trimmed[..end].parse::<f64>().ok()?;
    if val.is_finite() {
        Some((val, &trimmed[end..]))
    } else {
        None
    }
}

fn extract_metric_number(lower: &str, keys: &[&str]) -> Option<f64> {
    for &key in keys {
        let mut search = lower;
        while let Some(pos) = search.find(key) {
            let before_ok = pos == 0
                || !search.as_bytes()[pos - 1].is_ascii_alphanumeric()
                    && search.as_bytes()[pos - 1] != b'_';
            let after = &search[pos + key.len()..];
            if before_ok
                && after.starts_with(['=', ':', ' '])
                && let Some((val, _)) = extract_leading_f64(after)
                && val >= 0.0
            {
                return Some(val);
            }
            search = &search[pos + key.len()..];
        }
    }
    None
}

fn extract_memory_mb(lower: &str, keys: &[&str]) -> Option<u64> {
    for &key in keys {
        let mut search = lower;
        while let Some(pos) = search.find(key) {
            let before_ok = pos == 0
                || !search.as_bytes()[pos - 1].is_ascii_alphanumeric()
                    && search.as_bytes()[pos - 1] != b'_';
            let after = &search[pos + key.len()..];
            if before_ok
                && after.starts_with(['=', ':', ' '])
                && let Some((val, rest)) = extract_leading_f64(after)
                && val >= 0.0
            {
                let unit = rest.trim_start();
                let mb = if unit.starts_with("gb") || unit.starts_with("gib") {
                    val * 1024.0
                } else if unit.starts_with("kb") || unit.starts_with("kib") {
                    val / 1024.0
                } else {
                    val
                };
                return Some(mb.round() as u64);
            }
            search = &search[pos + key.len()..];
        }
    }
    None
}

fn extract_number_before_unit(s: &str, unit: &str) -> Option<f64> {
    let mut search = s;
    while let Some(pos) = search.find(unit) {
        let after_ok = pos + unit.len() == search.len()
            || !search.as_bytes()[pos + unit.len()].is_ascii_alphanumeric();
        if after_ok {
            let before = search[..pos].trim_end();
            let start = before
                .rfind(|c: char| !(c.is_ascii_digit() || c == '.'))
                .map(|i| i + 1)
                .unwrap_or(0);
            if start < before.len()
                && let Ok(val) = before[start..].parse::<f64>()
                && val.is_finite()
                && val > 0.0
            {
                return Some(val);
            }
        }
        search = &search[pos + unit.len()..];
    }
    None
}

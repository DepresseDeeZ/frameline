// SPDX-License-Identifier: Apache-2.0

//! Linux `/proc` and sysfs telemetry backend with cross-platform pure parser helpers
//! and a `D3cold` runtime-PM guard that avoids waking sleeping discrete GPUs.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use frameline_core::{
    CaptureHealth, CaptureOpts, FrameSample, MetricsBackend, MetricsError, RuntimePmState,
    SystemSnapshot, TargetFilter,
};
use serde::{Deserialize, Serialize};

use crate::ring::FrameRingBuffer;

/// Parsed CPU jiffies row from `/proc/stat`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ProcStatCpu {
    pub user: u64,
    pub nice: u64,
    pub system: u64,
    pub idle: u64,
    pub iowait: u64,
    pub irq: u64,
    pub softirq: u64,
    pub steal: u64,
}

impl ProcStatCpu {
    /// Sum of all accounted CPU time counters.
    pub fn total(&self) -> u64 {
        self.user
            .saturating_add(self.nice)
            .saturating_add(self.system)
            .saturating_add(self.idle)
            .saturating_add(self.iowait)
            .saturating_add(self.irq)
            .saturating_add(self.softirq)
            .saturating_add(self.steal)
    }

    /// Busy (non-idle, non-iowait) CPU time counters.
    pub fn busy(&self) -> u64 {
        self.total()
            .saturating_sub(self.idle)
            .saturating_sub(self.iowait)
    }

    /// Computes busy utilization percentage (`0.0..=100.0`) relative to an earlier sample.
    pub fn usage_pct(&self, prev: &Self) -> f64 {
        let total_delta = self.total().saturating_sub(prev.total());
        if total_delta == 0 {
            return 0.0;
        }
        let busy_delta = self.busy().saturating_sub(prev.busy());
        (busy_delta as f64 / total_delta as f64 * 100.0).clamp(0.0, 100.0)
    }
}

fn parse_cpu_counters<'a>(fields: impl Iterator<Item = &'a str>) -> Result<ProcStatCpu, MetricsError> {
    let nums: Vec<u64> = fields
        .take(8)
        .map(|s| {
            s.parse::<u64>()
                .map_err(|_| MetricsError::Parse(format!("invalid /proc/stat counter: {s}")))
        })
        .collect::<Result<Vec<_>, _>>()?;
    if nums.len() < 4 {
        return Err(MetricsError::Parse(
            "/proc/stat cpu line has fewer than 4 counters".into(),
        ));
    }
    Ok(ProcStatCpu {
        user: nums[0],
        nice: nums[1],
        system: nums[2],
        idle: nums[3],
        iowait: nums.get(4).copied().unwrap_or(0),
        irq: nums.get(5).copied().unwrap_or(0),
        softirq: nums.get(6).copied().unwrap_or(0),
        steal: nums.get(7).copied().unwrap_or(0),
    })
}

/// Parses the aggregate `cpu ` line from `/proc/stat`.
pub fn parse_proc_stat(contents: &str) -> Result<ProcStatCpu, MetricsError> {
    for line in contents.lines() {
        let mut parts = line.split_whitespace();
        if parts.next() == Some("cpu") {
            return parse_cpu_counters(parts);
        }
    }
    Err(MetricsError::Parse(
        "/proc/stat missing aggregate cpu line".into(),
    ))
}

/// Parses per-core `cpuN` lines from `/proc/stat`.
pub fn parse_proc_stat_per_core(contents: &str) -> Vec<(usize, ProcStatCpu)> {
    let mut cores = Vec::new();
    for line in contents.lines() {
        let mut parts = line.split_whitespace();
        let Some(label) = parts.next() else {
            continue;
        };
        if let Some(idx_str) = label.strip_prefix("cpu")
            && !idx_str.is_empty()
            && let Ok(idx) = idx_str.parse::<usize>()
            && let Ok(counters) = parse_cpu_counters(parts)
        {
            cores.push((idx, counters));
        }
    }
    cores
}

/// Parsed `/proc/<pid>/smaps_rollup` summary (values in KiB).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SmapsRollup {
    pub rss_kb: Option<u64>,
    pub pss_kb: Option<u64>,
    pub pss_anon_kb: Option<u64>,
    pub pss_file_kb: Option<u64>,
    pub pss_shmem_kb: Option<u64>,
    pub private_dirty_kb: Option<u64>,
    pub shared_dirty_kb: Option<u64>,
    pub swap_pss_kb: Option<u64>,
}

impl SmapsRollup {
    /// Returns proportional set size (`Pss:`) converted to MiB (rounded to nearest MiB).
    pub fn pss_mb(&self) -> Option<u64> {
        self.pss_kb.map(|kb| kb.saturating_add(512) / 1024)
    }
}

/// Parses `/proc/<pid>/smaps_rollup`, extracting `Pss:` and companion memory counters.
pub fn parse_smaps_rollup(contents: &str) -> Result<SmapsRollup, MetricsError> {
    let mut out = SmapsRollup::default();
    let mut saw_any = false;
    for line in contents.lines() {
        let Some((key, rest)) = line.split_once(':') else {
            continue;
        };
        let Some(val_str) = rest.split_whitespace().next() else {
            continue;
        };
        let Ok(val_kb) = val_str.parse::<u64>() else {
            continue;
        };
        match key.trim() {
            "Rss" => {
                out.rss_kb = Some(val_kb);
                saw_any = true;
            }
            "Pss" => {
                out.pss_kb = Some(val_kb);
                saw_any = true;
            }
            "Pss_Anon" => {
                out.pss_anon_kb = Some(val_kb);
                saw_any = true;
            }
            "Pss_File" => {
                out.pss_file_kb = Some(val_kb);
                saw_any = true;
            }
            "Pss_Shmem" => {
                out.pss_shmem_kb = Some(val_kb);
                saw_any = true;
            }
            "Private_Dirty" => {
                out.private_dirty_kb = Some(val_kb);
                saw_any = true;
            }
            "Shared_Dirty" => {
                out.shared_dirty_kb = Some(val_kb);
                saw_any = true;
            }
            "SwapPss" => {
                out.swap_pss_kb = Some(val_kb);
                saw_any = true;
            }
            _ => {}
        }
    }
    if !saw_any {
        return Err(MetricsError::Parse(
            "smaps_rollup contains no recognized memory fields".into(),
        ));
    }
    Ok(out)
}

/// Parsed cgroup v2 `cpu.stat` counters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CgroupCpuStat {
    pub usage_usec: u64,
    pub user_usec: u64,
    pub system_usec: u64,
    pub nr_periods: Option<u64>,
    pub nr_throttled: Option<u64>,
    pub throttled_usec: Option<u64>,
}

/// Parses Linux cgroup v2 `cpu.stat` key-value lines.
pub fn parse_cgroup_cpu_stat(contents: &str) -> Result<CgroupCpuStat, MetricsError> {
    let mut stat = CgroupCpuStat::default();
    let mut saw_usage = false;
    for line in contents.lines() {
        let mut parts = line.split_whitespace();
        let (Some(k), Some(v_str)) = (parts.next(), parts.next()) else {
            continue;
        };
        let Ok(v) = v_str.parse::<u64>() else {
            continue;
        };
        match k {
            "usage_usec" => {
                stat.usage_usec = v;
                saw_usage = true;
            }
            "user_usec" => stat.user_usec = v,
            "system_usec" => stat.system_usec = v,
            "nr_periods" => stat.nr_periods = Some(v),
            "nr_throttled" => stat.nr_throttled = Some(v),
            "throttled_usec" => stat.throttled_usec = Some(v),
            _ => {}
        }
    }
    if !saw_usage {
        return Err(MetricsError::Parse(
            "cgroup v2 cpu.stat missing usage_usec".into(),
        ));
    }
    Ok(stat)
}

/// Parses Linux cgroup v2 `memory.current` (bytes).
pub fn parse_cgroup_memory_current(contents: &str) -> Result<u64, MetricsError> {
    let trimmed = contents.trim();
    if trimmed.is_empty() {
        return Err(MetricsError::Parse(
            "cgroup v2 memory.current is empty".into(),
        ));
    }
    trimmed
        .parse::<u64>()
        .map_err(|_| MetricsError::Parse(format!("invalid cgroup v2 memory.current: {trimmed}")))
}

/// Parses PCIe runtime PM status (`/sys/class/drm/.../device/power/runtime_status`).
pub fn parse_gpu_runtime_status(contents: &str) -> RuntimePmState {
    match contents.trim() {
        "active" => RuntimePmState::Active,
        "suspended" => RuntimePmState::Suspended,
        _ => RuntimePmState::Unknown,
    }
}

/// Returns `true` when the `D3cold` guard must skip reading GPU metrics to avoid waking the dGPU.
pub fn should_skip_gpu_poll(pm_status_contents: &str) -> bool {
    parse_gpu_runtime_status(pm_status_contents) == RuntimePmState::Suspended
}

/// Parses a sysfs integer value (e.g., `gpu_busy_percent` or `mem_info_vram_used`).
pub fn parse_sysfs_u64(contents: &str) -> Result<u64, MetricsError> {
    let trimmed = contents.trim();
    trimmed
        .parse::<u64>()
        .map_err(|_| MetricsError::Parse(format!("invalid sysfs integer: {trimmed}")))
}

/// Parses hwmon temperature in millidegrees Celsius (`65000` -> `65.0`).
pub fn parse_hwmon_millideg_c(contents: &str) -> Result<f64, MetricsError> {
    let milli = contents
        .trim()
        .parse::<i64>()
        .map_err(|_| MetricsError::Parse(format!("invalid hwmon millideg C: {}", contents.trim())))?;
    Ok(milli as f64 / 1000.0)
}

/// Parses hwmon power in microwatts (`150000000` -> `150.0`).
pub fn parse_hwmon_microwatts(contents: &str) -> Result<f64, MetricsError> {
    let micro = parse_sysfs_u64(contents)?;
    Ok(micro as f64 / 1_000_000.0)
}

/// Normalized GPU telemetry parsed from sysfs/hwmon text fixtures.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct GpuMetricsSample {
    pub gpu_util_pct: Option<f64>,
    pub gpu_temp_c: Option<f64>,
    pub gpu_power_w: Option<f64>,
    pub vram_used_mb: Option<u64>,
    pub vram_total_mb: Option<u64>,
}

/// Parses key-value text GPU metrics fixtures (binary `amdgpu` `gpu_metrics` table decoding
/// is intentionally gated on verified kernel `kgd_pp_interface.h` revision headers).
pub fn parse_gpu_metrics_kv(contents: &str) -> GpuMetricsSample {
    let mut sample = GpuMetricsSample::default();
    for line in contents.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let sep = if trimmed.contains('=') { '=' } else { ':' };
        let Some((k, v)) = trimmed.split_once(sep) else {
            continue;
        };
        let key = k.trim().to_ascii_lowercase();
        let val = v.trim();
        match key.as_str() {
            "gpu_busy_percent" | "gpu_util_pct" | "gfx_activity" => {
                sample.gpu_util_pct = val.parse::<f64>().ok().filter(|x| x.is_finite());
            }
            "temp_edge_c" | "gpu_temp_c" => {
                sample.gpu_temp_c = val.parse::<f64>().ok().filter(|x| x.is_finite());
            }
            "temp1_input" => {
                sample.gpu_temp_c = parse_hwmon_millideg_c(val).ok();
            }
            "power_w" | "gpu_power_w" | "average_socket_power_w" => {
                sample.gpu_power_w = val.parse::<f64>().ok().filter(|x| x.is_finite());
            }
            "power1_average" | "power1_input" => {
                sample.gpu_power_w = parse_hwmon_microwatts(val).ok();
            }
            "vram_used_bytes" | "mem_info_vram_used" => {
                sample.vram_used_mb = parse_sysfs_u64(val).ok().map(|b| b / (1024 * 1024));
            }
            "vram_used_mb" => {
                sample.vram_used_mb = parse_sysfs_u64(val).ok();
            }
            "vram_total_bytes" | "mem_info_vram_total" => {
                sample.vram_total_mb = parse_sysfs_u64(val).ok().map(|b| b / (1024 * 1024));
            }
            "vram_total_mb" => {
                sample.vram_total_mb = parse_sysfs_u64(val).ok();
            }
            _ => {}
        }
    }
    sample
}

/// Filesystem paths used by [`LinuxProcSysfsBackend`] (overridable for fixture testing on any OS).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinuxProcSysfsConfig {
    pub proc_root: PathBuf,
    pub sys_drm_device: Option<PathBuf>,
    pub cgroup_dir: Option<PathBuf>,
    pub pid: Option<u32>,
}

impl Default for LinuxProcSysfsConfig {
    fn default() -> Self {
        Self {
            proc_root: PathBuf::from("/proc"),
            sys_drm_device: None,
            cgroup_dir: None,
            pid: None,
        }
    }
}

/// Linux `/proc` + sysfs telemetry adapter implementing [`MetricsBackend`].
///
/// Checks `<sys_drm_device>/power/runtime_status` before any GPU sysfs or hwmon read so
/// sleeping dGPUs stay in `D3cold`. `drain_batch` strictly drains the pre-allocated ring buffer
/// with zero heap allocations.
#[derive(Debug, Clone)]
pub struct LinuxProcSysfsBackend {
    config: LinuxProcSysfsConfig,
    ring: FrameRingBuffer,
    running: bool,
    filter: TargetFilter,
    prev_cpu_total: Option<ProcStatCpu>,
    prev_cpu_cores: Vec<(usize, ProcStatCpu)>,
    captured: u64,
    notes: Vec<String>,
    d3cold_note_recorded: bool,
}

impl LinuxProcSysfsBackend {
    /// Creates a backend configured with default `/proc` paths.
    pub fn new() -> Self {
        Self::with_config(LinuxProcSysfsConfig::default())
    }

    /// Creates a backend pointing at explicit `/proc`, DRM sysfs, and cgroup v2 directories.
    pub fn with_config(config: LinuxProcSysfsConfig) -> Self {
        Self {
            config,
            ring: FrameRingBuffer::new(1),
            running: false,
            filter: TargetFilter::default(),
            prev_cpu_total: None,
            prev_cpu_cores: Vec::new(),
            captured: 0,
            notes: Vec::new(),
            d3cold_note_recorded: false,
        }
    }

    /// Pushes a parsed frametime sample (e.g. from MangoHud/gamescope pipe) into the ring buffer.
    /// Zero heap allocations.
    pub fn push_sample(&mut self, sample: FrameSample) -> bool {
        self.ring.push(sample)
    }

    /// Checks the configured DRM device's runtime PM state (`D3cold` guard).
    pub fn read_dgpu_pm_state(&self) -> RuntimePmState {
        let Some(ref dev) = self.config.sys_drm_device else {
            return RuntimePmState::Unknown;
        };
        let status_path = dev.join("power").join("runtime_status");
        match fs::read_to_string(status_path) {
            Ok(text) => parse_gpu_runtime_status(&text),
            Err(_) => RuntimePmState::Unknown,
        }
    }

    /// Reads and parses `<proc_root>/<pid>/smaps_rollup`.
    pub fn read_process_smaps_rollup(&self, pid: u32) -> Result<SmapsRollup, MetricsError> {
        let path = self.config.proc_root.join(pid.to_string()).join("smaps_rollup");
        let text = fs::read_to_string(&path).map_err(|e| map_io_err(&path, e))?;
        parse_smaps_rollup(&text)
    }

    /// Reads and parses `<cgroup_dir>/cpu.stat` if configured.
    pub fn read_cgroup_cpu_stat(&self) -> Result<Option<CgroupCpuStat>, MetricsError> {
        let Some(ref dir) = self.config.cgroup_dir else {
            return Ok(None);
        };
        let path = dir.join("cpu.stat");
        let text = fs::read_to_string(&path).map_err(|e| map_io_err(&path, e))?;
        parse_cgroup_cpu_stat(&text).map(Some)
    }

    /// Reads and parses `<cgroup_dir>/memory.current` if configured.
    pub fn read_cgroup_memory_current(&self) -> Result<Option<u64>, MetricsError> {
        let Some(ref dir) = self.config.cgroup_dir else {
            return Ok(None);
        };
        let path = dir.join("memory.current");
        let text = fs::read_to_string(&path).map_err(|e| map_io_err(&path, e))?;
        parse_cgroup_memory_current(&text).map(Some)
    }

    fn read_gpu_metrics_guarded(&mut self) -> GpuMetricsSample {
        let Some(ref dev) = self.config.sys_drm_device else {
            return GpuMetricsSample::default();
        };
        if self.read_dgpu_pm_state() == RuntimePmState::Suspended {
            if !self.d3cold_note_recorded {
                self.notes.push(format!(
                    "Skipped GPU telemetry read: {} suspended in D3cold",
                    dev.display()
                ));
                self.d3cold_note_recorded = true;
            }
            return GpuMetricsSample::default();
        }

        let mut sample = GpuMetricsSample::default();
        if let Ok(text) = fs::read_to_string(dev.join("gpu_busy_percent")) {
            sample.gpu_util_pct = parse_sysfs_u64(&text).ok().map(|v| v as f64);
        }
        if let Ok(text) = fs::read_to_string(dev.join("mem_info_vram_used")) {
            sample.vram_used_mb = parse_sysfs_u64(&text).ok().map(|b| b / (1024 * 1024));
        }
        if let Ok(text) = fs::read_to_string(dev.join("mem_info_vram_total")) {
            sample.vram_total_mb = parse_sysfs_u64(&text).ok().map(|b| b / (1024 * 1024));
        }
        if let Some(hwmon) = find_first_hwmon_dir(&dev.join("hwmon")) {
            if let Ok(text) = fs::read_to_string(hwmon.join("temp1_input")) {
                sample.gpu_temp_c = parse_hwmon_millideg_c(&text).ok();
            }
            let power_path = hwmon.join("power1_average");
            let power_fallback = hwmon.join("power1_input");
            if let Ok(text) = fs::read_to_string(power_path) {
                sample.gpu_power_w = parse_hwmon_microwatts(&text).ok();
            } else if let Ok(text) = fs::read_to_string(power_fallback) {
                sample.gpu_power_w = parse_hwmon_microwatts(&text).ok();
            }
        }
        sample
    }

    /// Returns the active target PID (`filter.pid` falling back to `config.pid`).
    pub fn effective_pid(&self) -> Option<u32> {
        self.filter.pid.or(self.config.pid)
    }
}

impl Default for LinuxProcSysfsBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl MetricsBackend for LinuxProcSysfsBackend {
    fn start_capture(
        &mut self,
        filter: TargetFilter,
        opts: CaptureOpts,
    ) -> Result<(), MetricsError> {
        if self.running {
            return Err(MetricsError::AlreadyRunning);
        }
        self.ring = FrameRingBuffer::new(opts.ring_capacity.max(1));
        self.filter = filter;
        self.prev_cpu_total = None;
        self.prev_cpu_cores.clear();
        self.captured = 0;
        self.notes.clear();
        self.d3cold_note_recorded = false;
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
        let stat_path = self.config.proc_root.join("stat");
        let stat_text = fs::read_to_string(&stat_path).map_err(|e| map_io_err(&stat_path, e))?;
        let cur_total = parse_proc_stat(&stat_text)?;
        let cur_cores = parse_proc_stat_per_core(&stat_text);

        let cpu_total_pct = self
            .prev_cpu_total
            .as_ref()
            .map(|prev| cur_total.usage_pct(prev))
            .unwrap_or(0.0);

        let mut max_single_thread_pct = 0.0f64;
        if !self.prev_cpu_cores.is_empty() {
            for &(idx, ref cur_c) in &cur_cores {
                if let Some((_, prev_c)) = self.prev_cpu_cores.iter().find(|(pi, _)| *pi == idx) {
                    let pct = cur_c.usage_pct(prev_c);
                    if pct > max_single_thread_pct {
                        max_single_thread_pct = pct;
                    }
                }
            }
        }
        self.prev_cpu_total = Some(cur_total);
        self.prev_cpu_cores = cur_cores;

        let gpu = self.read_gpu_metrics_guarded();

        let timestamp_ns = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);

        Ok(SystemSnapshot {
            timestamp_ns,
            cpu_total_pct,
            max_single_thread_pct,
            gpu_util_pct: gpu.gpu_util_pct,
            gpu_temp_c: gpu.gpu_temp_c,
            cpu_temp_c: None,
            gpu_power_w: gpu.gpu_power_w,
            gpu_power_limited: false,
            thermal_throttling: false,
            vram_used_mb: gpu.vram_used_mb,
            vram_budget_mb: gpu.vram_total_mb,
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

fn find_first_hwmon_dir(hwmon_root: &Path) -> Option<PathBuf> {
    let entries = fs::read_dir(hwmon_root).ok()?;
    let mut dirs: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    dirs.into_iter().next()
}

fn map_io_err(path: &Path, err: std::io::Error) -> MetricsError {
    if err.kind() == std::io::ErrorKind::PermissionDenied {
        MetricsError::AccessDenied(format!("{}: {err}", path.display()))
    } else {
        MetricsError::Backend(format!("{}: {err}", path.display()))
    }
}

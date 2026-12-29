// SPDX-License-Identifier: Apache-2.0

//! Pre-allocated ring buffers, telemetry capture adapters, benchmark engine, and FFT spike detector.

#![forbid(unsafe_code)]

pub mod bench;
pub mod fft;
pub mod linux;
pub mod macos;
pub mod parsers;
pub mod presentmon;
pub mod replay;
pub mod ring;

pub use bench::{
    AbBenchmarkReport, BenchConfig, BenchError, MIN_BENCH_RUNS, MIN_DURATION_SECS, MIN_WARMUP_RUNS,
    PairOrder, PreflightFailure, PreflightState, RECOMMENDED_BENCH_RUNS, RunSummary,
    SelfTestReport, compute_fg_summary, run_ab_benchmark, run_self_test_check,
    validate_bench_preflight,
};
pub use fft::{
    FftSpikeConfig, PeriodicSpikeResult, detect_periodic_spikes, fft_radix2_in_place,
};
pub use linux::{
    CgroupCpuStat, GpuMetricsSample, LinuxProcSysfsBackend, LinuxProcSysfsConfig, ProcStatCpu,
    SmapsRollup, parse_cgroup_cpu_stat, parse_cgroup_memory_current, parse_gpu_metrics_kv,
    parse_gpu_runtime_status, parse_hwmon_microwatts, parse_hwmon_millideg_c, parse_proc_stat,
    parse_proc_stat_per_core, parse_smaps_rollup, parse_sysfs_u64, should_skip_gpu_poll,
};
pub use macos::MacosReadOnlyBackend;
pub use parsers::{
    MangoHudRow, MetalHudSample, PresentMonHeader, PresentMonRow, parse_csv_fields,
    parse_mangohud_csv, parse_metal_hud_line, parse_metal_hud_log, parse_presentmon_csv,
    parse_presentmon_csv_filtered, parse_presentmon_frame_type, parse_presentmon_header,
    parse_presentmon_lost_events, parse_presentmon_row,
};
pub use presentmon::{
    PresentMonConfig, PresentMonCsvReader, PresentMonEtwBackend, build_presentmon_args,
    validate_presentmon_exe_path,
};
pub use replay::ReplayFixtureBackend;
pub use ring::FrameRingBuffer;

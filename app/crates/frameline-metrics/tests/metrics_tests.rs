// SPDX-License-Identifier: Apache-2.0

//! Comprehensive tests for `frameline-metrics`:
//! - Ring buffer FIFO ordering and overflow accounting
//! - Golden CSV / log fixture parsers (PresentMon v2.6.1, MangoHud, `MTL_HUD_LOG_ENABLED=1`)
//! - Linux `/proc`, `smaps_rollup`, cgroup v2, hwmon, and `D3cold` guard pure parsers + mock dir backend
//! - macOS incremental log reader backend
//! - PresentMon path validation, argument builder, and streaming CSV reader
//! - Pure-Rust FFT periodic-spike detector (1000 ms spike, 500 ms spike, flat/clean series)
//! - Benchmark orchestrator pre-flight gates, interleaved N=5 A/B Student-t CI, and FG 3-column split

use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use frameline_core::{
    CaptureHealth, CaptureOpts, ComparisonVerdict, FrameSample, FrameType, LatencySource,
    MetricsBackend, OutlierFilter, RuntimePmState, TargetFilter, compute_benchmark_stats,
    evaluate_paired_comparison, ComparisonInput,
};
use frameline_metrics::{
    BenchConfig, BenchError, FftSpikeConfig, FrameRingBuffer, LinuxProcSysfsBackend,
    LinuxProcSysfsConfig, MacosReadOnlyBackend, PairOrder, PreflightFailure, PreflightState,
    PresentMonConfig, PresentMonCsvReader, PresentMonEtwBackend, ReplayFixtureBackend,
    build_presentmon_args, compute_fg_summary, detect_periodic_spikes, parse_cgroup_cpu_stat,
    parse_cgroup_memory_current, parse_gpu_metrics_kv, parse_gpu_runtime_status,
    parse_hwmon_microwatts, parse_hwmon_millideg_c, parse_mangohud_csv, parse_metal_hud_log,
    parse_presentmon_csv, parse_presentmon_header, parse_presentmon_lost_events,
    parse_presentmon_row, parse_proc_stat, parse_proc_stat_per_core, parse_smaps_rollup,
    run_ab_benchmark, run_self_test_check, should_skip_gpu_poll, validate_bench_preflight,
    validate_presentmon_exe_path,
};

fn make_sample(ts_ns: u64, frame_ms: f64, frame_type: FrameType, pcl: Option<f64>) -> FrameSample {
    FrameSample {
        present_ts_ns: ts_ns,
        frame_ms,
        display_ms: frame_ms,
        gpu_busy_ms: frame_ms * 0.75,
        cpu_busy_ms: frame_ms * 0.4,
        cpu_wait_ms: frame_ms * 0.2,
        gpu_wait_ms: frame_ms * 0.1,
        pc_latency_ms: pcl,
        frame_type,
        dropped: false,
        layer_index: 0,
    }
}

fn make_constant_series(count: usize, frame_ms: f64, pcl: Option<f64>) -> Vec<FrameSample> {
    let mut ts = 0u64;
    (0..count)
        .map(|_| {
            ts += (frame_ms * 1_000_000.0).round() as u64;
            make_sample(ts, frame_ms, FrameType::Application, pcl)
        })
        .collect()
}

fn unique_temp_dir(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "frameline-metrics-{name}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn ring_buffer_fifo_wrap_and_overwrite() {
    let mut ring = FrameRingBuffer::new(4);
    assert_eq!(ring.capacity(), 4);
    assert!(ring.is_empty());

    for i in 1..=4 {
        assert!(ring.push(make_sample(i, i as f64, FrameType::Application, None)));
    }
    assert!(ring.is_full());
    assert_eq!(ring.dropped_total(), 0);

    // Overwrite oldest (1) with 5.
    assert!(!ring.push(make_sample(5, 5.0, FrameType::Application, None)));
    assert_eq!(ring.dropped_total(), 1);
    assert_eq!(ring.pushed_total(), 5);

    // Non-overwriting try_push rejects while full.
    assert!(!ring.try_push(make_sample(6, 6.0, FrameType::Application, None)));
    assert_eq!(ring.dropped_total(), 2);

    let mut out = [FrameSample::default(); 4];
    let n = ring.drain_into(&mut out);
    assert_eq!(n, 4);
    assert_eq!(out[0].present_ts_ns, 2);
    assert_eq!(out[1].present_ts_ns, 3);
    assert_eq!(out[2].present_ts_ns, 4);
    assert_eq!(out[3].present_ts_ns, 5);
    assert!(ring.is_empty());
}

#[test]
fn presentmon_v261_golden_csv_and_missing_optional_columns() {
    let csv = "\
Application,ProcessID,PresentMode,Dropped,FrameType,TimeInSeconds,MsBetweenPresents,MsCPUBusy,MsGPUBusy,MsGPUActive,MsPCLatency
game.exe,4242,Hardware: Independent Flip,0,Application,0.016667,16.667,6.2,13.5,14.1,24.5
game.exe,4242,Hardware: Independent Flip,0,Generated,0.025000,8.333,1.1,2.0,2.2,NA
LostArk.exe,9999,Composed: Flip,1,Repeated,0.041667,16.667,5.0,10.0,10.5,31.2
";
    let samples = parse_presentmon_csv(csv).expect("parse presentmon csv");
    assert_eq!(samples.len(), 3);
    assert!((samples[0].frame_ms - 16.667).abs() < 1e-6);
    assert!((samples[0].gpu_busy_ms - 13.5).abs() < 1e-6);
    assert_eq!(samples[0].pc_latency_ms, Some(24.5));
    assert_eq!(samples[0].frame_type, FrameType::Application);

    assert_eq!(samples[1].frame_type, FrameType::Generated);
    assert_eq!(samples[1].pc_latency_ms, None);

    assert!(samples[2].dropped);
    assert_eq!(samples[2].frame_type, FrameType::Repeated);
    assert_eq!(samples[2].pc_latency_ms, Some(31.2));

    // Minimal header with only MsBetweenPresents and MsGPUActive / MsClickToPhoton fallback.
    let minimal = "MsBetweenPresents,MsGPUActive,MsClickToPhoton\n10.0,7.5,18.0\n";
    let hdr = parse_presentmon_header("MsBetweenPresents,MsGPUActive,MsClickToPhoton").unwrap();
    let mut ts = 0u64;
    let row = parse_presentmon_row(
        &hdr,
        "10.0,7.5,18.0",
        &TargetFilter::default(),
        &CaptureOpts::default(),
        &mut ts,
    )
    .unwrap()
    .unwrap();
    assert!((row.sample.gpu_busy_ms - 7.5).abs() < 1e-6);
    assert_eq!(row.gpu_active_ms, Some(7.5));
    assert_eq!(row.sample.pc_latency_ms, Some(18.0));
    assert_eq!(parse_presentmon_csv(minimal).unwrap().len(), 1);

    // LostArk.exe row must NOT trigger lost-event detection.
    assert_eq!(parse_presentmon_lost_events("LostArk.exe,9999,Composed: Flip,1"), None);
    assert_eq!(parse_presentmon_lost_events("warning: 17 events lost"), Some(17));
    assert_eq!(parse_presentmon_lost_events("Lost events: 4"), Some(4));

    // ReplayFixtureBackend from PresentMon CSV + injected lost events.
    let mut backend = ReplayFixtureBackend::from_presentmon_csv(csv)
        .expect("replay from csv")
        .with_lost_events(3);
    backend
        .start_capture(TargetFilter::default(), CaptureOpts::default())
        .unwrap();
    let mut buf = [FrameSample::default(); 8];
    assert_eq!(backend.drain_batch(&mut buf), 3);
    let health = backend.stop_capture().unwrap();
    assert_eq!(health.frames_captured, 3);
    assert_eq!(health.lost_events, 3);
}

#[test]
fn mangohud_golden_csv_parser() {
    let csv = "\
os,cpu,gpu,ram,kernel,driver,cpuscheduler
Linux,Ryzen 7 7800X3D,RX 7900 XTX,32000,6.12,mesa 24.3,eevdf
fps,frametime,cpu_load,gpu_load,cpu_temp,gpu_temp,gpu_vram_used,gpu_power,ram_used,elapsed
60.0,16.67,35.5,92.0,61.0,68.0,6.5,245.2,12.25,16670000
120.0,8.33,40.0,88.0,62.0,69.0,6.5,250.0,12.5,25000000
";
    let rows = parse_mangohud_csv(csv).expect("parse mangohud csv");
    assert_eq!(rows.len(), 2);
    assert!((rows[0].sample.frame_ms - 16.67).abs() < 1e-6);
    assert_eq!(rows[0].cpu_load_pct, Some(35.5));
    assert_eq!(rows[0].gpu_load_pct, Some(92.0));
    assert_eq!(rows[0].vram_used_mb, Some(6656));
    assert_eq!(rows[0].gpu_power_w, Some(245.2));
    assert_eq!(rows[0].elapsed_ns, Some(16_670_000));
    assert_eq!(rows[1].sample.present_ts_ns, 25_000_000);
}

#[test]
fn metal_hud_log_parser_and_incremental_macos_backend() {
    let log = "\
some unrelated stderr line
MTL_HUD: fps=60.0 frame_time=16.67ms gpu=12.40ms mem=2048.5MB
MetalHUD: 59.8 FPS, 16.72 ms, GPU 11.2 ms, Memory 1980 MB
[Metal HUD] fps: 120.0, frame time: 8.33 ms, gpu time: 6.10 ms, allocated: 3.2 GB
";
    let parsed = parse_metal_hud_log(log);
    assert_eq!(parsed.len(), 3);
    assert!((parsed[0].frame_ms - 16.67).abs() < 1e-6);
    assert_eq!(parsed[0].gpu_busy_ms, Some(12.40));
    assert_eq!(parsed[0].memory_mb, Some(2049));

    assert!((parsed[1].frame_ms - 16.72).abs() < 1e-6);
    assert_eq!(parsed[1].gpu_busy_ms, Some(11.2));
    assert_eq!(parsed[1].memory_mb, Some(1980));

    assert!((parsed[2].frame_ms - 8.33).abs() < 1e-6);
    assert_eq!(parsed[2].gpu_busy_ms, Some(6.10));
    assert_eq!(parsed[2].memory_mb, Some(3277));

    // Test incremental log ingestion on MacosReadOnlyBackend.
    let dir = unique_temp_dir("macos-hud");
    let log_path = dir.join("metal_hud.log");
    fs::write(
        &log_path,
        "MTL_HUD: fps=60.0 frame_time=16.67ms gpu=12.0ms mem=2048MB\n",
    )
    .unwrap();

    let mut backend = MacosReadOnlyBackend::new(Some(log_path.clone())).with_read_from_start(true);
    backend
        .start_capture(TargetFilter::default(), CaptureOpts::default())
        .unwrap();
    assert_eq!(backend.ingest_new_lines().unwrap(), 1);

    // Append second line.
    let mut existing = fs::read_to_string(&log_path).unwrap();
    existing.push_str("MTL_HUD: fps=120.0 frame_time=8.33ms gpu=6.0ms mem=2100MB\n");
    fs::write(&log_path, existing).unwrap();
    assert_eq!(backend.ingest_new_lines().unwrap(), 1);

    let mut out = [FrameSample::default(); 8];
    assert_eq!(backend.drain_batch(&mut out), 2);
    let snap = backend.poll_system_snapshot().unwrap();
    assert_eq!(snap.vram_used_mb, Some(2100));
    assert_eq!(snap.gpu_temp_c, None);
    let health = backend.stop_capture().unwrap();
    assert_eq!(health.frames_captured, 2);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn linux_pure_parsers_and_d3cold_guard() {
    let proc_stat = "\
cpu  1000 100 500 8000 200 50 50 0 0 0
cpu0 600 50 250 3900 100 25 25 0 0 0
cpu1 400 50 250 4100 100 25 25 0 0 0
";
    let agg = parse_proc_stat(proc_stat).unwrap();
    assert_eq!(agg.user, 1000);
    assert_eq!(agg.idle, 8000);
    let cores = parse_proc_stat_per_core(proc_stat);
    assert_eq!(cores.len(), 2);

    let smaps = "\
55a8f0000000-7fff00000000 ---p 00000000 00:00 0 [rollup]
Rss:              524288 kB
Pss:              262144 kB
Pss_Anon:         200000 kB
Pss_File:          60000 kB
Pss_Shmem:          2144 kB
Private_Dirty:    180000 kB
Shared_Dirty:       4096 kB
SwapPss:             512 kB
";
    let rollup = parse_smaps_rollup(smaps).unwrap();
    assert_eq!(rollup.pss_kb, Some(262_144));
    assert_eq!(rollup.pss_mb(), Some(256));
    assert_eq!(rollup.rss_kb, Some(524_288));
    assert_eq!(rollup.swap_pss_kb, Some(512));

    let cgroup_cpu = "\
usage_usec 12345678
user_usec 10000000
system_usec 2345678
nr_periods 100
nr_throttled 5
throttled_usec 50000
";
    let cg = parse_cgroup_cpu_stat(cgroup_cpu).unwrap();
    assert_eq!(cg.usage_usec, 12_345_678);
    assert_eq!(cg.nr_throttled, Some(5));
    assert_eq!(parse_cgroup_memory_current("1073741824\n").unwrap(), 1_073_741_824);
    assert!(parse_cgroup_memory_current("max\n").is_err());

    assert_eq!(parse_gpu_runtime_status("suspended\n"), RuntimePmState::Suspended);
    assert!(should_skip_gpu_poll("suspended\n"));
    assert!(!should_skip_gpu_poll("active\n"));
    assert!((parse_hwmon_millideg_c("67500\n").unwrap() - 67.5).abs() < 1e-6);
    assert!((parse_hwmon_microwatts("185000000\n").unwrap() - 185.0).abs() < 1e-6);

    let kv = parse_gpu_metrics_kv(
        "gpu_busy_percent=84\ntemp1_input=65000\npower1_average=150000000\nmem_info_vram_used=4294967296\n",
    );
    assert_eq!(kv.gpu_util_pct, Some(84.0));
    assert_eq!(kv.gpu_temp_c, Some(65.0));
    assert_eq!(kv.gpu_power_w, Some(150.0));
    assert_eq!(kv.vram_used_mb, Some(4096));

    // Mock directory backend verifying D3cold guard skips sleeping GPU reads.
    let dir = unique_temp_dir("linux-d3cold");
    let drm = dir.join("drm_dev");
    let pm = drm.join("power");
    fs::create_dir_all(&pm).unwrap();
    fs::write(dir.join("stat"), proc_stat).unwrap();
    fs::write(pm.join("runtime_status"), "suspended\n").unwrap();
    fs::write(drm.join("gpu_busy_percent"), "99\n").unwrap();

    let mut backend = LinuxProcSysfsBackend::with_config(LinuxProcSysfsConfig {
        proc_root: dir.clone(),
        sys_drm_device: Some(drm),
        cgroup_dir: None,
        pid: Some(1234),
    });
    backend
        .start_capture(TargetFilter::default(), CaptureOpts::default())
        .unwrap();
    let snap = backend.poll_system_snapshot().unwrap();
    assert_eq!(snap.gpu_util_pct, None, "D3cold guard must skip sleeping dGPU read");
    let health = backend.stop_capture().unwrap();
    assert!(health.notes.iter().any(|n| n.contains("D3cold")));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn presentmon_path_validation_args_and_stream_reader() {
    assert!(validate_presentmon_exe_path(Path::new("PresentMon.exe")).is_err());
    assert!(validate_presentmon_exe_path(Path::new("")).is_err());

    #[cfg(windows)]
    let abs = PathBuf::from(r"C:\Tools\PresentMon\PresentMon.exe");
    #[cfg(not(windows))]
    let abs = PathBuf::from("/opt/presentmon/PresentMon");
    assert!(validate_presentmon_exe_path(&abs).is_ok());

    let cfg = PresentMonConfig::new(abs.clone());
    let args = build_presentmon_args(
        &cfg,
        &TargetFilter {
            pid: Some(777),
            exe_name: None,
            track_all_foreground: false,
        },
        &CaptureOpts {
            track_gpu_busy: false,
            track_pc_latency: true,
            track_frame_type: true,
            ring_capacity: 1024,
        },
    );
    assert!(args.contains(&"--output_stdout".to_string()));
    assert!(!args.contains(&"--stop_existing_session".to_string()));
    assert!(args.contains(&"--no_track_gpu".to_string()));
    assert!(args.contains(&"--process_id".to_string()));
    assert!(args.contains(&"777".to_string()));

    let stream = "\
Application,ProcessID,MsBetweenPresents,MsGPUBusy,MsPCLatency
warning: 5 events lost
Game.exe,777,16.5,12.0,22.0
Game.exe,777,16.7,12.2,22.5
";
    let mut reader = PresentMonCsvReader::new(
        Cursor::new(stream.as_bytes()),
        TargetFilter::default(),
        CaptureOpts::default(),
    );
    let mut got = Vec::new();
    while let Some(s) = reader.next_sample().unwrap() {
        got.push(s);
    }
    assert_eq!(got.len(), 2);
    assert_eq!(reader.lost_events(), 5);
    assert_eq!(reader.frames_parsed(), 2);

    #[cfg(not(windows))]
    {
        let mut backend = PresentMonEtwBackend::new(PresentMonConfig::new(abs));
        assert!(backend
            .start_capture(TargetFilter::default(), CaptureOpts::default())
            .is_err());
    }
    #[cfg(windows)]
    {
        let _ = PresentMonEtwBackend::new(PresentMonConfig::new(abs));
    }
}

#[test]
fn fft_detects_1000ms_periodic_spike_and_passes_clean_series() {
    let cfg = FftSpikeConfig::default();

    // Clean flat 60 FPS series -> zero false alarms.
    let clean = vec![16.666_667; 1024];
    let clean_res = detect_periodic_spikes(&clean, &cfg);
    assert!(!clean_res.has_periodic_spike);
    assert_eq!(clean_res.dominant_period_ms, None);

    // Self-test check passes on clean series with 0 lost events.
    let pass_report = run_self_test_check(&clean, &CaptureHealth::default(), &cfg);
    assert!(pass_report.passed);

    // Injected 1000 ms (60-frame at 60 FPS) periodic spike (+25 ms stutter).
    let mut spiked = vec![16.666_667; 1024];
    for i in (0..spiked.len()).step_by(60) {
        spiked[i] = 41.666_667;
    }
    let spike_res = detect_periodic_spikes(&spiked, &cfg);
    assert!(
        spike_res.has_periodic_spike,
        "expected periodic spike detection, got {spike_res:?}"
    );
    let period = spike_res.dominant_period_ms.expect("dominant period");
    assert!(
        (period - 1000.0).abs() < 120.0,
        "expected ~1000 ms period, got {period:.2} ms"
    );
    assert!(spike_res.snr >= cfg.snr_threshold);

    let fail_report = run_self_test_check(&spiked, &CaptureHealth::default(), &cfg);
    assert!(!fail_report.passed);
}

#[test]
fn benchmark_preflight_gates_and_interleaved_n5_ab_and_fg_columns() {
    // Invalid pre-flight config blocked with all failures reported.
    let bad_cfg = BenchConfig {
        warmup_runs: 0,
        runs: 2,
        duration_s: 10,
        overlay_off: false,
        ..BenchConfig::default()
    };
    let bad_state = PreflightState {
        on_ac_power: false,
        drs_disabled: false,
        cap_and_vsync_configured: false,
        shader_cache_warm: false,
        no_stacked_caps: false,
        overlay_off: false,
    };
    let failures = validate_bench_preflight(&bad_cfg, &bad_state).expect_err("must block");
    assert!(failures.contains(&PreflightFailure::NotOnAcPower));
    assert!(failures.contains(&PreflightFailure::DrsEnabled));
    assert!(failures.contains(&PreflightFailure::CapOrVsyncUnconfigured));
    assert!(failures.contains(&PreflightFailure::ShaderCacheCold));
    assert!(failures.contains(&PreflightFailure::StackedFrameCaps));
    assert!(failures.contains(&PreflightFailure::OverlayNotOff));
    assert!(failures.contains(&PreflightFailure::InsufficientWarmup { got: 0, min: 1 }));
    assert!(failures.contains(&PreflightFailure::InsufficientRuns { got: 2, min: 3 }));
    assert!(failures.contains(&PreflightFailure::InsufficientDuration { got_s: 10, min_s: 30 }));

    let err = run_ab_benchmark(
        &bad_cfg,
        &bad_state,
        |_| ReplayFixtureBackend::from_samples(make_constant_series(128, 16.667, Some(25.0))),
        |_| ReplayFixtureBackend::from_samples(make_constant_series(128, 15.0, Some(22.0))),
    )
    .expect_err("preflight must block run");
    assert!(matches!(err, BenchError::PreflightFailed(_)));

    // Exact Student-t CI half-width checks for σ_d = 1.5%.
    let n3 = evaluate_paired_comparison(&ComparisonInput {
        paired_avg_fps_delta_pct: vec![3.5, 5.0, 6.5],
        low_1pct_delta_pct: 4.0,
        added_latency_ms: -1.0,
    })
    .unwrap();
    assert!((n3.ci_half_width_pct - 3.726).abs() < 0.05);

    let n5 = evaluate_paired_comparison(&ComparisonInput {
        paired_avg_fps_delta_pct: vec![5.0, 5.0 - 1.5, 5.0 + 1.5, 5.0 - 1.5, 5.0 + 1.5],
        low_1pct_delta_pct: 4.0,
        added_latency_ms: -1.0,
    })
    .unwrap();
    assert!((n5.ci_half_width_pct - 1.862).abs() < 0.05);

    // Valid interleaved N=5 A/B replay: B ~10% faster than A.
    let cfg = BenchConfig {
        warmup_runs: 1,
        runs: 5,
        duration_s: 30,
        outlier_filter: OutlierFilter::Iqr,
        ..BenchConfig::default()
    };
    let deltas_pct = [9.5, 10.0, 10.5, 9.8, 10.2];
    let report = run_ab_benchmark(
        &cfg,
        &PreflightState::default(),
        |_| ReplayFixtureBackend::from_samples(make_constant_series(128, 16.666_667, Some(25.0))),
        |i| {
            let fps_b = 60.0 * (1.0 + deltas_pct[i] / 100.0);
            ReplayFixtureBackend::from_samples(make_constant_series(
                128,
                1000.0 / fps_b,
                Some(22.5),
            ))
        },
    )
    .expect("valid A/B benchmark");

    assert_eq!(report.warmup_discarded, 1);
    assert_eq!(
        report.pair_orders,
        vec![
            PairOrder::AB,
            PairOrder::BA,
            PairOrder::AB,
            PairOrder::BA,
            PairOrder::AB
        ]
    );
    assert!(report.recommended_min_runs_met);
    assert!(report.self_test_passed);
    assert_eq!(report.comparison.verdict, ComparisonVerdict::Verified);
    assert!((report.comparison.mean_delta_pct - 10.0).abs() < 0.1);

    // Verify delegates match frameline-core stats.
    let expected_stats = compute_benchmark_stats(&[16.666_667; 128]).unwrap();
    assert!((report.runs_a[0].stats.raw.harmonic_avg_fps - expected_stats.harmonic_avg_fps).abs() < 1e-6);

    // Mandatory 3-column Frame Generation split: 2x FG (60 base -> 120 displayed, 32 ms PCL).
    let mut fg_samples = Vec::new();
    let mut ts = 0u64;
    for i in 0..120 {
        ts += 8_333_333;
        let ft = if i % 2 == 0 {
            FrameType::Application
        } else {
            FrameType::Generated
        };
        fg_samples.push(make_sample(ts, 8.333_333, ft, Some(32.0)));
    }
    let fg = compute_fg_summary(&fg_samples, LatencySource::SoftwarePclPresentMon).unwrap();
    assert!((fg.base_rendered_fps - 60.0).abs() < 0.1);
    assert!((fg.displayed_fps - 120.0).abs() < 0.1);
    assert_eq!(fg.end_to_end_latency_ms, Some(32.0));
    assert_eq!(fg.latency_source, LatencySource::SoftwarePclPresentMon);
}

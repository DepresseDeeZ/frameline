// SPDX-License-Identifier: Apache-2.0

//! Integration tests for `frameline-cli` parsing, IPC v1 framing, formatting,
//! offline PCIe calculations, TOML v1 validation, and self-tests.

use std::io::{self, Cursor, Read, Write};
use std::path::PathBuf;

use clap::Parser;
use frameline_cli::{
    BenchAction, Cli, Command, ProfileAction, build_command, build_dual_gpu_request,
    format_dual_gpu, format_fg_columns, format_status, ipc_path_for_platform, parse_res,
    run_cli, run_self_test, sanitize_pipe_user, send_request, validate_profile_toml, CliError,
};
use frameline_core::ipc::{
    IPC_VERSION, IpcCommand, IpcError, IpcResponseBody, MAX_FRAME_BYTES, RequestEnvelope,
    ResponseEnvelope, decode_request_frame, encode_frame,
};
use frameline_core::pcie::{PcieVerdict, evaluate_dual_gpu_link};
use frameline_core::stats::{FgColumnSummary, LatencySource};
use frameline_core::types::{CapabilityTier, SessionId};

/// In-memory duplex stream recording client writes and returning pre-encoded server bytes.
struct MockStream {
    read_buf: Cursor<Vec<u8>>,
    written: Vec<u8>,
}

impl MockStream {
    fn with_response_bytes(bytes: Vec<u8>) -> Self {
        Self {
            read_buf: Cursor::new(bytes),
            written: Vec::new(),
        }
    }
}

impl Read for MockStream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.read_buf.read(buf)
    }
}

impl Write for MockStream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.written.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn clap_parses_all_required_subcommands_and_flags() {
    let c = Cli::try_parse_from(["frameline", "status", "--json"]).expect("status");
    assert!(matches!(c.command, Command::Status { json: true }));
    assert_eq!(build_command(&c).unwrap(), Some(IpcCommand::GetStatus));

    let c = Cli::try_parse_from(["frameline", "start", "steam:12345", "--dry-run"]).expect("start dry-run");
    assert!(matches!(
        c.command,
        Command::Start {
            ref target,
            dry_run: true,
            apply_and_exit: false,
            json: false,
        } if target == "steam:12345"
    ));
    assert_eq!(
        build_command(&c).unwrap(),
        Some(IpcCommand::StartSession {
            profile_id: "steam:12345".to_string(),
            dry_run: true,
            apply_and_exit: false,
        })
    );

    let c = Cli::try_parse_from(["frameline", "start", "cyberpunk", "--apply-and-exit"])
        .expect("start apply-and-exit");
    assert_eq!(
        build_command(&c).unwrap(),
        Some(IpcCommand::StartSession {
            profile_id: "cyberpunk".to_string(),
            dry_run: false,
            apply_and_exit: true,
        })
    );

    let c = Cli::try_parse_from(["frameline", "stop"]).expect("stop");
    assert_eq!(
        build_command(&c).unwrap(),
        Some(IpcCommand::StopSession { session_id: None })
    );

    // `revert` requires `--all`.
    assert!(Cli::try_parse_from(["frameline", "revert"]).is_err());
    let c = Cli::try_parse_from(["frameline", "revert", "--all"]).expect("revert --all");
    assert_eq!(build_command(&c).unwrap(), Some(IpcCommand::RevertAll));

    let c = Cli::try_parse_from(["frameline", "diff"]).expect("diff");
    assert_eq!(build_command(&c).unwrap(), Some(IpcCommand::GetDiff));

    let c = Cli::try_parse_from(["frameline", "profile", "list"]).expect("profile list");
    assert!(matches!(
        c.command,
        Command::Profile {
            action: ProfileAction::List { json: false }
        }
    ));
    assert_eq!(build_command(&c).unwrap(), Some(IpcCommand::ListProfiles));

    let c = Cli::try_parse_from(["frameline", "profile", "show", "steam:730"]).expect("profile show");
    assert!(matches!(
        c.command,
        Command::Profile {
            action: ProfileAction::Show { ref id, .. }
        } if id == "steam:730"
    ));

    let c = Cli::try_parse_from(["frameline", "profile", "validate", "game.toml"])
        .expect("profile validate");
    assert_eq!(build_command(&c).unwrap(), None);

    let c = Cli::try_parse_from([
        "frameline",
        "profile",
        "export",
        "steam:730",
        "--out",
        "out.json",
    ])
    .expect("profile export");
    assert!(matches!(
        c.command,
        Command::Profile {
            action: ProfileAction::Export {
                ref id,
                out: Some(_),
                ..
            }
        } if id == "steam:730"
    ));

    let c = Cli::try_parse_from(["frameline", "profile", "edit", "steam:730"]).expect("profile edit");
    assert!(matches!(
        c.command,
        Command::Profile {
            action: ProfileAction::Edit { ref id, .. }
        } if id == "steam:730"
    ));

    let c = Cli::try_parse_from([
        "frameline",
        "bench",
        "run",
        "steam:730",
        "--runs",
        "5",
        "--warmup",
        "1",
        "--duration",
        "45",
    ])
    .expect("bench run");
    assert_eq!(
        build_command(&c).unwrap(),
        Some(IpcCommand::RunBenchmark {
            profile_id: "steam:730".to_string(),
            runs: 5,
            warmup: 1,
            duration_secs: 45,
        })
    );

    let c = Cli::try_parse_from(["frameline", "bench", "self-test"]).expect("bench self-test");
    assert!(matches!(
        c.command,
        Command::Bench {
            action: BenchAction::SelfTest { .. }
        }
    ));
    assert_eq!(build_command(&c).unwrap(), None);

    let c = Cli::try_parse_from(["frameline", "audit"]).expect("audit");
    assert_eq!(
        build_command(&c).unwrap(),
        Some(IpcCommand::AuditConflicts { snapshot: None })
    );

    let c = Cli::try_parse_from([
        "frameline",
        "dual-gpu",
        "--gen",
        "3",
        "--width",
        "4",
        "--res",
        "3840x2160",
        "--bpp",
        "8",
        "--base-fps",
        "60",
    ])
    .expect("dual-gpu");
    assert!(matches!(c.command, Command::DualGpu(_)));

    let c = Cli::try_parse_from(["frameline", "healthcheck"]).expect("healthcheck");
    assert_eq!(build_command(&c).unwrap(), Some(IpcCommand::Healthcheck));

    let c = Cli::try_parse_from([
        "frameline",
        "daemon",
        "--foreground",
        "--socket",
        "/tmp/fl.sock",
    ])
    .expect("daemon");
    assert!(matches!(c.command, Command::Daemon { foreground: true }));
    assert_eq!(c.socket, Some(PathBuf::from("/tmp/fl.sock")));
    assert_eq!(build_command(&c).unwrap(), None);
}

#[test]
fn parse_res_validates_dimensions() {
    assert_eq!(parse_res("3840x2160").unwrap(), (3840, 2160));
    assert_eq!(parse_res("1920X1080").unwrap(), (1920, 1080));
    assert!(parse_res("0x1080").is_err());
    assert!(parse_res("1920x0").is_err());
    assert!(parse_res("1920").is_err());
    assert!(parse_res("1920x1080x2").is_err());
    assert!(parse_res("axb").is_err());
}

#[test]
fn dual_gpu_offline_computes_exact_4k_overflow_and_estimate_label() {
    let cli = Cli::try_parse_from([
        "frameline",
        "dual-gpu",
        "--gen",
        "3",
        "--width",
        "4",
        "--res",
        "3840x2160",
        "--bpp",
        "8",
        "--base-fps",
        "60",
        "--offline",
    ])
    .expect("parse dual-gpu");

    let Command::DualGpu(args) = &cli.command else {
        panic!("expected DualGpu command");
    };
    let req = build_dual_gpu_request(args).expect("build request");
    let report = evaluate_dual_gpu_link(&req);
    assert_eq!(report.verdict, PcieVerdict::HardOverflow);
    assert!(
        (report.serialization_ms - 19.15).abs() < 0.05,
        "expected ~19.15 ms, got {:.4}",
        report.serialization_ms
    );

    let text = format_dual_gpu(&req, &report);
    assert!(text.contains("19.15 ms"));
    assert!(text.contains("HARD OVERFLOW"));
    assert!(text.contains("Estimate"));
    assert!(text.contains("0.40"));

    // End-to-end `run_cli` offline JSON output check.
    let cli_json = Cli::try_parse_from([
        "frameline",
        "dual-gpu",
        "--gen",
        "3",
        "--width",
        "4",
        "--res",
        "3840x2160",
        "--bpp",
        "8",
        "--base-fps",
        "60",
        "--offline",
        "--json",
    ])
    .expect("parse dual-gpu json");
    let out = run_cli(cli_json).expect("run_cli offline dual-gpu");
    assert!(out.success);
    assert!(out.text.contains("hard_overflow"));
}

#[test]
fn send_request_round_trips_and_surfaces_version_mismatch() {
    let expected = ResponseEnvelope {
        v: IPC_VERSION,
        id: 42,
        result: IpcResponseBody::Ok {
            session_id: Some(SessionId("sess-1".to_string())),
            effective_tier: Some(CapabilityTier::Tier1OsSchedulerPower),
            applied: Vec::new(),
            skipped: Vec::new(),
            conflicts: Vec::new(),
            plan: None,
            dual_gpu: None,
            payload: Some(serde_json::json!({
                "distro_fingerprint": {
                    "base_distro": "cachyos",
                    "immutable_root": false,
                    "session_compositor": "wayland",
                    "init_or_power_daemon": "power-profiles-daemon"
                }
            })),
        },
    };
    let resp_bytes = encode_frame(&expected).expect("encode ok response");
    let mut stream = MockStream::with_response_bytes(resp_bytes);

    let got = send_request(&mut stream, IpcCommand::GetStatus, 42).expect("round-trip");
    assert_eq!(got, expected);

    // Verify wire request encoded properly.
    let decoded_req: RequestEnvelope =
        decode_request_frame(&stream.written).expect("decode sent request");
    assert_eq!(decoded_req.v, IPC_VERSION);
    assert_eq!(decoded_req.id, 42);
    assert_eq!(decoded_req.cmd, IpcCommand::GetStatus);

    // Verify 4-axis Linux distro fingerprint rendering.
    let rendered = format_status(&got.result);
    assert!(rendered.contains("sess-1"));
    assert!(rendered.contains("Tier 1"));
    assert!(rendered.contains("base_distro"));
    assert!(rendered.contains("cachyos"));
    assert!(rendered.contains("immutable_root"));
    assert!(rendered.contains("session_compositor"));
    assert!(rendered.contains("init_or_power_daemon"));

    // Version mismatch must surface cleanly as `IpcError::VersionMismatch(2)`.
    let wrong_ver = ResponseEnvelope {
        v: 2,
        id: 7,
        result: IpcResponseBody::Ok {
            session_id: None,
            effective_tier: None,
            applied: Vec::new(),
            skipped: Vec::new(),
            conflicts: Vec::new(),
            plan: None,
            dual_gpu: None,
            payload: None,
        },
    };
    let bad_bytes = encode_frame(&wrong_ver).expect("encode v2 response");
    let mut bad_stream = MockStream::with_response_bytes(bad_bytes);
    let err = send_request(&mut bad_stream, IpcCommand::Healthcheck, 7)
        .expect_err("must reject v2");
    assert!(matches!(err, CliError::Ipc(IpcError::VersionMismatch(2))));

    // Oversized frame header must be rejected before allocating payload.
    let oversized_len = ((MAX_FRAME_BYTES + 1) as u32).to_le_bytes().to_vec();
    let mut big_stream = MockStream::with_response_bytes(oversized_len);
    let err = send_request(&mut big_stream, IpcCommand::Healthcheck, 8)
        .expect_err("must reject oversized frame");
    assert!(matches!(
        err,
        CliError::Ipc(IpcError::FrameTooLarge(n)) if n == MAX_FRAME_BYTES + 1
    ));
}

#[test]
fn fg_formatter_outputs_all_three_columns_with_latency_source() {
    let sw = FgColumnSummary {
        base_rendered_fps: 58.4,
        displayed_fps: 116.8,
        end_to_end_latency_ms: Some(46.2),
        latency_source: LatencySource::SoftwarePclPresentMon,
    };
    let sw_text = format_fg_columns(&sw);
    assert!(sw_text.contains("Base/Rendered FPS"));
    assert!(sw_text.contains("Displayed FPS"));
    assert!(sw_text.contains("End-to-End Input Latency"));
    assert!(sw_text.contains("58.40"));
    assert!(sw_text.contains("116.80"));
    assert!(sw_text.contains("46.20 ms"));
    assert!(sw_text.contains("software (PCL/PresentMon)"));

    let hw = FgColumnSummary {
        base_rendered_fps: 60.0,
        displayed_fps: 120.0,
        end_to_end_latency_ms: Some(41.5),
        latency_source: LatencySource::HardwarePhotodiodeReflexAnalyzer,
    };
    let hw_text = format_fg_columns(&hw);
    assert!(hw_text.contains("hardware (photodiode/Reflex Analyzer)"));

    let na = FgColumnSummary {
        base_rendered_fps: 45.0,
        displayed_fps: 90.0,
        end_to_end_latency_ms: None,
        latency_source: LatencySource::Unavailable,
    };
    let na_text = format_fg_columns(&na);
    assert!(na_text.contains("N/A [unavailable]"));
}

#[test]
fn profile_validate_accepts_valid_v1_and_rejects_invalid_toml() {
    let valid_toml = r#"
# Example Frameline v1 profile
schema_version = 1
id = "steam:1091500"
display_name = "Cyberpunk 2077"

[display]
mode = "unchanged"
sharpness_pct = 50
prefer_vrr = true

[frame_cap]
strategy = "reflex_or_antilag2"
target_fps = 120

[overlay]
mode = "off"
"#;
    let ok = validate_profile_toml(PathBuf::from("valid.toml"), valid_toml);
    assert!(ok.valid, "errors: {:?}", ok.errors);
    assert_eq!(ok.schema_version, Some(1));
    assert_eq!(ok.profile_id.as_deref(), Some("steam:1091500"));

    // Invalid schema version
    let bad_ver = "schema_version = 2\nid = \"x\"\ndisplay_name = \"X\"\n";
    let r = validate_profile_toml(PathBuf::from("bad_ver.toml"), bad_ver);
    assert!(!r.valid);

    // Syntax error & unclosed quote & duplicate key & out-of-range sharpness
    let broken = r#"
schema_version = 1
id = "unclosed
id = "dup"
display_name = "Broken"
not a valid line
[display]
sharpness_pct = 150
"#;
    let r = validate_profile_toml(PathBuf::from("broken.toml"), broken);
    assert!(!r.valid);
    assert!(r.errors.len() >= 4, "expected >=4 errors, got {:?}", r.errors);
}

#[test]
fn selftest_passes_all_core_checks() {
    let report = run_self_test();
    assert!(report.passed, "failed checks: {:?}", report.checks);
    assert!(report.checks.len() >= 5);
}

#[test]
fn default_ipc_paths_match_platform_contract() {
    assert_eq!(sanitize_pipe_user("alice.bob!"), "alicebob");
    assert_eq!(sanitize_pipe_user("///"), "local");

    let win = ipc_path_for_platform("windows", Some("alice_1"), None, None).unwrap();
    assert_eq!(win, PathBuf::from(r"\\.\pipe\frameline-v1-alice_1"));

    let lin = ipc_path_for_platform("linux", None, Some("/run/user/1000"), Some("/home/a")).unwrap();
    assert_eq!(lin, PathBuf::from("/run/user/1000/frameline/v1.sock"));

    let mac = ipc_path_for_platform("macos", None, None, Some("/Users/alice")).unwrap();
    assert_eq!(
        mac,
        PathBuf::from("/Users/alice/Library/Application Support/Frameline/v1.sock")
    );
}

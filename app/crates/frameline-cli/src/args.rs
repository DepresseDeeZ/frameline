// SPDX-License-Identifier: Apache-2.0

//! Command-line argument schema and pure IPC command builders for `frameline`.

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};
use frameline_core::ipc::IpcCommand;
use frameline_core::pcie::{DEFAULT_WARN_RATIO, DualGpuLinkRequest};

use crate::client::CliError;

/// Frameline — fail-closed, WAL-backed cross-platform game performance CLI.
#[derive(Debug, Clone, PartialEq, Parser)]
#[command(
    name = "frameline",
    version,
    about = "Non-invasive, fail-closed game performance optimizer CLI (talks to frameline-daemon over authenticated local IPC v1)"
)]
pub struct Cli {
    /// Override the default local IPC socket or Windows named pipe path.
    #[arg(long, global = true, value_name = "PATH")]
    pub socket: Option<PathBuf>,

    /// Subcommand to execute.
    #[command(subcommand)]
    pub command: Command,
}

/// Top-level CLI subcommands matching the IPC v1 contract.
#[derive(Debug, Clone, PartialEq, Subcommand)]
pub enum Command {
    /// Show active session, effective capability tier, and Linux 4-axis distro fingerprint.
    Status {
        /// Emit machine-readable JSON.
        #[arg(long)]
        json: bool,
    },
    /// Start an optimization session (or dry-run plan) for a profile ID, `steam:APPID`, or executable.
    Start {
        /// Profile ID, `steam:<APPID>`, or executable path/name.
        target: String,
        /// Preview plan decisions without mutating OS settings.
        #[arg(long)]
        dry_run: bool,
        /// Launch-only / persistent WAL mode; rejects session-scoped Tier 1 OS changes.
        #[arg(long)]
        apply_and_exit: bool,
        /// Emit machine-readable JSON.
        #[arg(long)]
        json: bool,
    },
    /// Stop the active session and revert session-scoped settings.
    Stop {
        /// Emit machine-readable JSON.
        #[arg(long)]
        json: bool,
    },
    /// Revert all active journaled changes (drift-safe rollback).
    Revert {
        /// Required explicit confirmation flag to revert all journaled entries.
        #[arg(long, required = true)]
        all: bool,
        /// Emit machine-readable JSON.
        #[arg(long)]
        json: bool,
    },
    /// Show currently applied changes and any skipped/drifted entries.
    Diff {
        /// Emit machine-readable JSON.
        #[arg(long)]
        json: bool,
    },
    /// Manage per-game TOML v1 profiles.
    Profile {
        #[command(subcommand)]
        action: ProfileAction,
    },
    /// Run reproducible A/B benchmarks or core math/protocol self-tests.
    Bench {
        #[command(subcommand)]
        action: BenchAction,
    },
    /// Run a read-only conflict and misconfiguration audit.
    Audit {
        /// Emit machine-readable JSON.
        #[arg(long)]
        json: bool,
    },
    /// Calculate dual-GPU frame-generation PCIe link serialization feasibility.
    DualGpu(DualGpuArgs),
    /// Run a daemon IPC healthcheck.
    Healthcheck {
        /// Emit machine-readable JSON.
        #[arg(long)]
        json: bool,
    },
    /// Launch the sibling `frameline-daemon` binary (zero PATH shell lookup).
    Daemon {
        /// Keep the daemon attached in the foreground.
        #[arg(long)]
        foreground: bool,
    },
}

/// Subcommands under `frameline profile`.
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum ProfileAction {
    /// List known profiles returned by `frameline-daemon`.
    List {
        /// Emit machine-readable JSON.
        #[arg(long)]
        json: bool,
    },
    /// Display one profile by ID.
    Show {
        /// Profile ID (e.g., `steam:12345` or custom ID).
        id: String,
        /// Emit machine-readable JSON.
        #[arg(long)]
        json: bool,
    },
    /// Validate a TOML v1 profile file locally without running the daemon.
    Validate {
        /// Path to the TOML v1 profile file.
        path: PathBuf,
        /// Emit machine-readable JSON.
        #[arg(long)]
        json: bool,
    },
    /// Display export/edit guidance for a profile (read-only CLI; never spawns an arbitrary shell).
    Edit {
        /// Profile ID to inspect for editing.
        id: String,
        /// Emit machine-readable JSON.
        #[arg(long)]
        json: bool,
    },
    /// Export a profile from `frameline-daemon` to stdout or a file.
    Export {
        /// Profile ID to export.
        id: String,
        /// Destination file path (defaults to stdout).
        #[arg(long, value_name = "PATH")]
        out: Option<PathBuf>,
        /// Emit machine-readable JSON.
        #[arg(long)]
        json: bool,
    },
}

/// Subcommands under `frameline bench`.
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum BenchAction {
    /// Run an interleaved benchmark via `frameline-daemon`.
    Run {
        /// Profile ID to benchmark.
        profile: String,
        /// Number of interleaved A/B pairs (minimum 3; 5+ recommended).
        #[arg(long, default_value_t = 5)]
        runs: u32,
        /// Number of discarded warm-up runs.
        #[arg(long, default_value_t = 1)]
        warmup: u32,
        /// Capture duration per run in seconds.
        #[arg(long, default_value_t = 30)]
        duration: u32,
        /// Emit machine-readable JSON.
        #[arg(long)]
        json: bool,
    },
    /// Run offline core math, stats, PCIe, and IPC framing self-tests.
    SelfTest {
        /// Emit machine-readable JSON.
        #[arg(long)]
        json: bool,
    },
}

/// Arguments for `frameline dual-gpu`.
#[derive(Debug, Clone, PartialEq, Args)]
pub struct DualGpuArgs {
    /// PCIe link generation (`3`, `4`, or `5`; core calculator supports `1..=6`).
    #[arg(long = "gen", value_name = "3|4|5", value_parser = parse_pcie_gen)]
    pub pcie_gen: u8,
    /// Active PCIe lane width (`1`, `2`, `4`, `8`, or `16`).
    #[arg(long, value_name = "1|2|4|8|16", value_parser = parse_lane_width)]
    pub width: u8,
    /// Frame resolution formatted as `<WIDTH>x<HEIGHT>` (e.g., `3840x2160`).
    #[arg(long, value_name = "WxH")]
    pub res: String,
    /// Bytes per pixel (`4` for 8-bit SDR / R10G10B10A2, `8` for 16-bit FP16 HDR).
    #[arg(long, value_name = "B")]
    pub bpp: u8,
    /// Base application rendered frame rate (FPS).
    #[arg(long, value_name = "F")]
    pub base_fps: f64,
    /// Configurable heuristic warning ratio of frame budget (Estimate; default 0.4).
    #[arg(long, default_value_t = DEFAULT_WARN_RATIO, value_name = "R")]
    pub warn_ratio: f64,
    /// Force offline computation via `frameline-core` without connecting to `frameline-daemon`.
    #[arg(long)]
    pub offline: bool,
    /// Emit machine-readable JSON.
    #[arg(long)]
    pub json: bool,
}

/// Parses a PCIe generation value accepted by `frameline-core` (`1..=6`).
pub fn parse_pcie_gen(raw: &str) -> Result<u8, String> {
    let val: u8 = raw
        .trim()
        .parse()
        .map_err(|_| format!("invalid PCIe generation '{raw}' (expected 3, 4, or 5)"))?;
    if (1..=6).contains(&val) {
        Ok(val)
    } else {
        Err(format!(
            "unsupported PCIe generation {val} (expected 3, 4, or 5; core supports 1..=6)"
        ))
    }
}

/// Parses an active PCIe lane width (`1`, `2`, `4`, `8`, or `16`).
pub fn parse_lane_width(raw: &str) -> Result<u8, String> {
    let val: u8 = raw
        .trim()
        .parse()
        .map_err(|_| format!("invalid PCIe lane width '{raw}' (expected 1, 2, 4, 8, or 16)"))?;
    match val {
        1 | 2 | 4 | 8 | 16 => Ok(val),
        _ => Err(format!(
            "unsupported PCIe lane width {val} (expected 1, 2, 4, 8, or 16)"
        )),
    }
}

/// Parses a `<WIDTH>x<HEIGHT>` resolution string into positive pixel dimensions.
pub fn parse_res(raw: &str) -> Result<(u32, u32), CliError> {
    let trimmed = raw.trim();
    let sep = trimmed
        .find(['x', 'X'])
        .ok_or_else(|| CliError::InvalidArgument(format!("invalid resolution '{raw}': expected WxH")))?;
    let w_str = &trimmed[..sep];
    let h_str = &trimmed[sep + 1..];
    if h_str.contains(['x', 'X']) {
        return Err(CliError::InvalidArgument(format!(
            "invalid resolution '{raw}': expected single 'x' separator"
        )));
    }
    let width: u32 = w_str
        .parse()
        .map_err(|_| CliError::InvalidArgument(format!("invalid resolution width '{w_str}'")))?;
    let height: u32 = h_str
        .parse()
        .map_err(|_| CliError::InvalidArgument(format!("invalid resolution height '{h_str}'")))?;
    if width == 0 || height == 0 {
        return Err(CliError::InvalidArgument(format!(
            "invalid resolution '{raw}': dimensions must be > 0"
        )));
    }
    Ok((width, height))
}

/// Validates a heuristic `warn_ratio` in `(0.0, 1.0]`.
pub fn parse_warn_ratio(val: f64) -> Result<f64, CliError> {
    if !val.is_finite() || val <= 0.0 || val > 1.0 {
        return Err(CliError::InvalidArgument(format!(
            "invalid warn_ratio {val}: expected a finite value in (0.0, 1.0]"
        )));
    }
    Ok(val)
}

/// Converts [`DualGpuArgs`] into a validated [`DualGpuLinkRequest`].
pub fn build_dual_gpu_request(args: &DualGpuArgs) -> Result<DualGpuLinkRequest, CliError> {
    let (width_px, height_px) = parse_res(&args.res)?;
    if args.bpp == 0 {
        return Err(CliError::InvalidArgument(
            "bytes per pixel (--bpp) must be > 0".to_string(),
        ));
    }
    if !args.base_fps.is_finite() || args.base_fps <= 0.0 {
        return Err(CliError::InvalidArgument(format!(
            "invalid --base-fps {}: must be finite and > 0",
            args.base_fps
        )));
    }
    let warn_ratio = parse_warn_ratio(args.warn_ratio)?;
    Ok(DualGpuLinkRequest {
        pcie_gen: args.pcie_gen,
        lane_width: args.width,
        width_px,
        height_px,
        bytes_per_pixel: args.bpp,
        base_fps: args.base_fps,
        warn_ratio,
    })
}

/// Maps a parsed [`Cli`] command to its IPC v1 [`IpcCommand`], or `Ok(None)` for local-only commands.
pub fn build_command(cli: &Cli) -> Result<Option<IpcCommand>, CliError> {
    match &cli.command {
        Command::Status { .. } => Ok(Some(IpcCommand::GetStatus)),
        Command::Start {
            target,
            dry_run,
            apply_and_exit,
            ..
        } => {
            if target.trim().is_empty() {
                return Err(CliError::InvalidArgument(
                    "start target cannot be empty".to_string(),
                ));
            }
            Ok(Some(IpcCommand::StartSession {
                profile_id: target.clone(),
                dry_run: *dry_run,
                apply_and_exit: *apply_and_exit,
            }))
        }
        Command::Stop { .. } => Ok(Some(IpcCommand::StopSession { session_id: None })),
        Command::Revert { all, .. } => {
            if !all {
                return Err(CliError::InvalidArgument(
                    "revert requires --all".to_string(),
                ));
            }
            Ok(Some(IpcCommand::RevertAll))
        }
        Command::Diff { .. } => Ok(Some(IpcCommand::GetDiff)),
        Command::Profile { action } => match action {
            ProfileAction::List { .. }
            | ProfileAction::Show { .. }
            | ProfileAction::Export { .. }
            | ProfileAction::Edit { .. } => Ok(Some(IpcCommand::ListProfiles)),
            ProfileAction::Validate { .. } => Ok(None),
        },
        Command::Bench { action } => match action {
            BenchAction::Run {
                profile,
                runs,
                warmup,
                duration,
                ..
            } => {
                if *runs == 0 {
                    return Err(CliError::InvalidArgument(
                        "benchmark --runs must be >= 1".to_string(),
                    ));
                }
                if *duration == 0 {
                    return Err(CliError::InvalidArgument(
                        "benchmark --duration must be >= 1".to_string(),
                    ));
                }
                Ok(Some(IpcCommand::RunBenchmark {
                    profile_id: profile.clone(),
                    runs: *runs,
                    warmup: *warmup,
                    duration_secs: *duration,
                }))
            }
            BenchAction::SelfTest { .. } => Ok(None),
        },
        Command::Audit { .. } => Ok(Some(IpcCommand::AuditConflicts { snapshot: None })),
        Command::DualGpu(args) => {
            let req = build_dual_gpu_request(args)?;
            if args.offline {
                Ok(None)
            } else {
                Ok(Some(IpcCommand::CalcDualGpu { request: req }))
            }
        }
        Command::Healthcheck { .. } => Ok(Some(IpcCommand::Healthcheck)),
        Command::Daemon { .. } => Ok(None),
    }
}

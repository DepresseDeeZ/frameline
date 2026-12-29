// SPDX-License-Identifier: Apache-2.0

//! Event-driven zero-write-idle daemon binary entrypoint for Frameline.

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use frameline_core::PlatformAdapter;
use frameline_daemon::{DaemonPaths, DaemonService, serve_local};

#[derive(Debug, Default)]
struct CliArgs {
    state_dir: Option<PathBuf>,
    config_dir: Option<PathBuf>,
    socket: Option<String>,
    show_help: bool,
}

fn parse_args(args: impl IntoIterator<Item = String>) -> Result<CliArgs, String> {
    let mut parsed = CliArgs::default();
    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--foreground" => {}
            "--state-dir" => {
                let val = iter
                    .next()
                    .ok_or_else(|| "--state-dir requires a path argument".to_string())?;
                parsed.state_dir = Some(PathBuf::from(val));
            }
            "--config-dir" => {
                let val = iter
                    .next()
                    .ok_or_else(|| "--config-dir requires a path argument".to_string())?;
                parsed.config_dir = Some(PathBuf::from(val));
            }
            "--socket" => {
                let val = iter
                    .next()
                    .ok_or_else(|| "--socket requires a socket or pipe path argument".to_string())?;
                parsed.socket = Some(val);
            }
            "--help" | "-h" => parsed.show_help = true,
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    Ok(parsed)
}

fn native_platform_adapter() -> Box<dyn PlatformAdapter> {
    #[cfg(windows)]
    {
        Box::new(frameline_platform::WindowsAdapter::new())
    }
    #[cfg(target_os = "macos")]
    {
        Box::new(frameline_platform::MacosAdapter::new())
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        Box::new(frameline_platform::LinuxAdapter::new())
    }
}

fn main() -> ExitCode {
    let args = match parse_args(std::env::args().skip(1)) {
        Ok(a) => a,
        Err(err) => {
            eprintln!("frameline-daemon: {err}");
            eprintln!(
                "usage: frameline-daemon [--foreground] [--state-dir <path>] [--config-dir <path>] [--socket <endpoint>]"
            );
            return ExitCode::from(2);
        }
    };

    if args.show_help {
        println!(
            "usage: frameline-daemon [--foreground] [--state-dir <path>] [--config-dir <path>] [--socket <endpoint>]"
        );
        return ExitCode::SUCCESS;
    }

    let paths = DaemonPaths::with_overrides(args.state_dir, args.config_dir, args.socket);
    let mut service = match DaemonService::open(paths, native_platform_adapter()) {
        Ok(s) => s,
        Err(err) => {
            eprintln!("frameline-daemon: failed to open service: {err}");
            return ExitCode::FAILURE;
        }
    };

    if let Err(err) = service.startup_recover() {
        eprintln!("frameline-daemon: startup dirty-journal recovery failed: {err}");
        return ExitCode::FAILURE;
    }

    let shutdown_flag = Arc::new(AtomicBool::new(false));
    if let Err(err) = serve_local(&mut service, &shutdown_flag) {
        eprintln!("frameline-daemon: IPC server stopped with error: {err}");
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}

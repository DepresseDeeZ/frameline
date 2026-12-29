// SPDX-License-Identifier: Apache-2.0

//! Thin `clap` CLI leaf client depending strictly on `frameline-core`.

#![forbid(unsafe_code)]

pub mod args;
pub mod client;
pub mod format;
pub mod selftest;
pub mod validate;

use std::path::Path;

use frameline_core::ipc::{IpcCommand, IpcResponseBody, ResponseEnvelope};
use frameline_core::pcie::evaluate_dual_gpu_link;

pub use args::{
    BenchAction, Cli, Command, DualGpuArgs, ProfileAction, build_command, build_dual_gpu_request,
    parse_lane_width, parse_pcie_gen, parse_res, parse_warn_ratio,
};
pub use client::{
    CliError, default_ipc_path, ipc_path_for_platform, launch_daemon, sanitize_pipe_user,
    send_request, send_to_daemon, sibling_daemon_path,
};
pub use format::{
    format_benchmark_response, format_benchmark_stats, format_changes, format_conflicts,
    format_dual_gpu, format_fg_columns, format_healthcheck, format_json, format_paired_comparison,
    format_plan, format_profile_detail, format_profiles_list, format_raw_and_filtered,
    format_selftest_report, format_session_response, format_setting_key, format_setting_target,
    format_setting_value, format_status, format_validation_report,
};
pub use selftest::{SelfTestCheck, SelfTestReport, run_self_test};
pub use validate::{ProfileValidationReport, validate_profile_file, validate_profile_toml};

/// Rendered output plus desired process success flag from [`run_cli`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliOutput {
    pub text: String,
    pub success: bool,
}

impl CliOutput {
    fn ok(text: String) -> Self {
        Self {
            text,
            success: true,
        }
    }

    fn fail(text: String) -> Self {
        Self {
            text,
            success: false,
        }
    }
}

/// Executes a parsed [`Cli`] command and returns formatted output.
pub fn run_cli(cli: Cli) -> Result<CliOutput, CliError> {
    let maybe_cmd = build_command(&cli)?;
    let socket_override = cli.socket.as_deref();

    match cli.command {
        Command::Status { json } => {
            let cmd = maybe_cmd.ok_or_else(|| CliError::UnexpectedResponse("missing status command".into()))?;
            let resp = call_daemon(socket_override, cmd, 1)?;
            render_response(&resp.result, json, format_status)
        }
        Command::Start { dry_run, json, .. } => {
            let cmd = maybe_cmd.ok_or_else(|| CliError::UnexpectedResponse("missing start command".into()))?;
            let resp = call_daemon(socket_override, cmd, 1)?;
            let heading = if dry_run {
                "Dry-Run Optimization Plan"
            } else {
                "Session Started"
            };
            render_response(&resp.result, json, |body| format_session_response(body, heading))
        }
        Command::Stop { json } => {
            let cmd = maybe_cmd.ok_or_else(|| CliError::UnexpectedResponse("missing stop command".into()))?;
            let resp = call_daemon(socket_override, cmd, 1)?;
            render_response(&resp.result, json, |body| {
                format_session_response(body, "Session Stopped")
            })
        }
        Command::Revert { json, .. } => {
            let cmd = maybe_cmd.ok_or_else(|| CliError::UnexpectedResponse("missing revert command".into()))?;
            let resp = call_daemon(socket_override, cmd, 1)?;
            render_response(&resp.result, json, |body| {
                format_session_response(body, "Revert All Changes")
            })
        }
        Command::Diff { json } => {
            let cmd = maybe_cmd.ok_or_else(|| CliError::UnexpectedResponse("missing diff command".into()))?;
            let resp = call_daemon(socket_override, cmd, 1)?;
            render_response(&resp.result, json, |body| {
                format_session_response(body, "Active Session Diff")
            })
        }
        Command::Profile { action } => run_profile_action(action, socket_override, maybe_cmd),
        Command::Bench { action } => match action {
            BenchAction::Run { json, .. } => {
                let cmd = maybe_cmd.ok_or_else(|| CliError::UnexpectedResponse("missing bench command".into()))?;
                let resp = call_daemon(socket_override, cmd, 1)?;
                render_response(&resp.result, json, format_benchmark_response)
            }
            BenchAction::SelfTest { json } => {
                let report = run_self_test();
                let text = if json {
                    format_json(&report)?
                } else {
                    format_selftest_report(&report)
                };
                Ok(CliOutput {
                    text,
                    success: report.passed,
                })
            }
        },
        Command::Audit { json } => {
            let cmd = maybe_cmd.ok_or_else(|| CliError::UnexpectedResponse("missing audit command".into()))?;
            let resp = call_daemon(socket_override, cmd, 1)?;
            render_response(&resp.result, json, |body| match body {
                IpcResponseBody::Ok { conflicts, .. } => format_conflicts(conflicts),
                IpcResponseBody::Error { code, message } => format!("Error [{code}]: {message}"),
            })
        }
        Command::DualGpu(args) => {
            let req = build_dual_gpu_request(&args)?;
            let report = if args.offline {
                evaluate_dual_gpu_link(&req)
            } else {
                let cmd = IpcCommand::CalcDualGpu {
                    request: req.clone(),
                };
                match call_daemon(socket_override, cmd, 1) {
                    Ok(ResponseEnvelope {
                        result: IpcResponseBody::Ok { dual_gpu: Some(r), .. },
                        ..
                    }) => r,
                    Ok(ResponseEnvelope {
                        result: IpcResponseBody::Error { code, message },
                        ..
                    }) => {
                        return Err(CliError::DaemonError { code, message });
                    }
                    // Offline fallback per CLI contract when daemon isn't running.
                    Ok(_) | Err(CliError::DaemonUnavailable { .. }) => evaluate_dual_gpu_link(&req),
                    Err(e) => return Err(e),
                }
            };
            let text = if args.json {
                format_json(&report)?
            } else {
                format_dual_gpu(&req, &report)
            };
            Ok(CliOutput::ok(text))
        }
        Command::Healthcheck { json } => {
            let cmd = maybe_cmd.ok_or_else(|| CliError::UnexpectedResponse("missing healthcheck command".into()))?;
            let resp = call_daemon(socket_override, cmd, 1)?;
            render_response(&resp.result, json, format_healthcheck)
        }
        Command::Daemon { foreground } => {
            let msg = launch_daemon(foreground, socket_override)?;
            Ok(CliOutput::ok(msg))
        }
    }
}

fn call_daemon(
    socket_override: Option<&Path>,
    cmd: IpcCommand,
    id: u64,
) -> Result<ResponseEnvelope, CliError> {
    let owned_default;
    let path = match socket_override {
        Some(p) => p,
        None => {
            owned_default = default_ipc_path()?;
            &owned_default
        }
    };
    send_to_daemon(path, cmd, id)
}

fn render_response<F>(
    body: &IpcResponseBody,
    json: bool,
    human: F,
) -> Result<CliOutput, CliError>
where
    F: FnOnce(&IpcResponseBody) -> String,
{
    if json {
        let text = format_json(body)?;
        let success = matches!(body, IpcResponseBody::Ok { .. });
        return Ok(CliOutput { text, success });
    }
    match body {
        IpcResponseBody::Ok { .. } => Ok(CliOutput::ok(human(body))),
        IpcResponseBody::Error { code, message } => {
            Ok(CliOutput::fail(format!("Error [{code}]: {message}")))
        }
    }
}

fn find_profile_in_payload<'a>(
    payload: Option<&'a serde_json::Value>,
    id: &str,
) -> Option<&'a serde_json::Value> {
    let val = payload?;
    let arr = val
        .get("profiles")
        .and_then(serde_json::Value::as_array)
        .or_else(|| val.as_array())?;
    arr.iter()
        .find(|item| item.get("id").and_then(serde_json::Value::as_str) == Some(id))
}

fn run_profile_action(
    action: ProfileAction,
    socket_override: Option<&Path>,
    maybe_cmd: Option<IpcCommand>,
) -> Result<CliOutput, CliError> {
    match action {
        ProfileAction::Validate { path, json } => {
            let report = validate_profile_file(&path)?;
            let text = if json {
                format_json(&report)?
            } else {
                format_validation_report(&report)
            };
            Ok(CliOutput {
                text,
                success: report.valid,
            })
        }
        ProfileAction::List { json } => {
            let cmd = maybe_cmd.ok_or_else(|| CliError::UnexpectedResponse("missing list command".into()))?;
            let resp = call_daemon(socket_override, cmd, 1)?;
            render_response(&resp.result, json, |body| match body {
                IpcResponseBody::Ok { payload, .. } => format_profiles_list(payload.as_ref()),
                IpcResponseBody::Error { code, message } => format!("Error [{code}]: {message}"),
            })
        }
        ProfileAction::Show { id, json } => {
            let cmd = maybe_cmd.ok_or_else(|| CliError::UnexpectedResponse("missing show command".into()))?;
            let resp = call_daemon(socket_override, cmd, 1)?;
            match resp.result {
                IpcResponseBody::Error { code, message } => Err(CliError::DaemonError { code, message }),
                IpcResponseBody::Ok { payload, .. } => {
                    let found = find_profile_in_payload(payload.as_ref(), &id)
                        .ok_or_else(|| CliError::ProfileNotFound(id.clone()))?;
                    let text = if json {
                        format_json(found)?
                    } else {
                        format_profile_detail(found)
                    };
                    Ok(CliOutput::ok(text))
                }
            }
        }
        ProfileAction::Edit { id, json } => {
            let cmd = maybe_cmd.ok_or_else(|| CliError::UnexpectedResponse("missing edit command".into()))?;
            let resp = call_daemon(socket_override, cmd, 1)?;
            match resp.result {
                IpcResponseBody::Error { code, message } => Err(CliError::DaemonError { code, message }),
                IpcResponseBody::Ok { payload, .. } => {
                    let _ = find_profile_in_payload(payload.as_ref(), &id)
                        .ok_or_else(|| CliError::ProfileNotFound(id.clone()))?;
                    let info = serde_json::json!({
                        "id": id,
                        "action": "export_validate_save",
                        "hint": format!("Run `frameline profile export {id} --out {id}.toml`, edit safely, then run `frameline profile validate {id}.toml`.")
                    });
                    let text = if json {
                        format_json(&info)?
                    } else {
                        format!(
                            "Profile '{id}' exists. Frameline CLI never launches an arbitrary editor shell.\nExport it with `frameline profile export {id} --out profile.toml`, edit it, and validate with `frameline profile validate profile.toml`."
                        )
                    };
                    Ok(CliOutput::ok(text))
                }
            }
        }
        ProfileAction::Export { id, out, json } => {
            let cmd = maybe_cmd.ok_or_else(|| CliError::UnexpectedResponse("missing export command".into()))?;
            let resp = call_daemon(socket_override, cmd, 1)?;
            match resp.result {
                IpcResponseBody::Error { code, message } => Err(CliError::DaemonError { code, message }),
                IpcResponseBody::Ok { payload, .. } => {
                    let found = find_profile_in_payload(payload.as_ref(), &id)
                        .ok_or_else(|| CliError::ProfileNotFound(id.clone()))?;
                    let serialized = format_json(found)?;
                    if let Some(dest) = out {
                        if let Some(parent) = dest.parent()
                            && !parent.as_os_str().is_empty()
                        {
                            std::fs::create_dir_all(parent)?;
                        }
                        std::fs::write(&dest, format!("{serialized}\n"))?;
                        let text = if json {
                            format_json(&serde_json::json!({
                                "exported": true,
                                "id": id,
                                "out": dest
                            }))?
                        } else {
                            format!("Exported profile '{id}' to {}", dest.display())
                        };
                        Ok(CliOutput::ok(text))
                    } else {
                        Ok(CliOutput::ok(serialized))
                    }
                }
            }
        }
    }
}

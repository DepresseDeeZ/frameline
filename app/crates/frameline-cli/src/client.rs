// SPDX-License-Identifier: Apache-2.0

//! Safe, framed IPC v1 client and sibling `frameline-daemon` launcher.

use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command as ProcessCommand, Stdio};

use frameline_core::ipc::{
    IpcCommand, IpcError, MAX_FRAME_BYTES, RequestEnvelope, ResponseEnvelope,
    decode_response_frame, encode_frame,
};
use thiserror::Error;

/// Errors returned by `frameline-cli` parsing, IPC, validation, or launcher operations.
#[derive(Debug, Error)]
pub enum CliError {
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),
    #[error("IPC protocol error: {0}")]
    Ipc(#[from] IpcError),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("invalid argument: {0}")]
    InvalidArgument(String),
    #[error("profile validation failed ({} error(s))", .0.len())]
    ProfileValidation(Vec<String>),
    #[error("daemon returned error [{code}]: {message}")]
    DaemonError { code: String, message: String },
    #[error("daemon IPC endpoint unavailable at {}: {reason}", path.display())]
    DaemonUnavailable { path: PathBuf, reason: String },
    #[error("sibling frameline-daemon executable not found at {}", .0.display())]
    DaemonBinaryNotFound(PathBuf),
    #[error("profile '{0}' not found")]
    ProfileNotFound(String),
    #[error("unexpected IPC response: {0}")]
    UnexpectedResponse(String),
    #[error("missing environment variable needed for default IPC path: {0}")]
    MissingEnv(&'static str),
}

/// Sends one IPC v1 framed request over any `Read + Write` stream and decodes the framed response.
///
/// Protocol framing is `[u32_le payload_len][UTF-8 JSON]` with `MAX_FRAME_BYTES` enforcement and
/// strict `"v": 1` checking via [`decode_response_frame`].
pub fn send_request<S: Read + Write>(
    stream: &mut S,
    cmd: IpcCommand,
    id: u64,
) -> Result<ResponseEnvelope, CliError> {
    let request = RequestEnvelope::new(id, cmd);
    let frame = encode_frame(&request)?;
    stream.write_all(&frame)?;
    stream.flush()?;

    let mut len_buf = [0u8; 4];
    let mut header_read = 0usize;
    while header_read < len_buf.len() {
        let n = stream.read(&mut len_buf[header_read..])?;
        if n == 0 {
            return Err(IpcError::TruncatedFrame {
                expected: 4,
                actual: header_read,
            }
            .into());
        }
        header_read += n;
    }

    let payload_len = u32::from_le_bytes(len_buf) as usize;
    if payload_len > MAX_FRAME_BYTES {
        return Err(IpcError::FrameTooLarge(payload_len).into());
    }

    let total_len = 4 + payload_len;
    let mut resp_frame = Vec::with_capacity(total_len);
    resp_frame.extend_from_slice(&len_buf);
    resp_frame.resize(total_len, 0);

    let mut body_read = 0usize;
    while body_read < payload_len {
        let n = stream.read(&mut resp_frame[4 + body_read..])?;
        if n == 0 {
            return Err(IpcError::TruncatedFrame {
                expected: total_len,
                actual: 4 + body_read,
            }
            .into());
        }
        body_read += n;
    }

    let envelope = decode_response_frame(&resp_frame)?;
    if envelope.id != id {
        return Err(CliError::UnexpectedResponse(format!(
            "response id mismatch: expected {id}, got {}",
            envelope.id
        )));
    }
    Ok(envelope)
}

pub use frameline_core::ipc::{sanitize_pipe_user, windows_pipe_name_for_user};

/// Computes the default platform IPC path from explicit environment values (pure helper for tests).
pub fn ipc_path_for_platform(
    os: &str,
    user: Option<&str>,
    xdg_runtime_dir: Option<&str>,
    home: Option<&str>,
) -> Result<PathBuf, CliError> {
    match os {
        "windows" => Ok(PathBuf::from(windows_pipe_name_for_user(
            user.unwrap_or("local"),
        ))),
        "macos" => {
            let home_dir = home
                .filter(|s| !s.trim().is_empty())
                .ok_or(CliError::MissingEnv("HOME"))?;
            Ok(PathBuf::from(home_dir)
                .join("Library")
                .join("Application Support")
                .join("Frameline")
                .join("v1.sock"))
        }
        _ => {
            if let Some(runtime) = xdg_runtime_dir.filter(|s| !s.trim().is_empty()) {
                return Ok(PathBuf::from(runtime).join("frameline").join("v1.sock"));
            }
            let home_dir = home
                .filter(|s| !s.trim().is_empty())
                .ok_or(CliError::MissingEnv("XDG_RUNTIME_DIR or HOME"))?;
            Ok(PathBuf::from(home_dir)
                .join(".local")
                .join("state")
                .join("frameline")
                .join("v1.sock"))
        }
    }
}

/// Returns the default platform-specific IPC endpoint path matching `frameline-daemon`.
///
/// - Windows: `\\.\pipe\frameline-v1-<user>`
/// - Linux: `$XDG_RUNTIME_DIR/frameline/v1.sock` (fallback: `$HOME/.local/state/frameline/v1.sock`)
/// - macOS: `~/Library/Application Support/Frameline/v1.sock`
pub fn default_ipc_path() -> Result<PathBuf, CliError> {
    let user_val = std::env::var("FRAMELINE_USER_SID")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| std::env::var("USERNAME").ok().filter(|s| !s.trim().is_empty()))
        .or_else(|| std::env::var("USER").ok().filter(|s| !s.trim().is_empty()));
    let xdg = std::env::var("XDG_RUNTIME_DIR").ok();
    let home = std::env::var("HOME").ok();
    ipc_path_for_platform(
        std::env::consts::OS,
        user_val.as_deref(),
        xdg.as_deref(),
        home.as_deref(),
    )
}

/// Opens a local IPC connection and sends one framed v1 request to `frameline-daemon`.
#[cfg(unix)]
pub fn send_to_daemon(path: &Path, cmd: IpcCommand, id: u64) -> Result<ResponseEnvelope, CliError> {
    let mut stream = std::os::unix::net::UnixStream::connect(path).map_err(|e| {
        CliError::DaemonUnavailable {
            path: path.to_path_buf(),
            reason: e.to_string(),
        }
    })?;
    send_request(&mut stream, cmd, id)
}

/// Opens a local Windows Named Pipe connection and sends one framed v1 request to `frameline-daemon`.
#[cfg(windows)]
pub fn send_to_daemon(path: &Path, cmd: IpcCommand, id: u64) -> Result<ResponseEnvelope, CliError> {
    let mut pipe = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .map_err(|e| CliError::DaemonUnavailable {
            path: path.to_path_buf(),
            reason: e.to_string(),
        })?;
    send_request(&mut pipe, cmd, id)
}

/// Returns the expected path to the sibling `frameline-daemon` executable beside this binary.
///
/// Uses `std::env::current_exe()` strictly so no `PATH` search or shell lookup ever occurs.
pub fn sibling_daemon_path() -> Result<PathBuf, CliError> {
    let current = std::env::current_exe()?;
    let dir = current.parent().ok_or_else(|| {
        CliError::DaemonBinaryNotFound(PathBuf::from("frameline-daemon"))
    })?;
    let exe_name = if cfg!(windows) {
        "frameline-daemon.exe"
    } else {
        "frameline-daemon"
    };
    Ok(dir.join(exe_name))
}

/// Launches the sibling `frameline-daemon` binary without shell or `PATH` lookup.
pub fn launch_daemon(foreground: bool, socket: Option<&Path>) -> Result<String, CliError> {
    let daemon_path = sibling_daemon_path()?;
    if !daemon_path.is_file() {
        return Err(CliError::DaemonBinaryNotFound(daemon_path));
    }
    let mut cmd = ProcessCommand::new(&daemon_path);
    if foreground {
        cmd.arg("--foreground");
    }
    if let Some(sock) = socket {
        cmd.arg("--socket").arg(sock);
    }

    if foreground {
        let status = cmd.status()?;
        if status.success() {
            Ok(format!(
                "frameline-daemon exited cleanly ({})",
                daemon_path.display()
            ))
        } else {
            Err(CliError::UnexpectedResponse(format!(
                "frameline-daemon exited with status {status}"
            )))
        }
    } else {
        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let child = cmd.spawn()?;
        Ok(format!(
            "Started frameline-daemon (pid {}) from {}",
            child.id(),
            daemon_path.display()
        ))
    }
}

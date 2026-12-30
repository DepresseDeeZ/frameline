// SPDX-License-Identifier: Apache-2.0

//! Lightweight on-demand IPC v1 framed client for communicating with `frameline-daemon`.
//!
//! Uses `[u32_le payload_len][UTF-8 JSON]` framing with a strict `MAX_FRAME_BYTES`
//! cap. Connects only when issuing a command (no resident polling threads) and
//! gracefully reports daemon-offline states without panicking.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use frameline_core::ipc::{
    IPC_VERSION, IpcCommand, IpcError, MAX_FRAME_BYTES, RequestEnvelope, ResponseEnvelope,
    decode_response_frame, encode_frame,
};
use frameline_core::types::{GameProfile, SessionId};

/// Default short TTL (seconds) for daemon metrics subscriptions opened by the UI.
pub const DEFAULT_METRICS_TTL_SECS: u64 = 10;

/// Errors returned by [`IpcClient`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IpcClientError {
    Offline(String),
    Protocol(IpcError),
    Io(String),
}

impl std::fmt::Display for IpcClientError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Offline(detail) => write!(f, "daemon offline at {detail}"),
            Self::Protocol(err) => write!(f, "IPC protocol error: {err}"),
            Self::Io(detail) => write!(f, "IPC I/O error: {detail}"),
        }
    }
}

impl std::error::Error for IpcClientError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Protocol(err) => Some(err),
            Self::Offline(_) | Self::Io(_) => None,
        }
    }
}

impl From<IpcError> for IpcClientError {
    fn from(err: IpcError) -> Self {
        Self::Protocol(err)
    }
}

/// Resolves the platform-specific local IPC v1 endpoint path (`design.md` §5.2).
///
/// Respects `FRAMELINE_IPC_PATH` when set (used for tests and custom deployments).
pub fn default_ipc_endpoint() -> PathBuf {
    if let Ok(override_path) = std::env::var("FRAMELINE_IPC_PATH") {
        let trimmed = override_path.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }

    #[cfg(windows)]
    {
        let suffix = std::env::var("FRAMELINE_USER_SID")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| {
                std::env::var("USERNAME")
                    .ok()
                    .filter(|s| !s.trim().is_empty())
            })
            .unwrap_or_else(|| "local".to_string());
        PathBuf::from(frameline_core::ipc::windows_pipe_name_for_user(&suffix))
    }

    #[cfg(target_os = "macos")]
    {
        let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
        PathBuf::from(home)
            .join("Library")
            .join("Application Support")
            .join("Frameline")
            .join("v1.sock")
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if let Ok(xdg) = std::env::var("XDG_RUNTIME_DIR") {
            let trimmed = xdg.trim();
            if !trimmed.is_empty() {
                return PathBuf::from(trimmed).join("frameline").join("v1.sock");
            }
        }
        let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
        PathBuf::from(home)
            .join(".local")
            .join("state")
            .join("frameline")
            .join("v1.sock")
    }
}

/// On-demand synchronous IPC v1 client.
#[derive(Debug, Clone)]
pub struct IpcClient {
    endpoint: PathBuf,
    next_id: u64,
}

impl Default for IpcClient {
    fn default() -> Self {
        Self::from_env()
    }
}

impl IpcClient {
    /// Creates a client targeting an explicit Unix socket or Windows Named Pipe path.
    pub fn new(endpoint: PathBuf) -> Self {
        Self {
            endpoint,
            next_id: 1,
        }
    }

    /// Creates a client targeting [`default_ipc_endpoint`].
    pub fn from_env() -> Self {
        Self::new(default_ipc_endpoint())
    }

    /// Returns the configured endpoint path.
    pub fn endpoint(&self) -> &Path {
        &self.endpoint
    }

    /// Sends one framed [`IpcCommand`] and decodes the daemon's [`ResponseEnvelope`].
    pub fn send(&mut self, cmd: IpcCommand) -> Result<ResponseEnvelope, IpcClientError> {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);

        let request = RequestEnvelope::new(id, cmd);
        let wire_bytes = encode_frame(&request)?;

        let mut stream = connect_stream(&self.endpoint)?;
        stream
            .write_all(&wire_bytes)
            .map_err(|e| IpcClientError::Io(e.to_string()))?;
        stream
            .flush()
            .map_err(|e| IpcClientError::Io(e.to_string()))?;

        let response_frame = read_framed_response(&mut stream)?;
        let envelope = decode_response_frame(&response_frame)?;
        if envelope.v != IPC_VERSION {
            return Err(IpcClientError::Protocol(IpcError::VersionMismatch(
                envelope.v,
            )));
        }
        Ok(envelope)
    }

    pub fn get_status(&mut self) -> Result<ResponseEnvelope, IpcClientError> {
        self.send(IpcCommand::GetStatus)
    }

    pub fn get_diff(&mut self) -> Result<ResponseEnvelope, IpcClientError> {
        self.send(IpcCommand::GetDiff)
    }

    pub fn revert_all(&mut self) -> Result<ResponseEnvelope, IpcClientError> {
        self.send(IpcCommand::RevertAll)
    }

    pub fn start_session(
        &mut self,
        profile_id: String,
        dry_run: bool,
        apply_and_exit: bool,
    ) -> Result<ResponseEnvelope, IpcClientError> {
        self.send(IpcCommand::StartSession {
            profile_id,
            dry_run,
            apply_and_exit,
        })
    }

    pub fn stop_session(
        &mut self,
        session_id: Option<SessionId>,
    ) -> Result<ResponseEnvelope, IpcClientError> {
        self.send(IpcCommand::StopSession { session_id })
    }

    pub fn save_profile(
        &mut self,
        profile: GameProfile,
    ) -> Result<ResponseEnvelope, IpcClientError> {
        self.send(IpcCommand::SaveProfile {
            profile: Box::new(profile),
        })
    }

    pub fn audit_conflicts(&mut self) -> Result<ResponseEnvelope, IpcClientError> {
        self.send(IpcCommand::AuditConflicts { snapshot: None })
    }

    pub fn run_benchmark(
        &mut self,
        profile_id: String,
        runs: u32,
        warmup: u32,
        duration_secs: u32,
    ) -> Result<ResponseEnvelope, IpcClientError> {
        self.send(IpcCommand::RunBenchmark {
            profile_id,
            runs,
            warmup,
            duration_secs,
        })
    }

    pub fn subscribe_metrics(
        &mut self,
        ttl_secs: u64,
        cancel: bool,
    ) -> Result<ResponseEnvelope, IpcClientError> {
        self.send(IpcCommand::SubscribeMetrics { ttl_secs, cancel })
    }

    /// Cancels active metrics polling immediately so the daemon returns to dormant idle.
    pub fn cancel_metrics_subscription(&mut self) -> Result<ResponseEnvelope, IpcClientError> {
        self.subscribe_metrics(0, true)
    }

    /// Ensures the sibling `frameline-daemon` binary is running so double-clicking
    /// `frameline-ui` works as a single-click standalone app while preserving 0 B UI RAM on close.
    ///
    /// Resolves the daemon strictly from `std::env::current_exe()`'s parent directory (never via
    /// `PATH` or a shell) and waits briefly for the local IPC endpoint to accept `healthcheck`.
    pub fn ensure_daemon_running(&mut self) -> Result<bool, IpcClientError> {
        if self.send(IpcCommand::Healthcheck).is_ok() {
            return Ok(false);
        }

        let current = std::env::current_exe()
            .map_err(|e| IpcClientError::Io(format!("cannot resolve current_exe: {e}")))?;
        let dir = current
            .parent()
            .ok_or_else(|| IpcClientError::Io("current_exe has no parent directory".to_string()))?;
        let daemon_name = if cfg!(windows) {
            "frameline-daemon.exe"
        } else {
            "frameline-daemon"
        };
        let daemon_path = dir.join(daemon_name);
        if !daemon_path.is_file() {
            return Err(IpcClientError::Offline(format!(
                "sibling daemon not found at {}",
                daemon_path.display()
            )));
        }

        let mut cmd = std::process::Command::new(&daemon_path);
        cmd.arg("--foreground")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());

        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            const DETACHED_PROCESS: u32 = 0x0000_0008;
            cmd.creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS);
        }

        cmd.spawn()
            .map_err(|e| IpcClientError::Io(format!("failed spawning daemon: {e}")))?;

        for _ in 0..20 {
            std::thread::sleep(std::time::Duration::from_millis(100));
            if self.send(IpcCommand::Healthcheck).is_ok() {
                return Ok(true);
            }
        }
        Err(IpcClientError::Offline(
            "daemon spawned but IPC healthcheck timed out after 2 s".to_string(),
        ))
    }
}

fn read_framed_response<R: Read>(reader: &mut R) -> Result<Vec<u8>, IpcClientError> {
    let mut header = [0u8; 4];
    reader
        .read_exact(&mut header)
        .map_err(|e| IpcClientError::Io(format!("failed reading IPC length prefix: {e}")))?;
    let payload_len = u32::from_le_bytes(header) as usize;
    if payload_len > MAX_FRAME_BYTES {
        return Err(IpcClientError::Protocol(IpcError::FrameTooLarge(
            payload_len,
        )));
    }
    let mut frame = vec![0u8; 4 + payload_len];
    frame[..4].copy_from_slice(&header);
    reader
        .read_exact(&mut frame[4..])
        .map_err(|e| IpcClientError::Io(format!("failed reading IPC payload: {e}")))?;
    Ok(frame)
}

#[cfg(unix)]
fn connect_stream(endpoint: &Path) -> Result<std::os::unix::net::UnixStream, IpcClientError> {
    use std::time::Duration;

    let stream = std::os::unix::net::UnixStream::connect(endpoint).map_err(|e| {
        if matches!(
            e.kind(),
            std::io::ErrorKind::NotFound | std::io::ErrorKind::ConnectionRefused
        ) {
            IpcClientError::Offline(format!("{} ({e})", endpoint.display()))
        } else {
            IpcClientError::Io(format!("{} ({e})", endpoint.display()))
        }
    })?;
    let timeout = Some(Duration::from_secs(2));
    let _ = stream.set_read_timeout(timeout);
    let _ = stream.set_write_timeout(timeout);
    Ok(stream)
}

#[cfg(windows)]
fn connect_stream(endpoint: &Path) -> Result<std::fs::File, IpcClientError> {
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(endpoint)
        .map_err(|e| {
            if matches!(
                e.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::ConnectionRefused
            ) {
                IpcClientError::Offline(format!("{} ({e})", endpoint.display()))
            } else {
                IpcClientError::Io(format!("{} ({e})", endpoint.display()))
            }
        })
}

#[cfg(not(any(unix, windows)))]
fn connect_stream(endpoint: &Path) -> Result<std::fs::File, IpcClientError> {
    Err(IpcClientError::Offline(format!(
        "IPC transport unsupported on this platform ({})",
        endpoint.display()
    )))
}

// SPDX-License-Identifier: Apache-2.0

//! Authenticated local IPC v1 envelope schema and length-prefixed JSON wire codec.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::conflicts::{ConflictFinding, ConflictSnapshot};
use crate::pcie::{DualGpuFeasibility, DualGpuLinkRequest};
use crate::planner::OptimizationPlan;
use crate::types::{CapabilityTier, GameProfile, SessionId, SettingKey, SettingValue};

/// Explicit IPC wire protocol version.
pub const IPC_VERSION: u32 = 1;

/// Maximum serialized UTF-8 JSON payload length (1 MiB DoS/OOM guard).
pub const MAX_FRAME_BYTES: usize = 1_048_576;

/// All 14 IPC v1 command variants (`design.md` §5.2).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum IpcCommand {
    GetStatus,
    ListProfiles,
    SaveProfile {
        profile: Box<GameProfile>,
    },
    PreviewPlan {
        profile_id: String,
        #[serde(default)]
        apply_and_exit: bool,
    },
    StartSession {
        profile_id: String,
        #[serde(default)]
        dry_run: bool,
        #[serde(default)]
        apply_and_exit: bool,
    },
    StopSession {
        session_id: Option<SessionId>,
    },
    RevertAll,
    GetDiff,
    SubscribeMetrics {
        ttl_secs: u64,
        #[serde(default)]
        cancel: bool,
    },
    RunBenchmark {
        profile_id: String,
        runs: u32,
        warmup: u32,
        duration_secs: u32,
    },
    AuditConflicts {
        snapshot: Option<ConflictSnapshot>,
    },
    CalcDualGpu {
        request: DualGpuLinkRequest,
    },
    Healthcheck,
    Shutdown,
}

/// Request envelope (`UI/CLI -> Daemon`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RequestEnvelope {
    pub v: u32,
    pub id: u64,
    pub cmd: IpcCommand,
}

impl RequestEnvelope {
    pub fn new(id: u64, cmd: IpcCommand) -> Self {
        Self {
            v: IPC_VERSION,
            id,
            cmd,
        }
    }
}

/// Applied setting summary inside IPC responses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppliedEntry {
    pub key: SettingKey,
    pub from: Option<SettingValue>,
    pub to: SettingValue,
}

/// Skipped setting summary inside IPC responses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkippedEntry {
    pub key: String,
    pub reason: String,
}

/// Response body (`Daemon -> UI/CLI`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum IpcResponseBody {
    Ok {
        #[serde(default)]
        session_id: Option<SessionId>,
        #[serde(default)]
        effective_tier: Option<CapabilityTier>,
        #[serde(default)]
        applied: Vec<AppliedEntry>,
        #[serde(default)]
        skipped: Vec<SkippedEntry>,
        #[serde(default)]
        conflicts: Vec<ConflictFinding>,
        #[serde(default)]
        plan: Option<Box<OptimizationPlan>>,
        #[serde(default)]
        dual_gpu: Option<DualGpuFeasibility>,
        #[serde(default)]
        payload: Option<serde_json::Value>,
    },
    Error {
        code: String,
        message: String,
    },
}

/// Response envelope (`Daemon -> UI/CLI`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResponseEnvelope {
    pub v: u32,
    pub id: u64,
    pub result: IpcResponseBody,
}

impl ResponseEnvelope {
    pub fn error(id: u64, code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            v: IPC_VERSION,
            id,
            result: IpcResponseBody::Error {
                code: code.into(),
                message: message.into(),
            },
        }
    }
}

/// Errors produced by [`encode_frame`] / [`decode_frame`].
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum IpcError {
    #[error("IPC frame exceeds MAX_FRAME_BYTES ({MAX_FRAME_BYTES}): got {0} bytes")]
    FrameTooLarge(usize),
    #[error("IPC frame truncated: need {expected} bytes, got {actual}")]
    TruncatedFrame { expected: usize, actual: usize },
    #[error("IPC protocol version mismatch: expected {IPC_VERSION}, got {0}")]
    VersionMismatch(u32),
    #[error("IPC JSON error: {0}")]
    Json(String),
}

/// Encodes any serializable IPC envelope as `[u32_le payload_len][UTF-8 JSON]`.
pub fn encode_frame<T: Serialize>(msg: &T) -> Result<Vec<u8>, IpcError> {
    let payload = serde_json::to_vec(msg).map_err(|e| IpcError::Json(e.to_string()))?;
    if payload.len() > MAX_FRAME_BYTES {
        return Err(IpcError::FrameTooLarge(payload.len()));
    }
    let len = payload.len() as u32;
    let mut frame = Vec::with_capacity(4 + payload.len());
    frame.extend_from_slice(&len.to_le_bytes());
    frame.extend_from_slice(&payload);
    Ok(frame)
}

/// Decodes a `[u32_le payload_len][UTF-8 JSON]` frame, rejecting payloads > `MAX_FRAME_BYTES`.
pub fn decode_frame<T: DeserializeOwned>(frame: &[u8]) -> Result<T, IpcError> {
    if frame.len() < 4 {
        return Err(IpcError::TruncatedFrame {
            expected: 4,
            actual: frame.len(),
        });
    }
    let len = u32::from_le_bytes([frame[0], frame[1], frame[2], frame[3]]) as usize;
    if len > MAX_FRAME_BYTES {
        return Err(IpcError::FrameTooLarge(len));
    }
    let expected = 4 + len;
    if frame.len() < expected {
        return Err(IpcError::TruncatedFrame {
            expected,
            actual: frame.len(),
        });
    }
    serde_json::from_slice(&frame[4..expected]).map_err(|e| IpcError::Json(e.to_string()))
}

#[derive(Deserialize)]
struct VersionPeek {
    v: u32,
}

fn check_frame_version(frame: &[u8]) -> Result<(), IpcError> {
    let peek: VersionPeek = decode_frame(frame)?;
    if peek.v != IPC_VERSION {
        return Err(IpcError::VersionMismatch(peek.v));
    }
    Ok(())
}

/// Decodes a [`RequestEnvelope`] and rejects protocol version mismatches before full decode.
pub fn decode_request_frame(frame: &[u8]) -> Result<RequestEnvelope, IpcError> {
    check_frame_version(frame)?;
    decode_frame(frame)
}

/// Decodes a [`ResponseEnvelope`] and rejects protocol version mismatches before full decode.
pub fn decode_response_frame(frame: &[u8]) -> Result<ResponseEnvelope, IpcError> {
    check_frame_version(frame)?;
    decode_frame(frame)
}

/// Canonical sanitizer for the user/SID suffix of a Windows Named Pipe endpoint.
///
/// Shared across `frameline-daemon`, `frameline-cli`, and `frameline-ui` so usernames containing
/// dots, spaces, or backslashes always resolve to the exact same pipe name.
#[must_use]
pub fn sanitize_pipe_user(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    if cleaned.is_empty() {
        "local".to_string()
    } else {
        cleaned
    }
}

/// Builds the canonical Windows Named Pipe path `\\.\pipe\frameline-v1-<sanitized>`.
#[must_use]
pub fn windows_pipe_name_for_user(user: &str) -> String {
    format!(r"\\.\pipe\frameline-v1-{}", sanitize_pipe_user(user))
}

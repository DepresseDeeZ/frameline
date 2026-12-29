// SPDX-License-Identifier: Apache-2.0

//! Single minimal typed elevated-broker contract, validator, and executor seam.
//!
//! Design invariants:
//! - No arbitrary shell strings, no `PATH` lookup, no `cmd`/`sh`/`powershell` invocation.
//! - Peer UID (`peer_uid == expected_uid`) is checked before any validation or execution.
//! - An entire batch of typed [`BrokerAction`] values executes in one atomic round-trip
//!   (replacing per-setting `pkexec` spawns).

use std::path::Path;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Allowlisted typed elevated operations accepted by the broker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum BrokerAction {
    /// Sets the active Windows power scheme GUID (`xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx`).
    SetPowerScheme { guid: String },
    /// Sets `/sys/firmware/acpi/platform_profile` to an allowlisted profile token.
    SetLinuxPlatformProfile { profile: String },
    /// Sets Linux cpufreq `scaling_governor` to an allowlisted governor token.
    SetLinuxCpuGovernor { governor: String },
    /// Writes `"0"` when `disable_mitigation == true`, `"1"` when `false`.
    SetSplitLockMitigate { disable_mitigation: bool },
    /// Sets GPU power limit in milliwatts after verifying `[min_mw, max_mw]` VBIOS bounds.
    SetGpuPowerLimitMw {
        pci_bdf: String,
        driver_hash: String,
        limit_mw: u32,
        min_mw: u32,
        max_mw: u32,
    },
}

/// Single batched elevated request authenticated with peer credentials.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrokerRequest {
    pub protocol_version: u32,
    pub peer_uid: u32,
    pub session_id: String,
    pub actions: Vec<BrokerAction>,
}

/// Current broker protocol version.
pub const BROKER_PROTOCOL_VERSION: u32 = 1;

/// Maximum actions allowed in one atomic broker request.
pub const MAX_BROKER_BATCH_LEN: usize = 16;

/// Allowlisted Linux `platform_profile` tokens.
const ALLOWED_PLATFORM_PROFILES: &[&str] = &[
    "quiet",
    "low-power",
    "balanced",
    "balanced-performance",
    "performance",
];

/// Allowlisted Linux CPU scaling governor tokens.
const ALLOWED_CPU_GOVERNORS: &[&str] = &[
    "powersave",
    "performance",
    "schedutil",
    "ondemand",
    "conservative",
    "userspace",
];

/// Peer-credential policy enforced by [`validate_request`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrokerPolicy {
    pub expected_uid: u32,
    pub max_gpu_power_mw: u32,
    pub is_immutable_root: bool,
}

impl BrokerPolicy {
    /// Creates a policy expecting `expected_uid` with a conservative 1000 W hardware sanity cap.
    pub const fn new(expected_uid: u32, is_immutable_root: bool) -> Self {
        Self {
            expected_uid,
            max_gpu_power_mw: 1_000_000,
            is_immutable_root,
        }
    }
}

/// Outcome of a single validated [`BrokerAction`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrokerActionResult {
    pub index: usize,
    pub applied: bool,
    pub detail: String,
}

/// Result returned from a single batched broker round-trip.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrokerBatchResult {
    pub session_id: String,
    pub results: Vec<BrokerActionResult>,
}

/// Validation or execution error produced by the broker contract.
#[derive(Debug, Clone, PartialEq, Eq, Error, Serialize, Deserialize)]
pub enum BrokerError {
    #[error("unsupported broker protocol version {0} (expected {BROKER_PROTOCOL_VERSION})")]
    UnsupportedVersion(u32),
    #[error("peer UID mismatch: got {actual}, expected {expected}")]
    PeerUidMismatch { actual: u32, expected: u32 },
    #[error("invalid session_id: {0}")]
    InvalidSessionId(String),
    #[error("empty broker action batch")]
    EmptyBatch,
    #[error("broker batch exceeds max length {MAX_BROKER_BATCH_LEN}: got {0}")]
    BatchTooLarge(usize),
    #[error("unallowlisted or malformed value for {field}: {reason}")]
    RejectedValue { field: &'static str, reason: String },
    #[error("action blocked on immutable root filesystem: {0}")]
    ImmutableRoot(String),
    #[error("broker execution failed: {0}")]
    ExecutionFailed(String),
}

/// Validates a [`BrokerRequest`] strictly before dispatching to any privileged OS helper.
pub fn validate_request(req: &BrokerRequest, policy: &BrokerPolicy) -> Result<(), BrokerError> {
    if req.protocol_version != BROKER_PROTOCOL_VERSION {
        return Err(BrokerError::UnsupportedVersion(req.protocol_version));
    }
    if req.peer_uid != policy.expected_uid {
        return Err(BrokerError::PeerUidMismatch {
            actual: req.peer_uid,
            expected: policy.expected_uid,
        });
    }
    if !is_safe_identifier(&req.session_id, 1, 128) {
        return Err(BrokerError::InvalidSessionId(req.session_id.clone()));
    }
    if req.actions.is_empty() {
        return Err(BrokerError::EmptyBatch);
    }
    if req.actions.len() > MAX_BROKER_BATCH_LEN {
        return Err(BrokerError::BatchTooLarge(req.actions.len()));
    }

    for action in &req.actions {
        validate_action(action, policy)?;
    }
    Ok(())
}

/// Validates a single [`BrokerAction`].
pub fn validate_action(action: &BrokerAction, policy: &BrokerPolicy) -> Result<(), BrokerError> {
    match action {
        BrokerAction::SetPowerScheme { guid } => validate_power_scheme_guid(guid),
        BrokerAction::SetLinuxPlatformProfile { profile } => {
            if contains_shell_metachar(profile) || !ALLOWED_PLATFORM_PROFILES.contains(&profile.as_str())
            {
                return Err(BrokerError::RejectedValue {
                    field: "profile",
                    reason: format!("not in allowlist: {profile}"),
                });
            }
            Ok(())
        }
        BrokerAction::SetLinuxCpuGovernor { governor } => {
            if contains_shell_metachar(governor)
                || !ALLOWED_CPU_GOVERNORS.contains(&governor.as_str())
            {
                return Err(BrokerError::RejectedValue {
                    field: "governor",
                    reason: format!("not in allowlist: {governor}"),
                });
            }
            Ok(())
        }
        BrokerAction::SetSplitLockMitigate { .. } => {
            if policy.is_immutable_root {
                return Err(BrokerError::ImmutableRoot(
                    "split_lock_mitigate is blocked on immutable root".to_string(),
                ));
            }
            Ok(())
        }
        BrokerAction::SetGpuPowerLimitMw {
            pci_bdf,
            driver_hash,
            limit_mw,
            min_mw,
            max_mw,
        } => {
            validate_pci_bdf(pci_bdf)?;
            if !is_safe_identifier(driver_hash, 1, 128) || contains_shell_metachar(driver_hash) {
                return Err(BrokerError::RejectedValue {
                    field: "driver_hash",
                    reason: "must be non-empty alphanumeric/hex identifier".to_string(),
                });
            }
            validate_gpu_power_limit_mw(*limit_mw, *min_mw, *max_mw, policy.max_gpu_power_mw)
        }
    }
}

/// Validates a canonical hyphenated Windows power-scheme GUID (`8-4-4-4-12` hex chars).
pub fn validate_power_scheme_guid(guid: &str) -> Result<(), BrokerError> {
    let trimmed = guid.trim();
    if trimmed.is_empty() || contains_shell_metachar(trimmed) {
        return Err(BrokerError::RejectedValue {
            field: "guid",
            reason: "empty or contains disallowed characters".to_string(),
        });
    }
    let bytes = trimmed.as_bytes();
    if bytes.len() != 36 {
        return Err(BrokerError::RejectedValue {
            field: "guid",
            reason: "expected 36-char UUID format".to_string(),
        });
    }
    for (i, &b) in bytes.iter().enumerate() {
        let is_dash_pos = matches!(i, 8 | 13 | 18 | 23);
        if is_dash_pos {
            if b != b'-' {
                return Err(BrokerError::RejectedValue {
                    field: "guid",
                    reason: "missing hyphen separator".to_string(),
                });
            }
        } else if !b.is_ascii_hexdigit() {
            return Err(BrokerError::RejectedValue {
                field: "guid",
                reason: "contains non-hex character".to_string(),
            });
        }
    }
    Ok(())
}

/// Validates a PCI BDF address such as `0000:01:00.0`.
pub fn validate_pci_bdf(bdf: &str) -> Result<(), BrokerError> {
    let bytes = bdf.as_bytes();
    let valid_len = bytes.len() == 12;
    let valid_shape = valid_len
        && bytes[4] == b':'
        && bytes[7] == b':'
        && bytes[10] == b'.'
        && bytes
            .iter()
            .enumerate()
            .all(|(i, &b)| matches!(i, 4 | 7 | 10) || b.is_ascii_hexdigit());
    if !valid_shape {
        return Err(BrokerError::RejectedValue {
            field: "pci_bdf",
            reason: format!("expected DDDD:BB:DD.F format, got {bdf}"),
        });
    }
    Ok(())
}

/// Validates that `limit_mw` is non-zero and strictly within `[min_mw, max_mw]` and `policy_cap_mw`.
pub fn validate_gpu_power_limit_mw(
    limit_mw: u32,
    min_mw: u32,
    max_mw: u32,
    policy_cap_mw: u32,
) -> Result<(), BrokerError> {
    if limit_mw == 0 {
        return Err(BrokerError::RejectedValue {
            field: "limit_mw",
            reason: "limit_mw must be > 0".to_string(),
        });
    }
    if min_mw == 0 || max_mw < min_mw {
        return Err(BrokerError::RejectedValue {
            field: "limit_mw",
            reason: format!("invalid driver bounds [{min_mw}, {max_mw}]"),
        });
    }
    if max_mw > policy_cap_mw {
        return Err(BrokerError::RejectedValue {
            field: "limit_mw",
            reason: format!("driver max {max_mw} exceeds policy cap {policy_cap_mw}"),
        });
    }
    if limit_mw < min_mw || limit_mw > max_mw {
        return Err(BrokerError::RejectedValue {
            field: "limit_mw",
            reason: format!("limit {limit_mw} outside VBIOS bounds [{min_mw}, {max_mw}]"),
        });
    }
    Ok(())
}

/// Checks that `path` is absolute, free of `..` traversal components, and free of NUL/shell chars.
pub fn is_safe_absolute_path(path: &Path) -> bool {
    let raw = path.to_string_lossy();
    if raw.is_empty() || raw.contains('\0') || raw.contains('\n') || raw.contains('\r') {
        return false;
    }
    if !path.is_absolute() {
        return false;
    }
    for comp in path.components() {
        if matches!(comp, std::path::Component::ParentDir) {
            return false;
        }
    }
    true
}

/// Returns `true` if `s` contains characters associated with shell/command injection.
pub fn contains_shell_metachar(s: &str) -> bool {
    s.bytes().any(|b| {
        matches!(
            b,
            0 | b'\n' | b'\r' | b';' | b'|' | b'&' | b'$' | b'`' | b'>' | b'<' | b'(' | b')'
        )
    })
}

fn is_safe_identifier(s: &str, min_len: usize, max_len: usize) -> bool {
    if s.len() < min_len || s.len() > max_len {
        return false;
    }
    s.bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b':' | b'.'))
}

/// Executes a validated batch in a single round-trip.
pub trait BrokerExecutor: Send + Sync {
    fn execute_batch(
        &self,
        req: &BrokerRequest,
        policy: &BrokerPolicy,
    ) -> Result<BrokerBatchResult, BrokerError>;
}

/// Pure dry-run validator/recorder implementing [`BrokerExecutor`] without spawning any process.
#[derive(Debug, Default)]
pub struct ValidatingDryRunBroker;

impl BrokerExecutor for ValidatingDryRunBroker {
    fn execute_batch(
        &self,
        req: &BrokerRequest,
        policy: &BrokerPolicy,
    ) -> Result<BrokerBatchResult, BrokerError> {
        validate_request(req, policy)?;
        let results = req
            .actions
            .iter()
            .enumerate()
            .map(|(index, action)| BrokerActionResult {
                index,
                applied: true,
                detail: match action {
                    BrokerAction::SetSplitLockMitigate { disable_mitigation } => format!(
                        "validated split_lock_mitigate -> {}",
                        frameline_core::split_lock_sysctl_value(*disable_mitigation)
                    ),
                    other => format!("validated {other:?}"),
                },
            })
            .collect();
        Ok(BrokerBatchResult {
            session_id: req.session_id.clone(),
            results,
        })
    }
}

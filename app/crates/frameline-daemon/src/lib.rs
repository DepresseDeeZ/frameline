// SPDX-License-Identifier: Apache-2.0

//! Event-driven, zero-write-idle local daemon library for Frameline.
//!
//! Exposes:
//! - [`paths::DaemonPaths`] for zero-write platform directory and IPC endpoint resolution.
//! - [`service::DaemonService`] implementing all 14 IPC v1 commands, startup WAL journal
//!   replay, `Apply & Exit` Tier 1 enforcement, session FSM, and TTL-scoped metrics polling.
//! - [`server`] implementing framed IPC v1 (`[u32_le len][UTF-8 JSON]`, 1 MiB cap, version
//!   gating), peer authorization helpers, Unix domain socket (`0600`), and Windows Named Pipe
//!   (`PIPE_REJECT_REMOTE_CLIENTS` + owner-only DACL).

pub mod paths;
pub mod server;
pub mod service;

pub use paths::{
    DaemonPaths, macos_socket_path_from_home, sanitize_pipe_user, unix_socket_path_from_runtime,
    windows_pipe_name_for_user,
};
pub use server::{
    ServerError, authorize_peer_uid, handle_stream, ipc_error_code, read_request_frame,
    serve_local, write_response_frame,
};
pub use service::{
    DaemonError, DaemonService, MAX_METRICS_TTL_SECS, MetricsSubscription, SessionState,
};

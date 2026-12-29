// SPDX-License-Identifier: Apache-2.0

//! On-demand native Rust GUI leaf client for Frameline.
//!
//! Strictly depends only on `frameline-core` within the workspace. Zero WebView,
//! Chromium, Electron, or tray-resident background processes: closing the window
//! exits completely and releases 100% of GUI/GPU memory.

#![forbid(unsafe_code)]

pub mod app;
pub mod cover_cache;
pub mod ipc_client;
pub mod overlay;
pub mod state;

pub use app::FramelineApp;
pub use cover_cache::{DEFAULT_MAX_COVER_BYTES, LruCoverCache};
pub use ipc_client::{IpcClient, IpcClientError, default_ipc_endpoint};
pub use overlay::{
    MpoHideStrategy, OVERLAY_CHART_MAX_HZ, OVERLAY_TEXT_MAX_HZ, OverlayWindowSpec,
};
pub use state::{
    BenchmarkChecklistItem, BenchmarkConfig, DiffEntryView, DiffStatus, HONEST_DISCLOSURES,
    PowerPhase, SessionIntent, TRADE_OFF_CHIPS, TradeOffChip, UiState, UiTab,
};

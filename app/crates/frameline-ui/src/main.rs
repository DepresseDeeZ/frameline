// SPDX-License-Identifier: Apache-2.0

//! On-demand native Rust GUI entry point for Frameline.
//!
//! Releases 100% of GUI and GPU memory on window close — zero background
//! tray WebView or resident polling process.

#![cfg_attr(windows, windows_subsystem = "windows")]
#![forbid(unsafe_code)]

use eframe::egui;
use frameline_ui::FramelineApp;
use frameline_ui::ipc_client::{IpcClient, default_ipc_endpoint};

fn main() -> eframe::Result {
    // One-click standalone UX: auto-launch sibling `frameline-daemon` if not already running.
    let mut client = IpcClient::new(default_ipc_endpoint());
    let _ = client.ensure_daemon_running();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1080.0, 720.0])
            .with_min_inner_size([760.0, 520.0])
            .with_title("Frameline"),
        ..Default::default()
    };

    eframe::run_native(
        "Frameline",
        options,
        Box::new(|cc| Ok(Box::new(FramelineApp::new(cc)))),
    )
}

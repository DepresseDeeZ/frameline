// SPDX-License-Identifier: Apache-2.0

//! Native dark-minimal `eframe`/`egui` dashboard for Frameline.
//!
//! Renders cleanly with the lightweight `glow` backend (zero WebView/Chromium/Electron)
//! and cancels any active daemon metrics subscription immediately on close.

use eframe::egui;
use frameline_core::conflicts::ConflictSeverity;
use frameline_core::pcie::{DEFAULT_WARN_RATIO, PcieVerdict};
use frameline_core::stats::{ComparisonVerdict, LatencySource, OutlierFilter};
use frameline_core::types::{
    AntiCheatAssessment, AntiCheatSignalSource, AntiCheatStatus, CapabilityTier, DisplayMode,
    FrameCapStrategy, GpuPref, OverlayMode, SafetyClassification,
};

use crate::cover_cache::LruCoverCache;
use crate::ipc_client::IpcClient;
use crate::state::{
    DiffStatus, HONEST_DISCLOSURES, PowerPhase, SessionIntent, TRADE_OFF_CHIPS, UiState, UiTab,
};

/// Main `eframe::App` implementation for Frameline.
#[derive(Debug)]
pub struct FramelineApp {
    pub state: UiState,
    pub ipc: IpcClient,
    pub cover_cache: LruCoverCache,
    close_cancel_sent: bool,
}

impl Default for FramelineApp {
    fn default() -> Self {
        Self::new_headless()
    }
}

impl FramelineApp {
    /// Creates the app from an `eframe::CreationContext` (sets dark visual style).
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::dark());
        let mut app = Self::new_headless();
        // Best-effort initial status probe & conflict audit; never blocks or panics if daemon is offline.
        app.dispatch_intent(SessionIntent::RefreshStatus);
        if app.state.daemon_connected {
            app.dispatch_intent(SessionIntent::AuditConflicts);
        }
        app
    }

    /// Creates an app instance without needing a live graphics context (useful in tests).
    pub fn new_headless() -> Self {
        Self {
            state: UiState::new(),
            ipc: IpcClient::from_env(),
            cover_cache: LruCoverCache::default(),
            close_cancel_sent: false,
        }
    }

    fn dispatch_intent(&mut self, intent: SessionIntent) {
        if let SessionIntent::StartSession { .. } = &intent {
            // Ensure the displayed/edited profile exists on disk in the daemon before starting.
            self.state.sync_profile_text_fields();
            let _ = self.ipc.ensure_daemon_running();
            let save_cmd = frameline_core::ipc::IpcCommand::SaveProfile {
                profile: Box::new(self.state.profile.clone()),
            };
            if let Ok(resp) = self.ipc.send(save_cmd.clone()) {
                self.state.apply_response(&resp, &save_cmd);
                if matches!(resp.result, frameline_core::ipc::IpcResponseBody::Error { .. }) {
                    return;
                }
            } else {
                self.state
                    .mark_daemon_offline("Could not reach frameline-daemon to save profile.".to_string());
                return;
            }
        }
        let cmd = intent.into_ipc_command();
        match self.ipc.send(cmd.clone()) {
            Ok(resp) => self.state.apply_response(&resp, &cmd),
            Err(err) => self.state.mark_daemon_offline(err.to_string()),
        }
    }

    fn send_close_cancel(&mut self) {
        if self.close_cancel_sent {
            return;
        }
        self.close_cancel_sent = true;
        if let Some(intent) = self.state.prepare_close_intent() {
            let _ = self.ipc.send(intent.into_ipc_command());
        }
    }

    fn render_top_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("frameline_top_bar").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.heading(egui::RichText::new("Frameline").strong());
                ui.separator();

                // Active effective-tier anti-cheat badge
                let badge_color = match self.state.anti_cheat.status {
                    AntiCheatStatus::Detected { .. } => egui::Color32::from_rgb(235, 160, 60),
                    AntiCheatStatus::Unknown if self.state.is_tier3_hard_blocked() => {
                        egui::Color32::from_rgb(220, 185, 70)
                    }
                    _ if self.state.effective_tier == CapabilityTier::Tier3OptInGameLayer => {
                        egui::Color32::from_rgb(130, 185, 255)
                    }
                    _ => egui::Color32::from_rgb(95, 205, 145),
                };
                ui.colored_label(badge_color, self.state.effective_tier_badge());

                ui.separator();

                let daemon_color = if self.state.daemon_connected {
                    egui::Color32::from_rgb(95, 205, 145)
                } else {
                    egui::Color32::from_rgb(175, 175, 185)
                };
                let daemon_text = if self.state.daemon_connected {
                    "Daemon Online"
                } else {
                    "Daemon Offline"
                };
                ui.colored_label(daemon_color, daemon_text);

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // Persistent prominent Revert All Changes button
                    let revert_btn = egui::Button::new(
                        egui::RichText::new("Revert All Changes")
                            .strong()
                            .color(egui::Color32::WHITE),
                    )
                    .fill(egui::Color32::from_rgb(165, 55, 55));
                    if ui.add(revert_btn).clicked() {
                        let intent = self.state.on_revert_all_pressed();
                        self.dispatch_intent(intent);
                    }

                    let diff_count = self.state.active_diff_count();
                    let drawer_label = format!("Diff Drawer ({diff_count})");
                    if ui
                        .selectable_label(self.state.diff_drawer_open, drawer_label)
                        .clicked()
                    {
                        self.state.diff_drawer_open = !self.state.diff_drawer_open;
                    }
                });
            });
            ui.add_space(4.0);
        });
    }

    fn render_bottom_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("frameline_bottom_bar").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new(format!(
                        "Overlay: {}",
                        self.state.overlay_spec.summary_label()
                    ))
                    .small(),
                );
                ui.separator();
                ui.label(
                    egui::RichText::new("No hidden tray WebView — closing exits completely").small(),
                );
                if let Some(err) = &self.state.last_error {
                    ui.separator();
                    ui.colored_label(egui::Color32::from_rgb(240, 100, 100), err);
                } else if let Some(notice) = &self.state.last_notice {
                    ui.separator();
                    ui.colored_label(egui::Color32::from_rgb(130, 210, 160), notice);
                }
            });
        });
    }

    fn render_diff_drawer(&mut self, ctx: &egui::Context) {
        if !self.state.diff_drawer_open {
            return;
        }
        egui::SidePanel::right("frameline_diff_drawer")
            .resizable(true)
            .default_width(340.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.heading("Active Diff Drawer");
                    if ui.button("Refresh").clicked() {
                        self.dispatch_intent(SessionIntent::RefreshDiff);
                    }
                });
                ui.separator();
                egui::ScrollArea::vertical().show(ui, |ui| {
                    if self.state.active_diffs.is_empty() {
                        ui.label("No active session mutations recorded.");
                    } else {
                        for entry in &self.state.active_diffs {
                            ui.group(|ui| {
                                ui.horizontal(|ui| {
                                    ui.strong(&entry.key_label);
                                    let status_color = match entry.status {
                                        DiffStatus::Applied => egui::Color32::from_rgb(110, 195, 255),
                                        DiffStatus::Reverted => egui::Color32::from_rgb(95, 205, 145),
                                        DiffStatus::DriftSkipped => {
                                            egui::Color32::from_rgb(235, 175, 70)
                                        }
                                        DiffStatus::SkippedProtected => {
                                            egui::Color32::from_rgb(210, 130, 130)
                                        }
                                    };
                                    ui.colored_label(status_color, entry.status.label());
                                });
                                ui.label(
                                    egui::RichText::new(format!(
                                        "{}  ->  {}",
                                        entry.from_label, entry.to_label
                                    ))
                                    .monospace()
                                    .small(),
                                );
                            });
                            ui.add_space(4.0);
                        }
                    }

                    if !self.state.skipped_notes.is_empty() {
                        ui.separator();
                        ui.strong("Skipped / Policy Notes");
                        for note in &self.state.skipped_notes {
                            ui.label(egui::RichText::new(format!("• {note}")).small());
                        }
                    }
                });
            });
    }

    fn render_tabs(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            for tab in UiTab::ALL {
                ui.selectable_value(&mut self.state.active_tab, tab, tab.label());
            }
        });
        ui.separator();
    }

    fn render_overview_tab(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            // Big dominant Power Button
            let btn_fill = match self.state.power_phase {
                PowerPhase::Idle | PowerPhase::Error(_) => egui::Color32::from_rgb(38, 125, 86),
                PowerPhase::Boosted => egui::Color32::from_rgb(185, 95, 40),
                PowerPhase::Starting | PowerPhase::Reverting => egui::Color32::from_rgb(75, 85, 95),
            };
            let power_btn = egui::Button::new(
                egui::RichText::new(self.state.power_button_label())
                    .size(22.0)
                    .strong()
                    .color(egui::Color32::WHITE),
            )
            .fill(btn_fill)
            .min_size(egui::vec2(260.0, 62.0));

            if ui
                .add_enabled(self.state.power_button_enabled(), power_btn)
                .clicked()
                && let Some(intent) = self.state.on_power_button_pressed()
            {
                self.dispatch_intent(intent);
            }

            ui.add_space(16.0);
            ui.vertical(|ui| {
                ui.strong(format!("Profile: {}", self.state.profile.display_name));
                ui.label(
                    egui::RichText::new(format!("ID: {}", self.state.profile.id))
                        .monospace()
                        .small(),
                );
                ui.label(
                    egui::RichText::new(format!(
                        "Active Diffs: {} | Effective Ceiling: {}",
                        self.state.active_diff_count(),
                        self.state.effective_tier.as_str()
                    ))
                    .small(),
                );
                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.state.dry_run, "Dry Run");
                    ui.checkbox(&mut self.state.apply_and_exit, "Apply & Exit");
                });
                if self.state.apply_and_exit {
                    ui.colored_label(
                        egui::Color32::from_rgb(235, 185, 80),
                        "Apply & Exit blocks session-scoped Tier 1 OS changes.",
                    );
                }
            });
        });

        if let Some(err) = &self.state.last_error {
            ui.add_space(6.0);
            ui.colored_label(egui::Color32::from_rgb(240, 100, 100), format!("Error: {err}"));
        } else if let Some(notice) = &self.state.last_notice {
            ui.add_space(6.0);
            ui.colored_label(egui::Color32::from_rgb(120, 215, 155), notice);
        }

        ui.add_space(10.0);

        // Status & Anti-Cheat Gate Card
        ui.group(|ui| {
            ui.strong("Passive Anti-Cheat Gate (Fail-Closed)");
            ui.label(&self.state.daemon_status_message);
            if self.state.is_tier3_hard_blocked() {
                ui.colored_label(
                    egui::Color32::from_rgb(235, 175, 70),
                    "Tier 3 is hard-blocked while anti-cheat is detected or status is Unknown.",
                );
            }
            ui.horizontal_wrapped(|ui| {
                ui.label("Simulate/Preview Status:");
                if ui.small_button("Unknown").clicked() {
                    self.state.set_anti_cheat(AntiCheatAssessment::unknown());
                }
                if ui.small_button("Detected (EAC)").clicked() {
                    self.state.set_anti_cheat(AntiCheatAssessment::detected(
                        "EasyAntiCheat",
                        AntiCheatSignalSource::FolderMarkerStat,
                    ));
                }
                if ui.small_button("None (Offline SP)").clicked() {
                    self.state
                        .set_anti_cheat(AntiCheatAssessment::none_detected_offline_sp());
                }
                if ui.small_button("Refresh Status").clicked() {
                    self.dispatch_intent(SessionIntent::RefreshStatus);
                }
            });
        });

        ui.add_space(8.0);

        // Honest Trade-Off Chips
        ui.group(|ui| {
            ui.strong("Honest Trade-Off Chips");
            ui.horizontal_wrapped(|ui| {
                for chip in TRADE_OFF_CHIPS {
                    ui.group(|ui| {
                        ui.label(egui::RichText::new(chip.control).strong().small());
                        ui.colored_label(egui::Color32::from_rgb(130, 195, 250), chip.chip);
                    })
                    .response
                    .on_hover_text(chip.note);
                }
            });
        });

        ui.add_space(8.0);

        ui.columns(2, |cols| {
            // Bottleneck card
            cols[0].group(|ui| {
                ui.strong("Deterministic Bottleneck Card");
                match &self.state.bottleneck_report {
                    Some(report) => {
                        ui.colored_label(
                            egui::Color32::from_rgb(135, 210, 255),
                            format!("{:?} (confidence: {:?})", report.regime, report.confidence),
                        );
                        ui.label(&report.evidence_summary);
                        if report.hags_skew_caveat {
                            ui.colored_label(
                                egui::Color32::from_rgb(235, 185, 80),
                                "HAGS skew caveat: msGPUActive can skew upward on Windows.",
                            );
                        }
                        if report.fg_active_label {
                            ui.colored_label(
                                egui::Color32::from_rgb(235, 185, 80),
                                "Frame Gen active: read Base / Rendered FPS separately.",
                            );
                        }
                        for hint in &report.top_hints {
                            ui.label(egui::RichText::new(format!("• {hint}")).small());
                        }
                    }
                    None => {
                        ui.label(
                            "No live capture window yet. Deterministic classifier checks active FPS cap/VSync before CPU-bound.",
                        );
                    }
                }
            });

            // Conflict alerts card
            cols[1].group(|ui| {
                ui.horizontal(|ui| {
                    ui.strong("Read-Only Conflict Alerts");
                    if ui.small_button("Audit").clicked() {
                        self.dispatch_intent(SessionIntent::AuditConflicts);
                    }
                });
                if self.state.conflict_findings.is_empty() {
                    ui.label("No conflicts reported. Frameline never auto-kills processes.");
                } else {
                    for finding in &self.state.conflict_findings {
                        let color = match finding.severity {
                            ConflictSeverity::Critical => egui::Color32::from_rgb(245, 95, 95),
                            ConflictSeverity::Warn => egui::Color32::from_rgb(235, 180, 70),
                            ConflictSeverity::Info => egui::Color32::from_rgb(130, 195, 250),
                        };
                        ui.colored_label(color, format!("[{:?}] {:?}", finding.severity, finding.code));
                        ui.label(egui::RichText::new(&finding.hint).small());
                    }
                }
            });
        });
    }

    fn render_profiles_tab(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading("TOML v1 Profile Editor");
            if self.state.profile_dirty {
                ui.colored_label(egui::Color32::from_rgb(235, 185, 80), "(unsaved)");
            }
            if ui.button("Save Profile").clicked() {
                self.state.sync_profile_text_fields();
                let profile = self.state.profile.clone();
                self.dispatch_intent(SessionIntent::SaveProfile {
                    profile: Box::new(profile),
                });
            }
        });

        ui.add_space(6.0);

        // Identity & [match]
        ui.group(|ui| {
            ui.strong("[profile] & [match]");
            egui::Grid::new("profile_match_grid")
                .num_columns(2)
                .spacing([12.0, 6.0])
                .show(ui, |ui| {
                    ui.label("Profile ID");
                    if ui.text_edit_singleline(&mut self.state.profile.id).changed() {
                        self.state.profile_dirty = true;
                    }
                    ui.end_row();
                    ui.label("Display Name");
                    if ui
                        .text_edit_singleline(&mut self.state.profile.display_name)
                        .changed()
                    {
                        self.state.profile_dirty = true;
                    }
                    ui.end_row();
                    ui.label("Steam App ID");
                    if ui
                        .text_edit_singleline(&mut self.state.steam_app_id_text)
                        .changed()
                    {
                        self.state.profile_dirty = true;
                    }
                    ui.end_row();
                });
        });

        ui.add_space(6.0);

        // [safety]
        ui.group(|ui| {
            ui.strong("[safety]");
            let mut class = self.state.profile.safety.classification;
            egui::ComboBox::from_id_salt("safety_classification_combo")
                .selected_text(format!("{class:?}"))
                .show_ui(ui, |ui| {
                    for opt in [
                        SafetyClassification::Auto,
                        SafetyClassification::Protected,
                        SafetyClassification::OnlineUnknown,
                        SafetyClassification::OfflineSinglePlayer,
                    ] {
                        ui.selectable_value(&mut class, opt, format!("{opt:?}"));
                    }
                });
            if class != self.state.profile.safety.classification {
                self.state.set_profile_classification(class);
            }

            let mut max_tier = self.state.requested_tier;
            egui::ComboBox::from_id_salt("safety_max_tier_combo")
                .selected_text(max_tier.as_str())
                .show_ui(ui, |ui| {
                    for opt in [
                        CapabilityTier::Tier0ReadOnly,
                        CapabilityTier::Tier1OsSchedulerPower,
                        CapabilityTier::Tier2ExternalOverlay,
                        CapabilityTier::Tier3OptInGameLayer,
                    ] {
                        let enabled = opt != CapabilityTier::Tier3OptInGameLayer
                            || !self.state.is_tier3_hard_blocked();
                        if ui
                            .add_enabled(
                                enabled,
                                egui::Button::new(opt.as_str()).selected(max_tier == opt),
                            )
                            .clicked()
                        {
                            max_tier = opt;
                        }
                    }
                });
            if max_tier != self.state.requested_tier {
                self.state.set_requested_tier(max_tier);
            }

            let tier3_blocked = self.state.is_tier3_hard_blocked();
            let mut tier3_checked = self.state.tier3_opt_in_requested;
            let resp = ui.add_enabled(
                !tier3_blocked,
                egui::Checkbox::new(
                    &mut tier3_checked,
                    "Allow Tier 3 opt-in game-layer / backed-up .ini edits (Offline SP only)",
                ),
            );
            if resp.changed()
                && let Err(msg) = self.state.set_tier3_opt_in(tier3_checked)
            {
                self.state.last_error = Some(msg.to_string());
            }
            if tier3_blocked {
                ui.colored_label(
                    egui::Color32::from_rgb(235, 165, 65),
                    "Disabled & hard-blocked: anti-cheat detected or status is Unknown.",
                );
            }
        });

        ui.add_space(6.0);

        // [display]
        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.strong("[display]");
                ui.colored_label(egui::Color32::from_rgb(130, 195, 250), "+FPS / -detail");
            });
            egui::ComboBox::from_id_salt("display_mode_combo")
                .selected_text(format!("{:?}", self.state.profile.display.mode))
                .show_ui(ui, |ui| {
                    for mode in [
                        DisplayMode::Unchanged,
                        DisplayMode::GamescopeFsr,
                        DisplayMode::GamescopeNis,
                        DisplayMode::GamescopeInteger,
                        DisplayMode::MacosMode,
                    ] {
                        if ui
                            .selectable_value(
                                &mut self.state.profile.display.mode,
                                mode,
                                format!("{mode:?}"),
                            )
                            .changed()
                        {
                            self.state.profile_dirty = true;
                        }
                    }
                });
            ui.horizontal(|ui| {
                ui.label("Render Res:");
                ui.text_edit_singleline(&mut self.state.render_res_text);
                ui.label("Output Res:");
                ui.text_edit_singleline(&mut self.state.output_res_text);
            });
            let gs_val = self.state.gamescope_sharpness_preview();
            if ui
                .add(
                    egui::Slider::new(&mut self.state.profile.display.sharpness_pct, 0..=100)
                        .text(format!("Sharpness % (gamescope: {gs_val})")),
                )
                .changed()
            {
                self.state.profile_dirty = true;
            }
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.state.profile.display.prefer_vrr, "Prefer VRR");
                ui.checkbox(&mut self.state.profile.display.prefer_hdr, "Prefer HDR");
            });
        });

        ui.add_space(6.0);

        // [frame_cap]
        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.strong("[frame_cap]");
                ui.colored_label(
                    egui::Color32::from_rgb(130, 195, 250),
                    "+pacing / +0..1 frame latency",
                );
            });
            egui::ComboBox::from_id_salt("frame_cap_strategy_combo")
                .selected_text(format!("{:?}", self.state.profile.frame_cap.strategy))
                .show_ui(ui, |ui| {
                    for s in [
                        FrameCapStrategy::ReflexOrAntilag2,
                        FrameCapStrategy::InGame,
                        FrameCapStrategy::Driver,
                        FrameCapStrategy::Dxvk,
                        FrameCapStrategy::GamescopeFifo,
                        FrameCapStrategy::RtssExternal,
                        FrameCapStrategy::Off,
                    ] {
                        ui.selectable_value(
                            &mut self.state.profile.frame_cap.strategy,
                            s,
                            format!("{s:?}"),
                        );
                    }
                });
            ui.horizontal(|ui| {
                ui.label("Target FPS:");
                ui.text_edit_singleline(&mut self.state.target_fps_text);
                ui.checkbox(
                    &mut self.state.profile.frame_cap.warn_on_stacked_limiters,
                    "Warn on stacked limiters",
                );
            });
        });

        ui.add_space(6.0);

        // [power_and_scheduler]
        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.strong("[power_and_scheduler]");
                ui.colored_label(
                    egui::Color32::from_rgb(130, 195, 250),
                    "+sustained clocks / +power / +heat",
                );
            });
            egui::ComboBox::from_id_salt("gpu_pref_combo")
                .selected_text(format!("{:?}", self.state.profile.power_and_scheduler.gpu_preference))
                .show_ui(ui, |ui| {
                    for pref in [
                        GpuPref::SystemDefault,
                        GpuPref::PowerSaving,
                        GpuPref::HighPerformance,
                    ] {
                        ui.selectable_value(
                            &mut self.state.profile.power_and_scheduler.gpu_preference,
                            pref,
                            format!("{pref:?}"),
                        );
                    }
                });
            egui::Grid::new("power_sched_grid")
                .num_columns(2)
                .spacing([12.0, 6.0])
                .show(ui, |ui| {
                    ui.label("Windows Power Plan");
                    ui.text_edit_singleline(
                        &mut self.state.profile.power_and_scheduler.windows_power_plan,
                    );
                    ui.end_row();
                    ui.label("Linux Platform Profile");
                    ui.text_edit_singleline(
                        &mut self.state.profile.power_and_scheduler.linux_platform_profile,
                    );
                    ui.end_row();
                    ui.label("Linux IO Priority");
                    ui.text_edit_singleline(
                        &mut self.state.profile.power_and_scheduler.linux_io_priority,
                    );
                    ui.end_row();
                    ui.label("GPU Power Limit (mW, 0=off)");
                    ui.add(
                        egui::DragValue::new(
                            &mut self.state.profile.power_and_scheduler.gpu_power_limit_mw,
                        )
                        .range(0..=600_000),
                    );
                    ui.end_row();
                    ui.label("Allowlisted Bg Apps (csv)");
                    ui.text_edit_singleline(&mut self.state.throttle_apps_text);
                    ui.end_row();
                });
            ui.checkbox(
                &mut self.state.profile.power_and_scheduler.linux_disable_split_lock,
                "Disable Linux split-lock mitigation (writes \"0\" cleanly)",
            );
        });

        ui.add_space(6.0);

        // [overlay]
        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.strong("[overlay] (Default: OFF)");
                ui.colored_label(
                    egui::Color32::from_rgb(130, 195, 250),
                    "+visibility / +0.1-0.5 ms GPU (Estimate)",
                );
            });
            let mut mode = self.state.profile.overlay.mode;
            let tier3_blocked = self.state.is_tier3_hard_blocked();
            egui::ComboBox::from_id_salt("overlay_mode_combo")
                .selected_text(format!("{mode:?}"))
                .show_ui(ui, |ui| {
                    for opt in [
                        OverlayMode::Off,
                        OverlayMode::Tier2External,
                        OverlayMode::GamescopeMangoapp,
                        OverlayMode::MetalHud,
                        OverlayMode::Tier3ExplicitMangohud,
                    ] {
                        let enabled = opt != OverlayMode::Tier3ExplicitMangohud || !tier3_blocked;
                        if ui
                            .add_enabled(
                                enabled,
                                egui::Button::new(format!("{opt:?}")).selected(mode == opt),
                            )
                            .clicked()
                        {
                            mode = opt;
                        }
                    }
                });
            if mode != self.state.profile.overlay.mode
                && let Err(msg) = self.state.set_overlay_mode(mode)
            {
                self.state.last_error = Some(msg.to_string());
            }
            let mut mpo = self.state.mpo_active;
            if ui
                .checkbox(&mut mpo, "Hardware MPO active (hide via EmptyFrame)")
                .changed()
            {
                self.state.set_mpo_active(mpo);
            }
            ui.label(
                egui::RichText::new(format!(
                    "Safety flags: click_through={}, topmost={}, no_activate={}, capture_exclusion={}, text<={} Hz, chart<={} Hz, hide={:?}",
                    self.state.overlay_spec.click_through,
                    self.state.overlay_spec.topmost,
                    self.state.overlay_spec.no_activate,
                    self.state.overlay_spec.exclude_from_capture(),
                    self.state.overlay_spec.text_max_hz,
                    self.state.overlay_spec.chart_max_hz,
                    self.state.overlay_spec.effective_hide_strategy(),
                ))
                .monospace()
                .small(),
            );
        });

        ui.add_space(6.0);

        // [launch_env]
        ui.group(|ui| {
            ui.strong("[launch_env] (strictly runtime-scoped; never leaks DXVK_* to native Linux)");
            ui.label(egui::RichText::new("proton_only (KEY=VALUE per line):").small());
            ui.text_edit_multiline(&mut self.state.env_proton_text);
            ui.label(egui::RichText::new("linux_native:").small());
            ui.text_edit_multiline(&mut self.state.env_linux_native_text);
            ui.label(egui::RichText::new("macos:").small());
            ui.text_edit_multiline(&mut self.state.env_macos_text);
            ui.label(egui::RichText::new("windows:").small());
            ui.text_edit_multiline(&mut self.state.env_windows_text);
        });
    }

    fn render_benchmark_tab(&mut self, ui: &mut egui::Ui) {
        ui.heading("Benchmark Mode & 3-Column Frame Generation Split");

        ui.group(|ui| {
            ui.strong("Pre-Flight Checklist");
            for item in &mut self.state.bench_checklist {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut item.passed, item.label);
                    ui.label(egui::RichText::new(&item.detail).small());
                });
            }
        });

        ui.add_space(8.0);

        ui.group(|ui| {
            ui.strong("Protocol Settings");
            ui.horizontal_wrapped(|ui| {
                ui.label("Interleaved Pairs (N):");
                ui.add(egui::DragValue::new(&mut self.state.bench_config.runs).range(3..=20));
                ui.label("Warm-up:");
                ui.add(egui::DragValue::new(&mut self.state.bench_config.warmup).range(1..=5));
                ui.label("Duration (s):");
                ui.add(
                    egui::DragValue::new(&mut self.state.bench_config.duration_secs).range(30..=300),
                );
                egui::ComboBox::from_id_salt("bench_filter_combo")
                    .selected_text(format!("{:?}", self.state.bench_config.filter))
                    .show_ui(ui, |ui| {
                        for filter in [
                            OutlierFilter::None,
                            OutlierFilter::DeciPercentile,
                            OutlierFilter::Iqr,
                            OutlierFilter::ThreeSigma,
                        ] {
                            ui.selectable_value(
                                &mut self.state.bench_config.filter,
                                filter,
                                format!("{filter:?}"),
                            );
                        }
                    });
                if ui.button("Run Benchmark").clicked() {
                    let intent = SessionIntent::RunBenchmark {
                        profile_id: self.state.profile.id.clone(),
                        runs: self.state.bench_config.runs,
                        warmup: self.state.bench_config.warmup,
                        duration_secs: self.state.bench_config.duration_secs,
                    };
                    self.dispatch_intent(intent);
                }
            });
        });

        ui.add_space(8.0);

        // Mandatory 3-column FG split
        ui.strong("Frame Generation 3-Column Split (Mandatory)");
        ui.columns(3, |cols| {
            cols[0].group(|ui| {
                ui.strong("Base / Rendered FPS");
                let text = self
                    .state
                    .bench_fg_summary
                    .as_ref()
                    .map(|s| format!("{:.1} FPS", s.base_rendered_fps))
                    .unwrap_or_else(|| "—".to_string());
                ui.heading(text);
                ui.label(egui::RichText::new("Real game frames rendered").small());
            });
            cols[1].group(|ui| {
                ui.strong("Displayed FPS");
                let text = self
                    .state
                    .bench_fg_summary
                    .as_ref()
                    .map(|s| format!("{:.1} FPS", s.displayed_fps))
                    .unwrap_or_else(|| "—".to_string());
                ui.heading(text);
                ui.label(egui::RichText::new("Includes generated frames").small());
            });
            cols[2].group(|ui| {
                ui.strong("End-to-End Input Latency (ms)");
                let (text, src_label) = match &self.state.bench_fg_summary {
                    Some(s) => {
                        let lat = s
                            .end_to_end_latency_ms
                            .map(|v| format!("{v:.2} ms"))
                            .unwrap_or_else(|| "Unavailable".to_string());
                        let src = match s.latency_source {
                            LatencySource::SoftwarePclPresentMon => "Software PCL / PresentMon",
                            LatencySource::HardwarePhotodiodeReflexAnalyzer => {
                                "Hardware LDAT / Reflex Analyzer"
                            }
                            LatencySource::Unavailable => "Unavailable",
                        };
                        (lat, src)
                    }
                    None => ("—".to_string(), "Not yet captured"),
                };
                ui.heading(text);
                ui.label(egui::RichText::new(src_label).small());
            });
        });

        if let Some(rf) = &self.state.bench_raw_and_filtered {
            ui.add_space(8.0);
            ui.group(|ui| {
                ui.strong(format!(
                    "Raw vs Filtered ({:?}, removed {} sample(s))",
                    rf.filter, rf.removed_count
                ));
                egui::Grid::new("bench_raw_vs_filtered_grid")
                    .num_columns(3)
                    .spacing([16.0, 4.0])
                    .show(ui, |ui| {
                        ui.strong("Metric");
                        ui.strong("Raw");
                        ui.strong("Filtered");
                        ui.end_row();
                        ui.label("Harmonic Avg FPS");
                        ui.monospace(format!("{:.1}", rf.raw.harmonic_avg_fps));
                        ui.monospace(format!("{:.1}", rf.filtered.harmonic_avg_fps));
                        ui.end_row();
                        ui.label("R-8 P1 FPS");
                        ui.monospace(format!("{:.1}", rf.raw.p1_fps));
                        ui.monospace(format!("{:.1}", rf.filtered.p1_fps));
                        ui.end_row();
                        ui.label("1% Low Avg FPS");
                        ui.monospace(format!("{:.1}", rf.raw.low_1pct_avg_fps));
                        ui.monospace(format!("{:.1}", rf.filtered.low_1pct_avg_fps));
                        ui.end_row();
                    });
            });
        }

        if let Some(cmp) = &self.state.bench_comparison {
            ui.add_space(8.0);
            ui.group(|ui| {
                let verdict_color = match cmp.verdict {
                    ComparisonVerdict::Verified => egui::Color32::from_rgb(95, 205, 145),
                    ComparisonVerdict::Minor => egui::Color32::from_rgb(130, 195, 250),
                    ComparisonVerdict::MixedTradeOff => egui::Color32::from_rgb(235, 175, 70),
                    ComparisonVerdict::Tie => egui::Color32::from_rgb(180, 180, 190),
                };
                ui.colored_label(
                    verdict_color,
                    format!(
                        "Verdict: {:?} | Mean: {:+.2}% (95% CI [{:+.2}%, {:+.2}%], N={})",
                        cmp.verdict, cmp.mean_delta_pct, cmp.ci_low_pct, cmp.ci_high_pct, cmp.n_pairs
                    ),
                );
            });
        }
    }

    fn render_dual_gpu_tab(&mut self, ui: &mut egui::Ui) {
        ui.heading("Dual-GPU PCIe Link Calculator (Works Offline)");
        ui.label(
            egui::RichText::new(
                "Decimal GB/s (10^9 B/s) with ~88% effective DMA payload efficiency. warn_ratio (default 0.40) is a configurable heuristic design Estimate, not a vendor specification.",
            )
            .small(),
        );
        ui.add_space(6.0);

        ui.horizontal_wrapped(|ui| {
            ui.label("Presets:");
            if ui
                .button("4K FP16 HDR · PCIe 3.0 x4 @ 60 Hz")
                .clicked()
            {
                self.state.dual_gpu_request.pcie_gen = 3;
                self.state.dual_gpu_request.lane_width = 4;
                self.state.dual_gpu_request.width_px = 3840;
                self.state.dual_gpu_request.height_px = 2160;
                self.state.dual_gpu_request.bytes_per_pixel = 8;
                self.state.dual_gpu_request.base_fps = 60.0;
                self.state.recompute_dual_gpu();
            }
            if ui
                .button("1440p SDR · PCIe 4.0 x4 @ 60 Hz")
                .clicked()
            {
                self.state.dual_gpu_request.pcie_gen = 4;
                self.state.dual_gpu_request.lane_width = 4;
                self.state.dual_gpu_request.width_px = 2560;
                self.state.dual_gpu_request.height_px = 1440;
                self.state.dual_gpu_request.bytes_per_pixel = 4;
                self.state.dual_gpu_request.base_fps = 60.0;
                self.state.recompute_dual_gpu();
            }
            if ui.button("4K SDR · PCIe 4.0 x8 @ 60 Hz").clicked() {
                self.state.dual_gpu_request.pcie_gen = 4;
                self.state.dual_gpu_request.lane_width = 8;
                self.state.dual_gpu_request.width_px = 3840;
                self.state.dual_gpu_request.height_px = 2160;
                self.state.dual_gpu_request.bytes_per_pixel = 4;
                self.state.dual_gpu_request.base_fps = 60.0;
                self.state.recompute_dual_gpu();
            }
        });

        ui.add_space(6.0);

        let mut changed = false;
        ui.group(|ui| {
            egui::Grid::new("dual_gpu_inputs")
                .num_columns(2)
                .spacing([14.0, 6.0])
                .show(ui, |ui| {
                    ui.label("PCIe Generation (1..=6)");
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut self.state.dual_gpu_request.pcie_gen)
                                .range(1..=6),
                        )
                        .changed();
                    ui.end_row();

                    ui.label("Lane Width (xN)");
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut self.state.dual_gpu_request.lane_width)
                                .range(1..=16),
                        )
                        .changed();
                    ui.end_row();

                    ui.label("Width (px)");
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut self.state.dual_gpu_request.width_px)
                                .range(320..=15360),
                        )
                        .changed();
                    ui.end_row();

                    ui.label("Height (px)");
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut self.state.dual_gpu_request.height_px)
                                .range(240..=8640),
                        )
                        .changed();
                    ui.end_row();

                    ui.label("Bytes / Pixel (4=SDR, 8=FP16 HDR)");
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut self.state.dual_gpu_request.bytes_per_pixel)
                                .range(1..=16),
                        )
                        .changed();
                    ui.end_row();

                    ui.label("Base Rendered FPS");
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut self.state.dual_gpu_request.base_fps)
                                .range(1.0..=1000.0)
                                .speed(1.0),
                        )
                        .changed();
                    ui.end_row();

                    ui.label(format!(
                        "warn_ratio (Estimate; default {DEFAULT_WARN_RATIO:.2})"
                    ));
                    changed |= ui
                        .add(
                            egui::Slider::new(
                                &mut self.state.dual_gpu_request.warn_ratio,
                                0.10..=0.95,
                            ),
                        )
                        .changed();
                    ui.end_row();
                });
        });

        if changed {
            self.state.recompute_dual_gpu();
        }

        ui.add_space(8.0);
        let res = &self.state.dual_gpu_result;
        ui.group(|ui| {
            let (verdict_text, verdict_color) = match res.verdict {
                PcieVerdict::Ok => ("OK — Link within budget", egui::Color32::from_rgb(95, 205, 145)),
                PcieVerdict::SaturationWarning => (
                    "Saturation Warning (heuristic Estimate)",
                    egui::Color32::from_rgb(235, 185, 70),
                ),
                PcieVerdict::HardOverflow => (
                    "Hard Overflow — Guaranteed Queuing Stalls",
                    egui::Color32::from_rgb(245, 90, 90),
                ),
                PcieVerdict::InvalidInput => {
                    ("Invalid Input", egui::Color32::from_rgb(220, 120, 120))
                }
            };
            ui.colored_label(
                verdict_color,
                egui::RichText::new(verdict_text).size(16.0).strong(),
            );
            ui.separator();
            egui::Grid::new("dual_gpu_outputs")
                .num_columns(2)
                .spacing([18.0, 4.0])
                .show(ui, |ui| {
                    ui.label("Uncompressed Frame Size");
                    ui.monospace(format!("{:.2} MiB ({} B)", res.frame_bytes as f64 / (1024.0 * 1024.0), res.frame_bytes));
                    ui.end_row();
                    ui.label("Required Bandwidth");
                    ui.monospace(format!("{:.2} GB/s", res.required_gbps));
                    ui.end_row();
                    ui.label("Raw Link Bandwidth");
                    ui.monospace(format!("{:.2} GB/s", res.raw_link_gbps));
                    ui.end_row();
                    ui.label("Effective DMA Bandwidth (~88%)");
                    ui.monospace(format!("{:.2} GB/s", res.effective_link_gbps));
                    ui.end_row();
                    ui.label("1-Frame Serialization Time");
                    ui.monospace(format!("{:.2} ms", res.serialization_ms));
                    ui.end_row();
                    ui.label("Frame Budget (1000 / base_fps)");
                    ui.monospace(format!("{:.2} ms", res.frame_budget_ms));
                    ui.end_row();
                });
            for note in &res.notes {
                ui.label(egui::RichText::new(format!("• {note}")).small());
            }
        });
    }

    fn render_safety_tab(&mut self, ui: &mut egui::Ui) {
        ui.heading("Safety, Revert Diff & Honest Disclosures");

        ui.group(|ui| {
            ui.strong("Honest Disclosures");
            for item in HONEST_DISCLOSURES {
                ui.label(egui::RichText::new(format!("• {item}")).small());
            }
        });

        ui.add_space(8.0);

        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.strong("Cover Art Cache (Bounded LRU)");
                if ui.small_button("Clear Cache").clicked() {
                    self.cover_cache.clear();
                }
            });
            ui.monospace(format!(
                "entries={} | used={} / {} bytes | evictions={}",
                self.cover_cache.len(),
                self.cover_cache.current_bytes(),
                self.cover_cache.max_bytes(),
                self.cover_cache.evictions(),
            ));
        });

        ui.add_space(8.0);

        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.strong("Session Revert Controls");
                if ui.button("Refresh Diff").clicked() {
                    self.dispatch_intent(SessionIntent::RefreshDiff);
                }
                if ui.button("Revert All Changes").clicked() {
                    let intent = self.state.on_revert_all_pressed();
                    self.dispatch_intent(intent);
                }
            });
            ui.label(format!(
                "Tracked active diff entries: {}",
                self.state.active_diff_count()
            ));
        });
    }
}

impl eframe::App for FramelineApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.viewport().close_requested()) {
            self.send_close_cancel();
        }

        self.render_top_bar(ctx);
        self.render_bottom_bar(ctx);
        self.render_diff_drawer(ctx);

        egui::CentralPanel::default().show(ctx, |ui| {
            self.render_tabs(ui);
            egui::ScrollArea::vertical().show(ui, |ui| match self.state.active_tab {
                UiTab::Overview => self.render_overview_tab(ui),
                UiTab::Profiles => self.render_profiles_tab(ui),
                UiTab::Benchmark => self.render_benchmark_tab(ui),
                UiTab::DualGpu => self.render_dual_gpu_tab(ui),
                UiTab::SafetyAndDiff => self.render_safety_tab(ui),
            });
        });
    }
}

impl Drop for FramelineApp {
    fn drop(&mut self) {
        self.send_close_cancel();
    }
}

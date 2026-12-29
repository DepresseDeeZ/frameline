// SPDX-License-Identifier: Apache-2.0

use frameline_core::ipc::{
    IpcCommand, IpcResponseBody, ResponseEnvelope, decode_request_frame, encode_frame,
};
use frameline_core::pcie::PcieVerdict;
use frameline_core::types::{
    AntiCheatAssessment, AntiCheatSignalSource, CapabilityTier, OverlayMode, ProfileOverlay,
    SafetyClassification, SessionId,
};
use frameline_ui::{
    LruCoverCache, MpoHideStrategy, OVERLAY_CHART_MAX_HZ, OVERLAY_TEXT_MAX_HZ, OverlayWindowSpec,
    PowerPhase, SessionIntent, UiState,
};

#[test]
fn power_button_transitions_and_revert_all_intent() {
    let mut state = UiState::new();
    assert_eq!(state.power_phase, PowerPhase::Idle);
    assert_eq!(state.power_button_label(), "Boost / Launch");

    // Idle -> Starting
    let start_intent = state
        .on_power_button_pressed()
        .expect("idle click should emit start intent");
    assert!(matches!(start_intent, SessionIntent::StartSession { .. }));
    assert_eq!(state.power_phase, PowerPhase::Starting);
    assert!(!state.power_button_enabled());

    // Debounced while Starting
    assert!(state.on_power_button_pressed().is_none());

    // Daemon confirms start -> Boosted
    let start_cmd = start_intent.into_ipc_command();
    let start_resp = ResponseEnvelope {
        v: 1,
        id: 1,
        result: IpcResponseBody::Ok {
            session_id: Some(SessionId("sess-01".to_string())),
            effective_tier: Some(CapabilityTier::Tier1OsSchedulerPower),
            applied: Vec::new(),
            skipped: Vec::new(),
            conflicts: Vec::new(),
            plan: None,
            dual_gpu: None,
            payload: None,
        },
    };
    state.apply_response(&start_resp, &start_cmd);
    assert_eq!(state.power_phase, PowerPhase::Boosted);
    assert_eq!(state.power_button_label(), "Stop / Revert");
    assert_eq!(state.active_session_id, Some(SessionId("sess-01".to_string())));

    // Boosted -> Reverting via StopSession
    let stop_intent = state
        .on_power_button_pressed()
        .expect("boosted click should emit stop intent");
    assert_eq!(
        stop_intent,
        SessionIntent::StopSession {
            session_id: Some(SessionId("sess-01".to_string()))
        }
    );
    assert_eq!(state.power_phase, PowerPhase::Reverting);

    // Daemon error -> Error state; power button retries cleanly
    let err_resp = ResponseEnvelope::error(2, "E_TEST", "simulated error");
    state.apply_response(&err_resp, &stop_intent.into_ipc_command());
    assert!(matches!(state.power_phase, PowerPhase::Error(_)));
    assert!(state.power_button_enabled());

    // Revert All always dispatches IpcCommand::RevertAll
    let revert_intent = state.on_revert_all_pressed();
    assert_eq!(revert_intent, SessionIntent::RevertAll);
    assert_eq!(state.power_phase, PowerPhase::Reverting);
    let wire = encode_frame(&frameline_core::ipc::RequestEnvelope::new(
        9,
        revert_intent.into_ipc_command(),
    ))
    .expect("encode should succeed");
    let decoded = decode_request_frame(&wire).expect("decode should succeed");
    assert_eq!(decoded.cmd, IpcCommand::RevertAll);
}

#[test]
fn anti_cheat_clamping_and_tier3_hard_block() {
    let mut state = UiState::new();

    // Default Unknown status fails closed at Tier 1 and blocks Tier 3
    assert!(state.is_tier3_hard_blocked());
    assert_eq!(state.effective_tier, CapabilityTier::Tier1OsSchedulerPower);
    assert!(state.set_tier3_opt_in(true).is_err());
    assert!(!state.tier3_opt_in_requested);
    assert!(
        state
            .set_overlay_mode(OverlayMode::Tier3ExplicitMangohud)
            .is_err()
    );
    assert_eq!(state.profile.overlay.mode, OverlayMode::Off);
    assert!(state.effective_tier_badge().contains("Unknown"));

    // Known anti-cheat ALWAYS hard-blocks Tier 3 even if user forces Offline SP override
    let mut ac_with_override = AntiCheatAssessment::detected(
        "EasyAntiCheat",
        AntiCheatSignalSource::AreWeAntiCheatYetDb,
    );
    ac_with_override.offline_sp_user_override = true;
    state.set_profile_classification(SafetyClassification::OfflineSinglePlayer);
    state.set_requested_tier(CapabilityTier::Tier3OptInGameLayer);
    state.set_anti_cheat(ac_with_override);

    assert!(state.is_tier3_hard_blocked());
    assert_eq!(state.effective_tier, CapabilityTier::Tier1OsSchedulerPower);
    assert!(state.set_tier3_opt_in(true).is_err());
    assert!(state.effective_tier_badge().contains("EasyAntiCheat"));

    // Verified Offline SP with no anti-cheat detected permits explicit Tier 3 opt-in
    state.set_anti_cheat(AntiCheatAssessment::none_detected_offline_sp());
    assert!(!state.is_tier3_hard_blocked());
    assert!(state.set_tier3_opt_in(true).is_ok());
    assert_eq!(state.effective_tier, CapabilityTier::Tier3OptInGameLayer);

    // Switching back to Detected immediately clears Tier 3 & resets Tier 3 overlay to Off
    assert!(
        state
            .set_overlay_mode(OverlayMode::Tier3ExplicitMangohud)
            .is_ok()
    );
    state.set_anti_cheat(AntiCheatAssessment::detected(
        "BattlEye",
        AntiCheatSignalSource::FolderMarkerStat,
    ));
    assert!(state.is_tier3_hard_blocked());
    assert!(!state.tier3_opt_in_requested);
    assert_eq!(state.profile.overlay.mode, OverlayMode::Off);
    assert!(!state.overlay_spec.enabled);
}

#[test]
fn default_overlay_is_off_and_copy_is_honest() {
    let state = UiState::new();
    assert_eq!(state.profile.overlay.mode, OverlayMode::Off);
    assert!(!state.overlay_spec.enabled);

    let forbidden = [
        "free fps",
        "lossless boost",
        "zero-ban guarantee",
        "100% zero-ban",
    ];
    for text in UiState::all_static_copy_strings() {
        let lower = text.to_ascii_lowercase();
        for phrase in forbidden {
            assert!(
                !lower.contains(phrase),
                "forbidden marketing claim '{phrase}' found in UI copy: {text}"
            );
        }
    }
}

#[test]
fn lru_cover_cache_caps_bytes_across_500_covers_and_evicts_lru() {
    let max_bytes = 500usize;
    let mut cache = LruCoverCache::new(max_bytes);

    for i in 0..500u32 {
        let key = format!("steam:{i}");
        let payload = vec![(i % 251) as u8; 32];
        assert!(cache.insert(key, payload));
        assert!(
            cache.current_bytes() <= max_bytes,
            "cache exceeded byte budget at insert {i}"
        );
    }

    assert!(cache.evictions() > 450);
    assert!(cache.current_bytes() <= cache.max_bytes());

    // Verify true LRU eviction order with a 3-slot cache
    let mut small = LruCoverCache::new(30);
    assert!(small.insert("a".to_string(), vec![1; 10]));
    assert!(small.insert("b".to_string(), vec![2; 10]));
    assert!(small.insert("c".to_string(), vec![3; 10]));
    // Touch "a" so "b" becomes least recently used
    assert!(small.get("a").is_some());
    assert!(small.insert("d".to_string(), vec![4; 10]));
    assert!(small.contains("a"));
    assert!(!small.contains("b"));
    assert!(small.contains("c"));
    assert!(small.contains("d"));

    // Oversized item is rejected without exceeding budget
    assert!(!small.insert("huge".to_string(), vec![9; 100]));
    assert!(small.current_bytes() <= small.max_bytes());
}

#[test]
fn overlay_window_spec_enforces_safety_invariants() {
    let default_spec = OverlayWindowSpec::default();
    assert!(!default_spec.enabled);
    assert!(!default_spec.exclude_from_capture());
    assert!(default_spec.click_through);
    assert!(default_spec.topmost);
    assert!(default_spec.no_activate);
    assert!(default_spec.transparent);
    assert_eq!(default_spec.mpo_hide, MpoHideStrategy::EmptyFrame);
    assert!(default_spec.text_max_hz <= OVERLAY_TEXT_MAX_HZ);
    assert!(default_spec.chart_max_hz <= OVERLAY_CHART_MAX_HZ);
    assert!(default_spec.satisfies_safety_invariants());
    assert_eq!(default_spec.macos_env_pair(), ("MTL_HUD_ENABLED", "0"));

    // Excessive refresh rates from profile are clamped strictly to <= 1 Hz / <= 10 Hz
    let profile = ProfileOverlay {
        mode: OverlayMode::Tier2External,
        refresh_hz: 60,
        chart_max_hz: 144,
    };
    let clamped = OverlayWindowSpec::from_profile(&profile, true);
    assert!(clamped.enabled);
    assert!(!clamped.exclude_from_capture());
    assert_eq!(clamped.mpo_hide, MpoHideStrategy::EmptyFrame);
    assert_eq!(clamped.effective_hide_strategy(), MpoHideStrategy::EmptyFrame);
    assert!(clamped.text_max_hz <= 1);
    assert!(clamped.chart_max_hz <= 10);
    assert!(clamped.satisfies_safety_invariants());
}

#[test]
fn dual_gpu_ui_state_flags_4k_fp16_pcie3_x4_overflow() {
    let mut state = UiState::new();
    // Default is already 3840x2160 8 B/px PCIe 3.0 x4 @ 60 Hz; mark offline to verify inline calc.
    state.mark_daemon_offline("not running");
    assert!(!state.daemon_connected);

    state.dual_gpu_request.pcie_gen = 3;
    state.dual_gpu_request.lane_width = 4;
    state.dual_gpu_request.width_px = 3840;
    state.dual_gpu_request.height_px = 2160;
    state.dual_gpu_request.bytes_per_pixel = 8;
    state.dual_gpu_request.base_fps = 60.0;
    state.recompute_dual_gpu();

    let res = &state.dual_gpu_result;
    assert_eq!(res.verdict, PcieVerdict::HardOverflow);
    assert!(
        (res.serialization_ms - 19.15).abs() < 0.05,
        "expected ~19.15 ms serialization, got {:.4} ms",
        res.serialization_ms
    );
}

#[test]
fn close_cancels_active_metrics_subscription() {
    let mut state = UiState::new();
    assert!(state.prepare_close_intent().is_none());

    state.metrics_subscribed = true;
    let close_intent = state
        .prepare_close_intent()
        .expect("should emit cancel intent when subscribed");
    assert_eq!(close_intent, SessionIntent::CancelMetricsSubscription);
    assert!(!state.metrics_subscribed);
    assert!(state.prepare_close_intent().is_none());
}

// SPDX-License-Identifier: Apache-2.0

//! Pure Tier 2 external overlay window specification and safety-flag builder.
//!
//! Default overlay state is always `Off` (`enabled: false`). Capture-exclusion
//! display affinity flags are never set (`exclude_from_capture` is hardcoded to
//! `false` behind a private field so callers cannot override it).

use frameline_core::types::{OverlayMode, ProfileOverlay};

/// Maximum refresh cadence for overlay text readouts (1 Hz).
pub const OVERLAY_TEXT_MAX_HZ: u8 = 1;

/// Maximum refresh cadence for overlay frametime charts (10 Hz).
pub const OVERLAY_CHART_MAX_HZ: u8 = 10;

/// Win32 extended window style bit for always-on-top external overlay window.
pub const WIN_WS_EX_TOPMOST: u32 = 0x0000_0008;

/// Win32 extended window style bit for pointer click-through.
pub const WIN_WS_EX_TRANSPARENT: u32 = 0x0000_0020;

/// Win32 extended window style bit for layered alpha composition.
pub const WIN_WS_EX_LAYERED: u32 = 0x0008_0000;

/// Win32 extended window style bit preventing focus stealing.
pub const WIN_WS_EX_NOACTIVATE: u32 = 0x0800_0000;

/// Strategy used to hide a Tier 2 external overlay window without triggering
/// Multi-Plane Overlay (MPO) reassignment blackouts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MpoHideStrategy {
    /// Submit an empty transparent frame while keeping the swapchain surface alive,
    /// avoiding 1–2 s MPO plane-reassignment blackouts.
    EmptyFrame,
    /// Skip rendering entirely when Hardware MPO is inactive.
    SkipRender,
}

/// Platform-neutral Tier 2 external overlay window specification.
///
/// The `exclude_from_capture` field is intentionally private and always `false`
/// so no caller can request capture-exclusion display affinity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OverlayWindowSpec {
    pub enabled: bool,
    pub mode: OverlayMode,
    pub click_through: bool,
    pub topmost: bool,
    pub no_activate: bool,
    pub transparent: bool,
    exclude_from_capture: bool,
    pub mpo_active: bool,
    pub mpo_hide: MpoHideStrategy,
    pub text_max_hz: u8,
    pub chart_max_hz: u8,
    pub use_partial_dirty_rects: bool,
}

impl Default for OverlayWindowSpec {
    fn default() -> Self {
        Self {
            enabled: false,
            mode: OverlayMode::Off,
            click_through: true,
            topmost: true,
            no_activate: true,
            transparent: true,
            exclude_from_capture: false,
            mpo_active: true,
            mpo_hide: MpoHideStrategy::EmptyFrame,
            text_max_hz: OVERLAY_TEXT_MAX_HZ,
            chart_max_hz: OVERLAY_CHART_MAX_HZ,
            use_partial_dirty_rects: true,
        }
    }
}

impl OverlayWindowSpec {
    /// Builds a safe, clamped specification from a TOML v1 `[overlay]` section.
    pub fn from_profile(profile: &ProfileOverlay, mpo_active: bool) -> Self {
        let enabled = profile.mode != OverlayMode::Off;
        let text_max_hz = profile.refresh_hz.clamp(1, OVERLAY_TEXT_MAX_HZ);
        let chart_max_hz = profile.chart_max_hz.clamp(1, OVERLAY_CHART_MAX_HZ);
        let mpo_hide = if mpo_active {
            MpoHideStrategy::EmptyFrame
        } else {
            MpoHideStrategy::SkipRender
        };

        Self {
            enabled,
            mode: profile.mode,
            click_through: true,
            topmost: true,
            no_activate: true,
            transparent: true,
            exclude_from_capture: false,
            mpo_active,
            mpo_hide,
            text_max_hz,
            chart_max_hz,
            use_partial_dirty_rects: true,
        }
    }

    /// Always `false`: Frameline never hides its overlay from capture APIs.
    pub const fn exclude_from_capture(&self) -> bool {
        self.exclude_from_capture
    }

    /// Computes the documented Windows extended style bitmask for Tier 2 DirectComposition.
    pub const fn windows_ex_style_bits(&self) -> u32 {
        let mut bits = 0u32;
        if self.topmost {
            bits |= WIN_WS_EX_TOPMOST;
        }
        if self.transparent {
            bits |= WIN_WS_EX_LAYERED;
        }
        if self.click_through {
            bits |= WIN_WS_EX_TRANSPARENT;
        }
        if self.no_activate {
            bits |= WIN_WS_EX_NOACTIVATE;
        }
        bits
    }

    /// Returns the effective hide strategy, forcing `EmptyFrame` whenever MPO is active.
    pub const fn effective_hide_strategy(&self) -> MpoHideStrategy {
        if self.mpo_active {
            MpoHideStrategy::EmptyFrame
        } else {
            self.mpo_hide
        }
    }

    /// Returns the per-launch macOS Metal Performance HUD environment pair.
    pub const fn macos_env_pair(&self) -> (&'static str, &'static str) {
        if self.enabled && matches!(self.mode, OverlayMode::MetalHud) {
            ("MTL_HUD_ENABLED", "1")
        } else {
            ("MTL_HUD_ENABLED", "0")
        }
    }

    /// Checks all hard safety invariants for this overlay specification.
    pub const fn satisfies_safety_invariants(&self) -> bool {
        !self.exclude_from_capture
            && self.click_through
            && self.topmost
            && self.no_activate
            && self.transparent
            && self.text_max_hz <= OVERLAY_TEXT_MAX_HZ
            && self.chart_max_hz <= OVERLAY_CHART_MAX_HZ
            && (!self.mpo_active || matches!(self.mpo_hide, MpoHideStrategy::EmptyFrame))
    }

    /// Short human-readable summary of the active overlay policy.
    pub const fn summary_label(&self) -> &'static str {
        match self.mode {
            OverlayMode::Off => "OFF (default — 0 MiB VRAM, 0% GPU overhead)",
            OverlayMode::Tier2External => "Tier 2 External (click-through, text <=1 Hz, chart <=10 Hz)",
            OverlayMode::GamescopeMangoapp => "Tier 2 gamescope --mangoapp (compositor-native)",
            OverlayMode::MetalHud => "Tier 2 Metal Performance HUD (MTL_HUD_ENABLED=1)",
            OverlayMode::Tier3ExplicitMangohud => "Tier 3 Explicit MangoHud (SP-only opt-in layer)",
        }
    }
}

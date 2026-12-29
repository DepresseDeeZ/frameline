// SPDX-License-Identifier: Apache-2.0

//! Runtime-scoped launch environment builder and `gamescope` argument helper.
//!
//! Hard invariant: `DXVK_*` and `VKD3D_*` environment variables are NEVER emitted
//! for `LinuxNative`, `Windows`, or `Macos` runtime targets.

use std::collections::BTreeMap;

use frameline_core::pcie::sharpness_pct_to_gamescope;
use frameline_core::types::{DisplayMode, FrameCapStrategy, GameProfile, OverlayMode};
use serde::{Deserialize, Serialize};

use crate::schema::{is_dxvk_or_vkd3d_var, parse_resolution};

/// Runtime target determining which `[launch_env]` section applies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuntimeTarget {
    Windows,
    ProtonOnly,
    LinuxNative,
    Macos,
}

/// Builds the scoped launch environment map for `profile` running under `runtime`.
///
/// Guarantees that `DXVK_*` and `VKD3D_*` keys are never emitted unless `runtime`
/// is [`RuntimeTarget::ProtonOnly`], even when called with an unvalidated in-memory
/// [`GameProfile`].
#[must_use]
pub fn build_launch_env(
    profile: &GameProfile,
    runtime: RuntimeTarget,
) -> BTreeMap<String, String> {
    let source = match runtime {
        RuntimeTarget::ProtonOnly => &profile.launch_env.proton_only,
        RuntimeTarget::LinuxNative => &profile.launch_env.linux_native,
        RuntimeTarget::Macos => &profile.launch_env.macos,
        RuntimeTarget::Windows => &profile.launch_env.windows,
    };

    let mut env = BTreeMap::new();
    for (key, value) in source {
        if runtime != RuntimeTarget::ProtonOnly && is_dxvk_or_vkd3d_var(key) {
            continue;
        }
        env.insert(key.clone(), value.clone());
    }

    if runtime == RuntimeTarget::Macos && profile.overlay.mode == OverlayMode::MetalHud {
        env.insert("MTL_HUD_ENABLED".to_string(), "1".to_string());
    }

    env
}

/// Maps `profile.display.sharpness_pct` (`0..=100`, higher = sharper) to `gamescope`'s
/// inverted scale (`20..=0`, lower = sharper).
#[must_use]
pub fn gamescope_sharpness(profile: &GameProfile) -> u8 {
    sharpness_pct_to_gamescope(profile.display.sharpness_pct)
}

/// Builds external `gamescope` CLI arguments when a `gamescope_*` display mode is selected.
///
/// Returns an empty vector for [`DisplayMode::Unchanged`] and [`DisplayMode::MacosMode`].
#[must_use]
pub fn build_gamescope_args(profile: &GameProfile) -> Vec<String> {
    let filter = match profile.display.mode {
        DisplayMode::GamescopeFsr => "fsr",
        DisplayMode::GamescopeNis => "nis",
        DisplayMode::GamescopeInteger => "integer",
        DisplayMode::Unchanged | DisplayMode::MacosMode => return Vec::new(),
    };

    let mut args = Vec::new();

    if let Some((w, h)) = profile
        .display
        .render_resolution
        .as_deref()
        .and_then(parse_resolution)
    {
        args.push("-w".to_string());
        args.push(w.to_string());
        args.push("-h".to_string());
        args.push(h.to_string());
    }

    if let Some((w, h)) = profile
        .display
        .output_resolution
        .as_deref()
        .and_then(parse_resolution)
    {
        args.push("-W".to_string());
        args.push(w.to_string());
        args.push("-H".to_string());
        args.push(h.to_string());
    }

    args.push("-F".to_string());
    args.push(filter.to_string());

    if matches!(
        profile.display.mode,
        DisplayMode::GamescopeFsr | DisplayMode::GamescopeNis
    ) {
        args.push("--sharpness".to_string());
        args.push(gamescope_sharpness(profile).to_string());
    }

    if profile.display.prefer_vrr {
        args.push("--adaptive-sync".to_string());
    }

    if profile.display.prefer_hdr {
        args.push("--hdr-enabled".to_string());
    }

    if profile.overlay.mode == OverlayMode::GamescopeMangoapp {
        args.push("--mangoapp".to_string());
    }

    if let Some(fps) = profile
        .frame_cap
        .target_fps
        .filter(|_| profile.frame_cap.strategy == FrameCapStrategy::GamescopeFifo)
    {
        args.push("-r".to_string());
        args.push(fps.to_string());
    }

    args
}

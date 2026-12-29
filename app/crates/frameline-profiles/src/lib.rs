// SPDX-License-Identifier: Apache-2.0

//! Per-game TOML v1 profiles, validation, comment-preserving atomic writes,
//! runtime-scoped launch environment builder, matcher, and Steam VDF/ACF reader.

pub mod error;
pub mod launch_env;
pub mod matcher;
pub mod schema;
pub mod steam;
pub mod store;

pub use error::ProfileError;
pub use launch_env::{RuntimeTarget, build_gamescope_args, build_launch_env, gamescope_sharpness};
pub use matcher::{GameQuery, MatchReason, ProfileMatchResult, match_profile};
pub use schema::{
    MAX_OVERLAY_CHART_HZ, MAX_OVERLAY_REFRESH_HZ, MAX_SHARPNESS_PCT, MAX_TARGET_FPS,
    MIN_OVERLAY_HZ, PROFILE_SCHEMA_VERSION, is_dxvk_or_vkd3d_var, is_valid_profile_id,
    merge_profile_into_document, parse_linux_io_priority, parse_profile, parse_resolution,
    profile_id_to_filename, serialize_profile, validate_profile,
};
pub use steam::{
    SteamAppManifest, SteamLibrary, VdfNode, VdfObject, assert_steam_not_running,
    detect_app_runtime, detect_runtime_target, discover_steam_games, escape_vdf_string,
    parse_app_manifest, parse_library_folders, parse_vdf, read_steam_launch_options,
    set_launch_options_in_vdf, write_steam_launch_options,
};
pub use store::{ProfileStore, atomic_write_and_verify};

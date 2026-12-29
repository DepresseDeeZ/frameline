// SPDX-License-Identifier: Apache-2.0

//! Integration tests for `frameline-profiles` (Phase M1 gates).

use std::fs;

use frameline_core::types::{
    CapabilityTier, DisplayMode, FrameCapStrategy, GameProfile, GpuPref, IoPrioLevel, OsKind,
    OverlayMode, SafetyClassification,
};
use frameline_profiles::{
    GameQuery, MatchReason, ProfileError, ProfileStore, RuntimeTarget, assert_steam_not_running,
    build_gamescope_args, build_launch_env, detect_runtime_target, discover_steam_games,
    gamescope_sharpness, match_profile, parse_app_manifest, parse_library_folders,
    parse_linux_io_priority, parse_profile, read_steam_launch_options, serialize_profile,
    set_launch_options_in_vdf, write_steam_launch_options,
};

const DESIGN_DOC_CYBERPUNK_TOML: &str = r#"# Top-level user comment must survive edits
schema_version = 1
id = "steam:1091500"
display_name = "Cyberpunk 2077"
future_top_level_flag = "preserve-me"

[match]
steam_app_id = 1091500
# Fallback matchers when launched outside Steam (case-insensitive on Windows):
exe_names = ["Cyberpunk2077.exe"]
exe_path_suffixes = ["bin/x64/Cyberpunk2077.exe"]

[safety]
# User note on safety
classification = "offline_single_player"
max_tier = "tier2_external_overlay"
allow_tier3_ini_edits = false
driver_profile_pin = { vendor = "nvidia", device_id = "0x25a2", driver_version = "581.08" }

[display]
mode = "unchanged"
render_resolution = "1920x1080"
output_resolution = "2560x1440"
sharpness_pct = 65 # inline sharpness comment
prefer_vrr = true
prefer_hdr = false
future_display_option = 42

[frame_cap]
strategy = "reflex_or_antilag2"
target_fps = 138
warn_on_stacked_limiters = true

[upscaling_and_fg]
recommended_upscaler = "dlss_sr_quality"
recommended_model_hint = "model_k_for_rtx20_30"
recommended_fg = "none"
low_latency_stack = "reflex"
rt_preset_advice = "medium_with_rr_if_supported"

[power_and_scheduler]
gpu_preference = "discrete"
windows_power_plan = "keep"
linux_platform_profile = "auto"
linux_io_priority = "unchanged"
linux_disable_split_lock = false
throttle_background_apps = ["discord.exe", "chrome.exe"]
gpu_power_limit_mw = 0

[overlay]
mode = "off"
refresh_hz = 1
chart_max_hz = 10

[launch_env]
proton_only = { DXVK_MAX_FRAME_LATENCY = "1", PROTON_USE_NTSYNC = "1", VKD3D_CONFIG = "no_upload_hvv" }
linux_native = { SDL_VIDEODRIVER = "wayland" }
macos = { MTL_HUD_ENABLED = "0" }
windows = {}

[future_experimental_section]
keep_this = true
"#;

#[test]
fn valid_design_doc_toml_round_trip() {
    let profile = parse_profile(DESIGN_DOC_CYBERPUNK_TOML).expect("design.md TOML must parse");
    assert_eq!(profile.schema_version, 1);
    assert_eq!(profile.id, "steam:1091500");
    assert_eq!(profile.display_name, "Cyberpunk 2077");
    assert_eq!(profile.r#match.steam_app_id, Some(1_091_500));
    assert_eq!(
        profile.safety.classification,
        SafetyClassification::OfflineSinglePlayer
    );
    assert_eq!(profile.safety.max_tier, CapabilityTier::Tier2ExternalOverlay);
    assert_eq!(profile.display.sharpness_pct, 65);
    assert_eq!(profile.frame_cap.strategy, FrameCapStrategy::ReflexOrAntilag2);
    assert_eq!(profile.frame_cap.target_fps, Some(138));
    assert_eq!(
        profile.power_and_scheduler.gpu_preference,
        GpuPref::HighPerformance
    );
    assert_eq!(profile.overlay.mode, OverlayMode::Off);
    assert_eq!(
        profile.launch_env.proton_only.get("DXVK_MAX_FRAME_LATENCY").map(String::as_str),
        Some("1")
    );

    let serialized = serialize_profile(&profile).expect("serialize must succeed");
    let reparsed = parse_profile(&serialized).expect("reparsed TOML must be valid");
    assert_eq!(reparsed, profile);
}

#[test]
fn rejects_unsupported_schema_version_and_invalid_fields() {
    let v2 = r#"
schema_version = 2
id = "steam:42"
display_name = "Future Game"
new_v2_only_field = { nested = true }
"#;
    match parse_profile(v2) {
        Err(ProfileError::UnsupportedSchemaVersion { found: 2, expected: 1 }) => {}
        other => panic!("expected UnsupportedSchemaVersion(2), got {other:?}"),
    }

    let bad_sharpness = r#"
schema_version = 1
id = "custom:bad"
display_name = "Bad Sharpness"

[display]
sharpness_pct = 101
"#;
    match parse_profile(bad_sharpness) {
        Err(ProfileError::Validation(errs)) => {
            assert!(
                errs.iter().any(|e| e.contains("sharpness_pct")),
                "unexpected errors: {errs:?}"
            );
        }
        other => panic!("expected Validation error for sharpness_pct, got {other:?}"),
    }

    // Verify GameMode -2 -> 0 ioprio regression is rejected.
    assert_eq!(parse_linux_io_priority("unchanged"), Ok(None));
    assert_eq!(parse_linux_io_priority("idle"), Ok(Some(IoPrioLevel::Idle)));
    assert_eq!(
        parse_linux_io_priority("best_effort:4"),
        Ok(Some(IoPrioLevel::BestEffort(4)))
    );
    assert!(parse_linux_io_priority("-2").is_err());
    assert!(parse_linux_io_priority("best_effort:8").is_err());
    assert!(parse_linux_io_priority("reset").is_err());

    // System process in throttle_background_apps must be rejected.
    let bad_throttle = r#"
schema_version = 1
id = "custom:sysproc"
display_name = "Bad Throttle"

[power_and_scheduler]
throttle_background_apps = ["csrss.exe"]
"#;
    assert!(matches!(
        parse_profile(bad_throttle),
        Err(ProfileError::Validation(_))
    ));

    // DXVK_* inside linux_native must be rejected at validation time.
    let bad_native_env = r#"
schema_version = 1
id = "custom:dxvk_native"
display_name = "Bad Native Env"

[launch_env]
linux_native = { DXVK_HUD = "fps" }
"#;
    assert!(matches!(
        parse_profile(bad_native_env),
        Err(ProfileError::Validation(_))
    ));
}

#[test]
fn toml_edit_preserves_comments_and_unknown_fields_across_atomic_save() {
    let dir = tempfile::tempdir().expect("tempdir");
    let store = ProfileStore::new(dir.path());
    let file_path = store
        .path_for_id("steam:1091500")
        .expect("canonical filename");
    fs::write(&file_path, DESIGN_DOC_CYBERPUNK_TOML).expect("seed profile");

    let updated = store
        .update_with("steam:1091500", |p| {
            p.display.sharpness_pct = 80;
            p.display.output_resolution = None;
            p.frame_cap.target_fps = Some(141);
            p.launch_env.proton_only.remove("VKD3D_CONFIG");
            p.launch_env
                .proton_only
                .insert("MANGOHUD".to_string(), "0".to_string());
        })
        .expect("update_with must succeed");

    assert_eq!(updated.display.sharpness_pct, 80);
    assert_eq!(updated.display.output_resolution, None);
    assert_eq!(updated.frame_cap.target_fps, Some(141));

    let raw_after = store.export_toml("steam:1091500").expect("export raw");
    assert!(raw_after.contains("# Top-level user comment must survive edits"));
    assert!(raw_after.contains("# Fallback matchers when launched outside Steam"));
    assert!(raw_after.contains("# User note on safety"));
    assert!(raw_after.contains("# inline sharpness comment"));
    assert!(raw_after.contains("future_top_level_flag = \"preserve-me\""));
    assert!(raw_after.contains("future_display_option = 42"));
    assert!(raw_after.contains("[future_experimental_section]"));
    assert!(raw_after.contains("keep_this = true"));
    assert!(raw_after.contains("sharpness_pct = 80"));
    assert!(!raw_after.contains("output_resolution"));
    assert!(!raw_after.contains("VKD3D_CONFIG"));
    assert!(raw_after.contains("MANGOHUD"));

    // Verify no leftover temp files remain.
    let entries: Vec<String> = fs::read_dir(dir.path())
        .expect("read_dir")
        .map(|e| e.expect("entry").file_name().to_string_lossy().to_string())
        .collect();
    assert_eq!(entries.len(), 1, "unexpected leftover files: {entries:?}");

    // Verify list, export_to_path, and delete.
    let listed = store.list().expect("list");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0], updated);

    let export_dest = dir.path().join("exports").join("cp2077.toml");
    store
        .export_to_path("steam:1091500", &export_dest)
        .expect("export_to_path");
    assert_eq!(fs::read_to_string(&export_dest).expect("read export"), raw_after);

    assert!(store.delete("steam:1091500").expect("delete"));
    assert!(!store.delete("steam:1091500").expect("delete again"));
    assert!(store.list().expect("list empty").is_empty());
}

#[test]
fn dxvk_and_vkd3d_never_emitted_for_non_proton_runtimes() {
    // Intentionally construct an unvalidated profile with DXVK_*/VKD3D_* in EVERY map.
    let mut profile = GameProfile::minimal("custom:test", "Env Isolation Test");
    profile
        .launch_env
        .proton_only
        .insert("DXVK_MAX_FRAME_LATENCY".to_string(), "1".to_string());
    profile
        .launch_env
        .proton_only
        .insert("VKD3D_CONFIG".to_string(), "no_upload_hvv".to_string());
    profile
        .launch_env
        .proton_only
        .insert("PROTON_USE_NTSYNC".to_string(), "1".to_string());

    for target_map in [
        &mut profile.launch_env.linux_native,
        &mut profile.launch_env.macos,
        &mut profile.launch_env.windows,
    ] {
        target_map.insert("DXVK_HUD".to_string(), "fps".to_string());
        target_map.insert("dxvk_frame_rate".to_string(), "60".to_string());
        target_map.insert("VKD3D_DEBUG".to_string(), "warn".to_string());
        target_map.insert("SAFE_FLAG".to_string(), "yes".to_string());
    }

    let proton_env = build_launch_env(&profile, RuntimeTarget::ProtonOnly);
    assert_eq!(proton_env.get("DXVK_MAX_FRAME_LATENCY").map(String::as_str), Some("1"));
    assert_eq!(proton_env.get("VKD3D_CONFIG").map(String::as_str), Some("no_upload_hvv"));
    assert_eq!(proton_env.get("PROTON_USE_NTSYNC").map(String::as_str), Some("1"));

    for runtime in [
        RuntimeTarget::LinuxNative,
        RuntimeTarget::Macos,
        RuntimeTarget::Windows,
    ] {
        let env = build_launch_env(&profile, runtime);
        assert_eq!(env.get("SAFE_FLAG").map(String::as_str), Some("yes"));
        for key in env.keys() {
            let upper = key.to_ascii_uppercase();
            assert!(
                !upper.starts_with("DXVK_") && !upper.starts_with("VKD3D_"),
                "leaked Proton var {key} for runtime {runtime:?}"
            );
        }
    }

    // Verify canonical sharpness mapping (0..=100 -> 20..=0) and gamescope args.
    profile.display.mode = DisplayMode::GamescopeFsr;
    profile.display.render_resolution = Some("1280x720".to_string());
    profile.display.output_resolution = Some("1920x1080".to_string());
    profile.display.sharpness_pct = 100;
    profile.overlay.mode = OverlayMode::GamescopeMangoapp;
    profile.frame_cap.strategy = FrameCapStrategy::GamescopeFifo;
    profile.frame_cap.target_fps = Some(60);
    assert_eq!(gamescope_sharpness(&profile), 0);

    let args = build_gamescope_args(&profile);
    assert!(args.windows(2).any(|w| w == ["--sharpness", "0"]));
    assert!(args.windows(2).any(|w| w == ["-F", "fsr"]));
    assert!(args.contains(&"--mangoapp".to_string()));
    assert!(args.windows(2).any(|w| w == ["-r", "60"]));

    profile.display.sharpness_pct = 0;
    assert_eq!(gamescope_sharpness(&profile), 20);
}

#[test]
fn steam_vdf_acf_discovery_and_proton_vs_native_detection() {
    let dir = tempfile::tempdir().expect("tempdir");
    let steam_root = dir.path().join("Steam");
    let lib2_root = dir.path().join("SecondLibrary");

    fs::create_dir_all(steam_root.join("steamapps/compatdata/1091500")).expect("compatdata");
    fs::create_dir_all(steam_root.join("steamapps/common/Cyberpunk 2077")).expect("cp2077");
    fs::create_dir_all(lib2_root.join("steamapps/common/Valheim")).expect("valheim");

    let lib_vdf = format!(
        r#"// Steam library folders
"libraryfolders"
{{
	"0"
	{{
		"path"		"{}"
		"apps"
		{{
			"1091500"		"65000000000"
		}}
	}}
	"1"
	{{
		"path"		"{}"
		"apps"
		{{
			"892970"		"1500000000"
		}}
	}}
}}"#,
        steam_root.to_string_lossy().replace('\\', "\\\\"),
        lib2_root.to_string_lossy().replace('\\', "\\\\"),
    );
    fs::write(steam_root.join("steamapps/libraryfolders.vdf"), &lib_vdf).expect("write lib vdf");

    let parsed_libs = parse_library_folders(&lib_vdf).expect("parse libraryfolders");
    assert_eq!(parsed_libs.len(), 2);
    assert_eq!(parsed_libs[0].apps, vec![1_091_500]);
    assert_eq!(parsed_libs[1].apps, vec![892_970]);

    let cp_acf = r#""AppState"
{
	"appid"		"1091500"
	"name"		"Cyberpunk 2077"
	"StateFlags"		"4"
	"installdir"		"Cyberpunk 2077"
}"#;
    let valheim_acf = r#""AppState"
{
	"appid"		"892970"
	"name"		"Valheim"
	"StateFlags"		"4"
	"installdir"		"Valheim"
}"#;

    fs::write(steam_root.join("steamapps/appmanifest_1091500.acf"), cp_acf).expect("cp acf");
    fs::write(lib2_root.join("steamapps/appmanifest_892970.acf"), valheim_acf).expect("val acf");

    let cp_manifest = parse_app_manifest(cp_acf, &steam_root).expect("parse cp acf");
    assert!(cp_manifest.compatdata_path.is_some());

    let games = discover_steam_games(&steam_root, OsKind::LinuxMutable).expect("discover games");
    assert_eq!(games.len(), 2);

    let valheim = games.iter().find(|(m, _)| m.app_id == 892_970).expect("valheim");
    assert_eq!(valheim.1, RuntimeTarget::LinuxNative);

    let cp = games.iter().find(|(m, _)| m.app_id == 1_091_500).expect("cp2077");
    assert_eq!(cp.1, RuntimeTarget::ProtonOnly);

    assert_eq!(
        detect_runtime_target(OsKind::Windows, true, true),
        RuntimeTarget::Windows
    );
    assert_eq!(
        detect_runtime_target(OsKind::MacOs, false, false),
        RuntimeTarget::Macos
    );
}

#[test]
fn localconfig_vdf_refuses_while_running_and_preserves_unrelated_entries() {
    let dir = tempfile::tempdir().expect("tempdir");
    let localconfig = dir.path().join("localconfig.vdf");

    let initial = r#""UserLocalConfigStore"
{
	"Software"
	{
		"Valve"
		{
			"Steam"
			{
				"apps"
				{
					"730"
					{
						"LaunchOptions"		"-novid -console"
						"Playtime"		"1234"
					}
					"1091500"
					{
						"LastPlayed"		"1735500000"
					}
				}
			}
		}
	}
}
"#;
    fs::write(&localconfig, initial).expect("write localconfig");

    assert!(matches!(
        assert_steam_not_running(true),
        Err(ProfileError::SteamRunning)
    ));
    assert!(matches!(
        write_steam_launch_options(&localconfig, 730, "-high", true),
        Err(ProfileError::SteamRunning)
    ));
    // File must remain completely untouched when refused.
    assert_eq!(fs::read_to_string(&localconfig).expect("read"), initial);

    // Case 1: update existing LaunchOptions when Steam is stopped.
    write_steam_launch_options(&localconfig, 730, "gamescope -f -- %command%", false)
        .expect("update 730");
    let after1 = fs::read_to_string(&localconfig).expect("read after1");
    assert_eq!(
        read_steam_launch_options(&after1, 730).expect("read 730"),
        Some("gamescope -f -- %command%".to_string())
    );
    assert!(after1.contains("\"Playtime\"\t\t\"1234\""));
    assert!(after1.contains("\"LastPlayed\"\t\t\"1735500000\""));

    // Case 2: insert LaunchOptions into existing app without one.
    let after2 = set_launch_options_in_vdf(&after1, 1_091_500, "PROTON_USE_NTSYNC=1 %command%")
        .expect("insert 1091500");
    assert_eq!(
        read_steam_launch_options(&after2, 1_091_500).expect("read 1091500"),
        Some("PROTON_USE_NTSYNC=1 %command%".to_string())
    );
    assert_eq!(
        read_steam_launch_options(&after2, 730).expect("read 730 again"),
        Some("gamescope -f -- %command%".to_string())
    );

    // Case 3: insert new app block with quoted/escaped chars.
    let complex_opts = "FOO=\"bar baz\" C:\\Tools\\wrap.exe %command%";
    let after3 = set_launch_options_in_vdf(&after2, 570, complex_opts).expect("insert 570");
    assert_eq!(
        read_steam_launch_options(&after3, 570).expect("read 570"),
        Some(complex_opts.to_string())
    );
    assert_eq!(
        read_steam_launch_options(&after3, 730).expect("read 730 final"),
        Some("gamescope -f -- %command%".to_string())
    );
}

#[test]
fn matcher_precedence_steam_id_over_suffix_over_exe_name() {
    let mut by_exe = GameProfile::minimal("custom:exe", "By Exe");
    by_exe.r#match.exe_names = vec!["Game.exe".to_string()];

    let mut by_short_suffix = GameProfile::minimal("custom:short", "By Short Suffix");
    by_short_suffix.r#match.exe_path_suffixes = vec!["x64/Game.exe".to_string()];

    let mut by_long_suffix = GameProfile::minimal("custom:long", "By Long Suffix");
    by_long_suffix.r#match.exe_path_suffixes = vec!["bin/x64/Game.exe".to_string()];

    let mut by_steam_id = GameProfile::minimal("steam:999", "By Steam ID");
    by_steam_id.r#match.steam_app_id = Some(999);

    let profiles = vec![by_exe, by_short_suffix, by_long_suffix, by_steam_id];

    // 1. steam_app_id beats everything.
    let mut q_all = GameQuery::for_os(OsKind::Windows);
    q_all.steam_app_id = Some(999);
    q_all.exe_path = Some(r"C:\Games\Test\bin\x64\game.exe".into());
    let hit = match_profile(&profiles, &q_all).expect("match");
    assert_eq!(hit.profile.id, "steam:999");
    assert_eq!(hit.reason, MatchReason::SteamAppId);

    // 2. Most specific exe_path_suffix beats shorter suffix and exe_name (case-insensitive Windows).
    let mut q_suffix = GameQuery::for_os(OsKind::Windows);
    q_suffix.exe_path = Some(r"C:\Games\Test\bin\x64\game.exe".into());
    let hit = match_profile(&profiles, &q_suffix).expect("match");
    assert_eq!(hit.profile.id, "custom:long");
    assert!(matches!(hit.reason, MatchReason::ExePathSuffix { .. }));

    // 3. Component boundary check: "mybin/x64/game.exe" must NOT match "bin/x64/game.exe".
    let mut q_boundary = GameQuery::for_os(OsKind::Windows);
    q_boundary.exe_path = Some(r"C:\Games\Test\mybin\x64\game.exe".into());
    let hit = match_profile(&profiles, &q_boundary).expect("match");
    assert_eq!(hit.profile.id, "custom:short");

    // 4. Case-sensitive Linux skips wrong casing.
    let mut q_linux_miss = GameQuery::for_os(OsKind::LinuxMutable);
    q_linux_miss.exe_path = Some("/games/test/bin/x64/game.exe".into());
    assert!(match_profile(&profiles, &q_linux_miss).is_none());

    // 5. Fallback to exe_name when no suffix matches.
    let mut q_exe = GameQuery::for_os(OsKind::Windows);
    q_exe.exe_path = Some(r"D:\Portable\game.exe".into());
    let hit = match_profile(&profiles, &q_exe).expect("match");
    assert_eq!(hit.profile.id, "custom:exe");
    assert_eq!(hit.reason, MatchReason::ExeName);
}

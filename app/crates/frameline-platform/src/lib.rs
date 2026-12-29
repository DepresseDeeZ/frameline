// SPDX-License-Identifier: Apache-2.0

//! Concrete OS/vendor [`frameline_core::PlatformAdapter`] implementations,
//! passive static anti-cheat detector, 4-axis Linux distro fingerprinter,
//! and single minimal typed elevated-broker validator.

pub mod anticheat;
pub mod broker;
pub mod distro;
pub mod fake;
pub mod linux;
pub mod macos;
pub mod sha256;
pub mod windows;

pub use anticheat::{
    AntiCheatDb, AntiCheatDbEntry, AntiCheatDbError, BUNDLED_DB_ATTRIBUTION, BUNDLED_DB_JSON,
    PassiveGameQuery, assess_game, assess_game_with_db, scan_install_dir_markers,
};
pub use broker::{
    BROKER_PROTOCOL_VERSION, BrokerAction, BrokerActionResult, BrokerBatchResult, BrokerError,
    BrokerExecutor, BrokerPolicy, BrokerRequest, MAX_BROKER_BATCH_LEN, ValidatingDryRunBroker,
    contains_shell_metachar, is_safe_absolute_path, validate_action, validate_gpu_power_limit_mw,
    validate_pci_bdf, validate_power_scheme_guid, validate_request,
};
pub use distro::{
    LinuxDistroFingerprint, LinuxProbeInputs, LinuxSessionKind, fingerprint_from_sources,
    is_root_mount_readonly, parse_kernel_version, parse_os_release, probe_linux_distro,
    probe_linux_distro_at,
};
pub use fake::{FakeExitBehavior, FakeExitWaiter, FakeOp, FakePlatformAdapter};
pub use linux::{
    ERRNO_EACCES, ERRNO_EPERM, IoPrioSpec, LinuxAdapter, io_priority_payload,
    is_amdgpu_power1_cap_safe, map_errno_to_outcome, parse_runtime_pm_status,
    split_lock_mitigate_payload,
};
pub use macos::{
    MacMemoryPressure, MacThermalLevel, MacosAdapter, MacosCapabilityMatrix,
    parse_memory_pressure_level, parse_thermal_level, validate_display_mode_token,
};
pub use sha256::{decode_hex_32, encode_hex, sha256_bytes, sha256_hex};
pub use windows::{
    WIN32_ERROR_ACCESS_DENIED, WindowsAdapter, WindowsHostHints, format_user_gpu_pref,
    map_win32_error_to_outcome, parse_powercfg_active_guid, parse_user_gpu_pref,
};

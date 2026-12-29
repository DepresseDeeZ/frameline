// SPDX-License-Identifier: Apache-2.0

//! Zero-write platform path resolution for state, profiles, and local IPC endpoints.

use std::path::{Path, PathBuf};

/// Resolved directories and IPC transport endpoint for `frameline-daemon`.
///
/// Resolving [`DaemonPaths`] performs **zero** filesystem writes and creates no directories.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DaemonPaths {
    /// Persistent state directory storing `journal.db` and `backups/`.
    pub state_dir: PathBuf,
    /// Per-game TOML v1 profiles directory.
    pub config_dir: PathBuf,
    /// Runtime directory used for Unix domain sockets (unused on Windows Named Pipes).
    pub runtime_dir: PathBuf,
    /// Unix socket path or Windows Named Pipe path (`\\.\pipe\frameline-v1-<user>`).
    pub ipc_endpoint: String,
}

impl DaemonPaths {
    /// Resolves default platform paths from environment variables without creating directories.
    #[must_use]
    pub fn resolve_default() -> Self {
        #[cfg(windows)]
        {
            let base = env_non_empty("LOCALAPPDATA")
                .map(PathBuf::from)
                .or_else(|| {
                    env_non_empty("USERPROFILE")
                        .map(|h| PathBuf::from(h).join("AppData").join("Local"))
                })
                .unwrap_or_else(|| PathBuf::from("."));
            let state_dir = base.join("Frameline");
            let config_dir = state_dir.join("profiles");
            let runtime_dir = state_dir.join("run");
            let user = env_non_empty("FRAMELINE_USER_SID")
                .or_else(|| env_non_empty("USERNAME"))
                .unwrap_or_else(|| "local".to_string());
            let ipc_endpoint = windows_pipe_name_for_user(&user);
            Self {
                state_dir,
                config_dir,
                runtime_dir,
                ipc_endpoint,
            }
        }

        #[cfg(target_os = "macos")]
        {
            let home = env_non_empty("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("."));
            let state_dir = home
                .join("Library")
                .join("Application Support")
                .join("Frameline");
            let config_dir = state_dir.join("profiles");
            let runtime_dir = state_dir.clone();
            let ipc_endpoint = macos_socket_path_from_home(&home)
                .to_string_lossy()
                .into_owned();
            Self {
                state_dir,
                config_dir,
                runtime_dir,
                ipc_endpoint,
            }
        }

        #[cfg(all(unix, not(target_os = "macos")))]
        {
            let home = env_non_empty("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("."));
            let state_dir = env_non_empty("XDG_STATE_HOME")
                .map(|p| PathBuf::from(p).join("frameline"))
                .unwrap_or_else(|| home.join(".local").join("state").join("frameline"));
            let config_dir = env_non_empty("XDG_CONFIG_HOME")
                .map(|p| PathBuf::from(p).join("frameline").join("profiles"))
                .unwrap_or_else(|| home.join(".config").join("frameline").join("profiles"));
            let runtime_dir = env_non_empty("XDG_RUNTIME_DIR")
                .map(|p| PathBuf::from(p).join("frameline"))
                .unwrap_or_else(|| {
                    let user = env_non_empty("USER").unwrap_or_else(|| "local".to_string());
                    PathBuf::from(format!("/tmp/frameline-{}", sanitize_pipe_user(&user)))
                });
            let ipc_endpoint = unix_socket_path_from_runtime(&runtime_dir)
                .to_string_lossy()
                .into_owned();
            Self {
                state_dir,
                config_dir,
                runtime_dir,
                ipc_endpoint,
            }
        }
    }

    /// Applies explicit CLI/test overrides on top of [`DaemonPaths::resolve_default`].
    #[must_use]
    pub fn with_overrides(
        state_dir: Option<PathBuf>,
        config_dir: Option<PathBuf>,
        socket: Option<String>,
    ) -> Self {
        let mut paths = Self::resolve_default();
        if let Some(dir) = state_dir {
            paths.state_dir = dir;
        }
        if let Some(dir) = config_dir {
            paths.config_dir = dir;
        }
        if let Some(sock) = socket {
            if let Some(parent) = Path::new(&sock)
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
            {
                paths.runtime_dir = parent.to_path_buf();
            }
            paths.ipc_endpoint = sock;
        }
        paths
    }
}

pub use frameline_core::ipc::{sanitize_pipe_user, windows_pipe_name_for_user};

/// Builds the canonical Linux/Unix IPC socket path under `runtime_dir`.
#[must_use]
pub fn unix_socket_path_from_runtime(runtime_dir: &Path) -> PathBuf {
    runtime_dir.join("v1.sock")
}

/// Builds the canonical macOS IPC socket path under `home`.
#[must_use]
pub fn macos_socket_path_from_home(home: &Path) -> PathBuf {
    home.join("Library")
        .join("Application Support")
        .join("Frameline")
        .join("v1.sock")
}

fn env_non_empty(key: &str) -> Option<String> {
    std::env::var(key).ok().filter(|v| !v.trim().is_empty())
}

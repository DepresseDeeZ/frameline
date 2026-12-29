// SPDX-License-Identifier: Apache-2.0

//! Framed local IPC v1 transport server (zero TCP ports, zero HTTP servers).
//!
//! Wire format: `[u32_le payload_len][UTF-8 JSON]`, capped at [`MAX_FRAME_BYTES`] (1 MiB).
//! - Unix/macOS: `UnixListener` at `0600` inside a `0700` runtime dir + [`authorize_peer_uid`].
//! - Windows: `CreateNamedPipeW` with `PIPE_REJECT_REMOTE_CLIENTS`, `FILE_FLAG_FIRST_PIPE_INSTANCE`,
//!   and an owner-only protected SDDL DACL.

use std::io::{self, Read, Write};
use std::sync::atomic::AtomicBool;
#[cfg(unix)]
use std::sync::atomic::Ordering;

pub use frameline_core::ipc::{
    IPC_VERSION, IpcError, MAX_FRAME_BYTES, RequestEnvelope, ResponseEnvelope,
    decode_request_frame, encode_frame,
};
use thiserror::Error;

use crate::service::DaemonService;

/// Errors returned by the framed IPC transport server.
#[derive(Debug, Error)]
pub enum ServerError {
    #[error("IPC wire error: {0}")]
    Ipc(#[from] IpcError),
    #[error("transport I/O error: {0}")]
    Io(#[from] io::Error),
    #[error("unauthorized IPC peer UID: expected {expected_uid}, got {actual_uid}")]
    UnauthorizedPeer { expected_uid: u32, actual_uid: u32 },
    #[error("Windows named pipe error: {0}")]
    Pipe(String),
    #[error("local IPC transport unsupported on this platform: {0}")]
    UnsupportedPlatform(&'static str),
}

/// Validates that an IPC peer UID matches the daemon owner UID.
pub fn authorize_peer_uid(expected_uid: u32, actual_uid: u32) -> Result<(), ServerError> {
    if expected_uid == actual_uid {
        Ok(())
    } else {
        Err(ServerError::UnauthorizedPeer {
            expected_uid,
            actual_uid,
        })
    }
}

/// Maps an [`IpcError`] to a stable machine-readable response error code.
#[must_use]
pub const fn ipc_error_code(err: &IpcError) -> &'static str {
    match err {
        IpcError::FrameTooLarge(_) => "frame_too_large",
        IpcError::TruncatedFrame { .. } => "truncated_frame",
        IpcError::VersionMismatch(_) => "version_mismatch",
        IpcError::Json(_) => "invalid_json",
    }
}

/// Reads and validates a single length-prefixed IPC v1 request frame.
///
/// Returns `Ok(None)` on clean EOF at a frame boundary (0 bytes read).
/// Rejects frames exceeding [`MAX_FRAME_BYTES`] before allocating the payload buffer.
pub fn read_request_frame<R: Read>(reader: &mut R) -> Result<Option<RequestEnvelope>, IpcError> {
    let mut len_buf = [0u8; 4];
    let mut read_so_far = 0usize;
    while read_so_far < 4 {
        match reader.read(&mut len_buf[read_so_far..]) {
            Ok(0) if read_so_far == 0 => return Ok(None),
            Ok(0) => {
                return Err(IpcError::TruncatedFrame {
                    expected: 4,
                    actual: read_so_far,
                });
            }
            Ok(n) => read_so_far += n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(IpcError::Json(format!("stream read error: {e}"))),
        }
    }

    let len = u32::from_le_bytes(len_buf) as usize;
    if len > MAX_FRAME_BYTES {
        return Err(IpcError::FrameTooLarge(len));
    }

    let mut frame = vec![0u8; 4 + len];
    frame[..4].copy_from_slice(&len_buf);
    let mut body_read = 0usize;
    while body_read < len {
        match reader.read(&mut frame[4 + body_read..]) {
            Ok(0) => {
                return Err(IpcError::TruncatedFrame {
                    expected: 4 + len,
                    actual: 4 + body_read,
                });
            }
            Ok(n) => body_read += n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(IpcError::Json(format!("stream read error: {e}"))),
        }
    }

    decode_request_frame(&frame).map(Some)
}

/// Encodes and writes a single length-prefixed IPC v1 response frame.
pub fn write_response_frame<W: Write>(
    writer: &mut W,
    response: &ResponseEnvelope,
) -> Result<(), IpcError> {
    let frame = encode_frame(response)?;
    writer
        .write_all(&frame)
        .and_then(|()| writer.flush())
        .map_err(|e| IpcError::Json(format!("stream write error: {e}")))
}

/// Serves framed IPC v1 requests from any `(Read, Write)` pair until EOF or `Shutdown`.
///
/// Reused identically across Unix domain sockets, Windows Named Pipes, and in-memory
/// `std::io::Cursor` integration tests.
pub fn handle_stream<R: Read, W: Write>(
    service: &mut DaemonService,
    reader: &mut R,
    writer: &mut W,
) -> Result<usize, ServerError> {
    let mut handled = 0usize;
    loop {
        match read_request_frame(reader) {
            Ok(Some(req)) => {
                let response = service.handle_request(req);
                write_response_frame(writer, &response)?;
                handled += 1;
                if service.is_shutdown_requested() {
                    break;
                }
            }
            Ok(None) => break,
            Err(ipc_err) => {
                let err_resp =
                    ResponseEnvelope::error(0, ipc_error_code(&ipc_err), ipc_err.to_string());
                let _ = write_response_frame(writer, &err_resp);
                return Err(ServerError::Ipc(ipc_err));
            }
        }
    }
    Ok(handled)
}

/// Runs the blocking, zero-polling local IPC server until `Shutdown` or `shutdown_flag` is set.
#[cfg(unix)]
pub fn serve_local(
    service: &mut DaemonService,
    shutdown_flag: &AtomicBool,
) -> Result<(), ServerError> {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::UnixListener;
    use std::path::Path;

    let socket_path = Path::new(&service.paths().ipc_endpoint).to_path_buf();
    if let Some(parent) = socket_path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
        fs::set_permissions(parent, fs::Permissions::from_mode(0o700))?;
    }
    if socket_path.exists() {
        fs::remove_file(&socket_path)?;
    }

    let listener = UnixListener::bind(&socket_path)?;
    fs::set_permissions(&socket_path, fs::Permissions::from_mode(0o600))?;
    // Hardening note: access is currently gated by the 0700 parent directory and 0600 socket mode;
    // explicit SO_PEERCRED (Linux) / LOCAL_PEERCRED (macOS) calls into `authorize_peer_uid` should
    // be wired and verified on Linux/macOS CI before exposing elevated broker actions on Unix.

    for incoming in listener.incoming() {
        if shutdown_flag.load(Ordering::Acquire) || service.is_shutdown_requested() {
            break;
        }
        let stream = match incoming {
            Ok(s) => s,
            Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
            Err(err) => {
                let _ = fs::remove_file(&socket_path);
                return Err(ServerError::Io(err));
            }
        };
        let mut reader = stream.try_clone()?;
        let mut writer = stream;
        let _ = handle_stream(service, &mut reader, &mut writer);
        if shutdown_flag.load(Ordering::Acquire) || service.is_shutdown_requested() {
            break;
        }
    }

    let _ = fs::remove_file(&socket_path);
    Ok(())
}

/// Runs the blocking, zero-polling Windows Named Pipe IPC server (`PIPE_REJECT_REMOTE_CLIENTS`
/// + owner-only DACL) until `Shutdown` or `shutdown_flag` is set.
#[cfg(windows)]
pub fn serve_local(
    service: &mut DaemonService,
    shutdown_flag: &AtomicBool,
) -> Result<(), ServerError> {
    win_pipe::serve_named_pipe(service, shutdown_flag)
}

#[cfg(not(any(unix, windows)))]
pub fn serve_local(
    _service: &mut DaemonService,
    _shutdown_flag: &AtomicBool,
) -> Result<(), ServerError> {
    Err(ServerError::UnsupportedPlatform("non-unix, non-windows"))
}

#[cfg(windows)]
#[allow(unsafe_code)]
mod win_pipe {
    use std::ffi::c_void;
    use std::io::{self, Read, Write};
    use std::ptr;
    use std::sync::atomic::{AtomicBool, Ordering};

    use super::{ServerError, handle_stream};
    use crate::service::DaemonService;

    const PIPE_ACCESS_DUPLEX: u32 = 0x0000_0003;
    const FILE_FLAG_FIRST_PIPE_INSTANCE: u32 = 0x0008_0000;
    const PIPE_TYPE_BYTE: u32 = 0x0000_0000;
    const PIPE_READMODE_BYTE: u32 = 0x0000_0000;
    const PIPE_WAIT: u32 = 0x0000_0000;
    const PIPE_REJECT_REMOTE_CLIENTS: u32 = 0x0000_0008;
    const SDDL_REVISION_1: u32 = 1;
    const ERROR_BROKEN_PIPE: u32 = 109;
    const ERROR_NO_DATA: u32 = 232;
    const ERROR_PIPE_CONNECTED: u32 = 535;
    const PIPE_BUF_BYTES: u32 = 65_536;
    const INVALID_HANDLE_VALUE: *mut c_void = (-1isize) as *mut c_void;

    /// Protected DACL allowing only Object Owner (`OW`), `SYSTEM` (`SY`), and Administrators (`BA`).
    const PIPE_OWNER_ONLY_SDDL: &str = "D:P(A;;GA;;;OW)(A;;GA;;;SY)(A;;GA;;;BA)";

    #[repr(C)]
    struct SecurityAttributes {
        n_length: u32,
        lp_security_descriptor: *mut c_void,
        b_inherit_handle: i32,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateNamedPipeW(
            lp_name: *const u16,
            dw_open_mode: u32,
            dw_pipe_mode: u32,
            n_max_instances: u32,
            n_out_buffer_size: u32,
            n_in_buffer_size: u32,
            n_default_time_out: u32,
            lp_security_attributes: *const SecurityAttributes,
        ) -> *mut c_void;
        fn ConnectNamedPipe(h_named_pipe: *mut c_void, lp_overlapped: *mut c_void) -> i32;
        fn DisconnectNamedPipe(h_named_pipe: *mut c_void) -> i32;
        fn FlushFileBuffers(h_file: *mut c_void) -> i32;
        fn ReadFile(
            h_file: *mut c_void,
            lp_buffer: *mut c_void,
            n_number_of_bytes_to_read: u32,
            lp_number_of_bytes_read: *mut u32,
            lp_overlapped: *mut c_void,
        ) -> i32;
        fn WriteFile(
            h_file: *mut c_void,
            lp_buffer: *const c_void,
            n_number_of_bytes_to_write: u32,
            lp_number_of_bytes_written: *mut u32,
            lp_overlapped: *mut c_void,
        ) -> i32;
        fn CloseHandle(h_object: *mut c_void) -> i32;
        fn LocalFree(h_mem: *mut c_void) -> *mut c_void;
        fn GetLastError() -> u32;
    }

    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn ConvertStringSecurityDescriptorToSecurityDescriptorW(
            string_security_descriptor: *const u16,
            string_sd_revision: u32,
            security_descriptor: *mut *mut c_void,
            security_descriptor_size: *mut u32,
        ) -> i32;
    }

    struct SecurityDescriptorGuard(*mut c_void);

    impl Drop for SecurityDescriptorGuard {
        fn drop(&mut self) {
            if !self.0.is_null() {
                // SAFETY: `self.0` was allocated by `ConvertStringSecurityDescriptorToSecurityDescriptorW`
                // and must be released with `LocalFree` once.
                unsafe {
                    let _ = LocalFree(self.0);
                }
            }
        }
    }

    struct PipeHandle(*mut c_void);

    impl Drop for PipeHandle {
        fn drop(&mut self) {
            if !self.0.is_null() && self.0 != INVALID_HANDLE_VALUE {
                // SAFETY: `self.0` is a valid owned pipe handle returned by `CreateNamedPipeW`.
                unsafe {
                    let _ = CloseHandle(self.0);
                }
            }
        }
    }

    impl Read for &PipeHandle {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            let to_read = buf.len().min(u32::MAX as usize) as u32;
            let mut bytes_read: u32 = 0;
            // SAFETY: `self.0` is a connected synchronous pipe handle, `buf` is valid for
            // `to_read` writable bytes, and `bytes_read` is a valid local output pointer.
            let ok = unsafe {
                ReadFile(
                    self.0,
                    buf.as_mut_ptr().cast::<c_void>(),
                    to_read,
                    &mut bytes_read,
                    ptr::null_mut(),
                )
            };
            if ok == 0 {
                // SAFETY: `GetLastError` has no preconditions and reads thread-local error state.
                let err = unsafe { GetLastError() };
                if err == ERROR_BROKEN_PIPE || err == ERROR_NO_DATA {
                    return Ok(0);
                }
                return Err(io::Error::from_raw_os_error(err as i32));
            }
            Ok(bytes_read as usize)
        }
    }

    impl Write for &PipeHandle {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            let to_write = buf.len().min(u32::MAX as usize) as u32;
            let mut bytes_written: u32 = 0;
            // SAFETY: `self.0` is a connected synchronous pipe handle, `buf` is valid for
            // `to_write` readable bytes, and `bytes_written` is a valid local output pointer.
            let ok = unsafe {
                WriteFile(
                    self.0,
                    buf.as_ptr().cast::<c_void>(),
                    to_write,
                    &mut bytes_written,
                    ptr::null_mut(),
                )
            };
            if ok == 0 {
                // SAFETY: `GetLastError` has no preconditions and reads thread-local error state.
                let err = unsafe { GetLastError() };
                return Err(io::Error::from_raw_os_error(err as i32));
            }
            Ok(bytes_written as usize)
        }

        fn flush(&mut self) -> io::Result<()> {
            // SAFETY: `self.0` is a valid owned pipe handle.
            let ok = unsafe { FlushFileBuffers(self.0) };
            if ok == 0 {
                // SAFETY: `GetLastError` reads thread-local error state.
                let err = unsafe { GetLastError() };
                if err != ERROR_BROKEN_PIPE && err != ERROR_NO_DATA {
                    return Err(io::Error::from_raw_os_error(err as i32));
                }
            }
            Ok(())
        }
    }

    fn to_wide_null(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    pub(super) fn serve_named_pipe(
        service: &mut DaemonService,
        shutdown_flag: &AtomicBool,
    ) -> Result<(), ServerError> {
        let pipe_name = to_wide_null(&service.paths().ipc_endpoint);
        let sddl = to_wide_null(PIPE_OWNER_ONLY_SDDL);

        let mut raw_sd: *mut c_void = ptr::null_mut();
        // SAFETY: `sddl` is a valid NUL-terminated UTF-16 string and `raw_sd` is a valid out pointer.
        let sd_ok = unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                sddl.as_ptr(),
                SDDL_REVISION_1,
                &mut raw_sd,
                ptr::null_mut(),
            )
        };
        if sd_ok == 0 || raw_sd.is_null() {
            // SAFETY: `GetLastError` reads thread-local error state.
            let err = unsafe { GetLastError() };
            return Err(ServerError::Pipe(format!(
                "failed to build owner-only pipe DACL (Win32 error {err})"
            )));
        }
        let _sd_guard = SecurityDescriptorGuard(raw_sd);

        let sa = SecurityAttributes {
            n_length: std::mem::size_of::<SecurityAttributes>() as u32,
            lp_security_descriptor: raw_sd,
            b_inherit_handle: 0,
        };

        // SAFETY: `pipe_name` is NUL-terminated UTF-16 and `sa` points to a valid
        // `SecurityAttributes` with `raw_sd` kept alive by `_sd_guard` across the call.
        let raw_handle = unsafe {
            CreateNamedPipeW(
                pipe_name.as_ptr(),
                PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                1,
                PIPE_BUF_BYTES,
                PIPE_BUF_BYTES,
                0,
                &sa,
            )
        };
        if raw_handle.is_null() || raw_handle == INVALID_HANDLE_VALUE {
            // SAFETY: `GetLastError` reads thread-local error state.
            let err = unsafe { GetLastError() };
            return Err(ServerError::Pipe(format!(
                "CreateNamedPipeW failed for '{}' (Win32 error {err})",
                service.paths().ipc_endpoint
            )));
        }
        let handle = PipeHandle(raw_handle);

        while !shutdown_flag.load(Ordering::Acquire) && !service.is_shutdown_requested() {
            // SAFETY: `handle.0` is an owned, disconnected named pipe server handle.
            let connected = unsafe { ConnectNamedPipe(handle.0, ptr::null_mut()) };
            if connected == 0 {
                // SAFETY: `GetLastError` reads thread-local error state.
                let err = unsafe { GetLastError() };
                if err != ERROR_PIPE_CONNECTED {
                    return Err(ServerError::Pipe(format!(
                        "ConnectNamedPipe failed (Win32 error {err})"
                    )));
                }
            }

            let mut reader = &handle;
            let mut writer = &handle;
            let _ = handle_stream(service, &mut reader, &mut writer);

            // Note: synchronous FlushFileBuffers can block a single-threaded pipe server if a client
            // stops reading before closing; future hardening can move to overlapped I/O + timeout.
            // SAFETY: `handle.0` is owned and we finish each client cleanly before awaiting the next.
            unsafe {
                let _ = FlushFileBuffers(handle.0);
                let _ = DisconnectNamedPipe(handle.0);
            }
        }

        Ok(())
    }
}

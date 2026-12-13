//! Run `cartouche.exe` (beside the manager exe) elevated, for the one install or
//! uninstall step that writes in the Wonderdraft folder (spec §7).
//!
//! `ShellExecuteExW` with the `runas` verb shows the UAC prompt; the manager
//! waits for `cartouche` to exit and returns its exit code. Untested against a
//! real UAC prompt in this task (the unit tests cover argument quoting and
//! the error mapping; the elevated run itself is checked live in Task 10).

// Only Windows elevates: on macOS and Linux every file Cartouche writes is
// in the state folder or a folder the owner already writes.
#![cfg_attr(not(windows), allow(dead_code))]

use std::path::PathBuf;

/// Windows' `ERROR_CANCELLED`: the owner said no at the UAC prompt.
pub const ERROR_CANCELLED: i32 = 1223;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ElevateError {
    /// The UAC prompt was declined.
    Cancelled,
    /// There is no `cartouche.exe` beside the manager.
    Missing(PathBuf),
    /// `ShellExecuteExW` or the wait failed with this Windows error code.
    Failed(i32),
}

impl std::fmt::Display for ElevateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ElevateError::Cancelled => f.write_str(crate::commands::DECLINED),
            ElevateError::Missing(path) => write!(
                f,
                "Cannot ask for administrator rights: {} is missing. Nothing was changed.",
                path.display()
            ),
            ElevateError::Failed(code) => write!(
                f,
                "Cannot start the administrator step (Windows error {code}). Nothing was changed."
            ),
        }
    }
}

/// Maps a Windows error code from `ShellExecuteExW`.
pub fn from_code(code: i32) -> ElevateError {
    if code == ERROR_CANCELLED {
        ElevateError::Cancelled
    } else {
        ElevateError::Failed(code)
    }
}

/// `cartouche.exe` beside the running manager (the Tauri sidecar's place).
pub fn cartouche_path() -> Result<PathBuf, ElevateError> {
    let exe = std::env::current_exe()
        .map_err(|_| ElevateError::Missing(PathBuf::from("cartouche.exe")))?;
    let path = exe
        .parent()
        .map(|p| p.join("cartouche.exe"))
        .unwrap_or_else(|| PathBuf::from("cartouche.exe"));
    if path.is_file() {
        Ok(path)
    } else {
        Err(ElevateError::Missing(path))
    }
}

/// One argument quoted for `CommandLineToArgvW` / the MSVC runtime: wrapped
/// in quotes when it has a space, tab or quote (or is empty); backslashes
/// before a quote, and at the end, doubled.
pub fn quote_arg(arg: &str) -> String {
    if !arg.is_empty() && !arg.contains([' ', '\t', '"', '\n']) {
        return arg.to_string();
    }
    let mut out = String::from("\"");
    let mut slashes = 0usize;
    for c in arg.chars() {
        match c {
            '\\' => slashes += 1,
            '"' => {
                out.push_str(&"\\".repeat(slashes * 2 + 1));
                out.push('"');
                slashes = 0;
            }
            _ => {
                out.push_str(&"\\".repeat(slashes));
                out.push(c);
                slashes = 0;
            }
        }
    }
    out.push_str(&"\\".repeat(slashes * 2));
    out.push('"');
    out
}

/// The parameter string `ShellExecuteExW` gets.
pub fn command_line(args: &[String]) -> String {
    args.iter()
        .map(|a| quote_arg(a))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Runs `cartouche.exe args...` elevated, hidden, and waits for it. Returns its
/// exit code.
#[cfg(windows)]
pub fn run_elevated(args: &[String]) -> Result<i32, ElevateError> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::{CloseHandle, GetLastError};
    use windows_sys::Win32::System::Threading::{
        GetExitCodeProcess, WaitForSingleObject, INFINITE,
    };
    use windows_sys::Win32::UI::Shell::{
        ShellExecuteExW, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_HIDE;

    fn wide(s: &std::ffi::OsStr) -> Vec<u16> {
        s.encode_wide().chain(std::iter::once(0)).collect()
    }

    let exe = cartouche_path()?;
    let file = wide(exe.as_os_str());
    let verb = wide(std::ffi::OsStr::new("runas"));
    let params = wide(std::ffi::OsStr::new(&command_line(args)));
    // SAFETY: a zeroed SHELLEXECUTEINFOW is valid (all pointers null); the
    // strings outlive the call; the process handle is closed below.
    unsafe {
        let mut info: SHELLEXECUTEINFOW = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
        info.fMask = SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC;
        info.lpVerb = verb.as_ptr();
        info.lpFile = file.as_ptr();
        info.lpParameters = params.as_ptr();
        info.nShow = SW_HIDE;
        if ShellExecuteExW(&mut info) == 0 {
            return Err(from_code(GetLastError() as i32));
        }
        if info.hProcess.is_null() {
            return Err(ElevateError::Failed(0));
        }
        WaitForSingleObject(info.hProcess, INFINITE);
        let mut code: u32 = 0;
        let ok = GetExitCodeProcess(info.hProcess, &mut code);
        let err = GetLastError();
        CloseHandle(info.hProcess);
        if ok == 0 {
            return Err(ElevateError::Failed(err as i32));
        }
        Ok(code as i32)
    }
}

#[cfg(not(windows))]
pub fn run_elevated(_args: &[String]) -> Result<i32, ElevateError> {
    Err(ElevateError::Failed(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_like_the_msvc_runtime() {
        assert_eq!(quote_arg("install"), "install");
        assert_eq!(quote_arg(""), "\"\"");
        assert_eq!(
            quote_arg("C:\\Program Files\\Wonderdraft"),
            "\"C:\\Program Files\\Wonderdraft\""
        );
        // A trailing backslash inside quotes is doubled, or it would eat the quote.
        assert_eq!(quote_arg("C:\\a b\\"), "\"C:\\a b\\\\\"");
        assert_eq!(quote_arg("say \"hi\""), "\"say \\\"hi\\\"\"");
        assert_eq!(
            command_line(&[
                "--state-dir".into(),
                "C:\\Users\\a b\\s".into(),
                "install".into()
            ]),
            "--state-dir \"C:\\Users\\a b\\s\" install"
        );
    }

    #[test]
    fn cancelled_is_1223() {
        assert_eq!(from_code(1223), ElevateError::Cancelled);
        assert_eq!(from_code(5), ElevateError::Failed(5));
        assert_eq!(
            ElevateError::Cancelled.to_string(),
            crate::commands::DECLINED
        );
    }
}

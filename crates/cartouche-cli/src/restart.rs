use std::path::Path;
use std::time::{Duration, Instant};

/// How long the loader has to accept or refuse (it checks every 0.5 s).
#[cfg_attr(not(windows), allow(dead_code))]
const HANDSHAKE: Duration = Duration::from_secs(15);
#[cfg_attr(not(windows), allow(dead_code))]
const POLL: Duration = Duration::from_millis(100);
/// How long Wonderdraft has to exit once it accepted.
#[cfg(windows)]
const EXIT_WAIT_MS: u32 = 120_000;

/// Waits for the loader to answer `ready`: it renames it to `.go` (accepted;
/// the `.go` file is consumed here) or removes it (refused). Gives up after
/// `timeout`, removing the ticket so a late answer cannot restart anything.
#[cfg_attr(not(windows), allow(dead_code))]
fn wait_for_go(ready: &Path, timeout: Duration, poll: Duration) -> Result<(), String> {
    let go = ready.with_extension("go");
    let deadline = Instant::now() + timeout;
    loop {
        if std::fs::remove_file(&go).is_ok() {
            return Ok(());
        }
        if !ready.exists() {
            // The loader renames atomically: look once more for its `.go`.
            if std::fs::remove_file(&go).is_ok() {
                return Ok(());
            }
            return Err("The restart was canceled in Wonderdraft.".into());
        }
        if Instant::now() >= deadline {
            return give_up(ready);
        }
        std::thread::sleep(poll);
    }
}

/// The deadline passed: withdraw the ticket. If it is already gone because
/// the loader renamed it to `.go` at that moment, Wonderdraft has accepted
/// and is quitting, so the restart goes ahead.
#[cfg_attr(not(windows), allow(dead_code))]
fn give_up(ready: &Path) -> Result<(), String> {
    let go = ready.with_extension("go");
    if std::fs::remove_file(ready).is_err() && std::fs::remove_file(&go).is_ok() {
        return Ok(());
    }
    Err("Wonderdraft did not confirm the restart; it stays open.".into())
}

#[cfg(windows)]
pub fn after_exit(
    state: &cartouche_core::state::StateDir,
    pid: u32,
    nonce: u64,
) -> Result<(), String> {
    use std::{fs, io, os::windows::ffi::OsStringExt, path::PathBuf, process::Command};
    use windows_sys::Win32::{
        Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0},
        System::Threading::{
            OpenProcess, QueryFullProcessImageNameW, WaitForSingleObject, PROCESS_NAME_WIN32,
            PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE,
        },
    };

    struct Process(HANDLE);
    impl Drop for Process {
        fn drop(&mut self) {
            // This handle belongs to OpenProcess in this function.
            unsafe { CloseHandle(self.0) };
        }
    }

    // Open a handle to this exact instance so PID reuse cannot affect the wait.
    let handle = unsafe {
        OpenProcess(
            PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE,
            0,
            pid,
        )
    };
    if handle.is_null() {
        return Err(io::Error::last_os_error().to_string());
    }
    let process = Process(handle);
    let mut path = vec![0u16; 32768];
    let mut len = path.len() as u32;
    if unsafe {
        QueryFullProcessImageNameW(process.0, PROCESS_NAME_WIN32, path.as_mut_ptr(), &mut len)
    } == 0
    {
        return Err(io::Error::last_os_error().to_string());
    }
    let exe = PathBuf::from(std::ffi::OsString::from_wide(&path[..len as usize]));
    let dir = exe.parent().ok_or("Wonderdraft's folder is missing.")?;
    if !cartouche_core::install::is_wonderdraft_exe(&exe) {
        return Err("The process is not a Wonderdraft installation.".into());
    }

    let ticket = state.root().join(format!("restart-{pid}-{nonce}.ready"));
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&ticket)
        .map_err(|error| error.to_string())?;
    // First the loader's yes (`.go`), then Wonderdraft's exit, which may be
    // slow (it finishes its own shutdown), so a slow exit is still a restart.
    wait_for_go(&ticket, HANDSHAKE, POLL)?;
    let result = unsafe { WaitForSingleObject(process.0, EXIT_WAIT_MS) };
    if result != WAIT_OBJECT_0 {
        return Err(format!(
            "Wonderdraft did not exit within {} seconds; it was not reopened.",
            EXIT_WAIT_MS / 1000
        ));
    }

    Command::new(&exe)
        .current_dir(dir)
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("Could not reopen Wonderdraft: {error}"))
}

#[cfg(not(windows))]
pub fn after_exit(_: &cartouche_core::state::StateDir, _: u32, _: u64) -> Result<(), String> {
    Err("Restart is available on Windows.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn ticket() -> (tempfile::TempDir, std::path::PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let ticket = dir.path().join("restart-1-2.ready");
        std::fs::write(&ticket, b"").unwrap();
        (dir, ticket)
    }

    #[test]
    fn the_go_file_is_awaited_before_anything_else() {
        let (_dir, ready) = ticket();
        let go = ready.with_extension("go");
        let loader = {
            let (ready, go) = (ready.clone(), go.clone());
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(150));
                std::fs::rename(ready, go).unwrap();
            })
        };
        wait_for_go(&ready, Duration::from_secs(5), Duration::from_millis(10)).unwrap();
        loader.join().unwrap();
        assert!(!go.exists(), "the go file is consumed");
        assert!(!ready.exists());
    }

    #[test]
    fn a_refused_ticket_cancels_without_waiting_for_the_deadline() {
        let (_dir, ready) = ticket();
        let loader = {
            let ready = ready.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(100));
                std::fs::remove_file(ready).unwrap();
            })
        };
        let started = std::time::Instant::now();
        let error =
            wait_for_go(&ready, Duration::from_secs(30), Duration::from_millis(10)).unwrap_err();
        loader.join().unwrap();
        assert!(error.contains("canceled"), "{error}");
        assert!(started.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn no_answer_from_the_loader_times_out_and_removes_the_ticket() {
        let (_dir, ready) = ticket();
        let error = wait_for_go(
            &ready,
            Duration::from_millis(200),
            Duration::from_millis(10),
        )
        .unwrap_err();
        assert!(error.contains("did not confirm"), "{error}");
        assert!(!ready.exists());
    }

    #[test]
    fn an_answer_that_races_the_timeout_still_counts() {
        let (_dir, ready) = ticket();
        let go = ready.with_extension("go");
        // The loader renamed `.ready` just as the helper gave up.
        std::fs::rename(&ready, &go).unwrap();
        give_up(&ready).unwrap();
        assert!(!go.exists(), "the go file is consumed");
        // No answer at all: refused, and the ticket is withdrawn.
        let (_dir, ready) = ticket();
        assert!(give_up(&ready).is_err());
        assert!(!ready.exists());
    }
}

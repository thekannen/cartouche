use std::path::Path;
use std::time::{Duration, Instant};

/// How long the loader has to accept or refuse (it checks every 0.5 s).
#[cfg_attr(not(any(windows, unix)), allow(dead_code))]
const HANDSHAKE: Duration = Duration::from_secs(15);
#[cfg_attr(not(any(windows, unix)), allow(dead_code))]
const POLL: Duration = Duration::from_millis(100);
/// How long Wonderdraft has to exit once it accepted.
#[cfg(windows)]
const EXIT_WAIT_MS: u32 = 120_000;
#[cfg(unix)]
const EXIT_WAIT: Duration = Duration::from_secs(120);

/// Waits for the loader to answer `ready`: it renames it to `.go` (accepted;
/// the `.go` file is consumed here) or removes it (refused). Gives up after
/// `timeout`, removing the ticket so a late answer cannot restart anything.
#[cfg_attr(not(any(windows, unix)), allow(dead_code))]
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
#[cfg_attr(not(any(windows, unix)), allow(dead_code))]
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

/// macOS and Linux: the same handshake; the exit is awaited by polling the
/// process id (`ps`; a zombie counts as gone), then Wonderdraft is started again the way that
/// loads Cartouche ([`cartouche_core::launch::command`]: on macOS with
/// `--main-pack`). Verified live on macOS only (2026-12-11).
#[cfg(unix)]
pub fn after_exit(
    state: &cartouche_core::state::StateDir,
    pid: u32,
    nonce: u64,
) -> Result<(), String> {
    use std::fs;
    let exe = process_exe(pid)?;
    if !exe
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.to_ascii_lowercase().starts_with("wonderdraft"))
        || !cartouche_core::fingerprint::pck_path(&exe).is_file()
    {
        return Err("The process is not a Wonderdraft installation.".into());
    }
    let ticket = state.root().join(format!("restart-{pid}-{nonce}.ready"));
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&ticket)
        .map_err(|error| error.to_string())?;
    wait_for_go(&ticket, HANDSHAKE, POLL)?;
    let deadline = Instant::now() + EXIT_WAIT;
    // Until `ps` says it is gone: if `ps` can't tell, wait, then give up.
    while alive(pid) != Some(false) {
        if Instant::now() >= deadline {
            return Err(format!(
                "Wonderdraft did not exit within {} seconds; it was not reopened.",
                EXIT_WAIT.as_secs()
            ));
        }
        std::thread::sleep(POLL);
    }
    cartouche_core::launch::command(&exe, state)
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("Could not reopen Wonderdraft: {error}"))
}

/// The executable of process `pid`: `/proc/<pid>/exe` on Linux, else
/// `ps -o comm=`, which gives the full path on macOS.
#[cfg(unix)]
fn process_exe(pid: u32) -> Result<std::path::PathBuf, String> {
    if let Ok(exe) = std::fs::read_link(format!("/proc/{pid}/exe")) {
        return Ok(exe);
    }
    let out = std::process::Command::new(PS)
        .args(["-o", "comm=", "-p", &pid.to_string()])
        .output()
        .map_err(|e| e.to_string())?;
    let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if !out.status.success() || !path.starts_with('/') {
        return Err("Wonderdraft's process was not found.".into());
    }
    Ok(path.into())
}

/// `ps` by its full path, so a changed `PATH` cannot stand in for it.
#[cfg(unix)]
const PS: &str = "/bin/ps";

/// Is process `pid` still running? `ps` names its state; a zombie (`Z`) has
/// exited and only waits for its parent to collect it, so it counts as gone
/// (a manager that started Wonderdraft is its parent; seen live on macOS,
/// 2026-12-12). `None` when `ps` can't tell: it did not start, or failed
/// and printed nothing (`ps -p` also fails, silently, for a missing pid,
/// so a failure with a clean stderr is "gone").
#[cfg(unix)]
fn alive(pid: u32) -> Option<bool> {
    let out = std::process::Command::new(PS)
        .args(["-o", "stat=", "-p", &pid.to_string()])
        .output()
        .ok()?;
    let stat = String::from_utf8_lossy(&out.stdout);
    if !out.status.success() && !out.stderr.is_empty() {
        return None;
    }
    Some(running_state(&stat))
}

/// `ps -o stat=` output for a process that is there and not a zombie.
#[cfg(any(unix, test))]
fn running_state(stat: &str) -> bool {
    let stat = stat.trim();
    !stat.is_empty() && !stat.starts_with('Z')
}

#[cfg(not(any(windows, unix)))]
pub fn after_exit(_: &cartouche_core::state::StateDir, _: u32, _: u64) -> Result<(), String> {
    Err("Restart is not available on this system.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn a_zombie_or_missing_process_is_not_running() {
        assert!(running_state("S+\n"));
        assert!(running_state(" R "));
        assert!(!running_state("Z\n"));
        assert!(!running_state("ZN"));
        assert!(!running_state(""));
    }

    #[cfg(unix)]
    #[test]
    fn a_collected_child_is_not_alive_and_this_process_is() {
        assert_eq!(alive(std::process::id()), Some(true));
        let mut child = std::process::Command::new("true").spawn().unwrap();
        let pid = child.id();
        // Exited but not collected: a zombie.
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while std::process::Command::new(PS)
            .args(["-o", "stat=", "-p", &pid.to_string()])
            .output()
            .is_ok_and(|o| !String::from_utf8_lossy(&o.stdout).trim().starts_with('Z'))
        {
            assert!(std::time::Instant::now() < deadline, "no zombie seen");
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(alive(pid), Some(false), "a zombie counts as gone");
        child.wait().unwrap();
        assert_eq!(alive(pid), Some(false));
    }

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

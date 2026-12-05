//! Is Wonderdraft running? (spec §7). Adapted from Worldmap MCP's
//! `installer.wonderdraft_running` (our MIT code; NOTICE.md).

/// True when `Wonderdraft.exe` is running. Windows only; elsewhere false.
///
/// Asks `tasklist /FI "IMAGENAME eq Wonderdraft.exe" /NH`, as Worldmap MCP
/// does. If `tasklist` cannot be started the answer is false, as there.
/// Untested here against a running Wonderdraft (the live check, Task 10).
pub fn wonderdraft_running() -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // No console window flashes when the manager (a GUI) asks.
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let out = std::process::Command::new("tasklist")
            .args(["/FI", "IMAGENAME eq Wonderdraft.exe", "/NH"])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
        match out {
            Ok(out) => listed(&String::from_utf8_lossy(&out.stdout)),
            Err(_) => false,
        }
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// `tasklist` prints a row naming the image when it runs, and an
/// "INFO: No tasks ..." line when it does not.
#[cfg_attr(not(windows), allow(dead_code))] // used on Windows and in tests
fn listed(stdout: &str) -> bool {
    stdout.to_lowercase().contains("wonderdraft.exe")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_tasklist_output() {
        assert!(listed(
            "\r\nWonderdraft.exe              1234 Console    1    812,345 K\r\n"
        ));
        assert!(!listed(
            "INFO: No tasks are running which match the specified criteria.\r\n"
        ));
        assert!(!listed(""));
    }
}

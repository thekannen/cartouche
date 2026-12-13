//! Is Wonderdraft running? (spec §7). Adapted from Worldmap MCP's
//! `installer.wonderdraft_running` (our MIT code; NOTICE.md).

/// True when Wonderdraft is running.
///
/// Windows: asks `tasklist /FI "IMAGENAME eq Wonderdraft.exe" /NH`, as
/// Worldmap MCP does. macOS and Linux: `pgrep -i '^wonderdraft'`, a process
/// name starting with Wonderdraft (`Wonderdraft` on macOS, the
/// `Wonderdraft.x86_64` name cut to 15 characters on Linux); on macOS with
/// `-a` too (see [`pgrep_args`]). If the tool
/// cannot be started the answer is false, as in Worldmap MCP. macOS
/// verified live (2026-12-11; from a child of Wonderdraft 2026-12-13, with
/// `-a`); Linux untested.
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
    #[cfg(unix)]
    {
        std::process::Command::new("pgrep")
            .args(pgrep_args("^wonderdraft"))
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    }
    #[cfg(not(any(windows, unix)))]
    {
        false
    }
}

/// `pgrep`'s arguments for a case-blind name pattern. macOS's `pgrep` leaves
/// out its own ancestors unless given `-a`: Cartouche opened from Wonderdraft's
/// Manage Mods… is a child of Wonderdraft, and without `-a` never saw it
/// running (found in 1.2.0's R3, 2026-12-13). Linux's `pgrep` leaves out only
/// itself, and its `-a` means something else (print the command line).
#[cfg(unix)]
fn pgrep_args(pattern: &str) -> Vec<&str> {
    if cfg!(target_os = "macos") {
        vec!["-a", "-i", pattern]
    } else {
        vec!["-i", pattern]
    }
}

/// `tasklist` prints a row naming the image when it runs, and an
/// "INFO: No tasks ..." line when it does not.
#[cfg(any(windows, test))]
fn listed(stdout: &str) -> bool {
    stdout.to_lowercase().contains("wonderdraft.exe")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The check runs from a child of the program it looks for, as Cartouche
    /// does when Wonderdraft's Manage Mods… starts it: a shell started through
    /// a link named `cartancestor` asks `pgrep` for its own name.
    #[cfg(unix)]
    #[test]
    fn pgrep_finds_an_ancestor() {
        let dir = std::env::temp_dir().join(format!("cartouche-pgrep-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let link = dir.join("cartancestor");
        let _ = std::fs::remove_file(&link);
        std::os::unix::fs::symlink("/bin/sh", &link).unwrap();
        let args = pgrep_args("^cartancestor").join(" ");
        let found = std::process::Command::new(&link)
            .args(["-c", &format!("pgrep {args} >/dev/null")])
            .status()
            .unwrap()
            .success();
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(found, "pgrep {args} did not see its parent");
    }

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

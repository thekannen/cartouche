//! Starting Wonderdraft so that it loads Cartouche.
//!
//! On Windows and Linux Wonderdraft reads `override.cfg` beside its
//! executable, so it is started as it is. A macOS app is started with
//! `--main-pack` on the link in the state folder's launch folder, so Godot
//! reads our `override.cfg` there and nothing goes inside the app (verified
//! live on macOS, 2026-12-11).

use crate::state::StateDir;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Is `exe` the executable of a macOS app (`*.app/Contents/MacOS/<exe>`)?
pub fn in_mac_app(exe: &Path) -> bool {
    let macos = exe.parent();
    let contents = macos.and_then(Path::parent);
    let app = contents.and_then(Path::parent);
    matches!((macos, contents, app), (Some(m), Some(c), Some(a))
        if m.file_name() == Some("MacOS".as_ref())
            && c.file_name() == Some("Contents".as_ref())
            && a.extension().is_some_and(|e| e.eq_ignore_ascii_case("app")))
}

/// For a macOS app's executable, the pack link `--main-pack` names, if
/// install made it for this app (a dangling link, or one to another app's
/// pack, counts as missing). `None` otherwise.
pub fn main_pack(exe: &Path, state: &StateDir) -> Option<PathBuf> {
    if !in_mac_app(exe) {
        return None;
    }
    let pck = crate::fingerprint::pck_path(exe);
    let link = state.mac_launch().join(pck.file_name()?);
    (link.is_file() && std::fs::read_link(&link).ok()? == pck).then_some(link)
}

/// The command that starts Wonderdraft from `exe` with Cartouche: in its own
/// folder, and for an installed macOS app with `--main-pack` and the state
/// folder (`CARTOUCHE_STATE_DIR`), so the loader finds this state even when
/// it is not the default one. Without an install it starts plain
/// Wonderdraft. Its input and output are not tied to the caller, so it keeps
/// running when a terminal that started it closes.
pub fn command(exe: &Path, state: &StateDir) -> Command {
    use std::process::Stdio;
    let mut command = Command::new(exe);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if let Some(dir) = exe.parent() {
        command.current_dir(dir);
    }
    if let Some(pack) = main_pack(exe, state) {
        command.arg("--main-pack").arg(pack);
        command.env("CARTOUCHE_STATE_DIR", state.root());
    }
    command
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    use std::fs;

    #[test]
    fn only_an_app_executable_is_in_a_mac_app() {
        assert!(in_mac_app(Path::new(
            "/Applications/Wonderdraft.app/Contents/MacOS/Wonderdraft"
        )));
        assert!(!in_mac_app(Path::new(
            "/opt/Wonderdraft/Wonderdraft.x86_64"
        )));
        assert!(!in_mac_app(Path::new("/x/Contents/MacOS/Wonderdraft")));
    }

    #[test]
    fn plain_exe_gets_no_arguments() {
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("Wonderdraft.exe");
        let state = StateDir::at(dir.path().join("state"));
        let c = command(&exe, &state);
        assert_eq!(c.get_args().count(), 0);
        assert_eq!(c.get_current_dir(), Some(dir.path()));
    }

    #[cfg(unix)]
    #[test]
    fn installed_mac_app_starts_on_the_link() {
        let dir = tempfile::tempdir().unwrap();
        let contents = dir.path().join("Wonderdraft.app").join("Contents");
        fs::create_dir_all(contents.join("MacOS")).unwrap();
        fs::create_dir_all(contents.join("Resources")).unwrap();
        let exe = contents.join("MacOS").join("Wonderdraft");
        fs::write(&exe, b"").unwrap();
        let pck = contents.join("Resources").join("Wonderdraft.pck");
        fs::write(&pck, b"").unwrap();
        let state = StateDir::at(dir.path().join("state"));
        // Not installed: plain Wonderdraft.
        assert_eq!(command(&exe, &state).get_args().count(), 0);
        fs::create_dir_all(state.mac_launch()).unwrap();
        let link = state.mac_launch().join("Wonderdraft.pck");
        std::os::unix::fs::symlink(&pck, &link).unwrap();
        let c = command(&exe, &state);
        let args: Vec<_> = c.get_args().collect();
        assert_eq!(
            args,
            [std::ffi::OsStr::new("--main-pack"), link.as_os_str()]
        );
        assert!(c
            .get_envs()
            .any(|(k, v)| k == "CARTOUCHE_STATE_DIR" && v == Some(state.root().as_os_str())));
    }
}

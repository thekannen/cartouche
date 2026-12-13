//! The state folder (spec §3): every file the manager and loader share.

use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum StateError {
    #[error(
        "{} is not set, and CARTOUCHE_STATE_DIR is not an absolute path",
        HOME_VAR
    )]
    NoProfile,
}

/// The environment variable naming the user's home folder: `USERPROFILE`
/// on Windows, `HOME` on macOS and Linux (as `loader.gd` reads them).
#[cfg(windows)]
pub const HOME_VAR: &str = "USERPROFILE";
#[cfg(not(windows))]
pub const HOME_VAR: &str = "HOME";

/// The state folder: `CARTOUCHE_STATE_DIR` (absolute only), else
/// `.cartouche` in the home folder (`%USERPROFILE%\.cartouche` on Windows,
/// `~/.cartouche` on macOS and Linux). Same rule as `loader.gd`
/// (`_state_directory`): a relative override is ignored, not an error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StateDir {
    root: PathBuf,
}

impl StateDir {
    pub fn resolve() -> Result<StateDir, StateError> {
        let over = std::env::var("CARTOUCHE_STATE_DIR").ok();
        let profile = std::env::var(HOME_VAR).ok();
        StateDir::resolve_from(over.as_deref(), profile.as_deref())
    }

    /// `resolve` with the two environment values passed in (testable).
    /// `profile` is the home folder, from [`HOME_VAR`].
    pub fn resolve_from(over: Option<&str>, profile: Option<&str>) -> Result<StateDir, StateError> {
        if let Some(over) = over {
            if Path::new(over).is_absolute() {
                return Ok(StateDir::at(PathBuf::from(over)));
            }
        }
        match profile {
            Some(profile) if !profile.is_empty() => {
                Ok(StateDir::at(PathBuf::from(profile).join(".cartouche")))
            }
            _ => Err(StateError::NoProfile),
        }
    }

    pub fn at(root: PathBuf) -> StateDir {
        StateDir { root }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The state path as the loader sees it: forward slashes.
    pub fn state_string(&self) -> String {
        self.root.to_string_lossy().replace('\\', "/")
    }

    /// `mods\<id>\mod.json` and the mod's files.
    pub fn mods(&self) -> PathBuf {
        self.root.join("mods")
    }
    /// `data\<id>\`: each mod's own writable folder (not hashed).
    pub fn data(&self) -> PathBuf {
        self.root.join("data")
    }
    /// `macos-launch\`: for a macOS app, our `override.cfg` and a link to
    /// Wonderdraft's pack, which Wonderdraft is started on with
    /// `--main-pack` (nothing goes inside the app).
    pub fn mac_launch(&self) -> PathBuf {
        self.root.join("macos-launch")
    }
    /// The loader copy `override.cfg` names.
    pub fn loader_script(&self) -> PathBuf {
        self.root.join("loader").join("loader.gd")
    }
    /// Make the desktop manager's current executable discoverable to the loader.
    pub fn register_manager(&self, exe: &Path) -> std::io::Result<()> {
        let path = exe.to_str().filter(|_| exe.is_absolute()).ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::InvalidInput, "invalid manager path")
        })?;
        crate::settings::write_atomic(&self.root.join("manager-path.txt"), path.as_bytes())
    }

    pub fn settings(&self) -> PathBuf {
        self.root.join("settings.json")
    }
    pub fn plan(&self) -> PathBuf {
        self.root.join("plan.json")
    }
    pub fn last_run(&self) -> PathBuf {
        self.root.join("last_run.json")
    }
    /// The cached community list and blocklist.
    pub fn list_cache(&self) -> PathBuf {
        self.root.join("list-cache.json")
    }
    /// The last community stats read (stars and downloads for Browse).
    pub fn stats_cache(&self) -> PathBuf {
        self.root.join("stats-cache.json")
    }
    pub fn log(&self) -> PathBuf {
        self.root.join("loader.log")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manager_registration_keeps_an_absolute_path_and_replaces_an_old_location() {
        let dir = tempfile::tempdir().unwrap();
        let state = StateDir::at(dir.path().join("state"));
        let exe = dir
            .path()
            .join("Cartouche Tools")
            .join("cartouche-manager.exe");
        assert!(state
            .register_manager(Path::new("cartouche-manager.exe"))
            .is_err());
        state.register_manager(&exe).unwrap();
        let moved = dir.path().join("cartouche-manager.exe");
        state.register_manager(&moved).unwrap();
        assert_eq!(
            std::fs::read_to_string(state.root().join("manager-path.txt")).unwrap(),
            moved.to_str().unwrap()
        );
    }

    /// An absolute temp path and a home folder, in this platform's form.
    #[cfg(windows)]
    const ABS_STATE: &str = "C:\\temp\\state";
    #[cfg(not(windows))]
    const ABS_STATE: &str = "/tmp/state";
    #[cfg(windows)]
    const HOME: &str = "C:\\Users\\me";
    #[cfg(not(windows))]
    const HOME: &str = "/Users/me";

    #[test]
    fn override_wins_when_absolute() {
        let s = StateDir::resolve_from(Some(ABS_STATE), Some(HOME)).unwrap();
        assert_eq!(s.root(), Path::new(ABS_STATE));
    }

    #[test]
    fn relative_override_is_ignored() {
        let s = StateDir::resolve_from(Some("state"), Some(HOME)).unwrap();
        assert_eq!(s.root(), Path::new(HOME).join(".cartouche"));
        let s = StateDir::resolve_from(Some(""), Some(HOME)).unwrap();
        assert_eq!(s.root(), Path::new(HOME).join(".cartouche"));
    }

    #[test]
    fn no_override_uses_profile() {
        let s = StateDir::resolve_from(None, Some(HOME)).unwrap();
        assert_eq!(s.root(), Path::new(HOME).join(".cartouche"));
    }

    #[test]
    fn nothing_to_go_on_is_an_error() {
        assert!(StateDir::resolve_from(None, None).is_err());
        assert!(StateDir::resolve_from(Some("rel"), Some("")).is_err());
    }

    #[test]
    fn accessors_match_spec_names() {
        let s = StateDir::at(PathBuf::from("C:\\s"));
        let rel = |p: PathBuf| p.strip_prefix("C:\\s").unwrap().to_path_buf();
        assert_eq!(rel(s.mods()), Path::new("mods"));
        assert_eq!(rel(s.data()), Path::new("data"));
        assert_eq!(
            rel(s.loader_script()),
            Path::new("loader").join("loader.gd")
        );
        assert_eq!(rel(s.settings()), Path::new("settings.json"));
        assert_eq!(rel(s.plan()), Path::new("plan.json"));
        assert_eq!(rel(s.last_run()), Path::new("last_run.json"));
        assert_eq!(rel(s.log()), Path::new("loader.log"));
    }

    #[test]
    fn state_string_uses_forward_slashes() {
        let s = StateDir::at(PathBuf::from("C:\\Users\\me\\.cartouche"));
        assert_eq!(s.state_string(), "C:/Users/me/.cartouche");
    }
}

//! Removing an installed mod: its folder under `mods/`, optionally its
//! `data/` folder, and what `settings.json` keeps about it.
//!
//! How a folder goes is the caller's: the manager and the CLI move it to the
//! Recycle Bin (`cartouche remove --permanent` deletes it), so a mistaken
//! removal can be undone. The caller refuses while Wonderdraft runs, saves
//! the settings and rewrites `plan.json`.

use crate::settings::Settings;
use crate::state::StateDir;
use std::path::Path;

/// Moves a folder away (to the Recycle Bin, or deletes it).
pub type Discard<'a> = &'a dyn Fn(&Path) -> Result<(), String>;

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum RemoveError {
    #[error("{0:?} is not a mod id.")]
    BadId(String),
    #[error("There is no mod folder {0}.")]
    Missing(String),
    #[error("{0} is a link, not a folder Cartouche installed; remove it by hand.")]
    Link(String),
    #[error("Could not remove {path}: {why}")]
    Discard { path: String, why: String },
}

/// What `remove_mod` did.
#[derive(Debug, PartialEq, Eq)]
pub struct Removed {
    /// The mod's name from its `mod.json`, else its id (a broken mod).
    pub name: String,
    /// `data/<id>` was there and was removed.
    pub data_removed: bool,
    /// `data/<id>` was there and stays (not asked for, or it failed: `data_error`).
    pub data_kept: bool,
    /// Removing `data/<id>` failed; the mod itself is gone.
    pub data_error: Option<String>,
}

/// Removes `mods/<id>` with `discard`, and `data/<id>` too when `with_data`.
/// Forgets the mod in `settings` (on/off, forced version, source) once its
/// folder is gone. A broken mod (no readable `mod.json`) can be removed:
/// `id` is its folder name.
pub fn remove_mod(
    state: &StateDir,
    settings: &mut Settings,
    id: &str,
    with_data: bool,
    discard: Discard,
) -> Result<Removed, RemoveError> {
    if id.is_empty() || id == "." || id == ".." || id.contains(['/', '\\', ':']) {
        return Err(RemoveError::BadId(id.to_string()));
    }
    let dir = state.mods().join(id);
    let meta = std::fs::symlink_metadata(&dir)
        .map_err(|_| RemoveError::Missing(dir.display().to_string()))?;
    if is_link(&meta) {
        return Err(RemoveError::Link(dir.display().to_string()));
    }
    if !meta.is_dir() {
        return Err(RemoveError::Missing(dir.display().to_string()));
    }
    let name = crate::manifest::read(&dir)
        .map(|m| m.name)
        .unwrap_or_else(|_| id.to_string());
    discard(&dir).map_err(|why| RemoveError::Discard {
        path: dir.display().to_string(),
        why,
    })?;
    settings.enabled.remove(id);
    settings.forced.remove(id);
    settings.sources.remove(id);

    let data = state.data().join(id);
    let data_there = std::fs::symlink_metadata(&data).is_ok_and(|m| m.is_dir() && !is_link(&m));
    let mut removed = Removed {
        name,
        data_removed: false,
        data_kept: data_there,
        data_error: None,
    };
    if with_data && data_there {
        match discard(&data) {
            Ok(()) => {
                removed.data_removed = true;
                removed.data_kept = false;
            }
            Err(why) => {
                removed.data_error = Some(format!("Could not remove {}: {why}", data.display()))
            }
        }
    }
    Ok(removed)
}

/// A symbolic link or (on Windows) a junction.
fn is_link(meta: &std::fs::Metadata) -> bool {
    if meta.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
        meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
    }
    #[cfg(not(windows))]
    {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::listing::ModSource;
    use std::cell::RefCell;
    use std::fs;
    use std::path::PathBuf;

    fn state() -> (tempfile::TempDir, StateDir) {
        let tmp = tempfile::tempdir().unwrap();
        let state = StateDir::at(tmp.path().join("state"));
        (tmp, state)
    }

    fn add_mod(state: &StateDir, id: &str) {
        let dir = state.mods().join(id);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("mod.json"),
            format!(
                r#"{{"id": "{id}", "name": "Mod {id}", "version": "1.0.0", "entry": "main.gd", "supported_wonderdraft": ["1.1.8.2"]}}"#
            ),
        )
        .unwrap();
        fs::write(dir.join("main.gd"), "extends Node\n").unwrap();
    }

    fn add_data(state: &StateDir, id: &str) {
        let dir = state.data().join(id);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("saved.json"), "{}").unwrap();
    }

    fn known(settings: &mut Settings, id: &str) {
        settings.enabled.insert(id.into(), true);
        settings.forced.insert(id.into(), "1.1.8.2".into());
        settings.sources.insert(
            id.into(),
            ModSource::Listed {
                repo: "someone/mod".into(),
            },
        );
    }

    /// Deletes, and records what it was given.
    fn deleting(seen: &RefCell<Vec<PathBuf>>) -> impl Fn(&Path) -> Result<(), String> + '_ {
        move |p: &Path| {
            seen.borrow_mut().push(p.to_path_buf());
            fs::remove_dir_all(p).map_err(|e| e.to_string())
        }
    }

    #[test]
    fn removes_the_folder_and_forgets_the_mod_but_keeps_its_data() {
        let (_tmp, state) = state();
        add_mod(&state, "alpha");
        add_mod(&state, "beta");
        add_data(&state, "alpha");
        let mut settings = Settings::default();
        known(&mut settings, "alpha");
        known(&mut settings, "beta");
        let seen = RefCell::new(Vec::new());

        let removed = remove_mod(&state, &mut settings, "alpha", false, &deleting(&seen)).unwrap();

        assert_eq!(removed.name, "Mod alpha");
        assert!(!removed.data_removed && removed.data_kept);
        assert_eq!(*seen.borrow(), vec![state.mods().join("alpha")]);
        assert!(!state.mods().join("alpha").exists());
        assert!(state.data().join("alpha").join("saved.json").is_file());
        assert!(!settings.enabled.contains_key("alpha"));
        assert!(!settings.forced.contains_key("alpha"));
        assert!(!settings.sources.contains_key("alpha"));
        // The other mod is untouched.
        assert!(state.mods().join("beta").is_dir());
        assert_eq!(settings.enabled.get("beta"), Some(&true));
    }

    #[test]
    fn removes_the_data_folder_when_asked() {
        let (_tmp, state) = state();
        add_mod(&state, "alpha");
        add_data(&state, "alpha");
        let mut settings = Settings::default();
        let seen = RefCell::new(Vec::new());

        let removed = remove_mod(&state, &mut settings, "alpha", true, &deleting(&seen)).unwrap();

        assert!(removed.data_removed && !removed.data_kept);
        assert!(!state.data().join("alpha").exists());
    }

    #[test]
    fn no_data_folder_is_not_an_error() {
        let (_tmp, state) = state();
        add_mod(&state, "alpha");
        let seen = RefCell::new(Vec::new());
        let removed = remove_mod(
            &state,
            &mut Settings::default(),
            "alpha",
            true,
            &deleting(&seen),
        )
        .unwrap();
        assert!(!removed.data_removed && !removed.data_kept && removed.data_error.is_none());
        assert_eq!(seen.borrow().len(), 1);
    }

    #[test]
    fn a_broken_mod_is_removed_by_its_folder_name() {
        let (_tmp, state) = state();
        fs::create_dir_all(state.mods().join("broken")).unwrap();
        let seen = RefCell::new(Vec::new());
        let removed = remove_mod(
            &state,
            &mut Settings::default(),
            "broken",
            false,
            &deleting(&seen),
        )
        .unwrap();
        assert_eq!(removed.name, "broken");
        assert!(!state.mods().join("broken").exists());
    }

    #[test]
    fn refuses_bad_ids_and_missing_folders_and_changes_nothing() {
        let (_tmp, state) = state();
        add_mod(&state, "alpha");
        let mut settings = Settings::default();
        known(&mut settings, "alpha");
        let never = |_: &Path| -> Result<(), String> { panic!("nothing should be discarded") };
        for id in ["", ".", "..", "../alpha", "a/b", r"a\b", "c:x"] {
            assert_eq!(
                remove_mod(&state, &mut settings, id, true, &never),
                Err(RemoveError::BadId(id.into()))
            );
        }
        assert!(matches!(
            remove_mod(&state, &mut settings, "gone", true, &never),
            Err(RemoveError::Missing(_))
        ));
        // A file, not a folder.
        fs::write(state.mods().join("file"), "x").unwrap();
        assert!(matches!(
            remove_mod(&state, &mut settings, "file", true, &never),
            Err(RemoveError::Missing(_))
        ));
        assert_eq!(settings.enabled.get("alpha"), Some(&true));
    }

    #[test]
    fn a_failed_discard_keeps_the_settings() {
        let (_tmp, state) = state();
        add_mod(&state, "alpha");
        let mut settings = Settings::default();
        known(&mut settings, "alpha");
        let failing = |_: &Path| -> Result<(), String> { Err("in use".into()) };
        let err = remove_mod(&state, &mut settings, "alpha", false, &failing).unwrap_err();
        assert!(matches!(err, RemoveError::Discard { ref why, .. } if why == "in use"));
        assert_eq!(settings.enabled.get("alpha"), Some(&true));
        assert!(state.mods().join("alpha").is_dir());
    }

    #[test]
    fn a_failed_data_discard_is_reported_after_the_mod_is_gone() {
        let (_tmp, state) = state();
        add_mod(&state, "alpha");
        add_data(&state, "alpha");
        let mut settings = Settings::default();
        known(&mut settings, "alpha");
        let data = state.data().join("alpha");
        let discard = |p: &Path| -> Result<(), String> {
            if p == data {
                Err("in use".into())
            } else {
                fs::remove_dir_all(p).map_err(|e| e.to_string())
            }
        };
        let removed = remove_mod(&state, &mut settings, "alpha", true, &discard).unwrap();
        assert!(removed.data_kept && !removed.data_removed);
        assert!(removed.data_error.unwrap().contains("in use"));
        assert!(!settings.enabled.contains_key("alpha"));
    }

    #[cfg(windows)]
    #[test]
    fn refuses_a_junction() {
        let (tmp, state) = state();
        let elsewhere = tmp.path().join("elsewhere");
        add_mod(&state, "alpha");
        fs::create_dir_all(&elsewhere).unwrap();
        let link = state.mods().join("linked");
        let made = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&link)
            .arg(&elsewhere)
            .output()
            .unwrap();
        assert!(made.status.success(), "mklink /J failed");
        let never = |_: &Path| -> Result<(), String> { panic!("nothing should be discarded") };
        assert!(matches!(
            remove_mod(&state, &mut Settings::default(), "linked", true, &never),
            Err(RemoveError::Link(_))
        ));
        assert!(elsewhere.is_dir());
    }
}

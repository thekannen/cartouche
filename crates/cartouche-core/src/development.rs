use crate::{fingerprint::Fingerprint, hash, manifest, plan, settings, state::StateDir};
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub project: Option<PathBuf>,
    pub map: Option<PathBuf>,
    pub include_other_mods: bool,
    pub last_run: Option<String>,
}

impl Preferences {
    pub fn load(state: &StateDir) -> Result<Self, String> {
        match fs::read(state.root().join("development.json")) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(text),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(text(error)),
        }
    }

    pub fn save(&self, state: &StateDir) -> Result<(), String> {
        let bytes = serde_json::to_vec_pretty(self).map_err(text)?;
        settings::write_atomic(&state.root().join("development.json"), &bytes).map_err(text)
    }

    pub fn run_state(&self, state: &StateDir) -> Option<StateDir> {
        let id = self.last_run.as_deref()?;
        if !id.starts_with("run-") || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            return None;
        }
        Some(StateDir::at(state.root().join("development").join(id)))
    }
}

pub struct PreparedRun {
    folder: tempfile::TempDir,
    pub project: manifest::Manifest,
}

impl PreparedRun {
    pub fn path(&self) -> &Path {
        self.folder.path()
    }

    /// Keep the test snapshot and logs available after the manager closes.
    pub fn keep(self) -> PathBuf {
        self.folder.keep()
    }
}

pub fn prepare(
    main: &StateDir,
    preferences: &Preferences,
    fingerprint: &Fingerprint,
    current: &settings::Settings,
) -> Result<PreparedRun, String> {
    let source = preferences
        .project
        .as_deref()
        .ok_or("Choose a local mod project first.")?;
    let version = current
        .version_for(fingerprint)
        .ok_or("Start Wonderdraft once so Cartouche can detect its version.")?;
    let root = main.root().join("development");
    fs::create_dir_all(&root).map_err(text)?;
    // Collect before creating the run directory. The source itself is never changed.
    let project_files = hash::inventory(source, true).map_err(text)?;
    let identity = manifest::read(source).map_err(text)?;
    if !manifest::valid_id(&identity.id) {
        return Err(manifest::ManifestError::BadId.to_string());
    }

    let folder = tempfile::Builder::new()
        .prefix("run-")
        .tempdir_in(&root)
        .map_err(text)?;
    let state = StateDir::at(folder.path().to_path_buf());
    let target = state.mods().join(&identity.id);
    copy(&project_files, &target)?;
    let project = manifest::load(&target).map_err(text)?;
    if !project.supported_wonderdraft.iter().any(|v| v == version) {
        return Err(format!(
            "Add Wonderdraft {version} to supported_wonderdraft before testing this project."
        ));
    }
    let mut settings = current.clone();
    settings.enabled.clear();
    if preferences.include_other_mods {
        let installed = plan::build(main, current, fingerprint).map_err(text)?;
        for item in installed
            .mods
            .into_iter()
            .filter(|item| item.id != project.id)
        {
            let files = hash::inventory(&main.mods().join(&item.id), false).map_err(text)?;
            let target = state.mods().join(&item.id);
            copy(&files, &target)?;
            if hash::mod_hash(&target).map_err(text)? != item.hash {
                return Err(format!(
                    "{} changed while preparing the test run. Try again.",
                    item.id
                ));
            }
            settings.enabled.insert(item.id, true);
        }
    }
    settings.enabled.insert(project.id.clone(), true);
    let test_plan = plan::build(&state, &settings, fingerprint).map_err(text)?;
    if !test_plan.mods.iter().any(|item| item.id == project.id) {
        return Err("Cartouche could not plan the development build.".into());
    }
    plan::write(&state, &test_plan).map_err(text)?;
    Ok(PreparedRun { folder, project })
}

/// How many development runs (`<state>/development/run-*`) are kept.
pub const KEEP_RUNS: usize = 10;

/// Deletes all but the `keep` newest run folders (by creation time, else
/// modification time); returns how many were deleted. Only `run-*` folders
/// are touched, never a link.
pub fn prune_runs(main: &StateDir, keep: usize) -> Result<usize, String> {
    let root = main.root().join("development");
    let entries = match fs::read_dir(&root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(0),
        Err(error) => return Err(text(error)),
    };
    let mut runs = Vec::new();
    for entry in entries {
        let entry = entry.map_err(text)?;
        let meta = fs::symlink_metadata(entry.path()).map_err(text)?;
        let is_run = entry
            .file_name()
            .to_str()
            .is_some_and(|n| n.starts_with("run-"));
        if !is_run || !meta.is_dir() || hash::is_link(&meta) {
            continue;
        }
        let made = meta.created().or_else(|_| meta.modified()).map_err(text)?;
        runs.push((made, entry.path()));
    }
    runs.sort();
    let old = runs.len().saturating_sub(keep);
    for (_, path) in &runs[..old] {
        fs::remove_dir_all(path).map_err(text)?;
    }
    Ok(old)
}

fn copy(files: &[(String, PathBuf)], destination: &Path) -> Result<(), String> {
    for (relative, source) in files {
        let dest = destination.join(relative);
        fs::create_dir_all(dest.parent().expect("validated relative mod path")).map_err(text)?;
        fs::copy(source, dest).map_err(text)?;
    }
    Ok(())
}

fn text(error: impl std::fmt::Display) -> String {
    error.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{fingerprint, settings::KnownVersion};

    #[test]
    fn run_stages_local_code_without_touching_the_installed_mod() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let main = StateDir::at(root.join("manager"));
        let exe = root.join("Wonderdraft.exe");
        fs::write(&exe, b"fixture").unwrap();
        let fingerprint = fingerprint::of(&exe).unwrap();
        let installed = main.mods().join("hello");
        let local = root.join("my-checkout");
        for (path, version) in [(&installed, "1"), (&local, "2")] {
            fs::create_dir_all(path).unwrap();
            fs::write(path.join("mod.json"), format!(
                r#"{{"id":"hello","name":"Hello","version":"{version}","entry":"main.gd","supported_wonderdraft":["1.1.8.2"]}}"#
            )).unwrap();
            fs::write(path.join("main.gd"), format!("# {version}\nextends Node")).unwrap();
        }
        fs::create_dir(local.join(".git")).unwrap();
        fs::write(local.join(".git/config"), b"private").unwrap();
        let mut settings = settings::Settings::default();
        settings.versions.push(KnownVersion {
            fingerprint: fingerprint.clone(),
            version: "1.1.8.2".into(),
        });
        let preferences = Preferences {
            project: Some(local),
            ..Preferences::default()
        };
        let prepared = prepare(&main, &preferences, &fingerprint, &settings).unwrap();
        let snapshot = prepared.path().join("mods/hello");
        assert_eq!(prepared.project.version, "2");
        assert!(!snapshot.join(".git").exists());
        assert!(fs::read_to_string(snapshot.join("main.gd"))
            .unwrap()
            .starts_with("# 2"));
        assert!(fs::read_to_string(installed.join("main.gd"))
            .unwrap()
            .starts_with("# 1"));
        assert!(!main.plan().exists());
    }

    #[test]
    fn only_the_newest_runs_are_kept() {
        let temp = tempfile::tempdir().unwrap();
        let main = StateDir::at(temp.path().join("manager"));
        let root = main.root().join("development");
        fs::create_dir_all(&root).unwrap();
        let mut made = Vec::new();
        for i in 0..13 {
            // Names that do not sort by age, as tempfile's random ones.
            let run = root.join(format!("run-{}", ["q", "a", "z", "m"][i % 4].repeat(i + 1)));
            fs::create_dir(&run).unwrap();
            fs::write(run.join("loader.log"), b"log").unwrap();
            made.push(run);
            std::thread::sleep(std::time::Duration::from_millis(30));
        }
        fs::write(root.join("run-not-a-folder"), b"").unwrap();
        fs::create_dir(root.join("keep-me")).unwrap();

        assert_eq!(prune_runs(&main, 10).unwrap(), 3);
        for (i, run) in made.iter().enumerate() {
            assert_eq!(run.exists(), i >= 3, "{}", run.display());
        }
        assert!(root.join("run-not-a-folder").exists());
        assert!(root.join("keep-me").exists());
        assert_eq!(prune_runs(&main, 10).unwrap(), 0);
        assert_eq!(
            prune_runs(&StateDir::at(temp.path().join("none")), 10).unwrap(),
            0
        );
    }
}

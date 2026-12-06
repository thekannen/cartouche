//! `settings.json` (spec §3, §5): which mods are on, forced mods, version names.

use crate::fingerprint::Fingerprint;
use crate::listing::ModSource;
use crate::state::StateDir;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    #[error("cannot read or write settings.json: {0}")]
    Io(#[from] std::io::Error),
    #[error("settings.json is not valid: {0}")]
    BadJson(#[from] serde_json::Error),
}

/// A fingerprint associated with a Wonderdraft version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KnownVersion {
    pub fingerprint: Fingerprint,
    pub version: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub install_dir: Option<PathBuf>,
    pub exe_path: Option<PathBuf>,
    /// Mod id -> switched on. A mod with no entry is off.
    pub enabled: BTreeMap<String, bool>,
    /// Mod id -> the one Wonderdraft version it is forced for.
    pub forced: BTreeMap<String, String>,
    pub versions: Vec<KnownVersion>,
    /// Mod id -> where it was installed from.
    #[serde(default)]
    pub sources: BTreeMap<String, ModSource>,
    /// The owner has accepted the third-party mods notice.
    #[serde(default)]
    pub notice_accepted: bool,
    /// Mod id -> the companion program Cartouche has put in its folder.
    #[serde(default)]
    pub companions: BTreeMap<String, InstalledCompanion>,
    /// Mod id -> the companion `hash_key` the owner declined.
    #[serde(default)]
    pub companion_declined: BTreeMap<String, String>,
}

/// A companion Cartouche downloaded and unpacked; Cartouche never runs it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstalledCompanion {
    pub version: String,
    /// `listing::hash_key` form: `sha256:<lowercase hex>`.
    pub sha256: String,
}

impl Settings {
    /// A missing file is the default (everything off); an unreadable or
    /// unparsable one is an error, so a typo never silently resets the owner's
    /// choices.
    pub fn load(state: &StateDir) -> Result<Settings, SettingsError> {
        match std::fs::read(state.settings()) {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Settings::default()),
            Err(e) => Err(e.into()),
        }
    }

    /// Written to a temporary file beside `settings.json`, then renamed over it.
    pub fn save(&self, state: &StateDir) -> Result<(), SettingsError> {
        let text = serde_json::to_vec_pretty(self)?;
        write_atomic(&state.settings(), &text)?;
        Ok(())
    }

    /// Accept a version reported by the loader for this installation.
    pub fn detect_version(&mut self, state: &StateDir, fingerprint: &Fingerprint) -> bool {
        let Some(run) = crate::last_run::read(state) else {
            return false;
        };
        let Some(found) = run.version_setting_for(fingerprint) else {
            return false;
        };
        // Stored names are trimmed (`name_version`): compare trimmed, or a
        // padded value would rewrite settings and the plan on every overview.
        let version = found.value.trim();
        if self.version_for(fingerprint) == Some(version) {
            return false;
        }
        let version = version.to_string();
        self.name_version(fingerprint, &version).is_ok()
    }

    /// Names this install's version by hand (`cartouche set-version`, the
    /// manager's fallback), bound to `fingerprint` exactly as detection does.
    pub fn name_version(&mut self, fingerprint: &Fingerprint, version: &str) -> Result<(), String> {
        let version = version.trim();
        if version.is_empty() {
            return Err("The version must not be empty.".into());
        }
        self.versions
            .retain(|known| !known.fingerprint.same_install(fingerprint));
        self.versions.push(KnownVersion {
            fingerprint: fingerprint.clone(),
            version: version.to_string(),
        });
        Ok(())
    }

    pub fn version_for(&self, fingerprint: &Fingerprint) -> Option<&str> {
        self.versions
            .iter()
            .find(|k| k.fingerprint.same_install(fingerprint))
            .map(|k| k.version.as_str())
    }
}

/// Create the parent folder, write `<path>.tmp`, rename it over `path`.
pub(crate) fn write_atomic(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fingerprint::Stamp;

    fn fp(size: i64) -> Fingerprint {
        let stamp = |name: &str| Stamp {
            name: name.into(),
            size,
            mtime: 1700000000,
        };
        Fingerprint {
            exe: stamp("Wonderdraft.exe"),
            pck: stamp("Wonderdraft.pck"),
        }
    }

    #[test]
    fn old_settings_load_without_companions() {
        let dir = tempfile::tempdir().unwrap();
        let state = StateDir::at(dir.path().join("state"));
        std::fs::create_dir_all(state.settings().parent().unwrap()).unwrap();
        std::fs::write(state.settings(), br#"{"enabled":{"a":true}}"#).unwrap();
        let loaded = Settings::load(&state).unwrap();
        assert!(loaded.companions.is_empty());
        assert!(loaded.companion_declined.is_empty());
        assert_eq!(loaded.enabled.get("a"), Some(&true));
    }

    #[test]
    fn settings_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let state = StateDir::at(dir.path().join("state"));
        assert_eq!(Settings::load(&state).unwrap(), Settings::default());
        let mut s = Settings {
            install_dir: Some(PathBuf::from("C:/Games/Wonderdraft")),
            exe_path: Some(PathBuf::from("C:/Games/Wonderdraft/Wonderdraft.exe")),
            ..Settings::default()
        };
        s.enabled.insert("example-hello".into(), true);
        s.forced.insert("some-mod".into(), "1.1.9.0".into());
        s.versions.push(KnownVersion {
            fingerprint: fp(10),
            version: "1.1.8.2".into(),
        });
        s.save(&state).unwrap();
        assert!(!dir.path().join("state/settings.json.tmp").exists());
        assert_eq!(Settings::load(&state).unwrap(), s);
        // A second save replaces the first.
        s.enabled.insert("example-hello".into(), false);
        s.save(&state).unwrap();
        assert_eq!(Settings::load(&state).unwrap(), s);
        assert_eq!(s.version_for(&fp(10)), Some("1.1.8.2"));
        assert_eq!(s.version_for(&fp(11)), None);
    }

    #[test]
    fn settings_partial_file_uses_defaults_and_bad_file_errors() {
        let dir = tempfile::tempdir().unwrap();
        let state = StateDir::at(dir.path().to_path_buf());
        std::fs::write(state.settings(), r#"{"enabled": {"a-b": true}}"#).unwrap();
        let s = Settings::load(&state).unwrap();
        assert_eq!(s.enabled.get("a-b"), Some(&true));
        assert!(s.versions.is_empty());
        std::fs::write(state.settings(), "{ nope").unwrap();
        assert!(matches!(
            Settings::load(&state),
            Err(SettingsError::BadJson(_))
        ));
    }

    #[test]
    fn old_settings_without_sources_load() {
        let dir = tempfile::tempdir().unwrap();
        let state = StateDir::at(dir.path().to_path_buf());
        std::fs::write(
            state.settings(),
            r#"{"install_dir": null, "exe_path": null, "enabled": {"a-b": true}, "forced": {}, "versions": []}"#,
        )
        .unwrap();
        let s = Settings::load(&state).unwrap();
        assert!(s.sources.is_empty());
        assert!(!s.notice_accepted);
        assert_eq!(s.enabled.get("a-b"), Some(&true));
    }

    #[test]
    fn a_named_version_is_bound_to_the_fingerprint_and_replaces_its_old_name() {
        let mut s = Settings::default();
        s.name_version(&fp(10), " 1.1.8.2 ").unwrap();
        s.name_version(&fp(11), "1.1.9.0").unwrap();
        s.name_version(&fp(10), "1.1.8.3").unwrap();
        assert_eq!(s.versions.len(), 2);
        assert_eq!(s.version_for(&fp(10)), Some("1.1.8.3"));
        assert_eq!(s.version_for(&fp(11)), Some("1.1.9.0"));
        assert!(s.name_version(&fp(10), "  ").is_err());
    }

    #[test]
    fn version_lookup_and_detection_ignore_file_name_case() {
        let dir = tempfile::tempdir().unwrap();
        let state = StateDir::at(dir.path().to_path_buf());
        let mut lower = fp(10);
        lower.exe.name = "wonderdraft.exe".into();
        lower.pck.name = "wonderdraft.pck".into();
        let mut s = Settings::default();
        s.name_version(&lower, "1.1.8.2").unwrap();
        assert_eq!(s.version_for(&fp(10)), Some("1.1.8.2"));

        std::fs::write(
            state.last_run(),
            serde_json::to_vec(&serde_json::json!({
                "format": 1, "time": 5, "plan_matched": false, "fingerprint": lower,
                "version_setting": {"key": "global.VERSION", "value": "1.1.9.0"},
            }))
            .unwrap(),
        )
        .unwrap();
        assert!(s.detect_version(&state, &fp(10)));
        assert_eq!(
            s.versions.len(),
            1,
            "the old name for this install is replaced"
        );
        assert_eq!(s.version_for(&fp(10)), Some("1.1.9.0"));
    }

    #[test]
    fn a_detected_version_with_spaces_is_not_rewritten_every_time() {
        let dir = tempfile::tempdir().unwrap();
        let state = StateDir::at(dir.path().to_path_buf());
        std::fs::write(
            state.last_run(),
            serde_json::to_vec(&serde_json::json!({
                "format": 1, "time": 5, "plan_matched": false, "fingerprint": fp(10),
                "version_setting": {"key": "global.VERSION", "value": " 1.1.8.2
            "},
            }))
            .unwrap(),
        )
        .unwrap();
        let mut s = Settings::default();
        assert!(s.detect_version(&state, &fp(10)));
        assert_eq!(s.version_for(&fp(10)), Some("1.1.8.2"));
        assert!(!s.detect_version(&state, &fp(10)), "nothing changed");
    }
}

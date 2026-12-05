//! `last_run.json`, written by the loader (spec §6). The manager only reads it.

use crate::fingerprint::Fingerprint;
use crate::state::StateDir;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionSetting {
    pub key: String,
    pub value: String,
}

/// `outcome` is the loader's own text (`started`, `forced`,
/// `skipped: entry not found`, ...), kept as a string on purpose.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunMod {
    pub id: String,
    pub outcome: String,
    #[serde(default)]
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LastRun {
    pub format: u32,
    pub time: i64,
    #[serde(default)]
    pub fingerprint: Option<Fingerprint>,
    pub plan_matched: bool,
    #[serde(default)]
    pub version_setting: Option<VersionSetting>,
    #[serde(default)]
    pub mods: Vec<RunMod>,
}

impl LastRun {
    pub fn version_setting_for(&self, fingerprint: &Fingerprint) -> Option<&VersionSetting> {
        if self
            .fingerprint
            .as_ref()
            .is_some_and(|seen| seen.same_install(fingerprint))
        {
            self.version_setting.as_ref()
        } else {
            None
        }
    }
}

/// `None` when the file is missing or cannot be parsed (the loader may not
/// have run yet, or the file may be half-written).
pub fn read(state: &StateDir) -> Option<LastRun> {
    let bytes = std::fs::read(state.last_run()).ok()?;
    serde_json::from_slice(&bytes).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> (tempfile::TempDir, StateDir) {
        let dir = tempfile::tempdir().unwrap();
        let state = StateDir::at(dir.path().to_path_buf());
        (dir, state)
    }

    #[test]
    fn reads_loader_output() {
        let (_d, state) = state();
        let text = r#"{"format":1,"time":1700000000,
          "fingerprint":{"exe":{"name":"Wonderdraft.exe","size":1,"mtime":2},
                         "pck":{"name":"Wonderdraft.pck","size":-1,"mtime":-1}},
          "plan_matched":true,
          "version_setting":{"key":"application/config/version","value":"1.1.8.2"},
          "mods":[{"id":"example-hello","outcome":"started","detail":""},
                  {"id":"x-y","outcome":"skipped: changed since plan","detail":"hash differs"}]}"#;
        std::fs::write(state.last_run(), text).unwrap();
        let run = read(&state).unwrap();
        assert!(run.plan_matched);
        let fingerprint = run.fingerprint.as_ref().unwrap();
        assert_eq!(
            run.version_setting_for(fingerprint).unwrap().value,
            "1.1.8.2"
        );
        let mut updated = fingerprint.clone();
        updated.exe.mtime += 1;
        assert!(run.version_setting_for(&updated).is_none());
        assert_eq!(run.mods.len(), 2);
        assert_eq!(run.mods[1].outcome, "skipped: changed since plan");
        assert_eq!(run.fingerprint.unwrap().pck.size, -1);
    }

    #[test]
    fn reads_the_missing_plan_case() {
        let (_d, state) = state();
        std::fs::write(
            state.last_run(),
            r#"{"format":1,"time":5,"fingerprint":{"exe":{"name":"a","size":1,"mtime":1},"pck":{"name":"b","size":1,"mtime":1}},"plan_matched":false,"version_setting":null,"mods":[]}"#,
        )
        .unwrap();
        let run = read(&state).unwrap();
        assert!(!run.plan_matched);
        assert!(run.mods.is_empty());
        assert!(run.version_setting.is_none());
    }

    #[test]
    fn missing_or_bad_file_is_none() {
        let (_d, state) = state();
        assert!(read(&state).is_none());
        std::fs::write(state.last_run(), "{ half").unwrap();
        assert!(read(&state).is_none());
    }

    #[test]
    fn version_setting_matches_file_names_case_insensitively() {
        let (_d, state) = state();
        std::fs::write(
            state.last_run(),
            r#"{"format":1,"time":5,
              "fingerprint":{"exe":{"name":"wonderdraft.exe","size":1,"mtime":2},
                             "pck":{"name":"wonderdraft.pck","size":3,"mtime":4}},
              "plan_matched":false,
              "version_setting":{"key":"global.VERSION","value":"1.1.8.2"},"mods":[]}"#,
        )
        .unwrap();
        let run = read(&state).unwrap();
        let mut ours = run.fingerprint.clone().unwrap();
        ours.exe.name = "Wonderdraft.exe".into();
        ours.pck.name = "Wonderdraft.PCK".into();
        assert_eq!(run.version_setting_for(&ours).unwrap().value, "1.1.8.2");
        ours.pck.size += 1;
        assert!(run.version_setting_for(&ours).is_none());
    }
}

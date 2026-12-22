//! Mod scan and plan (spec §5, §6): what the manager lists and what it asks
//! the loader to start.

use crate::fingerprint::Fingerprint;
use crate::hash;
use crate::listing::{self, Blocklist};
use crate::manifest::{self, Manifest};
use crate::settings::{self, Settings};
use crate::state::StateDir;
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowStatus {
    /// Will start (version listed by the mod).
    Planned,
    /// Will start because the owner forced it for this exact version.
    Forced,
    /// Switched off (the default for a new mod).
    Off,
    /// Switched on, but the current version is not supported and not forced.
    Unsupported { version: String },
    /// Switched on, but the current fingerprint has no version name.
    UnknownVersion,
    /// The folder or its `mod.json` is bad; see `problem`.
    Broken,
    /// The community blocklist blocks this mod at this version; never planned.
    Blocked { reason: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModRow {
    pub id: String,
    pub manifest: Option<Manifest>,
    pub hash: Option<String>,
    pub problem: Option<String>,
    pub enabled: bool,
    pub status: RowStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlanMod {
    pub id: String,
    pub version: String,
    pub entry: String,
    pub hash: String,
    pub forced: bool,
}

/// `plan.json`, format 1 (read by `loader.gd`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Plan {
    pub format: u32,
    pub made_by: String,
    pub fingerprint: Fingerprint,
    pub wonderdraft_version: Option<String>,
    pub mods: Vec<PlanMod>,
}

#[derive(Debug, thiserror::Error)]
pub enum PlanError {
    #[error("cannot write plan.json: {0}")]
    Io(#[from] std::io::Error),
    #[error("cannot read the mods folder: {0}")]
    Scan(std::io::Error),
    #[error("cannot serialise the plan: {0}")]
    Json(#[from] serde_json::Error),
}

/// Every folder under `mods/`, sorted by id (the folder name). A missing
/// `mods/` is an empty list. Loose files are ignored. Any other error reading
/// `mods/` or one of its entries is returned, not swallowed, so an unreadable
/// folder never looks like "no mods". An entry whose metadata cannot be read
/// is listed as `Broken`, naming the error.
pub fn scan(
    state: &StateDir,
    settings: &Settings,
    current: &Fingerprint,
) -> std::io::Result<Vec<ModRow>> {
    let version = settings.version_for(current);
    let cache = listing::load_cache(state);
    let blocklist = cache.as_ref().and_then(|c| c.blocklist.as_ref());
    let mut rows = Vec::new();
    let entries = match std::fs::read_dir(state.mods()) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(rows),
        Err(e) => return Err(e),
    };
    for entry in entries {
        let entry = entry?;
        let id = entry.file_name().to_string_lossy().into_owned();
        let meta = match std::fs::symlink_metadata(entry.path()) {
            Ok(meta) => meta,
            Err(e) => {
                let enabled = settings.enabled.get(&id).copied().unwrap_or(false);
                rows.push(ModRow {
                    id,
                    manifest: None,
                    hash: None,
                    problem: Some(format!("cannot read the mod folder: {e}")),
                    enabled,
                    status: RowStatus::Broken,
                });
                continue;
            }
        };
        let linked = hash::is_link(&meta);
        if !meta.is_dir() && !linked {
            continue;
        }
        rows.push(row_for(
            &id,
            &entry.path(),
            linked,
            settings,
            version,
            blocklist,
        ));
    }
    rows.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(rows)
}

fn row_for(
    id: &str,
    dir: &Path,
    linked: bool,
    settings: &Settings,
    version: Option<&str>,
    blocklist: Option<&Blocklist>,
) -> ModRow {
    let enabled = settings.enabled.get(id).copied().unwrap_or(false);
    let broken = |problem: String| ModRow {
        id: id.to_string(),
        manifest: None,
        hash: None,
        problem: Some(problem),
        enabled,
        status: RowStatus::Broken,
    };
    if linked {
        return broken("the mod folder is a link".to_string());
    }
    let manifest = match manifest::load(dir) {
        Ok(m) => m,
        Err(e) => return broken(e.to_string()),
    };
    let hash = match hash::mod_hash(dir) {
        Ok(h) => h,
        Err(e) => return broken(e.to_string()),
    };
    let blocked = blocklist.and_then(|list| {
        // Hash the files again (without version-control metadata) only when
        // some entry lists hashes. A folder that can't be hashed this way
        // matches by name only.
        let files = listing::has_hashes(list)
            .then(|| hash::package_hash(dir).ok())
            .flatten();
        listing::blocked_by(
            list,
            id,
            settings.sources.get(id),
            &manifest.version,
            files.as_deref(),
        )
    });
    let status = if let Some(entry) = blocked {
        RowStatus::Blocked {
            reason: entry.reason.clone(),
        }
    } else if !enabled {
        RowStatus::Off
    } else {
        match version {
            None => RowStatus::UnknownVersion,
            Some(v) if manifest.supported_wonderdraft.iter().any(|s| s == v) => RowStatus::Planned,
            Some(v) if settings.forced.get(id).map(String::as_str) == Some(v) => RowStatus::Forced,
            Some(v) => RowStatus::Unsupported {
                version: v.to_string(),
            },
        }
    };
    ModRow {
        id: id.to_string(),
        manifest: Some(manifest),
        hash: Some(hash),
        problem: None,
        enabled,
        status,
    }
}

/// The plan for the current install: every `Planned` or `Forced` row. With no
/// version name for `current` no row can be either, so the plan has no mods.
/// A `mods/` folder that cannot be read is an error, not an empty plan.
pub fn build(
    state: &StateDir,
    settings: &Settings,
    current: &Fingerprint,
) -> Result<Plan, PlanError> {
    let prefix = state.state_string();
    let mods = scan(state, settings, current)
        .map_err(PlanError::Scan)?
        .into_iter()
        .filter_map(|row| {
            let forced = match row.status {
                RowStatus::Planned => false,
                RowStatus::Forced => true,
                _ => return None,
            };
            let (manifest, hash) = (row.manifest?, row.hash?);
            Some(PlanMod {
                entry: format!("{prefix}/mods/{}/{}", row.id, manifest.entry),
                id: row.id,
                version: manifest.version,
                hash,
                forced,
            })
        })
        .collect();
    Ok(Plan {
        format: 1,
        made_by: format!("cartouche {}", env!("CARGO_PKG_VERSION")),
        fingerprint: current.clone(),
        wonderdraft_version: settings.version_for(current).map(str::to_string),
        mods,
    })
}

/// An installed mod the cached blocklist blocks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockedMod {
    pub id: String,
    /// The manifest's name (the id when the manifest can't be read).
    pub name: String,
    pub reason: String,
}

/// Rows for the blocklist only: a fingerprint no settings name, since a
/// block doesn't depend on Wonderdraft's version.
fn blocked_rows(state: &StateDir, settings: &Settings) -> std::io::Result<Vec<BlockedMod>> {
    let none = crate::fingerprint::Stamp {
        name: String::new(),
        size: -2,
        mtime: -2,
    };
    let current = Fingerprint {
        exe: none.clone(),
        pck: none,
    };
    Ok(scan(state, settings, &current)?
        .into_iter()
        .filter_map(|row| match row.status {
            RowStatus::Blocked { reason } => Some(BlockedMod {
                name: row.manifest.map_or_else(|| row.id.clone(), |m| m.name),
                id: row.id,
                reason,
            }),
            _ => None,
        })
        .collect())
}

/// Sets `enabled[id] = false` and drops `forced[id]` for every mod the cached
/// blocklist blocks; deletes nothing and saves nothing. Returns every blocked
/// installed mod, whether or not it was on.
pub fn switch_off_blocked(
    state: &StateDir,
    settings: &mut Settings,
) -> std::io::Result<Vec<BlockedMod>> {
    let blocked = blocked_rows(state, settings)?;
    for m in &blocked {
        if settings.enabled.get(&m.id).copied().unwrap_or(false) {
            settings.enabled.insert(m.id.clone(), false);
        }
        settings.forced.remove(&m.id);
    }
    Ok(blocked)
}

/// A companion program removed because the community list blocks it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockedCompanion {
    /// The mod id the companion belongs to.
    pub id: String,
    pub reason: String,
}

/// What `remove_blocked_companions` did: the companions removed (their
/// records dropped), and those it could not remove, with why (still
/// recorded, so the next overview tries again).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct BlockedRemoval {
    pub removed: Vec<BlockedCompanion>,
    /// Mod id and the error.
    pub failed: Vec<(String, String)>,
}

/// Removes every companion the cached blocklist blocks: by its recorded
/// hash, or because its mod is blocked by name (the mod's source and
/// installed version, as `blocked_by`). Deletes the folder under `root` and
/// the settings record; saves nothing. One that cannot be removed stays
/// recorded and does not stop the others.
pub fn remove_blocked_companions(
    state: &StateDir,
    settings: &mut Settings,
    root: &Path,
) -> BlockedRemoval {
    remove_blocked_companions_with(state, settings, root, crate::companion::remove)
}

/// `remove_blocked_companions` with the folder removal injected.
fn remove_blocked_companions_with(
    state: &StateDir,
    settings: &mut Settings,
    root: &Path,
    remove: impl Fn(&Path, &str) -> std::io::Result<bool>,
) -> BlockedRemoval {
    let mut done = BlockedRemoval::default();
    let Some(list) = listing::load_cache(state).and_then(|c| c.blocklist) else {
        return done;
    };
    for (id, companion) in settings.companions.clone() {
        let dir = state.mods().join(&id);
        let version = manifest::load(&dir).ok().map(|m| m.version);
        let files = listing::has_hashes(&list)
            .then(|| hash::package_hash(&dir).ok())
            .flatten();
        let entry = listing::companion_blocked(&list, &companion.sha256).or_else(|| {
            version.as_deref().and_then(|v| {
                listing::blocked_by(&list, &id, settings.sources.get(&id), v, files.as_deref())
            })
        });
        let Some(entry) = entry else { continue };
        let reason = entry.reason.clone();
        match remove(root, &id) {
            Ok(_) => {
                settings.companions.remove(&id);
                done.removed.push(BlockedCompanion { id, reason });
            }
            Err(e) => done.failed.push((id, e.to_string())),
        }
    }
    done
}

/// Refuses a mod the community list blocks at its installed version.
pub fn refuse_blocked(state: &StateDir, settings: &Settings, id: &str) -> Result<(), String> {
    let blocked =
        blocked_rows(state, settings).map_err(|e| format!("Cannot read the mods folder: {e}"))?;
    match blocked.into_iter().find(|m| m.id == id) {
        Some(m) => Err(format!(
            "{} was removed from the community list: {}",
            m.name, m.reason
        )),
        None => Ok(()),
    }
}

/// Written to a temporary file, then renamed over `plan.json`.
pub fn write(state: &StateDir, plan: &Plan) -> Result<(), PlanError> {
    let text = serde_json::to_vec_pretty(plan)?;
    settings::write_atomic(&state.plan(), &text)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fingerprint::Stamp;
    use crate::settings::KnownVersion;
    use std::fs;

    fn fp() -> Fingerprint {
        let stamp = |name: &str| Stamp {
            name: name.into(),
            size: 7,
            mtime: 1700000000,
        };
        Fingerprint {
            exe: stamp("Wonderdraft.exe"),
            pck: stamp("Wonderdraft.pck"),
        }
    }

    fn manifest_json(id: &str, supported: &str) -> String {
        format!(
            r#"{{"id":"{id}","name":"Mod {id}","version":"0.1.0","entry":"main.gd","supported_wonderdraft":[{supported}]}}"#
        )
    }

    fn add_mod(state: &StateDir, id: &str, supported: &str) {
        let dir = state.mods().join(id);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("mod.json"), manifest_json(id, supported)).unwrap();
        fs::write(dir.join("main.gd"), "extends Node\n").unwrap();
    }

    fn setup(version: Option<&str>, on: &[&str]) -> (tempfile::TempDir, StateDir, Settings) {
        let tmp = tempfile::tempdir().unwrap();
        let state = StateDir::at(tmp.path().join("state"));
        let mut settings = Settings::default();
        if let Some(v) = version {
            settings.versions.push(KnownVersion {
                fingerprint: fp(),
                version: v.into(),
            });
        }
        for id in on {
            settings.enabled.insert((*id).into(), true);
        }
        (tmp, state, settings)
    }

    #[test]
    fn plans_supported_enabled_mod() {
        let (_t, state, settings) = setup(Some("1.1.8.2"), &["example-hello"]);
        add_mod(&state, "example-hello", r#""1.1.8.2""#);
        let plan = build(&state, &settings, &fp()).unwrap();
        assert_eq!(plan.mods.len(), 1);
        let m = &plan.mods[0];
        assert_eq!(m.id, "example-hello");
        assert!(!m.forced);
        assert_eq!(
            m.entry,
            format!("{}/mods/example-hello/main.gd", state.state_string())
        );
        assert!(m.hash.starts_with("sha256:"));
        assert_eq!(plan.wonderdraft_version.as_deref(), Some("1.1.8.2"));
    }

    #[test]
    fn skips_disabled() {
        let (_t, state, settings) = setup(Some("1.1.8.2"), &[]);
        add_mod(&state, "example-hello", r#""1.1.8.2""#);
        assert!(build(&state, &settings, &fp()).unwrap().mods.is_empty());
        let rows = scan(&state, &settings, &fp()).unwrap();
        assert_eq!(rows[0].status, RowStatus::Off);
        let mut off = settings.clone();
        off.enabled.insert("example-hello".into(), false);
        assert!(build(&state, &off, &fp()).unwrap().mods.is_empty());
    }

    #[test]
    fn skips_unsupported_version() {
        let (_t, state, settings) = setup(Some("1.1.9.0"), &["example-hello"]);
        add_mod(&state, "example-hello", r#""1.1.8.2""#);
        assert!(build(&state, &settings, &fp()).unwrap().mods.is_empty());
        assert_eq!(
            scan(&state, &settings, &fp()).unwrap()[0].status,
            RowStatus::Unsupported {
                version: "1.1.9.0".into()
            }
        );
    }

    #[test]
    fn forced_only_for_its_version() {
        let (_t, state, mut settings) = setup(Some("1.1.9.1"), &["example-hello"]);
        add_mod(&state, "example-hello", r#""1.1.8.2""#);
        settings
            .forced
            .insert("example-hello".into(), "1.1.9.0".into());
        assert!(build(&state, &settings, &fp()).unwrap().mods.is_empty());
        settings
            .forced
            .insert("example-hello".into(), "1.1.9.1".into());
        let plan = build(&state, &settings, &fp()).unwrap();
        assert_eq!(plan.mods.len(), 1);
        assert!(plan.mods[0].forced);
        assert_eq!(
            scan(&state, &settings, &fp()).unwrap()[0].status,
            RowStatus::Forced
        );
    }

    #[test]
    fn unknown_version_plans_nothing() {
        let (_t, state, mut settings) = setup(None, &["example-hello"]);
        add_mod(&state, "example-hello", r#""1.1.8.2""#);
        settings
            .forced
            .insert("example-hello".into(), "1.1.8.2".into());
        let plan = build(&state, &settings, &fp()).unwrap();
        assert!(plan.mods.is_empty());
        assert_eq!(plan.wonderdraft_version, None);
        assert_eq!(
            scan(&state, &settings, &fp()).unwrap()[0].status,
            RowStatus::UnknownVersion
        );
    }

    #[test]
    fn new_mod_defaults_off() {
        let (_t, state, settings) = setup(Some("1.1.8.2"), &[]);
        add_mod(&state, "brand-new", r#""1.1.8.2""#);
        let rows = scan(&state, &settings, &fp()).unwrap();
        assert!(!rows[0].enabled);
        assert_eq!(rows[0].status, RowStatus::Off);
        assert!(build(&state, &settings, &fp()).unwrap().mods.is_empty());
    }

    // The junction is made with `cmd /c mklink /J`: Windows only.
    #[cfg(windows)]
    #[test]
    fn broken_mods_listed_not_planned() {
        let (_t, state, settings) = setup(
            Some("1.1.8.2"),
            &["good-mod", "no-json", "bad-json", "wrong-id", "has-link"],
        );
        add_mod(&state, "good-mod", r#""1.1.8.2""#);
        // No mod.json.
        fs::create_dir_all(state.mods().join("no-json")).unwrap();
        // Bad JSON.
        let dir = state.mods().join("bad-json");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("mod.json"), "{ nope").unwrap();
        // Id mismatch.
        add_mod(&state, "wrong-id", r#""1.1.8.2""#);
        fs::write(
            state.mods().join("wrong-id/mod.json"),
            manifest_json("other-id", r#""1.1.8.2""#),
        )
        .unwrap();
        // A junction inside an otherwise good mod.
        add_mod(&state, "has-link", r#""1.1.8.2""#);
        let target = tempfile::tempdir().unwrap();
        let link = state.mods().join("has-link").join("lnk");
        let out = std::process::Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .arg(&link)
            .arg(target.path())
            .output()
            .unwrap();
        assert!(out.status.success(), "mklink failed");

        let plan = build(&state, &settings, &fp()).unwrap();
        let rows = scan(&state, &settings, &fp()).unwrap();
        // Remove the junction itself before asserting, never the target's files.
        fs::remove_dir(&link).unwrap();

        assert_eq!(plan.mods.len(), 1);
        assert_eq!(plan.mods[0].id, "good-mod");
        let ids: Vec<&str> = rows.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(
            ids,
            ["bad-json", "good-mod", "has-link", "no-json", "wrong-id"]
        );
        for row in &rows {
            if row.id == "good-mod" {
                assert_eq!(row.status, RowStatus::Planned);
                assert!(row.problem.is_none());
            } else {
                assert_eq!(row.status, RowStatus::Broken, "{}", row.id);
                assert!(row.problem.as_deref().is_some_and(|p| !p.is_empty()));
                assert!(row.manifest.is_none() && row.hash.is_none());
            }
        }
        let link_row = rows.iter().find(|r| r.id == "has-link").unwrap();
        assert!(link_row.problem.as_ref().unwrap().contains("link"));
    }

    #[test]
    fn scan_without_mods_folder_is_empty() {
        let (_t, state, settings) = setup(Some("1.1.8.2"), &[]);
        assert!(scan(&state, &settings, &fp()).unwrap().is_empty());
    }

    #[test]
    fn scan_unreadable_mods_folder_is_an_error() {
        let (_t, state, settings) = setup(Some("1.1.8.2"), &[]);
        // `mods` is a file, so reading it as a folder fails (not NotFound).
        fs::create_dir_all(state.root()).unwrap();
        fs::write(state.mods(), "not a folder").unwrap();
        assert!(scan(&state, &settings, &fp()).is_err());
        assert!(matches!(
            build(&state, &settings, &fp()),
            Err(PlanError::Scan(_))
        ));
    }

    fn cache_blocking(state: &StateDir, id: &str) {
        cache_blocking_files(state, id, &[]);
    }

    fn cache_blocking_files(state: &StateDir, id: &str, hashes: &[String]) {
        use crate::listing::{save_cache, BlockEntry, Blocklist, ListCache, Versions, APP};
        let cache = ListCache {
            fetched: 1,
            list: None,
            blocklist: Some(Blocklist {
                format: 1,
                blocked: vec![BlockEntry {
                    app: APP.into(),
                    id: id.into(),
                    repo: "*".into(),
                    versions: Versions::All,
                    hashes: hashes.to_vec(),
                    reason: "Sent map files away.".into(),
                    date: "2026-12-20".into(),
                }],
            }),
            companions: None,
        };
        save_cache(state, &cache).unwrap();
    }

    /// Records a GitHub source, so a block by id applies (spec §12.3).
    fn from_github(settings: &mut Settings, id: &str) {
        settings.sources.insert(
            id.into(),
            crate::listing::ModSource::Listed {
                repo: format!("someone/{id}"),
            },
        );
    }

    fn add_companion(settings: &mut Settings, root: &Path, id: &str, sha: &str) {
        let dir = crate::companion::folder(root, id);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("tool.exe"), "x").unwrap();
        settings.companions.insert(
            id.into(),
            crate::settings::InstalledCompanion {
                version: "1.0".into(),
                sha256: sha.into(),
            },
        );
    }

    const HEX: &str = "1111111111111111111111111111111111111111111111111111111111111111";

    #[test]
    fn blocked_hash_removes_the_companion() {
        let (t, state, mut settings) = setup(None, &[]);
        let root = t.path().join("companions");
        add_companion(&mut settings, &root, "some-mod", &format!("sha256:{HEX}"));
        cache_blocking_files(&state, "other-id", &[format!("sha256:{HEX}")]);
        let gone = remove_blocked_companions(&state, &mut settings, &root).removed;
        assert_eq!(
            gone,
            [BlockedCompanion {
                id: "some-mod".into(),
                reason: "Sent map files away.".into()
            }]
        );
        assert!(settings.companions.is_empty());
        assert!(!root.join("some-mod").exists());
    }

    #[test]
    fn blocked_mod_removes_its_companion() {
        let (t, state, mut settings) = setup(None, &[]);
        let root = t.path().join("companions");
        add_mod(&state, "bad-mod", r#""1.1.8.2""#);
        from_github(&mut settings, "bad-mod");
        add_companion(&mut settings, &root, "bad-mod", &format!("sha256:{HEX}"));
        cache_blocking(&state, "bad-mod");
        let gone = remove_blocked_companions(&state, &mut settings, &root).removed;
        assert_eq!(gone.len(), 1);
        assert_eq!(gone[0].id, "bad-mod");
        assert!(settings.companions.is_empty());
        assert!(!root.join("bad-mod").exists());
    }

    #[test]
    fn a_failed_removal_does_not_stop_the_others() {
        let (t, state, mut settings) = setup(None, &[]);
        let root = t.path().join("companions");
        add_companion(&mut settings, &root, "a-mod", &format!("sha256:{HEX}"));
        add_companion(&mut settings, &root, "b-mod", &format!("sha256:{HEX}"));
        cache_blocking_files(&state, "other-id", &[format!("sha256:{HEX}")]);
        let first_fails = |root: &Path, id: &str| {
            if id == "a-mod" {
                Err(std::io::Error::other("in use"))
            } else {
                crate::companion::remove(root, id)
            }
        };
        let done = remove_blocked_companions_with(&state, &mut settings, &root, first_fails);
        assert_eq!(
            done.removed,
            [BlockedCompanion {
                id: "b-mod".into(),
                reason: "Sent map files away.".into()
            }]
        );
        assert_eq!(done.failed.len(), 1);
        assert_eq!(done.failed[0].0, "a-mod");
        assert!(done.failed[0].1.contains("in use"), "{:?}", done.failed);
        assert!(!root.join("b-mod").exists());
        assert!(root.join("a-mod").is_dir());
        let left: Vec<_> = settings.companions.keys().collect();
        assert_eq!(left, ["a-mod"]);
    }

    #[test]
    fn unblocked_companion_stays() {
        let (t, state, mut settings) = setup(None, &[]);
        let root = t.path().join("companions");
        add_mod(&state, "good-mod", r#""1.1.8.2""#);
        from_github(&mut settings, "good-mod");
        add_companion(&mut settings, &root, "good-mod", &format!("sha256:{HEX}"));
        // No cache at all, then a block on something else.
        assert_eq!(
            remove_blocked_companions(&state, &mut settings, &root),
            BlockedRemoval::default()
        );
        cache_blocking(&state, "bad-mod");
        assert_eq!(
            remove_blocked_companions(&state, &mut settings, &root),
            BlockedRemoval::default()
        );
        assert_eq!(settings.companions.len(), 1);
        assert!(root.join("good-mod").join("tool.exe").is_file());
    }

    #[test]
    fn plan_leaves_out_blocked_mod() {
        let (_t, state, mut settings) = setup(Some("1.1.8.2"), &["good-mod", "bad-mod"]);
        from_github(&mut settings, "bad-mod");
        add_mod(&state, "good-mod", r#""1.1.8.2""#);
        add_mod(&state, "bad-mod", r#""1.1.8.2""#);
        cache_blocking(&state, "bad-mod");
        let plan = build(&state, &settings, &fp()).unwrap();
        assert_eq!(plan.mods.len(), 1);
        assert_eq!(plan.mods[0].id, "good-mod");
        let rows = scan(&state, &settings, &fp()).unwrap();
        let bad = rows.iter().find(|r| r.id == "bad-mod").unwrap();
        assert_eq!(
            bad.status,
            RowStatus::Blocked {
                reason: "Sent map files away.".into()
            }
        );
        let good = rows.iter().find(|r| r.id == "good-mod").unwrap();
        assert_eq!(good.status, RowStatus::Planned);
    }

    #[test]
    fn forced_blocked_mod_is_not_planned() {
        let (_t, state, mut settings) = setup(Some("1.1.9.0"), &["bad-mod"]);
        add_mod(&state, "bad-mod", r#""1.1.8.2""#);
        from_github(&mut settings, "bad-mod");
        settings.forced.insert("bad-mod".into(), "1.1.9.0".into());
        assert_eq!(build(&state, &settings, &fp()).unwrap().mods.len(), 1);
        cache_blocking(&state, "bad-mod");
        assert!(build(&state, &settings, &fp()).unwrap().mods.is_empty());
        assert!(matches!(
            scan(&state, &settings, &fp()).unwrap()[0].status,
            RowStatus::Blocked { .. }
        ));
    }

    #[test]
    fn blocked_mods_are_switched_off_and_refused() {
        let (_t, state, mut settings) = setup(Some("1.1.9.0"), &["bad-mod", "good-mod"]);
        add_mod(&state, "bad-mod", r#""1.1.8.2""#);
        add_mod(&state, "good-mod", r#""1.1.8.2""#);
        from_github(&mut settings, "bad-mod");
        settings.forced.insert("bad-mod".into(), "1.1.9.0".into());
        assert!(switch_off_blocked(&state, &mut settings)
            .unwrap()
            .is_empty());
        assert!(refuse_blocked(&state, &settings, "bad-mod").is_ok());

        cache_blocking(&state, "bad-mod");
        let blocked = switch_off_blocked(&state, &mut settings).unwrap();
        assert_eq!(
            blocked,
            [BlockedMod {
                id: "bad-mod".into(),
                name: "Mod bad-mod".into(),
                reason: "Sent map files away.".into(),
            }]
        );
        assert_eq!(settings.enabled.get("bad-mod"), Some(&false));
        assert!(!settings.forced.contains_key("bad-mod"));
        assert_eq!(settings.enabled.get("good-mod"), Some(&true));
        assert_eq!(
            refuse_blocked(&state, &settings, "bad-mod").unwrap_err(),
            "Mod bad-mod was removed from the community list: Sent map files away."
        );
        assert!(refuse_blocked(&state, &settings, "good-mod").is_ok());
        assert!(refuse_blocked(&state, &settings, "missing").is_ok());
    }

    #[test]
    fn hand_installed_mod_is_blocked_only_by_its_files() {
        let (_t, state, mut settings) = setup(Some("1.1.8.2"), &["bad-mod"]);
        add_mod(&state, "bad-mod", r#""1.1.8.2""#);
        // No recorded source (a local ZIP, a clone): the id alone doesn't block.
        cache_blocking(&state, "bad-mod");
        assert_eq!(build(&state, &settings, &fp()).unwrap().mods.len(), 1);
        assert_eq!(
            scan(&state, &settings, &fp()).unwrap()[0].status,
            RowStatus::Planned
        );
        assert!(switch_off_blocked(&state, &mut settings)
            .unwrap()
            .is_empty());
        assert!(refuse_blocked(&state, &settings, "bad-mod").is_ok());
        let other = "sha256:2222222222222222222222222222222222222222222222222222222222222222";
        cache_blocking_files(&state, "bad-mod", &[other.into()]);
        assert_eq!(build(&state, &settings, &fp()).unwrap().mods.len(), 1);

        // Its exact files are blocked, under any id.
        let files = hash::package_hash(&state.mods().join("bad-mod")).unwrap();
        cache_blocking_files(&state, "another-id", &[files]);
        assert!(build(&state, &settings, &fp()).unwrap().mods.is_empty());
        assert_eq!(
            scan(&state, &settings, &fp()).unwrap()[0].status,
            RowStatus::Blocked {
                reason: "Sent map files away.".into()
            }
        );
        assert_eq!(switch_off_blocked(&state, &mut settings).unwrap().len(), 1);
        assert_eq!(settings.enabled.get("bad-mod"), Some(&false));
        assert_eq!(
            refuse_blocked(&state, &settings, "bad-mod").unwrap_err(),
            "Mod bad-mod was removed from the community list: Sent map files away."
        );
    }

    #[test]
    fn package_hash_leaves_out_version_control_metadata() {
        // A git clone of a blocked release is still caught.
        let (_t, state, settings) = setup(Some("1.1.8.2"), &["bad-mod"]);
        add_mod(&state, "bad-mod", r#""1.1.8.2""#);
        let files = hash::package_hash(&state.mods().join("bad-mod")).unwrap();
        let git = state.mods().join("bad-mod").join(".git");
        fs::create_dir_all(&git).unwrap();
        fs::write(
            git.join("HEAD"),
            "ref: refs/heads/main
",
        )
        .unwrap();
        cache_blocking_files(&state, "another-id", &[files]);
        assert!(build(&state, &settings, &fp()).unwrap().mods.is_empty());
    }

    #[test]
    fn no_cache_blocks_nothing() {
        let (_t, state, settings) = setup(Some("1.1.8.2"), &["bad-mod"]);
        add_mod(&state, "bad-mod", r#""1.1.8.2""#);
        assert_eq!(build(&state, &settings, &fp()).unwrap().mods.len(), 1);
        // A cache with no blocklist blocks nothing either.
        crate::listing::save_cache(
            &state,
            &crate::listing::ListCache {
                fetched: 1,
                list: None,
                blocklist: None,
                companions: None,
            },
        )
        .unwrap();
        assert_eq!(build(&state, &settings, &fp()).unwrap().mods.len(), 1);
    }

    #[test]
    fn plan_json_shape() {
        let (_t, state, settings) = setup(Some("1.1.8.2"), &["example-hello"]);
        add_mod(&state, "example-hello", r#""1.1.8.2""#);
        let plan = build(&state, &settings, &fp()).unwrap();
        write(&state, &plan).unwrap();
        assert!(!fs::read_dir(state.root()).unwrap().any(|e| e
            .unwrap()
            .path()
            .extension()
            .is_some_and(|x| x == "tmp")));
        let v: serde_json::Value =
            serde_json::from_slice(&fs::read(state.plan()).unwrap()).unwrap();
        let obj = v.as_object().unwrap();
        let mut keys: Vec<&str> = obj.keys().map(String::as_str).collect();
        keys.sort();
        assert_eq!(
            keys,
            [
                "fingerprint",
                "format",
                "made_by",
                "mods",
                "wonderdraft_version"
            ]
        );
        assert_eq!(v["format"], 1);
        assert_eq!(
            v["made_by"],
            format!("cartouche {}", env!("CARGO_PKG_VERSION"))
        );
        assert_eq!(v["wonderdraft_version"], "1.1.8.2");
        assert_eq!(
            v["fingerprint"],
            serde_json::json!({
                "exe": {"name": "Wonderdraft.exe", "size": 7, "mtime": 1700000000},
                "pck": {"name": "Wonderdraft.pck", "size": 7, "mtime": 1700000000},
            })
        );
        let m = v["mods"][0].as_object().unwrap();
        let mut keys: Vec<&str> = m.keys().map(String::as_str).collect();
        keys.sort();
        assert_eq!(keys, ["entry", "forced", "hash", "id", "version"]);
        assert_eq!(m["forced"], false);
        assert_eq!(m["version"], "0.1.0");
        // No version name: `wonderdraft_version` is null, not absent.
        let none = build(&state, &Settings::default(), &fp()).unwrap();
        let v = serde_json::to_value(&none).unwrap();
        assert!(v["wonderdraft_version"].is_null());
        assert_eq!(v["mods"], serde_json::json!([]));
    }
}

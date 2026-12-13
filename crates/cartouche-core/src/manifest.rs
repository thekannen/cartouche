//! `mod.json` (spec §4).

use serde::Deserialize;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Manifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub entry: String,
    pub supported_wonderdraft: Vec<String>,
    /// Optional: the app the mod is for. Only `wonderdraft` (any case) is
    /// accepted; a mod without it is a Wonderdraft mod.
    #[serde(default)]
    pub app: Option<String>,
    /// Optional: the mod's GitHub repository, as `owner/name`. The manager
    /// links to it; a mod installed from GitHub links to its source anyway.
    #[serde(default)]
    pub repo: Option<String>,
    /// Optional: an `https://` page with the mod's documentation.
    #[serde(default)]
    pub docs: Option<String>,
    /// Optional: a PNG inside the mod's folder, shown in the manager and in
    /// Wonderdraft. Its path follows `entry`'s rules; the file itself is
    /// read only by `icon_bytes`, and a problem with it is a warning.
    #[serde(default)]
    pub icon: Option<String>,
    /// Optional: the systems the mod runs on (`windows`, `macos`, `linux`).
    /// None means every system (`platform`).
    #[serde(default)]
    pub platforms: Option<Vec<String>>,
}

/// The largest icon file read (256 KB).
pub const ICON_MAX_BYTES: u64 = 262_144;
const PNG_SIGNATURE: &[u8] = &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ManifestError {
    #[error("mod.json is missing")]
    Missing,
    #[error("mod.json is not valid: {0}")]
    BadJson(String),
    #[error("folder name {folder:?} does not match id {id:?}")]
    IdMismatch { folder: String, id: String },
    #[error("id must match ^[a-z0-9][a-z0-9-]{{1,39}}$")]
    BadId,
    #[error("name must be 1 to 80 characters")]
    BadName,
    #[error("version must not be empty")]
    BadVersion,
    #[error("bad entry: {0}")]
    BadEntry(String),
    #[error("entry file not found")]
    EntryNotFound,
    #[error("repo must be a GitHub owner/name, such as someone/my-mod")]
    BadRepo,
    #[error("docs must be an https:// address without credentials")]
    BadDocs,
    #[error("this mod is for {0:?}: Cartouche runs Wonderdraft mods")]
    OtherApp(String),
    #[error("bad icon: {0}")]
    BadIcon(String),
    #[error("{0}")]
    BadPlatforms(String),
    #[error("non-ASCII path in mod folder: {0}")]
    NonAsciiPath(String),
    #[error("cannot read mod folder: {0}")]
    Io(String),
}

/// Reads and checks `<mod_dir>/mod.json` (spec §4's table), then checks that
/// the entry file exists and every path in the folder is ASCII.
pub fn load(mod_dir: &Path) -> Result<Manifest, ManifestError> {
    let manifest = read(mod_dir)?;
    if !valid_id(&manifest.id) {
        return Err(ManifestError::BadId);
    }
    if let Some(folder) = folder_mismatch(mod_dir, &manifest) {
        return Err(ManifestError::IdMismatch {
            folder,
            id: manifest.id,
        });
    }
    checked(mod_dir, manifest, false)
}

/// `cartouche validate`: what `load` checks, except that the folder may have
/// any name (a checkout; see `folder_mismatch`) and version-control
/// metadata is skipped.
pub fn check_package(mod_dir: &Path) -> Result<Manifest, ManifestError> {
    let manifest = read(mod_dir)?;
    if !valid_id(&manifest.id) {
        return Err(ManifestError::BadId);
    }
    checked(mod_dir, manifest, true)
}

/// The folder's name, when it is not the manifest's id.
pub fn folder_mismatch(mod_dir: &Path, manifest: &Manifest) -> Option<String> {
    let folder = mod_dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    (folder != manifest.id).then_some(folder)
}

fn checked(mod_dir: &Path, manifest: Manifest, skip_vcs: bool) -> Result<Manifest, ManifestError> {
    let name_len = manifest.name.chars().count();
    if !(1..=80).contains(&name_len) {
        return Err(ManifestError::BadName);
    }
    if manifest.version.is_empty() {
        return Err(ManifestError::BadVersion);
    }
    if let Some(app) = &manifest.app {
        if !app.eq_ignore_ascii_case("wonderdraft") {
            return Err(ManifestError::OtherApp(app.clone()));
        }
    }
    if manifest
        .repo
        .as_deref()
        .is_some_and(|r| !crate::listing::valid_repo(r))
    {
        return Err(ManifestError::BadRepo);
    }
    if manifest
        .docs
        .as_deref()
        .is_some_and(|d| crate::net::https_url(d).is_err() || d.trim() != d)
    {
        return Err(ManifestError::BadDocs);
    }
    if let Some(icon) = &manifest.icon {
        check_rel_path(icon, ".png").map_err(ManifestError::BadIcon)?;
    }
    if let Some(problem) = manifest
        .platforms
        .as_deref()
        .and_then(crate::platform::problem)
    {
        return Err(ManifestError::BadPlatforms(problem));
    }
    check_rel_path(&manifest.entry, ".gd").map_err(ManifestError::BadEntry)?;
    if !mod_dir.join(&manifest.entry).is_file() {
        return Err(ManifestError::EntryNotFound);
    }
    check_ascii(mod_dir, "", skip_vcs)?;
    Ok(manifest)
}

pub(crate) fn read(mod_dir: &Path) -> Result<Manifest, ManifestError> {
    let text = match std::fs::read(mod_dir.join("mod.json")) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(ManifestError::Missing),
        Err(e) => return Err(ManifestError::BadJson(e.to_string())),
    };
    serde_json::from_slice(&text).map_err(|e| ManifestError::BadJson(e.to_string()))
}

/// `^[a-z0-9][a-z0-9-]{1,39}$`, by hand (2 to 40 characters).
pub(crate) fn valid_id(id: &str) -> bool {
    let bytes = id.as_bytes();
    (2..=40).contains(&bytes.len())
        && (bytes[0].is_ascii_lowercase() || bytes[0].is_ascii_digit())
        && bytes[1..]
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
}

/// The mod's icon file: `Ok(None)` when it declares none, else its bytes,
/// or a one-line problem (missing, over `ICON_MAX_BYTES`, not a PNG). A
/// problem is a warning: the mod runs without an icon.
pub fn icon_bytes(mod_dir: &Path, manifest: &Manifest) -> Result<Option<Vec<u8>>, String> {
    use std::io::Read;
    let Some(icon) = manifest.icon.as_deref() else {
        return Ok(None);
    };
    let path = mod_dir.join(icon);
    let meta = std::fs::metadata(&path).map_err(|_| format!("icon {icon} not found"))?;
    if !meta.is_file() {
        return Err(format!("icon {icon} not found"));
    }
    let too_big = || format!("icon {icon} is larger than 256 KB");
    if meta.len() > ICON_MAX_BYTES {
        return Err(too_big());
    }
    let mut bytes = Vec::new();
    std::fs::File::open(&path)
        .and_then(|f| f.take(ICON_MAX_BYTES + 1).read_to_end(&mut bytes))
        .map_err(|e| format!("icon {icon} cannot be read: {e}"))?;
    if bytes.len() as u64 > ICON_MAX_BYTES {
        return Err(too_big());
    }
    if !bytes.starts_with(PNG_SIGNATURE) {
        return Err(format!("icon {icon} is not a PNG"));
    }
    Ok(Some(bytes))
}

/// Relative, `/` separators, ends with `ext`, no `..`, no drive, no leading
/// slash: the rules for `entry` (`.gd`) and `icon` (`.png`).
fn check_rel_path(entry: &str, ext: &str) -> Result<(), String> {
    let bad = |why: &str| Err(format!("{entry:?}: {why}"));
    if entry.is_empty() {
        return bad("empty");
    }
    if entry.contains('\\') {
        return bad("backslash");
    }
    if entry.starts_with('/') {
        return bad("leading slash");
    }
    if entry.contains(':') {
        return bad("drive or colon");
    }
    if !entry.ends_with(ext) {
        return bad(&format!("not a {ext} file"));
    }
    for segment in entry.split('/') {
        if segment.is_empty() {
            return bad("empty path segment");
        }
        if segment == ".." || segment == "." {
            return bad("dot segment");
        }
    }
    Ok(())
}

/// Every path in the folder must be ASCII (spec §4). Links are not followed;
/// the hash step reports them.
fn check_ascii(root: &Path, rel: &str, skip_vcs: bool) -> Result<(), ManifestError> {
    let folder = if rel.is_empty() {
        root.to_path_buf()
    } else {
        root.join(rel)
    };
    let entries = std::fs::read_dir(&folder).map_err(|e| ManifestError::Io(e.to_string()))?;
    for entry in entries {
        let entry = entry.map_err(|e| ManifestError::Io(e.to_string()))?;
        let name = entry.file_name();
        if skip_vcs && crate::hash::is_vcs_metadata(&name) {
            continue;
        }
        let shown = name.to_string_lossy();
        let child = if rel.is_empty() {
            shown.to_string()
        } else {
            format!("{rel}/{shown}")
        };
        if name.to_str().is_none_or(|n| !n.is_ascii()) {
            return Err(ManifestError::NonAsciiPath(child));
        }
        // file_type() does not follow links, so a link is never walked.
        let kind = entry
            .file_type()
            .map_err(|e| ManifestError::Io(e.to_string()))?;
        if kind.is_dir() {
            check_ascii(root, &child, skip_vcs)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const EXAMPLE: &str = r#"{
  "id": "example-hello",
  "name": "Example: hello",
  "version": "0.1.0",
  "entry": "main.gd",
  "supported_wonderdraft": ["1.1.8.2"]
}"#;

    /// A mod folder named `folder` holding `json` as mod.json and main.gd.
    fn make(folder: &str, json: &str) -> (tempfile::TempDir, std::path::PathBuf) {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join(folder);
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("mod.json"), json).unwrap();
        fs::write(dir.join("main.gd"), "extends Node\n").unwrap();
        (root, dir)
    }

    fn with(field: &str, value: &str) -> String {
        let mut v: serde_json::Value = serde_json::from_str(EXAMPLE).unwrap();
        v[field] = serde_json::from_str(value).unwrap();
        v.to_string()
    }

    #[test]
    fn manifest_accepts_spec_example() {
        let (_r, dir) = make("example-hello", EXAMPLE);
        let m = load(&dir).unwrap();
        assert_eq!(m.id, "example-hello");
        assert_eq!(m.name, "Example: hello");
        assert_eq!(m.version, "0.1.0");
        assert_eq!(m.entry, "main.gd");
        assert_eq!(m.supported_wonderdraft, vec!["1.1.8.2".to_string()]);
    }

    #[test]
    fn icon_path_rules_match_entry() {
        let (_r, dir) = make("example-hello", &with("icon", r#""icons/a.png""#));
        assert_eq!(load(&dir).unwrap().icon.as_deref(), Some("icons/a.png"));
        for bad in [
            r#""../a.png""#,
            r#""/a.png""#,
            r#""C:/a.png""#,
            r#""a\\b.png""#,
            r#""a.jpg""#,
            r#""""#,
        ] {
            let (_r, dir) = make("example-hello", &with("icon", bad));
            assert!(
                matches!(load(&dir), Err(ManifestError::BadIcon(_))),
                "{bad}"
            );
        }
        let (_r, dir) = make("example-hello", &with("icon", r#""a.jpg""#));
        assert!(load(&dir)
            .unwrap_err()
            .to_string()
            .contains("not a .png file"));
    }

    const PNG_SIG: &[u8] = b"\x89PNG\r\n\x1a\n";

    #[test]
    fn icon_is_optional() {
        let (_r, dir) = make("example-hello", EXAMPLE);
        let m = load(&dir).unwrap();
        assert_eq!(m.icon, None);
        assert_eq!(icon_bytes(&dir, &m), Ok(None));
    }

    #[test]
    fn icon_bytes_reads_a_png() {
        let (_r, dir) = make("example-hello", &with("icon", r#""icon.png""#));
        let bytes = [PNG_SIG, b"rest"].concat();
        fs::write(dir.join("icon.png"), &bytes).unwrap();
        let m = load(&dir).unwrap();
        assert_eq!(icon_bytes(&dir, &m), Ok(Some(bytes)));
    }

    #[test]
    fn icon_missing_is_a_warning() {
        let (_r, dir) = make("example-hello", &with("icon", r#""nope.png""#));
        let m = load(&dir).unwrap();
        assert_eq!(
            icon_bytes(&dir, &m),
            Err("icon nope.png not found".to_string())
        );
    }

    #[test]
    fn icon_over_the_cap_is_a_warning() {
        let (_r, dir) = make("example-hello", &with("icon", r#""icon.png""#));
        let mut bytes = PNG_SIG.to_vec();
        bytes.resize(ICON_MAX_BYTES as usize + 1, 0);
        fs::write(dir.join("icon.png"), &bytes).unwrap();
        let m = load(&dir).unwrap();
        assert_eq!(
            icon_bytes(&dir, &m),
            Err("icon icon.png is larger than 256 KB".to_string())
        );
    }

    #[test]
    fn icon_that_is_not_png_is_a_warning() {
        let (_r, dir) = make("example-hello", &with("icon", r#""icon.png""#));
        fs::write(dir.join("icon.png"), b"GIF89a..").unwrap();
        let m = load(&dir).unwrap();
        assert_eq!(
            icon_bytes(&dir, &m),
            Err("icon icon.png is not a PNG".to_string())
        );
    }

    #[test]
    fn app_is_optional_and_must_be_wonderdraft() {
        let (_r, dir) = make("example-hello", EXAMPLE);
        assert_eq!(load(&dir).unwrap().app, None);
        for good in [r#""wonderdraft""#, r#""Wonderdraft""#] {
            let (_r, dir) = make("example-hello", &with("app", good));
            assert!(load(&dir).is_ok(), "{good}");
        }
        let (_r, dir) = make("example-hello", &with("app", r#""some-other-app""#));
        assert_eq!(
            load(&dir),
            Err(ManifestError::OtherApp("some-other-app".into()))
        );
        let (_r, dir) = make("example-hello", &with("app", "3"));
        assert!(matches!(load(&dir), Err(ManifestError::BadJson(_))));
        let (_r, dir) = make("example-hello", &with("app", r#""elsewhere""#));
        assert!(matches!(
            check_package(&dir),
            Err(ManifestError::OtherApp(_))
        ));
    }

    #[test]
    fn repo_and_docs_are_optional_and_checked() {
        let (_r, dir) = make("example-hello", EXAMPLE);
        let m = load(&dir).unwrap();
        assert_eq!((m.repo, m.docs), (None, None));

        let json = with("repo", r#""someone/my-mod""#);
        let mut v: serde_json::Value = serde_json::from_str(&json).unwrap();
        v["docs"] = "https://example.com/my-mod/docs".into();
        let (_r, dir) = make("example-hello", &v.to_string());
        let m = load(&dir).unwrap();
        assert_eq!(m.repo.as_deref(), Some("someone/my-mod"));
        assert_eq!(m.docs.as_deref(), Some("https://example.com/my-mod/docs"));

        for bad in [
            r#""https://github.com/someone/my-mod""#,
            r#""someone""#,
            r#""a/b/c""#,
            r#""../x""#,
        ] {
            let (_r, dir) = make("example-hello", &with("repo", bad));
            assert_eq!(load(&dir), Err(ManifestError::BadRepo), "{bad}");
        }
        for bad in [
            r#""http://example.com/docs""#,
            r#""https://user:pw@example.com/""#,
            r#""file:///C:/x""#,
            r#""javascript:alert(1)""#,
            r#""not a url""#,
            r#"" https://example.com/""#,
        ] {
            let (_r, dir) = make("example-hello", &with("docs", bad));
            assert_eq!(load(&dir), Err(ManifestError::BadDocs), "{bad}");
        }
    }

    #[test]
    fn platforms_are_optional_and_checked() {
        let (_r, dir) = make("example-hello", EXAMPLE);
        assert_eq!(load(&dir).unwrap().platforms, None);
        let (_r, dir) = make(
            "example-hello",
            &with("platforms", r#"["windows","linux"]"#),
        );
        assert_eq!(
            load(&dir).unwrap().platforms,
            Some(vec!["windows".to_string(), "linux".to_string()])
        );
        for bad in [
            r#"[]"#,
            r#"["Windows"]"#,
            r#"["bsd"]"#,
            r#"["macos","macos"]"#,
        ] {
            let (_r, dir) = make("example-hello", &with("platforms", bad));
            assert!(
                matches!(load(&dir), Err(ManifestError::BadPlatforms(_))),
                "{bad}"
            );
            assert!(
                matches!(check_package(&dir), Err(ManifestError::BadPlatforms(_))),
                "{bad}"
            );
        }
        let (_r, dir) = make("example-hello", &with("platforms", r#""windows""#));
        assert!(matches!(load(&dir), Err(ManifestError::BadJson(_))));
    }

    #[test]
    fn manifest_ignores_unknown_fields() {
        let (_r, dir) = make("example-hello", &with("loader_api", "2"));
        assert!(load(&dir).is_ok());
    }

    #[test]
    fn manifest_rejects_missing() {
        let root = tempfile::tempdir().unwrap();
        assert_eq!(load(root.path()), Err(ManifestError::Missing));
    }

    #[test]
    fn manifest_rejects_bad_json() {
        let (_r, dir) = make("example-hello", "{ not json");
        assert!(matches!(load(&dir), Err(ManifestError::BadJson(_))));
        let (_r, dir) = make("example-hello", r#"{"id": "example-hello"}"#);
        assert!(matches!(load(&dir), Err(ManifestError::BadJson(_))));
    }

    #[test]
    fn manifest_rejects_id_mismatch() {
        let (_r, dir) = make("other-folder", EXAMPLE);
        assert_eq!(
            load(&dir),
            Err(ManifestError::IdMismatch {
                folder: "other-folder".into(),
                id: "example-hello".into()
            })
        );
    }

    #[test]
    fn manifest_rejects_bad_id() {
        let long = "a".repeat(41);
        for id in [
            "",
            "a",
            "-ab",
            "Ab",
            "a_b",
            "a b",
            "a.b",
            "é-ab",
            long.as_str(),
        ] {
            let (_r, dir) = make("example-hello", &with("id", &format!("{id:?}")));
            assert_eq!(load(&dir), Err(ManifestError::BadId), "id {id:?}");
        }
        // Boundaries that are fine: 2 and 40 characters.
        for id in ["ab", "0a", &"a".repeat(40)] {
            let (_r, dir) = make(id, &with("id", &format!("{id:?}")));
            assert!(load(&dir).is_ok(), "id {id:?}");
        }
    }

    #[test]
    fn manifest_rejects_bad_name() {
        for name in ["".to_string(), "x".repeat(81)] {
            let (_r, dir) = make("example-hello", &with("name", &format!("{name:?}")));
            assert_eq!(load(&dir), Err(ManifestError::BadName));
        }
        let (_r, dir) = make(
            "example-hello",
            &with("name", &format!("{:?}", "x".repeat(80))),
        );
        assert!(load(&dir).is_ok());
    }

    #[test]
    fn manifest_rejects_empty_version() {
        let (_r, dir) = make("example-hello", &with("version", "\"\""));
        assert_eq!(load(&dir), Err(ManifestError::BadVersion));
    }

    #[test]
    fn manifest_rejects_bad_entry() {
        for entry in [
            "",
            "main.txt",
            "../main.gd",
            "sub/../main.gd",
            "sub\\main.gd",
            "C:main.gd",
            "C:/main.gd",
            "/main.gd",
            "sub//main.gd",
        ] {
            let (_r, dir) = make("example-hello", &with("entry", &format!("{entry:?}")));
            assert!(
                matches!(load(&dir), Err(ManifestError::BadEntry(_))),
                "entry {entry:?}"
            );
        }
    }

    #[test]
    fn manifest_rejects_entry_not_found() {
        let (_r, dir) = make("example-hello", &with("entry", "\"other.gd\""));
        assert_eq!(load(&dir), Err(ManifestError::EntryNotFound));
        // A folder named like the entry is not a file.
        fs::create_dir(dir.join("dir.gd")).unwrap();
        fs::write(dir.join("mod.json"), with("entry", "\"dir.gd\"")).unwrap();
        assert_eq!(load(&dir), Err(ManifestError::EntryNotFound));
    }

    #[test]
    fn manifest_accepts_nested_entry() {
        let (_r, dir) = make("example-hello", &with("entry", "\"src/main.gd\""));
        fs::create_dir(dir.join("src")).unwrap();
        fs::write(dir.join("src").join("main.gd"), "extends Node\n").unwrap();
        assert!(load(&dir).is_ok());
    }

    #[test]
    fn manifest_rejects_non_ascii_path() {
        let (_r, dir) = make("example-hello", EXAMPLE);
        fs::create_dir(dir.join("sub")).unwrap();
        fs::write(dir.join("sub").join("caf\u{e9}.txt"), "x").unwrap();
        assert_eq!(
            load(&dir),
            Err(ManifestError::NonAsciiPath("sub/caf\u{e9}.txt".into()))
        );
    }
}

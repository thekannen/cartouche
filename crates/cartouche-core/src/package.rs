use crate::{hash, manifest, state::StateDir};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek};
use std::path::{Path, PathBuf};

pub const MAX_ARCHIVE_BYTES: u64 = 128 * 1024 * 1024;
pub const MAX_MANIFEST_BYTES: u64 = 64 * 1024;
/// All entries, version-control metadata included (that is skipped).
const MAX_ZIP_ENTRIES: usize = 200_000;

pub struct StagedMod {
    staging: tempfile::TempDir,
    folder: PathBuf,
    pub manifest: manifest::Manifest,
    pub replacing: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum PackageError {
    #[error("{0}")]
    Invalid(String),
    #[error("Cannot read the ZIP: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("Cannot install the mod: {0}")]
    Io(#[from] io::Error),
    #[error("{0}")]
    Manifest(#[from] manifest::ManifestError),
    #[error("{0}")]
    Inventory(#[from] hash::HashError),
}

fn invalid(message: impl Into<String>) -> PackageError {
    PackageError::Invalid(message.into())
}

pub fn stage(state: &StateDir, mut source: impl Read + Seek) -> Result<StagedMod, PackageError> {
    if source.seek(io::SeekFrom::End(0))? > MAX_ARCHIVE_BYTES {
        return Err(invalid("The ZIP exceeds 128 MiB."));
    }
    source.rewind()?;
    fs::create_dir_all(state.root())?;
    let staging = tempfile::Builder::new()
        .prefix("mod-import-")
        .tempdir_in(state.root())?;
    let extracted = staging.path().join("extracted");
    fs::create_dir(&extracted)?;
    extract(zip::ZipArchive::new(source)?, &extracted)?;

    let misplaced = || invalid("Put mod.json at the ZIP root or inside one top-level folder.");
    let folder = if extracted.join("mod.json").is_file() {
        extracted
    } else {
        let mut entries = fs::read_dir(&extracted)?;
        match (entries.next().transpose()?, entries.next()) {
            (Some(entry), None) if entry.file_type()?.is_dir() => entry.path(),
            _ => return Err(misplaced()),
        }
    };
    if !folder.join("mod.json").is_file() {
        return Err(misplaced());
    }
    let mut json = Vec::new();
    File::open(folder.join("mod.json"))?
        .take(MAX_MANIFEST_BYTES + 1)
        .read_to_end(&mut json)?;
    if json.len() as u64 > MAX_MANIFEST_BYTES {
        return Err(invalid("mod.json exceeds 64 KiB."));
    }
    let claimed: manifest::Manifest = serde_json::from_slice(&json)
        .map_err(|e| manifest::ManifestError::BadJson(e.to_string()))?;
    if !manifest::valid_id(&claimed.id) {
        return Err(manifest::ManifestError::BadId.into());
    }
    let validated_parent = staging.path().join("package");
    fs::create_dir(&validated_parent)?;
    let validated = validated_parent.join(&claimed.id);
    fs::rename(folder, &validated)?;
    let manifest = manifest::load(&validated)?;
    hash::mod_hash(&validated)?;
    let replacing = existing_mod(&state.mods().join(&manifest.id))?;
    Ok(StagedMod {
        staging,
        folder: validated,
        manifest,
        replacing,
    })
}

impl StagedMod {
    pub fn install(self, state: &StateDir) -> Result<manifest::Manifest, PackageError> {
        let mods = state.mods();
        fs::create_dir_all(&mods)?;
        if hash::is_link(&fs::symlink_metadata(&mods)?) {
            return Err(invalid("The mods folder is a link."));
        }
        let destination = mods.join(&self.manifest.id);
        if existing_mod(&destination)? != self.replacing {
            return Err(invalid(
                "The installed mod changed. Open the package again.",
            ));
        }
        let backup = self.staging.path().join("previous");
        if self.replacing {
            fs::rename(&destination, &backup)?;
        }
        if let Err(error) = fs::rename(&self.folder, &destination) {
            if self.replacing {
                if let Err(restore) = fs::rename(&backup, &destination) {
                    let kept = self.staging.keep();
                    return Err(invalid(format!(
                        "Could not install ({error}) or restore ({restore}). Previous files are in {}.",
                        kept.join("previous").display()
                    )));
                }
            }
            return Err(error.into());
        }
        Ok(self.manifest)
    }
}

fn existing_mod(path: &Path) -> Result<bool, PackageError> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() && !hash::is_link(&meta) => Ok(true),
        Ok(_) => Err(invalid(format!(
            "The mod destination is not a regular folder: {}",
            path.display()
        ))),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e.into()),
    }
}

pub(crate) fn extract<R: Read + Seek>(
    mut archive: zip::ZipArchive<R>,
    root: &Path,
) -> Result<(), PackageError> {
    // Version-control metadata (`.git/`, `.hg/`, ... at any depth) is left
    // out, by the rule `cartouche validate` uses (`hash::is_vcs_metadata`),
    // so a zipped checkout installs with the digest validate printed. Only
    // the entries kept count toward the 5000-file cap.
    if archive.len() > MAX_ZIP_ENTRIES {
        return Err(invalid("The ZIP has too many entries."));
    }
    let mut kept = 0;
    let mut remaining = MAX_ARCHIVE_BYTES;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)?;
        let raw_name = entry.name()?.into_owned();
        let name = raw_name.trim_end_matches('/');
        if name
            .split('/')
            .any(|part| hash::is_vcs_metadata(std::ffi::OsStr::new(part)))
        {
            continue;
        }
        kept += 1;
        if kept > hash::MAX_FILES {
            return Err(invalid("The ZIP has more than 5000 entries."));
        }
        if !name.is_ascii()
            || name.split('/').any(|part| !portable_component(part))
            || name.split('/').count() > hash::MAX_DEPTH + 2
            || (!entry.is_file() && !entry.is_dir())
            || entry.is_symlink()
        {
            return Err(invalid(format!("Unsupported ZIP entry: {raw_name:?}")));
        }
        let path = root.join(name);
        if entry.is_dir() {
            fs::create_dir_all(&path)?;
            continue;
        }
        if entry.size() > remaining {
            return Err(invalid("The expanded ZIP exceeds 128 MiB."));
        }
        fs::create_dir_all(path.parent().expect("validated ZIP path"))?;
        let mut output = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)?;
        let written = io::copy(&mut (&mut entry).take(remaining + 1), &mut output)?;
        keep_executable(&path, entry.unix_mode())?;
        remaining = remaining
            .checked_sub(written)
            .ok_or_else(|| invalid("The expanded ZIP exceeds 128 MiB."))?;
    }
    Ok(())
}

/// A file the ZIP marks executable (any `x` bit in its Unix mode) becomes
/// 0755, so a companion program built for macOS or Linux can run. Nothing
/// else of the mode is kept. Windows has no such bit.
#[cfg(unix)]
fn keep_executable(path: &Path, mode: Option<u32>) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    if mode.is_some_and(|m| m & 0o111 != 0) {
        fs::set_permissions(path, fs::Permissions::from_mode(0o755))?;
    }
    Ok(())
}

#[cfg(not(unix))]
fn keep_executable(_: &Path, _: Option<u32>) -> io::Result<()> {
    Ok(())
}

fn portable_component(name: &str) -> bool {
    if name.is_empty()
        || name.ends_with(['.', ' '])
        || name
            .bytes()
            .any(|b| b.is_ascii_control() || b"\\:<>|\"?*".contains(&b))
    {
        return false;
    }
    let stem = name
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end()
        .to_ascii_uppercase();
    !matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) && !(stem.len() == 4
        && (stem.starts_with("COM") || stem.starts_with("LPT"))
        && stem.as_bytes()[3].is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Cursor, Write};

    fn archive(entries: &[(&str, &str)]) -> Cursor<Vec<u8>> {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (path, text) in entries {
            zip.start_file(*path, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(text.as_bytes()).unwrap();
        }
        zip.finish().unwrap()
    }

    const MANIFEST: &str = r#"{"id":"hello","name":"Hello","version":"1","entry":"main.gd","supported_wonderdraft":["1.1.8.2"]}"#;

    #[test]
    fn installs_wrapped_zip_and_keeps_data_on_replacement() {
        let temp = tempfile::tempdir().unwrap();
        let state = StateDir::at(temp.path().join("state"));
        for expected in [false, true] {
            let src = archive(&[
                ("release-1/mod.json", MANIFEST),
                ("release-1/main.gd", "extends Node"),
            ]);
            let staged = stage(&state, src).unwrap();
            assert_eq!(staged.replacing, expected);
            staged.install(&state).unwrap();
            assert!(state.mods().join("hello/main.gd").is_file());
            let data = state.data().join("hello");
            fs::create_dir_all(&data).unwrap();
            if expected {
                assert_eq!(fs::read(data.join("notes")).unwrap(), b"keep");
            } else {
                fs::write(data.join("notes"), b"keep").unwrap();
            }
        }
    }

    #[test]
    fn a_replacement_replaces_the_folder_rather_than_merging() {
        let temp = tempfile::tempdir().unwrap();
        let state = StateDir::at(temp.path().join("state"));
        let v1 = archive(&[
            ("mod.json", MANIFEST),
            ("main.gd", "v1"),
            ("old.gd", "gone"),
        ]);
        stage(&state, v1).unwrap().install(&state).unwrap();
        let v2 = archive(&[("mod.json", MANIFEST), ("main.gd", "v2")]);
        stage(&state, v2).unwrap().install(&state).unwrap();
        let folder = state.mods().join("hello");
        assert_eq!(fs::read_to_string(folder.join("main.gd")).unwrap(), "v2");
        assert!(!folder.join("old.gd").exists());
    }

    #[test]
    fn a_mod_installed_after_staging_is_not_replaced() {
        let temp = tempfile::tempdir().unwrap();
        let state = StateDir::at(temp.path().join("state"));
        let staged = stage(&state, archive(&[("mod.json", MANIFEST), ("main.gd", "x")])).unwrap();
        assert!(!staged.replacing);
        // Another install of the same id lands between staging and install.
        let folder = state.mods().join("hello");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("theirs.gd"), "kept").unwrap();
        let error = staged.install(&state).unwrap_err().to_string();
        assert!(error.contains("installed mod changed"), "{error}");
        assert_eq!(
            fs::read_to_string(folder.join("theirs.gd")).unwrap(),
            "kept"
        );
        assert!(!folder.join("main.gd").exists());
    }

    #[test]
    fn refuses_archives_over_the_caps_or_without_a_manifest_in_place() {
        let temp = tempfile::tempdir().unwrap();
        let state = StateDir::at(temp.path().join("state"));
        let refused = |src: Cursor<Vec<u8>>, says: &str| {
            let error = stage(&state, src).err().expect("refused").to_string();
            assert!(error.contains(says), "{error} (expected {says:?})");
            assert!(!state.mods().join("hello").exists());
        };

        // More than 5000 kept entries.
        let names: Vec<String> = (0..=hash::MAX_FILES).map(|i| format!("f{i}.gd")).collect();
        let mut entries: Vec<(&str, &str)> = vec![("mod.json", MANIFEST)];
        entries.extend(names.iter().map(|n| (n.as_str(), "")));
        refused(archive(&entries), "more than 5000");

        // A mod.json over 64 KiB.
        let big = format!(
            "{},\"x\":\"{}\"}}",
            &MANIFEST[..MANIFEST.len() - 1],
            "a".repeat(70_000)
        );
        refused(
            archive(&[("mod.json", &big), ("main.gd", "")]),
            "exceeds 64 KiB",
        );

        // mod.json two folders down: neither the root nor one wrapping folder.
        refused(
            archive(&[("a/b/mod.json", MANIFEST), ("a/b/main.gd", "")]),
            "Put mod.json at the ZIP root",
        );

        // A symlink entry.
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default();
        zip.start_file("mod.json", options).unwrap();
        zip.write_all(MANIFEST.as_bytes()).unwrap();
        zip.add_symlink("main.gd", "C:/Windows/win.ini", options)
            .unwrap();
        refused(zip.finish().unwrap(), "Unsupported ZIP entry");

        // An entry that expands past 128 MiB (its header says so).
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        zip.start_file("mod.json", options).unwrap();
        zip.write_all(MANIFEST.as_bytes()).unwrap();
        let options = options.large_file(true).compression_level(Some(1));
        zip.start_file("huge.bin", options).unwrap();
        let chunk = vec![0u8; 1 << 20];
        for _ in 0..=MAX_ARCHIVE_BYTES >> 20 {
            zip.write_all(&chunk).unwrap();
        }
        refused(zip.finish().unwrap(), "128 MiB");
    }

    #[test]
    fn rejects_unsafe_and_proprietary_entries_without_installing() {
        let temp = tempfile::tempdir().unwrap();
        let state = StateDir::at(temp.path().join("state"));
        for name in [
            "../escape",
            "dir/../../escape",
            "C:/escape",
            "dir/AUX.txt",
            "nested/Wonderdraft.pck",
            "Wonderdraft.exe",
            "nested/Wonderdraft.x86_64",
            "WONDERDRAFT.X86_64",
        ] {
            let result = stage(
                &state,
                archive(&[
                    ("mod.json", MANIFEST),
                    ("main.gd", "extends Node"),
                    (name, "test"),
                ]),
            );
            assert!(result.is_err(), "{name} was accepted");
        }
        assert!(!state.mods().exists());
        assert!(!temp.path().join("escape").exists());
    }

    #[test]
    fn a_zipped_checkout_installs_without_vcs_metadata_and_hashes_as_validate() {
        let temp = tempfile::tempdir().unwrap();
        let state = StateDir::at(temp.path().join("state"));
        let entries = [
            ("hello-main/mod.json", MANIFEST),
            ("hello-main/main.gd", "extends Node"),
            ("hello-main/.git/config", "[core]"),
            ("hello-main/.git/Wonderdraft.pck", "fixture"),
            ("hello-main/sub/.HG/store", "x"),
            ("hello-main/sub/keep.txt", "kept"),
        ];
        // The same checkout on disk, as `cartouche validate` sees it.
        let checkout = temp.path().join("hello-main");
        for (path, text) in entries {
            let file = temp.path().join(path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        }
        let mut many: Vec<(String, &str)> =
            entries.iter().map(|(p, t)| (p.to_string(), *t)).collect();
        // More Git objects than the 5000-entry cap: they do not count.
        for i in 0..5100 {
            many.push((format!("hello-main/.git/objects/{i:05}"), "o"));
        }
        let refs: Vec<(&str, &str)> = many.iter().map(|(p, t)| (p.as_str(), *t)).collect();
        stage(&state, archive(&refs))
            .unwrap()
            .install(&state)
            .unwrap();
        let installed = state.mods().join("hello");
        assert!(!installed.join(".git").exists());
        assert!(!installed.join("sub/.HG").exists());
        assert!(installed.join("sub/keep.txt").is_file());
        assert_eq!(
            hash::mod_hash(&installed).unwrap(),
            hash::package_hash(&checkout).unwrap()
        );
    }

    #[cfg(unix)]
    #[test]
    fn executable_bits_are_kept_as_0755() {
        use std::os::unix::fs::PermissionsExt;
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, mode) in [("tool", 0o700), ("notes.txt", 0o666)] {
            let options = zip::write::SimpleFileOptions::default().unix_permissions(mode);
            zip.start_file(name, options).unwrap();
            zip.write_all(b"x").unwrap();
        }
        let bytes = zip.finish().unwrap();
        let temp = tempfile::tempdir().unwrap();
        extract(zip::ZipArchive::new(bytes).unwrap(), temp.path()).unwrap();
        let mode = |name: &str| {
            fs::metadata(temp.path().join(name))
                .unwrap()
                .permissions()
                .mode()
                & 0o777
        };
        assert_eq!(mode("tool"), 0o755);
        assert_eq!(mode("notes.txt") & 0o111, 0, "no x bit is added");
    }
}

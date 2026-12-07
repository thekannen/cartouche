//! Companion programs: folders Cartouche owns, swapped whole. Cartouche
//! unpacks a companion and never runs it.

use crate::package::{self, PackageError};
use std::fs;
use std::io::{self, Read, Seek};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Where companions live: `CARTOUCHE_COMPANION_DIR` if absolute, else the
/// per-user data folder. Never a relative path.
pub fn companion_root() -> Result<PathBuf, String> {
    let env = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty());
    let absolute = |name: &str| env(name).map(PathBuf::from).filter(|p| p.is_absolute());
    if let Some(dir) = absolute("CARTOUCHE_COMPANION_DIR") {
        return Ok(dir);
    }
    let base = if cfg!(windows) {
        absolute("LOCALAPPDATA").map(|p| p.join("Cartouche"))
    } else {
        absolute("XDG_DATA_HOME")
            .map(|p| p.join("cartouche"))
            .or_else(|| absolute("HOME").map(|p| p.join(".local").join("share").join("cartouche")))
    };
    base.map(|p| p.join("companions"))
        .ok_or_else(|| "Cannot find a folder for companions: no usable environment.".to_string())
}

/// The most a companion's ZIP may be: the most a ZIP may expand to
/// (`package::MAX_ARCHIVE_BYTES`, 128 MiB), so nothing larger is fetched
/// only to be refused.
pub const MAX_COMPANION_BYTES: u64 = package::MAX_ARCHIVE_BYTES;

pub fn folder(root: &Path, id: &str) -> PathBuf {
    root.join(id)
}

fn suffix() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or_default();
    format!(
        "{:x}-{:x}-{:x}",
        nanos,
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    )
}

fn check_id(id: &str) -> Result<(), PackageError> {
    let ok = !id.is_empty()
        && id != "."
        && id != ".."
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'));
    if ok {
        Ok(())
    } else {
        Err(PackageError::Invalid(format!(
            "Not a valid companion id: {id:?}"
        )))
    }
}

/// Delete `<id>.new-*`, `<id>.old-*` and `<id>.del-*` leftovers of an
/// interrupted install or removal.
/// When the folder itself is missing, the newest `.old-*` is put back first;
/// if that fails, nothing is deleted and the error says so.
fn clean_stale(
    root: &Path,
    id: &str,
    rename: &impl Fn(&Path, &Path) -> io::Result<()>,
) -> Result<(), PackageError> {
    let Ok(entries) = fs::read_dir(root) else {
        return Ok(());
    };
    let (new, old, del) = (
        format!("{id}.new-"),
        format!("{id}.old-"),
        format!("{id}.del-"),
    );
    let mut olds = Vec::new();
    let mut others = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with(&old) {
            let modified = entry.metadata().and_then(|m| m.modified()).ok();
            olds.push((modified, entry.path()));
        } else if name.starts_with(&new) || name.starts_with(&del) {
            others.push(entry.path());
        }
    }
    // A crash between "target -> old" and "new -> target" leaves the only
    // copy as an `.old-*`: put the newest back before deleting anything.
    olds.sort();
    if fs::symlink_metadata(folder(root, id)).is_err() {
        if let Some((_, newest)) = olds.pop() {
            // The only copy: keep every `.old-*` rather than lose it.
            rename(&newest, &folder(root, id)).map_err(|e| {
                PackageError::Invalid(format!(
                    "Cannot restore the program's folder from {} ({e}). Close the program, then try again.",
                    newest.display()
                ))
            })?;
        }
    }
    others.extend(olds.into_iter().map(|(_, path)| path));
    for path in others {
        let _ = fs::remove_dir_all(path);
    }
    Ok(())
}

pub fn install(root: &Path, id: &str, zip: impl Read + Seek) -> Result<PathBuf, PackageError> {
    install_with(root, id, zip, |from, to| fs::rename(from, to))
}

/// `install` with the rename injected, so a locked folder can be simulated.
fn install_with(
    root: &Path,
    id: &str,
    zip: impl Read + Seek,
    rename: impl Fn(&Path, &Path) -> io::Result<()>,
) -> Result<PathBuf, PackageError> {
    check_id(id)?;
    fs::create_dir_all(root)?;
    clean_stale(root, id, &rename)?;
    let fresh = root.join(format!("{id}.new-{}", suffix()));
    fs::create_dir(&fresh)?;
    let result = swap_in(root, id, zip, &fresh, &rename);
    if result.is_err() {
        let _ = fs::remove_dir_all(&fresh);
    }
    result
}

fn swap_in(
    root: &Path,
    id: &str,
    zip: impl Read + Seek,
    fresh: &Path,
    rename: &impl Fn(&Path, &Path) -> io::Result<()>,
) -> Result<PathBuf, PackageError> {
    package::extract(zip::ZipArchive::new(zip)?, fresh)?;
    let target = folder(root, id);
    let exists = match fs::symlink_metadata(&target) {
        Ok(_) => true,
        Err(e) if e.kind() == io::ErrorKind::NotFound => false,
        Err(e) => return Err(e.into()),
    };
    let old = root.join(format!("{id}.old-{}", suffix()));
    if exists {
        rename(&target, &old).map_err(|e| {
            PackageError::Invalid(format!(
                "Cannot replace the companion folder ({e}). Close the program if it is running, then try again."
            ))
        })?;
    }
    if let Err(error) = rename(fresh, &target) {
        if exists {
            if let Err(restore) = fs::rename(&old, &target) {
                return Err(PackageError::Invalid(format!(
                    "Could not install ({error}) or restore ({restore}). The previous files are in {}.",
                    old.display()
                )));
            }
        }
        return Err(PackageError::Invalid(format!(
            "Cannot put the companion in place ({error}). Close the program if it is running, then try again."
        )));
    }
    if exists {
        let _ = fs::remove_dir_all(&old);
    }
    Ok(target)
}

/// Puts back a folder an interrupted install left as `<id>.old-*`, and
/// deletes the other leftovers (`clean_stale`), so the folder opens again.
pub fn recover(root: &Path, id: &str) -> Result<(), PackageError> {
    check_id(id)?;
    clean_stale(root, id, &|from: &Path, to: &Path| fs::rename(from, to))
}

/// Delete the companion's folder. `Ok(false)` if there was none.
pub fn remove(root: &Path, id: &str) -> io::Result<bool> {
    remove_with(root, id, |from, to| fs::rename(from, to))
}

/// `remove` with the rename injected. The folder is first renamed aside
/// whole (on Windows that fails while a file in it is in use, so nothing is
/// half-deleted), then deleted; a failure there leaves only a leftover that
/// `clean_stale` deletes later.
fn remove_with(
    root: &Path,
    id: &str,
    rename: impl Fn(&Path, &Path) -> io::Result<()>,
) -> io::Result<bool> {
    if check_id(id).is_err() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Not a valid companion id.",
        ));
    }
    let target = folder(root, id);
    let existed = match fs::symlink_metadata(&target) {
        Ok(_) => true,
        Err(e) if e.kind() == io::ErrorKind::NotFound => false,
        Err(e) => return Err(e),
    };
    if existed {
        // `.del-`, never `.old-`: a removed folder must not be put back.
        let gone = root.join(format!("{id}.del-{}", suffix()));
        rename(&target, &gone).map_err(|e| {
            io::Error::new(
                e.kind(),
                format!(
                    "Cannot remove the program's folder {} ({e}). Close the program, then try again.",
                    target.display()
                ),
            )
        })?;
        let _ = fs::remove_dir_all(&gone);
    }
    delete_leftovers(root, id);
    Ok(existed)
}

/// Deletes every `<id>.new-*`, `<id>.old-*` and `<id>.del-*`, best effort.
fn delete_leftovers(root: &Path, id: &str) {
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    let prefixes = [".new-", ".old-", ".del-"].map(|kind| format!("{id}{kind}"));
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if prefixes.iter().any(|p| name.starts_with(p.as_str())) {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Cursor, Write};

    fn zip_of(entries: &[(String, String)]) -> Cursor<Vec<u8>> {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (path, text) in entries {
            zip.start_file(path.as_str(), zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(text.as_bytes()).unwrap();
        }
        Cursor::new(zip.finish().unwrap().into_inner())
    }

    fn files(entries: &[(&str, &str)]) -> Cursor<Vec<u8>> {
        let owned: Vec<_> = entries
            .iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect();
        zip_of(&owned)
    }

    fn names(root: &Path) -> Vec<String> {
        let mut v: Vec<_> = fs::read_dir(root)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        v.sort();
        v
    }

    #[test]
    fn install_unpacks_into_the_mod_folder() {
        let temp = tempfile::tempdir().unwrap();
        let path = install(temp.path(), "hello", files(&[("app/run.txt", "v1")])).unwrap();
        assert_eq!(path, folder(temp.path(), "hello"));
        assert_eq!(fs::read_to_string(path.join("app/run.txt")).unwrap(), "v1");
    }

    #[test]
    fn install_replaces_and_leaves_no_temp_folders() {
        let temp = tempfile::tempdir().unwrap();
        install(
            temp.path(),
            "hello",
            files(&[("a.txt", "1"), ("gone.txt", "x")]),
        )
        .unwrap();
        install(temp.path(), "hello", files(&[("a.txt", "2")])).unwrap();
        let dir = folder(temp.path(), "hello");
        assert_eq!(fs::read_to_string(dir.join("a.txt")).unwrap(), "2");
        assert!(!dir.join("gone.txt").exists());
        assert_eq!(names(temp.path()), vec!["hello"]);
    }

    #[test]
    fn failed_unpack_keeps_the_old_folder() {
        let temp = tempfile::tempdir().unwrap();
        install(temp.path(), "hello", files(&[("a.txt", "1")])).unwrap();
        let bad = Cursor::new(b"this is not a zip".to_vec());
        assert!(install(temp.path(), "hello", bad).is_err());
        let dir = folder(temp.path(), "hello");
        assert_eq!(fs::read_to_string(dir.join("a.txt")).unwrap(), "1");
        assert_eq!(names(temp.path()), vec!["hello"]);
    }

    #[test]
    fn locked_old_folder_keeps_it_whole() {
        let temp = tempfile::tempdir().unwrap();
        install(temp.path(), "hello", files(&[("a.txt", "1")])).unwrap();
        let locked = |_: &Path, _: &Path| {
            Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "in use by another process",
            ))
        };
        let error = install_with(temp.path(), "hello", files(&[("a.txt", "2")]), locked)
            .unwrap_err()
            .to_string();
        assert!(error.contains("Close the program"), "{error}");
        let dir = folder(temp.path(), "hello");
        assert_eq!(fs::read_to_string(dir.join("a.txt")).unwrap(), "1");
        assert_eq!(names(temp.path()), vec!["hello"]);
    }

    #[test]
    fn failed_move_into_place_restores_the_old_folder() {
        let temp = tempfile::tempdir().unwrap();
        install(temp.path(), "hello", files(&[("a.txt", "1")])).unwrap();
        let calls = std::cell::Cell::new(0);
        let second_fails = |from: &Path, to: &Path| {
            calls.set(calls.get() + 1);
            if calls.get() == 2 {
                Err(io::Error::other("denied"))
            } else {
                fs::rename(from, to)
            }
        };
        assert!(
            install_with(temp.path(), "hello", files(&[("a.txt", "2")]), second_fails).is_err()
        );
        let dir = folder(temp.path(), "hello");
        assert_eq!(fs::read_to_string(dir.join("a.txt")).unwrap(), "1");
        assert_eq!(names(temp.path()), vec!["hello"]);
    }

    #[test]
    fn stale_temp_folders_are_cleaned() {
        let temp = tempfile::tempdir().unwrap();
        for stale in ["hello.new-1", "hello.old-2", "hello.del-3"] {
            fs::create_dir_all(temp.path().join(stale)).unwrap();
            fs::write(temp.path().join(stale).join("x"), "x").unwrap();
        }
        fs::create_dir(temp.path().join("other.new-1")).unwrap();
        install(temp.path(), "hello", files(&[("a.txt", "1")])).unwrap();
        assert_eq!(names(temp.path()), vec!["hello", "other.new-1"]);
    }

    #[test]
    fn crash_between_the_swap_renames_is_recovered_before_cleanup() {
        let temp = tempfile::tempdir().unwrap();
        install(temp.path(), "hello", files(&[("a.txt", "1")])).unwrap();
        // The crashed state: target renamed to .old-*, fresh never moved in.
        fs::rename(
            folder(temp.path(), "hello"),
            temp.path().join("hello.old-9"),
        )
        .unwrap();
        fs::create_dir(temp.path().join("hello.new-9")).unwrap();
        let bad = Cursor::new(b"this is not a zip".to_vec());
        assert!(install(temp.path(), "hello", bad).is_err());
        let dir = folder(temp.path(), "hello");
        assert_eq!(fs::read_to_string(dir.join("a.txt")).unwrap(), "1");
        assert_eq!(names(temp.path()), vec!["hello"]);
    }

    #[test]
    fn failed_recovery_rename_keeps_the_old_copy_and_stops() {
        let temp = tempfile::tempdir().unwrap();
        install(temp.path(), "hello", files(&[("a.txt", "1")])).unwrap();
        fs::rename(
            folder(temp.path(), "hello"),
            temp.path().join("hello.old-9"),
        )
        .unwrap();
        let locked = |_: &Path, _: &Path| Err(io::Error::other("in use by another process"));
        let error = install_with(temp.path(), "hello", files(&[("a.txt", "2")]), locked)
            .unwrap_err()
            .to_string();
        assert!(error.contains("Close the program"), "{error}");
        let old = temp.path().join("hello.old-9");
        assert_eq!(fs::read_to_string(old.join("a.txt")).unwrap(), "1");
        assert_eq!(names(temp.path()), vec!["hello.old-9"]);
    }

    #[test]
    fn refused_zip_is_an_error_not_a_panic() {
        let temp = tempfile::tempdir().unwrap();
        let many: Vec<_> = (0..5001)
            .map(|i| (format!("f{i}.txt"), String::new()))
            .collect();
        assert!(install(temp.path(), "hello", zip_of(&many)).is_err());
        assert!(names(temp.path()).is_empty());
    }

    #[test]
    fn unsafe_ids_are_refused() {
        let temp = tempfile::tempdir().unwrap();
        for id in ["", "..", "a/b", "a\\b"] {
            assert!(install(temp.path(), id, files(&[("a", "1")])).is_err());
        }
    }

    #[test]
    fn remove_deletes_and_reports() {
        let temp = tempfile::tempdir().unwrap();
        install(temp.path(), "hello", files(&[("a.txt", "1")])).unwrap();
        assert!(remove(temp.path(), "hello").unwrap());
        assert!(!folder(temp.path(), "hello").exists());
        assert!(!remove(temp.path(), "hello").unwrap());
    }

    #[test]
    fn remove_with_a_failed_rename_keeps_the_folder_whole() {
        let temp = tempfile::tempdir().unwrap();
        install(
            temp.path(),
            "hello",
            files(&[("a.txt", "1"), ("b.txt", "2")]),
        )
        .unwrap();
        let locked = |_: &Path, _: &Path| Err(io::Error::other("in use by another process"));
        let error = remove_with(temp.path(), "hello", locked)
            .unwrap_err()
            .to_string();
        assert!(
            error.ends_with("Close the program, then try again."),
            "{error}"
        );
        let dir = folder(temp.path(), "hello");
        assert_eq!(fs::read_to_string(dir.join("a.txt")).unwrap(), "1");
        assert_eq!(fs::read_to_string(dir.join("b.txt")).unwrap(), "2");
        assert_eq!(names(temp.path()), vec!["hello"]);
    }

    #[test]
    fn remove_leaves_nothing_of_the_id_behind() {
        let temp = tempfile::tempdir().unwrap();
        install(temp.path(), "hello", files(&[("a.txt", "1")])).unwrap();
        for stale in ["hello.new-1", "hello.old-2"] {
            fs::create_dir(temp.path().join(stale)).unwrap();
        }
        fs::create_dir(temp.path().join("other")).unwrap();
        assert!(remove(temp.path(), "hello").unwrap());
        assert_eq!(names(temp.path()), vec!["other"]);
    }

    #[test]
    fn recover_puts_a_crash_left_folder_back() {
        let temp = tempfile::tempdir().unwrap();
        install(temp.path(), "hello", files(&[("a.txt", "1")])).unwrap();
        fs::rename(
            folder(temp.path(), "hello"),
            temp.path().join("hello.old-9"),
        )
        .unwrap();
        recover(temp.path(), "hello").unwrap();
        let dir = folder(temp.path(), "hello");
        assert_eq!(fs::read_to_string(dir.join("a.txt")).unwrap(), "1");
        assert_eq!(names(temp.path()), vec!["hello"]);
        // Nothing to recover, or no folder for programs yet: fine.
        recover(temp.path(), "hello").unwrap();
        recover(&temp.path().join("missing"), "hello").unwrap();
    }

    /// A download no bigger than what may be unpacked from it.
    #[test]
    fn the_download_cap_is_the_extraction_cap() {
        assert_eq!(MAX_COMPANION_BYTES, 128 * 1024 * 1024);
        assert_eq!(MAX_COMPANION_BYTES, package::MAX_ARCHIVE_BYTES);
    }

    // One test touches the environment, so nothing races it.
    #[test]
    fn companion_root_honours_the_override() {
        let temp = tempfile::tempdir().unwrap();
        std::env::set_var("CARTOUCHE_COMPANION_DIR", temp.path());
        assert_eq!(companion_root().unwrap(), temp.path());
        std::env::set_var("CARTOUCHE_COMPANION_DIR", "relative/dir");
        let root = companion_root();
        if let Ok(path) = root {
            assert!(path.is_absolute());
        }
        std::env::remove_var("CARTOUCHE_COMPANION_DIR");
    }
}

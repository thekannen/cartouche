//! Mod hash (spec §9), identical to `loader.gd` and `tools/fixture.py`.

use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

/// Contract caps (spec §9), the same as the loader's `MAX_DEPTH`/`MAX_FILES`.
pub const MAX_DEPTH: usize = 16;
pub const MAX_FILES: usize = 5000;

#[derive(Debug, thiserror::Error)]
pub enum HashError {
    #[error("link in mod folder: {0}")]
    Link(PathBuf),
    #[error("Wonderdraft installation file in mod folder: {0}")]
    WonderdraftFile(PathBuf),
    #[error("non-ASCII path in mod folder: {0}")]
    NonAscii(PathBuf),
    #[error("cannot hash mod folder: {0}")]
    TooLarge(String),
    #[error("not a regular file or folder: {0}")]
    Other(PathBuf),
    #[error("cannot read {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

/// `"sha256:<hex>"` over every regular file under `mod_dir` (hidden files
/// included): rows `path\0hex(sha256(bytes))\n` sorted by path bytes.
pub fn mod_hash(mod_dir: &Path) -> Result<String, HashError> {
    digest(inventory(mod_dir, false)?)
}

fn digest(mut files: Vec<(String, PathBuf)>) -> Result<String, HashError> {
    // Sort by the path's bytes (UTF-8; ASCII only, so also by character).
    files.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    let mut text = Vec::new();
    for (rel, path) in &files {
        let io_err = |source| HashError::Io {
            path: path.clone(),
            source,
        };
        let mut file = std::fs::File::open(path).map_err(io_err)?;
        let mut digest = Sha256::new();
        std::io::copy(&mut file, &mut digest).map_err(io_err)?;
        text.extend_from_slice(rel.as_bytes());
        text.push(0);
        text.extend_from_slice(hex(&digest.finalize()).as_bytes());
        text.push(b'\n');
    }
    Ok(format!("sha256:{}", hex(&Sha256::digest(&text))))
}

/// The hash a package built from a working folder will have: `mod_hash`
/// without version-control metadata (`.git`, `.hg`, ...), which a ZIP or
/// release leaves out. For `cartouche validate`.
pub fn package_hash(mod_dir: &Path) -> Result<String, HashError> {
    digest(inventory(mod_dir, true)?)
}

/// Version-control metadata folders (or files, as a worktree's `.git`).
pub fn is_vcs_metadata(name: &std::ffi::OsStr) -> bool {
    [".git", ".hg", ".svn", ".bzr", "_darcs", ".jj"]
        .iter()
        .any(|vcs| name.eq_ignore_ascii_case(vcs))
}

pub(crate) fn inventory(
    mod_dir: &Path,
    omit_vcs: bool,
) -> Result<Vec<(String, PathBuf)>, HashError> {
    let metadata = std::fs::symlink_metadata(mod_dir).map_err(|source| HashError::Io {
        path: mod_dir.to_path_buf(),
        source,
    })?;
    if is_link(&metadata) {
        return Err(HashError::Link(mod_dir.to_path_buf()));
    }
    let mut files: Vec<(String, PathBuf)> = Vec::new();
    list_files(mod_dir, "", 0, omit_vcs, &mut files)?;
    Ok(files)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// A symlink or a junction (any reparse point), not followed.
pub(crate) fn is_link(meta: &std::fs::Metadata) -> bool {
    meta.file_type().is_symlink() || is_reparse_point(meta)
}

#[cfg(windows)]
fn is_reparse_point(meta: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

/// Junctions and other reparse points exist only on Windows.
#[cfg(not(windows))]
fn is_reparse_point(_meta: &std::fs::Metadata) -> bool {
    false
}

/// Appends (relative `/` path, full path) of every file below `root/rel`.
/// Same caps as the loader's `_list_files`: a folder deeper than MAX_DEPTH or
/// more than MAX_FILES files is an error.
fn list_files(
    root: &Path,
    rel: &str,
    depth: usize,
    omit_vcs: bool,
    out: &mut Vec<(String, PathBuf)>,
) -> Result<(), HashError> {
    if depth > MAX_DEPTH {
        return Err(HashError::TooLarge(format!(
            "folders nested deeper than {MAX_DEPTH}"
        )));
    }
    let folder = if rel.is_empty() {
        root.to_path_buf()
    } else {
        root.join(rel)
    };
    let io_err = |path: &Path, source| HashError::Io {
        path: path.to_path_buf(),
        source,
    };
    let mut subdirs = Vec::new();
    for entry in std::fs::read_dir(&folder).map_err(|e| io_err(&folder, e))? {
        let entry = entry.map_err(|e| io_err(&folder, e))?;
        let path = entry.path();
        let name = entry.file_name();
        if omit_vcs && is_vcs_metadata(&name) {
            continue;
        }
        let child = match name.to_str() {
            Some(n) if n.is_ascii() => {
                if rel.is_empty() {
                    n.to_string()
                } else {
                    format!("{rel}/{n}")
                }
            }
            _ => return Err(HashError::NonAscii(path)),
        };
        let meta = std::fs::symlink_metadata(&path).map_err(|e| io_err(&path, e))?;
        if is_link(&meta) {
            return Err(HashError::Link(path));
        }
        if meta.is_dir() {
            subdirs.push(child);
        } else if meta.is_file() {
            let name = name.to_string_lossy();
            if ["Wonderdraft.exe", "Wonderdraft.pck", "Wonderdraft.x86_64"]
                .iter()
                .any(|own| name.eq_ignore_ascii_case(own))
            {
                return Err(HashError::WonderdraftFile(path));
            }
            out.push((child, path));
            if out.len() > MAX_FILES {
                return Err(HashError::TooLarge(format!("more than {MAX_FILES} files")));
            }
        } else {
            return Err(HashError::Other(path));
        }
    }
    for sub in subdirs {
        list_files(root, &sub, depth + 1, omit_vcs, out)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};
    use std::fs;

    fn hex(bytes: &[u8]) -> String {
        Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }

    #[test]
    fn hash_matches_definition() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a.gd"), b"extends Node\n").unwrap();
        fs::create_dir(dir.path().join("sub")).unwrap();
        fs::write(dir.path().join("sub").join("b.txt"), b"hello\n").unwrap();
        let text = format!(
            "a.gd\0{}\nsub/b.txt\0{}\n",
            hex(b"extends Node\n"),
            hex(b"hello\n")
        );
        let want = format!("sha256:{}", hex(text.as_bytes()));
        assert_eq!(mod_hash(dir.path()).unwrap(), want);
    }

    #[test]
    fn hash_sorts_by_bytes() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a.gd"), b"1").unwrap();
        fs::write(dir.path().join("B.gd"), b"2").unwrap();
        let text = format!("B.gd\0{}\na.gd\0{}\n", hex(b"2"), hex(b"1"));
        let want = format!("sha256:{}", hex(text.as_bytes()));
        assert_eq!(mod_hash(dir.path()).unwrap(), want);
    }

    /// Pins Rust against the Python reference (and so the loader, which the
    /// fixture checks against it). The value was obtained once by running,
    /// from the repo root, on a folder holding a.gd="extends Node\n", B.gd="x",
    /// .hidden="h" and sub/b.txt="hello\n":
    ///   python -I -c "import sys,pathlib; sys.path.insert(0,'tools');
    ///   import fixture; print(fixture.mod_hash(pathlib.Path(DIR)))"
    #[test]
    fn hash_matches_python_reference() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a.gd"), b"extends Node\n").unwrap();
        fs::write(dir.path().join("B.gd"), b"x").unwrap();
        fs::write(dir.path().join(".hidden"), b"h").unwrap();
        fs::create_dir(dir.path().join("sub")).unwrap();
        fs::write(dir.path().join("sub").join("b.txt"), b"hello\n").unwrap();
        assert_eq!(
            mod_hash(dir.path()).unwrap(),
            "sha256:81b43baef1deb9905ff9520f40ec6f4ae1ced2a033c6baec93485320aee58b30"
        );
    }

    #[test]
    fn hash_counts_hidden_files() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a.gd"), b"1").unwrap();
        let before = mod_hash(dir.path()).unwrap();
        fs::write(dir.path().join(".secret"), b"2").unwrap();
        assert_ne!(mod_hash(dir.path()).unwrap(), before);
    }

    #[cfg(windows)]
    #[test]
    fn hash_refuses_junction() {
        let dir = tempfile::tempdir().unwrap();
        let target = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a.gd"), b"1").unwrap();
        let link = dir.path().join("lnk");
        let out = std::process::Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .arg(&link)
            .arg(target.path())
            .output()
            .unwrap();
        assert!(out.status.success(), "mklink failed");
        assert!(matches!(mod_hash(dir.path()), Err(HashError::Link(p)) if p == link));
        // Remove the junction itself, never the target's contents.
        fs::remove_dir(&link).unwrap();
    }

    #[test]
    fn hash_refuses_non_ascii_path() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("caf\u{e9}.gd"), b"1").unwrap();
        assert!(matches!(mod_hash(dir.path()), Err(HashError::NonAscii(_))));
    }

    #[test]
    fn hash_caps_file_count() {
        let dir = tempfile::tempdir().unwrap();
        for i in 0..MAX_FILES {
            fs::write(dir.path().join(format!("f{i}")), b"").unwrap();
        }
        assert!(mod_hash(dir.path()).is_ok());
        fs::write(dir.path().join("one-more"), b"").unwrap();
        assert!(matches!(mod_hash(dir.path()), Err(HashError::TooLarge(_))));
    }

    #[test]
    fn hash_caps_depth() {
        // Loader: the mod folder is depth 0; a folder at depth 17 is refused.
        let dir = tempfile::tempdir().unwrap();
        let mut deep = dir.path().to_path_buf();
        for _ in 0..MAX_DEPTH {
            deep.push("d");
        }
        fs::create_dir_all(&deep).unwrap();
        fs::write(deep.join("f"), b"x").unwrap();
        assert!(mod_hash(dir.path()).is_ok(), "16 nested folders is allowed");
        deep.push("d");
        fs::create_dir(&deep).unwrap();
        fs::write(deep.join("f"), b"x").unwrap();
        assert!(matches!(mod_hash(dir.path()), Err(HashError::TooLarge(_))));
    }
}

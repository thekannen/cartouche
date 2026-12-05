//! Install fingerprint (spec §5): size and mtime of the exe and its `.pck`.
//! Here only `stat`; nothing is opened. The loader opens each file read-only
//! for `File.get_len()` (Godot 3.0 has no size-by-path call) and reads no
//! bytes.

use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stamp {
    pub name: String,
    pub size: i64,
    pub mtime: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fingerprint {
    pub exe: Stamp,
    pub pck: Stamp,
}

impl Fingerprint {
    /// Same sizes and mtimes, and the same file names ignoring ASCII case
    /// (Windows file names), as the loader's `_same_fingerprint`.
    pub fn same_install(&self, other: &Fingerprint) -> bool {
        self.exe.same_file(&other.exe) && self.pck.same_file(&other.pck)
    }
}

impl Stamp {
    fn same_file(&self, other: &Stamp) -> bool {
        self.size == other.size
            && self.mtime == other.mtime
            && self.name.eq_ignore_ascii_case(&other.name)
    }
}

/// The fingerprint of `exe` and `<stem>.pck` beside it. A missing pck gives
/// size and mtime -1; a missing exe is an error.
pub fn of(exe: &Path) -> std::io::Result<Fingerprint> {
    let pck = exe.with_extension("pck");
    Ok(Fingerprint {
        exe: stamp(exe)?,
        pck: match stamp(&pck) {
            Ok(stamp) => stamp,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Stamp {
                name: file_name(&pck),
                size: -1,
                mtime: -1,
            },
            Err(e) => return Err(e),
        },
    })
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Whole Unix seconds (truncated toward zero, as Python's `int()` does).
fn stamp(path: &Path) -> std::io::Result<Stamp> {
    let meta = std::fs::metadata(path)?;
    let mtime = match meta.modified()?.duration_since(std::time::UNIX_EPOCH) {
        Ok(d) => d.as_secs() as i64,
        Err(e) => -(e.duration().as_secs() as i64),
    };
    Ok(Stamp {
        name: file_name(path),
        size: meta.len() as i64,
        mtime,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn fingerprint_missing_pck() {
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("Wonderdraft.exe");
        fs::write(&exe, b"12345").unwrap();
        let f = of(&exe).unwrap();
        assert_eq!(f.exe.name, "Wonderdraft.exe");
        assert_eq!(f.exe.size, 5);
        assert!(f.exe.mtime > 0);
        assert_eq!(
            f.pck,
            Stamp {
                name: "Wonderdraft.pck".into(),
                size: -1,
                mtime: -1
            }
        );
    }

    #[test]
    fn fingerprint_with_pck_and_json_shape() {
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("Wonderdraft.exe");
        fs::write(&exe, b"12345").unwrap();
        fs::write(dir.path().join("Wonderdraft.pck"), b"123").unwrap();
        let f = of(&exe).unwrap();
        assert_eq!(f.pck.size, 3);
        let v = serde_json::to_value(&f).unwrap();
        assert_eq!(v["exe"]["name"], "Wonderdraft.exe");
        assert_eq!(v["exe"]["size"], 5);
        assert_eq!(v["pck"]["name"], "Wonderdraft.pck");
        assert!(v["pck"]["mtime"].is_i64());
    }

    #[test]
    fn missing_exe_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        assert!(of(&dir.path().join("nope.exe")).is_err());
    }
}

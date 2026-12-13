//! Install fingerprint (spec §5): size and mtime of the exe and its `.pck`.
//! Here only `stat`; nothing is opened. The loader opens each file read-only
//! for `File.get_len()` (Godot 3.0 has no size-by-path call) and reads no
//! bytes.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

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

/// The fingerprint of `exe` and its pack ([`pck_path`]). A missing pck
/// gives size and mtime -1; a missing exe is an error.
pub fn of(exe: &Path) -> std::io::Result<Fingerprint> {
    let pck = pck_path(exe);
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

/// The pack Wonderdraft loads: `<stem>.pck` beside `exe`; failing that, for
/// an executable in a macOS app's `Contents/MacOS`,
/// `Contents/Resources/<stem>.pck`. Godot looks in the same two places, in
/// this order. Same rule as `loader.gd` (`_pack_path`). With neither file,
/// the path beside `exe`.
pub fn pck_path(exe: &Path) -> PathBuf {
    let beside = exe.with_extension("pck");
    if beside.is_file() {
        return beside;
    }
    let macos = exe.parent();
    let contents = macos.and_then(Path::parent);
    if let (Some(macos), Some(contents), Some(stem)) = (macos, contents, exe.file_stem()) {
        if macos.file_name() == Some("MacOS".as_ref())
            && contents.file_name() == Some("Contents".as_ref())
        {
            let mut name = stem.to_os_string();
            name.push(".pck");
            return contents.join("Resources").join(name);
        }
    }
    beside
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
    fn mac_app_pack_is_in_resources() {
        let dir = tempfile::tempdir().unwrap();
        let contents = dir.path().join("Wonderdraft.app").join("Contents");
        fs::create_dir_all(contents.join("MacOS")).unwrap();
        fs::create_dir_all(contents.join("Resources")).unwrap();
        let exe = contents.join("MacOS").join("Wonderdraft");
        fs::write(&exe, b"12345").unwrap();
        let pck = contents.join("Resources").join("Wonderdraft.pck");
        assert_eq!(pck_path(&exe), pck);
        fs::write(&pck, b"1234").unwrap();
        let f = of(&exe).unwrap();
        assert_eq!(f.exe.name, "Wonderdraft");
        assert_eq!(f.pck.name, "Wonderdraft.pck");
        assert_eq!(f.pck.size, 4);
        // A pack beside the executable comes first, as in Godot.
        fs::write(contents.join("MacOS").join("Wonderdraft.pck"), b"1").unwrap();
        assert_eq!(of(&exe).unwrap().pck.size, 1);
    }

    #[test]
    fn plain_folder_pack_stays_beside_the_exe() {
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("MacOS").join("Wonderdraft.exe");
        assert_eq!(
            pck_path(&exe),
            dir.path().join("MacOS").join("Wonderdraft.pck")
        );
    }

    #[test]
    fn missing_exe_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        assert!(of(&dir.path().join("nope.exe")).is_err());
    }
}

//! Update now on Linux: installs the release's `.deb` (checked against
//! `SHA256SUMS` when downloaded, and again just before installing) with
//! `pkexec apt-get install`, which asks for the owner's password in the
//! system's own dialog. Cartouche never stores or sees the password, and
//! changes nothing without it.

use sha2::{Digest, Sha256};
use std::ffi::OsString;
use std::io;
use std::path::Path;

/// The package name every Cartouche `.deb` has.
pub const PACKAGE: &str = "cartouche";
/// By full path, never through `PATH`: a program planted earlier in the
/// user's `PATH` must not be the one that asks for their password.
const PKEXEC: &str = "/usr/bin/pkexec";
const APT_GET: &str = "/usr/bin/apt-get";

/// Reads a `.deb`'s `Package` and `Version` fields (`dpkg-deb --field`).
pub type ReadFields<'a> = &'a dyn Fn(&Path) -> Result<String, String>;
/// Runs a program with arguments and returns its exit code.
pub type Run<'a> = &'a dyn Fn(&str, &[OsString]) -> io::Result<i32>;

/// `Some(value)` of field `name` in `dpkg-deb --field` output.
fn field<'a>(fields: &'a str, name: &str) -> Option<&'a str> {
    fields.lines().find_map(|line| {
        let (key, value) = line.split_once(':')?;
        (key.trim() == name).then(|| value.trim())
    })
}

/// The package must be Cartouche's, at `version`.
pub fn check_fields(fields: &str, version: &str) -> Result<(), String> {
    let refused =
        |why: String| format!("The downloaded package was refused: {why}. Nothing was changed.");
    match field(fields, "Package") {
        Some(PACKAGE) => {}
        other => return Err(refused(format!("it is {other:?}, not {PACKAGE}"))),
    }
    match field(fields, "Version") {
        Some(v) if v == version => Ok(()),
        other => Err(refused(format!("it is version {other:?}, not {version}"))),
    }
}

/// What to run as root: `apt-get install -y --no-remove <deb>`. The path
/// is absolute, so apt reads it as a file, not a package name;
/// `--no-remove` refuses rather than remove another package unasked.
pub fn install_args(deb: &Path) -> Vec<OsString> {
    vec![
        APT_GET.into(),
        "install".into(),
        "-y".into(),
        "--no-remove".into(),
        deb.as_os_str().to_owned(),
    ]
}

fn by_hand(deb: &Path) -> String {
    format!(
        "You can install it yourself: sudo apt install {}",
        deb.display()
    )
}

/// The file must still be the one checked at download (`sha256`, hex):
/// it waited in a folder the user can write, and is installed as root.
fn check_hash(deb: &Path, sha256: &str) -> Result<(), String> {
    let bytes = std::fs::read(deb)
        .map_err(|e| format!("Cannot read the downloaded update: {e}. Nothing was changed."))?;
    if crate::net::hex(&Sha256::digest(&bytes)) != sha256 {
        return Err(
            "The downloaded package changed after it was checked, so it was refused. \
             Nothing was changed. Check for updates again."
                .into(),
        );
    }
    Ok(())
}

/// Installs `deb` (Cartouche `version`, SHA-256 `sha256` in hex) through
/// `pkexec`. On a refusal before pkexec the file is not worth keeping; on
/// a failed install the messages name it, so the caller keeps it.
pub fn apply(
    deb: &Path,
    version: &str,
    sha256: &str,
    read_fields: ReadFields,
    run: Run,
) -> Result<(), String> {
    if !deb.is_absolute() {
        return Err(format!("{} is not an absolute path.", deb.display()));
    }
    check_fields(&read_fields(deb)?, version)?;
    check_hash(deb, sha256)?;
    match run(PKEXEC, &install_args(deb)) {
        Ok(0) => Ok(()),
        // pkexec: 126, the dialog was dismissed; 127, not authorized, no
        // password dialog could be shown, or apt-get is missing.
        Ok(126 | 127) => Err(format!(
            "The update was not installed: the password was not given, no password \
             dialog could be shown, or apt-get is missing. Nothing was changed. {}",
            by_hand(deb)
        )),
        Ok(code) => Err(format!(
            "The update could not be installed (apt-get exit code {code}). If the \
             package manager reports a half-installed package, run \
             sudo dpkg --configure -a. {}",
            by_hand(deb)
        )),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Err(format!(
            "pkexec is not installed, so Cartouche can't ask for your password. {}",
            by_hand(deb)
        )),
        Err(e) => Err(format!("Cannot run pkexec: {e}. {}", by_hand(deb))),
    }
}

/// The real tools: `dpkg-deb` and `pkexec`.
#[cfg(target_os = "linux")]
pub mod tools {
    use std::ffi::OsString;
    use std::io;
    use std::path::Path;
    use std::process::Command;

    pub fn read_fields(deb: &Path) -> Result<String, String> {
        let out = Command::new("/usr/bin/dpkg-deb")
            .arg("--field")
            .arg(deb)
            .args(["Package", "Version"])
            .output()
            .map_err(|e| format!("Cannot run dpkg-deb: {e}"))?;
        if !out.status.success() {
            return Err(format!(
                "The downloaded package could not be read: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }

    pub fn run(program: &str, args: &[OsString]) -> io::Result<i32> {
        let status = Command::new(program).args(args).status()?;
        Ok(status.code().unwrap_or(-1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::path::PathBuf;

    const FIELDS: &str = "Package: cartouche\nVersion: 1.2.1\n";

    #[test]
    fn fields_must_name_cartouche_at_the_version() {
        assert_eq!(check_fields(FIELDS, "1.2.1"), Ok(()));
        assert!(check_fields(FIELDS, "1.2.2")
            .unwrap_err()
            .contains("not 1.2.2"));
        let other = "Package: evil\nVersion: 1.2.1\n";
        assert!(check_fields(other, "1.2.1")
            .unwrap_err()
            .contains("not cartouche"));
        assert!(check_fields("", "1.2.1").is_err());
    }

    /// A real file at an absolute path on every system (`/home/...` is not
    /// absolute on Windows), and its hash.
    fn deb(dir: &tempfile::TempDir) -> (PathBuf, String) {
        let path = dir.path().join("cartouche-1.2.1-linux-amd64.deb");
        std::fs::write(&path, b"deb bytes").unwrap();
        (path, crate::net::hex(&Sha256::digest(b"deb bytes")))
    }

    #[test]
    fn pkexec_runs_apt_get_on_the_file() {
        let ran = RefCell::new(Vec::new());
        let run = |program: &str, args: &[OsString]| {
            ran.borrow_mut().push((program.to_string(), args.to_vec()));
            Ok(0)
        };
        let dir = tempfile::tempdir().unwrap();
        let (deb, sha) = deb(&dir);
        apply(&deb, "1.2.1", &sha, &|_| Ok(FIELDS.into()), &run).unwrap();
        let ran = ran.into_inner();
        assert_eq!(ran.len(), 1);
        assert_eq!(ran[0].0, "/usr/bin/pkexec");
        assert_eq!(ran[0].1, install_args(&deb));
        assert_eq!(ran[0].1[0], "/usr/bin/apt-get");
        assert!(ran[0].1.iter().any(|a| a == "--no-remove"));
    }

    #[test]
    fn a_wrong_package_is_never_installed() {
        let run = |_: &str, _: &[OsString]| -> io::Result<i32> { panic!("must not run") };
        let dir = tempfile::tempdir().unwrap();
        let (deb, sha) = deb(&dir);
        let e = apply(&deb, "1.2.2", &sha, &|_| Ok(FIELDS.into()), &run).unwrap_err();
        assert!(e.contains("refused"), "{e}");
        let e = apply(
            Path::new("x.deb"),
            "1.2.1",
            &sha,
            &|_| Ok(FIELDS.into()),
            &run,
        )
        .unwrap_err();
        assert!(e.contains("absolute"), "{e}");
        // Swapped after the download check: refused before pkexec.
        std::fs::write(&deb, b"other bytes").unwrap();
        let e = apply(&deb, "1.2.1", &sha, &|_| Ok(FIELDS.into()), &run).unwrap_err();
        assert!(e.contains("changed after it was checked"), "{e}");
    }

    #[test]
    fn outcomes_are_explained() {
        let dir = tempfile::tempdir().unwrap();
        let (deb, sha) = deb(&dir);
        let fields = |_: &Path| Ok(FIELDS.to_string());
        let by_hand = format!("sudo apt install {}", deb.display());
        for (code, says) in [
            (126, "password"),
            (127, "apt-get is missing"),
            (100, "exit code 100"),
        ] {
            let e = apply(&deb, "1.2.1", &sha, &fields, &|_, _| Ok(code)).unwrap_err();
            assert!(e.contains(says), "{code}: {e}");
            assert!(e.contains(&by_hand), "{e}");
        }
        let missing = |_: &str, _: &[OsString]| Err(io::Error::from(io::ErrorKind::NotFound));
        let e = apply(&deb, "1.2.1", &sha, &fields, &missing).unwrap_err();
        assert!(e.contains("pkexec is not installed"), "{e}");
    }
}

//! Update now on macOS: replaces `Cartouche.app` with the release's
//! notarized build, beside it in the same folder.
//!
//! The release zip (`cartouche-<version>-macos-universal.zip`, already
//! checked against `SHA256SUMS`) is unpacked with `ditto` into a hidden
//! folder next to the app. The new app must be validly signed, by the same
//! team as the running one, accepted by Gatekeeper (notarized) and of the
//! version asked for. Then two renames swap it in: the running app moves
//! aside and the new one takes its name. If the second rename fails the
//! first is undone. Cartouche never writes inside an app bundle; it only
//! moves whole bundles.

use std::fs;
use std::path::{Path, PathBuf};

/// The app's name, in the release zip and on disk.
pub const APP_NAME: &str = "Cartouche.app";
const STAGING_PREFIX: &str = ".cartouche-update-";
const OLD_PREFIX: &str = ".Cartouche-old-";

/// Unpacks a zip into a folder (`ditto -x -k`).
pub type Unzip<'a> = &'a dyn Fn(&Path, &Path) -> Result<(), String>;
/// Checks a new app (first) against the running one (second) and the
/// version asked for.
pub type Verify<'a> = &'a dyn Fn(&Path, &Path, &str) -> Result<(), String>;

/// The app bundle a manager in `app_dir` (`…/Cartouche.app/Contents/MacOS`)
/// runs from, or `None` when it does not run from an app.
pub fn bundle_of(app_dir: &Path) -> Option<PathBuf> {
    let contents = app_dir
        .file_name()
        .is_some_and(|n| n == "MacOS")
        .then(|| app_dir.parent())??;
    let bundle = contents
        .file_name()
        .is_some_and(|n| n == "Contents")
        .then(|| contents.parent())??;
    bundle
        .extension()
        .is_some_and(|e| e == "app")
        .then(|| bundle.to_path_buf())
}

fn suffix() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or_default();
    format!("{nanos:x}-{:x}", std::process::id())
}

/// Removes what an interrupted update left beside `bundle`: unpacked
/// releases and the previous app. Only while `bundle` itself is there, so
/// the one copy of Cartouche is never removed.
pub fn clean_leftovers(bundle: &Path) {
    let Some(parent) = bundle.parent() else {
        return;
    };
    if !bundle.is_dir() {
        return;
    }
    let Ok(entries) = fs::read_dir(parent) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let ours = name.starts_with(STAGING_PREFIX)
            || (name.starts_with(OLD_PREFIX) && name.ends_with(".app"));
        if ours && entry.path() != bundle {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

/// A folder itself, not a link to one.
fn real_dir(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_dir())
}

/// The one `Cartouche.app` in an unpacked release: at its top or in its one
/// top folder. A link is never followed, so what is checked and moved is
/// the folder in the release itself.
fn find_app(staging: &Path) -> Result<PathBuf, String> {
    let mut found = Vec::new();
    let direct = staging.join(APP_NAME);
    if real_dir(&direct) {
        found.push(direct);
    }
    for entry in fs::read_dir(staging).map_err(|e| e.to_string())?.flatten() {
        let app = entry.path().join(APP_NAME);
        if real_dir(&entry.path()) && real_dir(&app) {
            found.push(app);
        }
    }
    match found.len() {
        1 => Ok(found.remove(0)),
        0 => Err(format!("The downloaded release has no {APP_NAME}.")),
        _ => Err(format!(
            "The downloaded release has more than one {APP_NAME}."
        )),
    }
}

fn cannot_write(parent: &Path, e: impl std::fmt::Display) -> String {
    format!(
        "Cartouche can't replace itself in {} ({e}). Nothing was changed. \
         Get the new version from the release page, or move Cartouche to a \
         folder you can change, such as Applications.",
        parent.display()
    )
}

/// Installs the release `zip` in place of `bundle`. On success the new app
/// is at `bundle`, and the old one is gone; on failure `bundle` is as it was.
pub fn apply(
    bundle: &Path,
    zip: &Path,
    version: &str,
    unzip: Unzip,
    verify: Verify,
) -> Result<(), String> {
    let parent = bundle
        .parent()
        .ok_or_else(|| format!("{} has no folder.", bundle.display()))?;
    clean_leftovers(bundle);
    let staging = parent.join(format!("{STAGING_PREFIX}{}", suffix()));
    fs::create_dir(&staging).map_err(|e| cannot_write(parent, e))?;
    let result = unzip(zip, &staging)
        .and_then(|()| find_app(&staging))
        .and_then(|new| verify(&new, bundle, version).map(|()| new))
        .and_then(|new| swap(bundle, &new));
    let _ = fs::remove_dir_all(&staging);
    result
}

fn swap(bundle: &Path, new: &Path) -> Result<(), String> {
    let parent = bundle.parent().expect("checked by apply");
    let old = parent.join(format!("{OLD_PREFIX}{}.app", suffix()));
    fs::rename(bundle, &old).map_err(|e| cannot_write(parent, e))?;
    if let Err(e) = fs::rename(new, bundle) {
        return match fs::rename(&old, bundle) {
            Ok(()) => Err(cannot_write(parent, e)),
            Err(back) => Err(format!(
                "The update stopped halfway ({e}), and the previous Cartouche could not be \
                 put back ({back}). It is at {}: rename it to {APP_NAME}, or download \
                 Cartouche again from the release page.",
                old.display()
            )),
        };
    }
    let _ = fs::remove_dir_all(&old);
    Ok(())
}

/// The `TeamIdentifier=` that `codesign -dv` prints (to stderr), unless it
/// is missing or "not set".
pub fn team_id(codesign_details: &str) -> Option<String> {
    codesign_details
        .lines()
        .find_map(|line| line.strip_prefix("TeamIdentifier="))
        .map(str::trim)
        .filter(|id| !id.is_empty() && *id != "not set")
        .map(str::to_string)
}

/// Cartouche's bundle identifier (`tauri.conf.json`).
pub const IDENTIFIER: &str = "com.knownframe.cartouche";

/// The code requirement an update must meet: signed through Apple's
/// certificate chain (not a self-made certificate with our team's name),
/// as Cartouche, by `team`. `None` for a team ID that is not plain
/// letters and digits, which never goes into the requirement.
pub fn requirement(team: &str) -> Option<String> {
    (!team.is_empty() && team.chars().all(|c| c.is_ascii_alphanumeric())).then(|| {
        format!(
            "anchor apple generic and identifier \"{IDENTIFIER}\" and \
             certificate leaf[subject.OU] = \"{team}\""
        )
    })
}

/// The real tools: `ditto`, `codesign`, `spctl` and `PlistBuddy`.
#[cfg(target_os = "macos")]
pub mod tools {
    use std::path::Path;
    use std::process::Command;

    fn run(program: &str, args: &[&std::ffi::OsStr]) -> Result<std::process::Output, String> {
        Command::new(program)
            .args(args)
            .output()
            .map_err(|e| format!("Cannot run {program}: {e}"))
    }

    pub fn unzip(zip: &Path, dest: &Path) -> Result<(), String> {
        let out = run(
            "/usr/bin/ditto",
            &[
                "-x".as_ref(),
                "-k".as_ref(),
                zip.as_os_str(),
                dest.as_os_str(),
            ],
        )?;
        if out.status.success() {
            Ok(())
        } else {
            Err(format!(
                "The downloaded release could not be unpacked: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ))
        }
    }

    fn team(app: &Path) -> Option<String> {
        let out = run(
            "/usr/bin/codesign",
            &["-dv".as_ref(), "--verbose=2".as_ref(), app.as_os_str()],
        )
        .ok()?;
        super::team_id(&String::from_utf8_lossy(&out.stderr))
    }

    pub fn verify(new: &Path, current: &Path, version: &str) -> Result<(), String> {
        let refused = |why: &str| {
            format!("The downloaded Cartouche was refused: {why}. Nothing was changed.")
        };
        let not_signed = || {
            "This Cartouche is not signed, so it can't check an update. Get the new version \
             from the release page."
                .to_string()
        };
        let ours = team(current).ok_or_else(not_signed)?;
        let requirement = super::requirement(&ours).ok_or_else(not_signed)?;
        let mut with = std::ffi::OsString::from("-R=");
        with.push(&requirement);
        let signed = run(
            "/usr/bin/codesign",
            &[
                "--verify".as_ref(),
                "--deep".as_ref(),
                "--strict".as_ref(),
                with.as_os_str(),
                new.as_os_str(),
            ],
        )?;
        if !signed.status.success() {
            return Err(refused(
                "its signature is not valid, or it is not Cartouche signed by the same developer",
            ));
        }
        let assessed = run(
            "/usr/sbin/spctl",
            &[
                "--assess".as_ref(),
                "--type".as_ref(),
                "execute".as_ref(),
                new.as_os_str(),
            ],
        )?;
        if !assessed.status.success() {
            return Err(refused("macOS does not accept it (it is not notarized)"));
        }
        // PlistBuddy, not `plutil -extract … raw`, which macOS 11 lacks.
        let plist = new.join("Contents/Info.plist");
        let out = run(
            "/usr/libexec/PlistBuddy",
            &[
                "-c".as_ref(),
                "Print :CFBundleShortVersionString".as_ref(),
                plist.as_os_str(),
            ],
        )?;
        if !out.status.success() {
            return Err(refused("its version could not be read"));
        }
        let found = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if found != version {
            return Err(refused(&format!("it is version {found:?}, not {version}")));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(at: &Path, marker: &str) {
        fs::create_dir_all(at.join("Contents/MacOS")).unwrap();
        fs::write(at.join("Contents/MacOS/marker"), marker).unwrap();
    }

    fn marker(bundle: &Path) -> String {
        fs::read_to_string(bundle.join("Contents/MacOS/marker")).unwrap()
    }

    /// An "unzip" that lays out a release folder holding a new app.
    fn fake_unzip(zip: &Path, dest: &Path) -> Result<(), String> {
        let top = dest.join("cartouche-1.2.1-macos-universal");
        app(&top.join(APP_NAME), &fs::read_to_string(zip).unwrap());
        fs::write(top.join("LICENSE"), "MIT").unwrap();
        Ok(())
    }

    fn setup() -> (tempfile::TempDir, PathBuf, PathBuf) {
        let temp = tempfile::tempdir().unwrap();
        let apps = temp.path().join("Applications");
        let bundle = apps.join(APP_NAME);
        app(&bundle, "old");
        let zip = temp.path().join("release.zip");
        fs::write(&zip, "new").unwrap();
        (temp, bundle, zip)
    }

    fn only_the_app(bundle: &Path) {
        let names: Vec<String> = fs::read_dir(bundle.parent().unwrap())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, [APP_NAME], "nothing is left beside the app");
    }

    #[test]
    fn bundle_of_finds_the_app() {
        let dir = Path::new("/Applications/Cartouche.app/Contents/MacOS");
        assert_eq!(
            bundle_of(dir),
            Some(PathBuf::from("/Applications/Cartouche.app"))
        );
        assert_eq!(bundle_of(Path::new("/usr/bin")), None);
        assert_eq!(bundle_of(Path::new("/x/Contents/MacOS")), None);
        assert_eq!(bundle_of(Path::new("/x/y.app/Other/MacOS")), None);
    }

    #[test]
    fn a_good_release_replaces_the_app() {
        let (_temp, bundle, zip) = setup();
        let ok = |new: &Path, current: &Path, version: &str| {
            assert_eq!(marker(new), "new");
            assert_eq!(marker(current), "old");
            assert_eq!(version, "1.2.1");
            Ok(())
        };
        apply(&bundle, &zip, "1.2.1", &fake_unzip, &ok).unwrap();
        assert_eq!(marker(&bundle), "new");
        only_the_app(&bundle);
    }

    #[test]
    fn a_refused_release_changes_nothing() {
        let (_temp, bundle, zip) = setup();
        let refuse = |_: &Path, _: &Path, _: &str| Err("not signed".to_string());
        let e = apply(&bundle, &zip, "1.2.1", &fake_unzip, &refuse).unwrap_err();
        assert_eq!(e, "not signed");
        assert_eq!(marker(&bundle), "old");
        only_the_app(&bundle);
    }

    #[test]
    fn a_release_without_the_app_is_refused() {
        let (_temp, bundle, zip) = setup();
        let empty = |_: &Path, dest: &Path| {
            fs::create_dir(dest.join("cartouche-1.2.1")).unwrap();
            Ok(())
        };
        let ok = |_: &Path, _: &Path, _: &str| Ok(());
        let e = apply(&bundle, &zip, "1.2.1", &empty, &ok).unwrap_err();
        assert!(e.contains("has no Cartouche.app"), "{e}");
        assert_eq!(marker(&bundle), "old");
        only_the_app(&bundle);
    }

    #[test]
    fn leftovers_go_only_while_the_app_is_there() {
        let (_temp, bundle, _) = setup();
        let parent = bundle.parent().unwrap();
        let old = parent.join(".Cartouche-old-1.app");
        app(&old, "older");
        fs::create_dir(parent.join(".cartouche-update-1")).unwrap();
        fs::create_dir(parent.join("Other.app")).unwrap();
        clean_leftovers(&bundle);
        assert!(!old.exists());
        assert!(!parent.join(".cartouche-update-1").exists());
        assert!(
            parent.join("Other.app").exists(),
            "other apps are left alone"
        );

        // Cut off between the renames: the previous app is the only copy.
        app(&old, "older");
        fs::rename(&bundle, parent.join("moved")).unwrap();
        clean_leftovers(&bundle);
        assert!(old.exists(), "the only copy is kept");
    }

    #[test]
    fn requirements_name_apple_cartouche_and_the_team() {
        let r = requirement("ABCDE12345").unwrap();
        assert!(r.starts_with("anchor apple generic and identifier \"com.knownframe.cartouche\""));
        assert!(r.ends_with("certificate leaf[subject.OU] = \"ABCDE12345\""));
        assert_eq!(requirement(""), None);
        assert_eq!(requirement("AB\" or true"), None);
    }

    #[cfg(unix)]
    #[test]
    fn a_linked_app_in_a_release_is_never_used() {
        let temp = tempfile::tempdir().unwrap();
        let elsewhere = temp.path().join("elsewhere");
        app(&elsewhere.join(APP_NAME), "linked");
        let staging = temp.path().join("staging");
        fs::create_dir_all(staging.join("top")).unwrap();
        std::os::unix::fs::symlink(elsewhere.join(APP_NAME), staging.join("top").join(APP_NAME))
            .unwrap();
        assert!(find_app(&staging).unwrap_err().contains("has no"));
        fs::remove_dir_all(staging.join("top")).unwrap();
        std::os::unix::fs::symlink(&elsewhere, staging.join("top")).unwrap();
        assert!(find_app(&staging).unwrap_err().contains("has no"));
        fs::remove_dir(staging.join("top")).ok();
        fs::remove_file(staging.join("top")).ok();
        app(&staging.join(APP_NAME), "direct");
        assert_eq!(find_app(&staging).unwrap(), staging.join(APP_NAME));
    }

    #[test]
    fn team_ids_are_read() {
        let details =
            "Executable=/x\nIdentifier=com.knownframe.cartouche\nTeamIdentifier=ABCDE12345\n";
        assert_eq!(team_id(details), Some("ABCDE12345".into()));
        assert_eq!(team_id("TeamIdentifier=not set\n"), None);
        assert_eq!(team_id("Identifier=x\n"), None);
    }

    /// The real tools on a real release: `CARTOUCHE_MAC_ZIP` names a
    /// release's macOS zip and `CARTOUCHE_MAC_VERSION` its version. Its app
    /// is unpacked as "the running app", then replaced by the same zip.
    /// `cargo test -p cartouche-core mac_update -- --ignored`
    #[cfg(target_os = "macos")]
    #[test]
    #[ignore = "needs a signed release zip"]
    fn real_tools_on_a_real_release() {
        let zip = PathBuf::from(std::env::var_os("CARTOUCHE_MAC_ZIP").expect("CARTOUCHE_MAC_ZIP"));
        let version = std::env::var("CARTOUCHE_MAC_VERSION").expect("CARTOUCHE_MAC_VERSION");
        let temp = tempfile::tempdir().unwrap();
        let unpacked = temp.path().join("first");
        fs::create_dir(&unpacked).unwrap();
        tools::unzip(&zip, &unpacked).unwrap();
        let apps = temp.path().join("Applications");
        fs::create_dir(&apps).unwrap();
        let bundle = apps.join(APP_NAME);
        fs::rename(find_app(&unpacked).unwrap(), &bundle).unwrap();

        let e = apply(&bundle, &zip, "0.0.1", &tools::unzip, &tools::verify).unwrap_err();
        assert!(e.contains("not 0.0.1"), "{e}");
        apply(&bundle, &zip, &version, &tools::unzip, &tools::verify).unwrap();
        assert!(bundle.join("Contents/Info.plist").is_file());
        only_the_app(&bundle);
        tools::verify(&bundle, &bundle, &version).unwrap();
    }
}

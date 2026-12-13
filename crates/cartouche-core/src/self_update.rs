//! Names and layout rules for Cartouche's in-app update: where the staged
//! files go, how a release's `SHA256SUMS` is read, and which release zips are
//! accepted (one top folder, flat files with plain names, both programs).

use std::fs;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};

use crate::app_update::{is_newer, valid_version};
use crate::net::{self, ListBase};

/// The folder beside the manager where an update is staged.
pub const STAGING: &str = ".cartouche-update";

const MANAGER_EXE: &str = "cartouche-manager.exe";
const CLI_EXE: &str = "cartouche.exe";
const MAX_FILES: usize = 32;
const MAX_FILE_BYTES: u64 = 256 * 1024 * 1024;

/// A release's Windows zip file name.
pub fn zip_name(version: &str) -> String {
    format!("cartouche-{version}-windows-x64.zip")
}

/// The release file Update now installs on `system` (as
/// `platform::current` names it): the Windows zip, the macOS app's zip, or
/// the Linux `.deb`.
pub fn asset_name(version: &str, system: &str) -> String {
    match system {
        "macos" => format!("cartouche-{version}-macos-universal.zip"),
        "linux" => format!("cartouche-{version}-linux-amd64.deb"),
        _ => zip_name(version),
    }
}

/// The lowercase hex hash `sums` (`sha256sum` output: `<hash>  <name>` or
/// `<hash> *<name>`) lists for exactly `file`.
pub fn sums_hash(sums: &str, file: &str) -> Option<String> {
    for line in sums.lines() {
        let line = line.trim_end_matches('\r');
        let Some((hash, rest)) = line.split_once(' ') else {
            continue;
        };
        let name = rest
            .strip_prefix(' ')
            .or_else(|| rest.strip_prefix('*'))
            .unwrap_or(rest);
        if name == file && !hash.is_empty() && hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

const SUMS_FILE: &str = "SHA256SUMS";
const MAX_SUMS_BYTES: u64 = 16 * 1024;
const MAX_ZIP_BYTES: u64 = 64 * 1024 * 1024;
const DOWNLOAD_TIME: Duration = Duration::from_secs(300);

/// A release file (`asset_name`: a zip, or the Linux `.deb`) saved to
/// disk and checked against `SHA256SUMS`.
#[derive(Debug)]
pub struct Downloaded {
    pub zip: PathBuf,
    /// Lowercase hex, as `SHA256SUMS` lists it.
    pub sha256: String,
    pub version: String,
}

/// Fetches `version`'s zip into `dest` (created if missing), only when it is
/// newer than `current`, and saves it only when its hash is the one the
/// release's `SHA256SUMS` lists. Nothing is saved on any failure.
pub fn download(
    base: &ListBase,
    current: &str,
    version: &str,
    dest: &Path,
) -> Result<Downloaded, String> {
    if !valid_version(version) || !is_newer(current, version) {
        return Err(format!(
            "Version {version} is not a newer release than {current}. Nothing was downloaded."
        ));
    }
    let name = asset_name(version, crate::platform::current());
    let deadline = Instant::now() + DOWNLOAD_TIME;
    let sums = net::fetch_file(base, SUMS_FILE, deadline, MAX_SUMS_BYTES)?;
    let sums = String::from_utf8_lossy(&sums);
    let want = sums_hash(&sums, &name).ok_or_else(|| {
        format!(
            "{SUMS_FILE} has no line for {name}. A newer release may have just come out: \
             check for updates again. Nothing was downloaded."
        )
    })?;
    let bytes = net::fetch_file(base, &name, deadline, MAX_ZIP_BYTES)?;
    let got = net::hex(&Sha256::digest(&bytes));
    if got != want {
        return Err(format!(
            "{name} does not match its hash in {SUMS_FILE}. Nothing was saved."
        ));
    }
    fs::create_dir_all(dest).map_err(|e| format!("Cannot create {}: {e}", dest.display()))?;
    let zip = dest.join(&name);
    let part = dest.join(format!("{name}.part"));
    fs::write(&part, &bytes).map_err(|e| format!("Cannot save {name}: {e}"))?;
    if let Err(e) = fs::rename(&part, &zip) {
        let _ = fs::remove_file(&part);
        return Err(format!("Cannot save {name}: {e}"));
    }
    Ok(Downloaded {
        zip,
        sha256: got,
        version: version.to_string(),
    })
}

/// One file of a release, by its plain name.
pub struct ReleaseFile {
    pub name: String,
    pub bytes: Vec<u8>,
}

/// Files the updater keeps in the staging folder itself.
const MARKERS: [&str; 2] = ["swap-started", "swap-done"];

/// Windows device names, which name a device whatever the extension.
fn reserved_device(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or("").to_ascii_lowercase();
    match stem.as_str() {
        "con" | "prn" | "aux" | "nul" => true,
        _ => {
            (stem.starts_with("com") || stem.starts_with("lpt"))
                && stem.len() == 4
                && matches!(stem.as_bytes()[3], b'1'..=b'9')
        }
    }
}

/// A plain file name that means the same on Windows as it reads: letters,
/// digits, `.`, `_`, `-`; not hidden, no trailing dot, not a leftover `.old`
/// (any case), not a device name and not one of the updater's own markers.
fn plain_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    !name.is_empty()
        && !name.starts_with('.')
        && !name.ends_with('.')
        && !lower.ends_with(".old")
        && !reserved_device(name)
        && !MARKERS.contains(&lower.as_str())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

/// The folder every release zip holds, so an install keeps one name
/// (`C:\Tools\Cartouche`) through updates.
pub const TOP_FOLDER: &str = "Cartouche";

/// The files of a release zip, if it follows the layout:
/// everything inside one folder `Cartouche/` (exact case), flat,
/// with plain names (no two alike in any case), at most 32 files, and both programs present. Programs
/// come last, `cartouche-manager.exe` then `cartouche.exe`. The folder carries no
/// version: the hash from the release's own `SHA256SUMS` binds the zip to it.
pub fn read_release(zip: &[u8]) -> Result<Vec<ReleaseFile>, String> {
    let mut archive = zip::ZipArchive::new(Cursor::new(zip))
        .map_err(|e| format!("the release is not a readable zip: {e}"))?;
    let top = TOP_FOLDER;
    let mut files: Vec<ReleaseFile> = Vec::new();
    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|e| format!("the release zip has a bad entry: {e}"))?;
        let raw = entry
            .name()
            .map_err(|e| format!("the release zip has an unreadable name: {e}"))?
            .into_owned();
        let Some(rest) = raw.strip_prefix(top).and_then(|r| r.strip_prefix('/')) else {
            return Err(format!("`{raw}` is not inside `{top}/`"));
        };
        if rest.is_empty() {
            continue; // the top folder's own entry
        }
        if !plain_name(rest) {
            return Err(format!("`{raw}` is not a plain file name in `{top}/`"));
        }
        if files.len() >= MAX_FILES {
            return Err(format!("the release has more than {MAX_FILES} files"));
        }
        if files.iter().any(|f| f.name.eq_ignore_ascii_case(rest)) {
            return Err(format!("`{rest}` is in the release twice"));
        }
        let mut bytes = Vec::new();
        entry
            .by_ref()
            .take(MAX_FILE_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| format!("could not read `{rest}` from the release: {e}"))?;
        if bytes.len() as u64 > MAX_FILE_BYTES {
            return Err(format!("`{rest}` in the release is too large"));
        }
        files.push(ReleaseFile {
            name: rest.to_string(),
            bytes,
        });
    }
    for exe in [MANAGER_EXE, CLI_EXE] {
        if !files.iter().any(|f| f.name == exe) {
            return Err(format!("the release has no `{exe}`"));
        }
    }
    let (mut exes, mut rest): (Vec<_>, Vec<_>) = files
        .into_iter()
        .partition(|f| f.name == MANAGER_EXE || f.name == CLI_EXE);
    exes.sort_by_key(|f| f.name == CLI_EXE);
    rest.extend(exes);
    Ok(rest)
}

const PROBE: &str = ".cartouche-write-probe";

/// Whether this process can write in `install`: creates and removes a probe
/// file there.
pub fn writable(install: &Path) -> bool {
    let probe = install.join(PROBE);
    fs::write(&probe, b"").is_ok() && fs::remove_file(&probe).is_ok()
}

/// What [`recover`] found.
#[derive(Debug, PartialEq, Eq)]
pub enum Recovered {
    /// Nothing to put back or tidy.
    Nothing,
    /// A finished (or never started) update's leftovers were removed, or as
    /// many as could be: a listed `.old` still in use waits for the next start.
    Tidied,
    /// An interrupted swap was undone: the earlier version is back.
    PutBack,
}

fn old_path(install: &Path, name: &str) -> PathBuf {
    install.join(format!("{name}.old"))
}

fn exists(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}

/// Marks a name in `swap-started` that did not exist in the install folder
/// before the swap.
const NEW_MARK: char = '+';

/// One name of a swap, and whether it was new to the install folder.
struct Listed {
    name: String,
    new: bool,
}

/// The names `swap-started` lists, one per line, each marked with
/// [`NEW_MARK`] if new; only plain names count.
fn swap_list(staging: &Path) -> Vec<Listed> {
    let Ok(text) = fs::read_to_string(staging.join(MARKERS[0])) else {
        return Vec::new();
    };
    // A last line with no line feed was cut off mid-write: ignore it.
    let whole = match text.rfind('\n') {
        Some(end) => &text[..end],
        None => "",
    };
    // `lines` also drops a carriage return before each line feed.
    whole
        .lines()
        .filter_map(|line| {
            let (name, new) = match line.strip_prefix(NEW_MARK) {
                Some(name) => (name, true),
                None => (line, false),
            };
            plain_name(name).then(|| Listed {
                name: name.to_string(),
                new,
            })
        })
        .collect()
}

/// Move `path` into staging as `name`, or else remove it.
fn back_to_staging(path: &Path, staging: &Path, name: &str) -> Result<(), String> {
    if fs::rename(path, staging.join(name)).is_ok() {
        return Ok(());
    }
    fs::remove_file(path).map_err(|e| format!("`{name}` ({e})"))
}

/// Clean up after an earlier update, at every start and before every update.
/// Only files the update's `swap-started` list names (and their `.old`) are
/// touched; with no staging folder nothing is.
///
/// A swap that was started and not finished (`swap-started` without
/// `swap-done`) is undone: each listed `<name>.old` goes back to `<name>`, the
/// new `<name>` going back to staging (or removed), and a listed file new to
/// the folder in that release (marked in the list) that was already placed goes
/// back to staging. After a
/// finished swap the listed `.old` files are removed; the staging folder (with
/// the list) stays until all of them are gone.
pub fn recover(install: &Path) -> Result<Recovered, String> {
    let staging = install.join(STAGING);
    if !staging.is_dir() {
        return Ok(Recovered::Nothing);
    }
    let started = staging.join(MARKERS[0]).is_file();
    let done = staging.join(MARKERS[1]).is_file();
    if !started {
        // Staged but never swapped: nothing outside staging was touched.
        let _ = fs::remove_dir_all(&staging);
        return Ok(Recovered::Tidied);
    }
    let listed = swap_list(&staging);
    if done {
        for item in &listed {
            let _ = fs::remove_file(old_path(install, &item.name));
        }
        if !listed.iter().any(|i| exists(&old_path(install, &i.name))) {
            let _ = fs::remove_dir_all(&staging);
        }
        return Ok(Recovered::Tidied);
    }
    let mut put_back = false;
    let mut failures = Vec::new();
    for Listed { name, new } in &listed {
        let current = install.join(name);
        let old = old_path(install, name);
        if exists(&old) {
            put_back = true;
            if exists(&current) {
                if let Err(e) = back_to_staging(&current, &staging, name) {
                    failures.push(e);
                    continue;
                }
            }
            if let Err(e) = fs::rename(&old, &current) {
                failures.push(format!("`{name}.old` ({e})"));
            }
        } else if *new && exists(&current) && !exists(&staging.join(name)) {
            // New to the folder in that release, and already placed. Only a
            // marked name: an unmarked one may be the old file put back.
            put_back = true;
            if let Err(e) = back_to_staging(&current, &staging, name) {
                failures.push(e);
            }
        }
    }
    if !failures.is_empty() {
        return Err(format!(
            "An update was interrupted and could not be put back: {}",
            failures.join(", ")
        ));
    }
    if fs::remove_dir_all(&staging).is_err() {
        // At least don't report this swap as interrupted again.
        let _ = fs::remove_file(staging.join(MARKERS[0]));
    }
    Ok(if put_back {
        Recovered::PutBack
    } else {
        Recovered::Nothing
    })
}

/// Update the Cartouche installed in `install` to `version` from the release
/// `zip`, whose SHA-256 must be `expected_sha256`. Files the release lacks are
/// left in place. On error the earlier version is kept (or, if the process is
/// cut off mid-swap, put back by the next [`recover`]).
pub fn apply(
    install: &Path,
    zip: &[u8],
    expected_sha256: &str,
    version: &str,
) -> Result<(), String> {
    recover(install)?;
    // 1. Check the hash of the bytes in hand, then 2. the layout.
    let actual = net::hex(&Sha256::digest(zip));
    if !actual.eq_ignore_ascii_case(expected_sha256.trim()) {
        return Err(format!(
            "The download does not match its published SHA-256 (expected {expected_sha256}, got {actual})."
        ));
    }
    let files = read_release(zip)
        .map_err(|e| format!("The Cartouche {version} download is not a release: {e}"))?;
    // 3. Stage.
    let staging = install.join(STAGING);
    if staging.is_dir() {
        fs::remove_dir_all(&staging)
            .map_err(|e| format!("could not remove the earlier `{STAGING}` folder: {e}"))?;
    }
    fs::create_dir(&staging).map_err(|e| format!("could not create `{STAGING}`: {e}"))?;
    let abandon = |error: String| {
        let _ = fs::remove_dir_all(&staging);
        Err(error)
    };
    for file in &files {
        if let Err(e) = fs::write(staging.join(&file.name), &file.bytes) {
            return abandon(format!("could not stage `{}`: {e}", file.name));
        }
    }
    let names: Vec<String> = files.into_iter().map(|f| f.name).collect();
    // Every listed `.old` present during the swap must belong to it (see
    // `recover`); other `.old` files are not ours and are left alone.
    for name in &names {
        let old = old_path(install, name);
        if exists(&old) {
            if let Err(e) = fs::remove_file(&old) {
                return abandon(format!(
                    "A leftover {name}.old from an earlier update can't be removed: {e}"
                ));
            }
        }
    }
    // 4. Swap, with the names being swapped, in order, in `swap-started`;
    // names not yet in the folder are marked so `recover` may take them out.
    let list: String = names
        .iter()
        .map(|n| {
            let mark = if exists(&install.join(n)) {
                String::new()
            } else {
                NEW_MARK.to_string()
            };
            format!("{mark}{n}\n")
        })
        .collect();
    // On disk before the first rename, so a cut-off swap can be put back.
    let started = (|| {
        use std::io::Write;
        let mut f = fs::File::create(staging.join(MARKERS[0]))?;
        f.write_all(list.as_bytes())?;
        f.sync_all()
    })();
    if let Err(e) = started {
        return abandon(format!("could not start the swap: {e}"));
    }
    let swapped =
        swap_with(install, &staging, &names, &|from, to| fs::rename(from, to)).and_then(|()| {
            fs::write(staging.join(MARKERS[1]), b"")
                .map_err(|e| format!("could not finish the swap: {e}"))
        });
    if let Err(error) = swapped {
        // Puts back whatever the undo could not, and removes staging.
        return match recover(install) {
            Ok(_) => Err(format!("{error}; the earlier version was kept.")),
            Err(more) => Err(format!("{error}; {more}")),
        };
    }
    // 5. Tidy what can go now; a running program's `.old` waits for `recover`.
    for name in &names {
        let _ = fs::remove_file(old_path(install, name));
        let _ = fs::remove_file(staging.join(name));
    }
    Ok(())
}

/// Swap each staged file in `names`, in order, into `install`: the current
/// `<name>` (if any) becomes `<name>.old`, then the staged file becomes
/// `<name>`. `rename` does those moves. On error, what was done is undone in
/// reverse with `std::fs::rename` (new file back to staging, `.old` back).
fn swap_with(
    install: &Path,
    staged: &Path,
    names: &[String],
    rename: &dyn Fn(&Path, &Path) -> std::io::Result<()>,
) -> Result<(), String> {
    // (name, moved aside to `.old`, staged file placed)
    let mut done: Vec<(&str, bool, bool)> = Vec::new();
    let mut failure = None;
    for name in names {
        let target = install.join(name);
        let aside = exists(&target);
        if aside {
            if let Err(e) = rename(&target, &old_path(install, name)) {
                failure = Some(format!("could not move `{name}` aside: {e}"));
                break;
            }
        }
        if let Err(e) = rename(&staged.join(name), &target) {
            done.push((name, aside, false));
            failure = Some(format!("could not replace `{name}`: {e}"));
            break;
        }
        done.push((name, aside, true));
    }
    let Some(failure) = failure else {
        return Ok(());
    };
    let mut stuck = Vec::new();
    for (name, aside, placed) in done.into_iter().rev() {
        let target = install.join(name);
        if placed
            && fs::rename(&target, staged.join(name)).is_err()
            && fs::remove_file(&target).is_err()
        {
            stuck.push(name.to_string());
            continue;
        }
        if aside && fs::rename(old_path(install, name), &target).is_err() {
            stuck.push(name.to_string());
        }
    }
    if stuck.is_empty() {
        Err(format!("The update could not be applied ({failure})"))
    } else {
        Err(format!(
            "The update could not be applied ({failure}) or fully undone ({})",
            stuck.join(", ")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    const SIX: [&str; 6] = [
        "README.md",
        "LICENSE",
        "NOTICE.md",
        "loader.zip",
        "cartouche-manager.exe",
        "cartouche.exe",
    ];

    fn zip_of(names: &[&str]) -> Vec<u8> {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for name in names {
            let options = zip::write::SimpleFileOptions::default();
            if name.ends_with('/') {
                zip.add_directory(*name, options).unwrap();
            } else {
                zip.start_file(*name, options).unwrap();
                zip.write_all(name.as_bytes()).unwrap();
            }
        }
        zip.finish().unwrap().into_inner()
    }

    fn under(top: &str, names: &[&str]) -> Vec<u8> {
        let full: Vec<String> = names.iter().map(|n| format!("{top}/{n}")).collect();
        let refs: Vec<&str> = full.iter().map(String::as_str).collect();
        zip_of(&refs)
    }

    const TOP: &str = "Cartouche";

    fn release_folder(zip: &[u8], sums_hash_hex: Option<&str>) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let name = asset_name("1.0.1", crate::platform::current());
        fs::write(dir.path().join(&name), zip).unwrap();
        if let Some(h) = sums_hash_hex {
            fs::write(
                dir.path().join("SHA256SUMS"),
                format!(
                    "{h}  {name}
"
                ),
            )
            .unwrap();
        } else {
            fs::write(
                dir.path().join("SHA256SUMS"),
                "abc  other.zip
",
            )
            .unwrap();
        }
        dir
    }

    #[test]
    fn each_system_downloads_its_own_file() {
        assert_eq!(
            asset_name("1.2.1", "windows"),
            "cartouche-1.2.1-windows-x64.zip"
        );
        assert_eq!(
            asset_name("1.2.1", "macos"),
            "cartouche-1.2.1-macos-universal.zip"
        );
        assert_eq!(
            asset_name("1.2.1", "linux"),
            "cartouche-1.2.1-linux-amd64.deb"
        );
    }

    #[test]
    fn download_saves_the_zip_and_its_hash() {
        let zip = under(TOP, &SIX);
        let src = release_folder(&zip, Some(&sha(&zip)));
        let dest = tempfile::tempdir().unwrap();
        let out = dest.path().join("new");
        let got = download(&ListBase::Folder(src.path().into()), "1.0.0", "1.0.1", &out).unwrap();
        let name = asset_name("1.0.1", crate::platform::current());
        assert_eq!(got.zip, out.join(&name));
        assert_eq!(got.sha256, sha(&zip));
        assert_eq!(got.version, "1.0.1");
        assert_eq!(fs::read(&got.zip).unwrap(), zip);
        assert!(!out.join(format!("{name}.part")).exists());
    }

    #[test]
    fn download_refuses_without_a_sums_line() {
        let zip = under(TOP, &SIX);
        let src = release_folder(&zip, None);
        let dest = tempfile::tempdir().unwrap();
        let err = download(
            &ListBase::Folder(src.path().into()),
            "1.0.0",
            "1.0.1",
            dest.path(),
        )
        .unwrap_err();
        assert!(err.contains("SHA256SUMS"), "{err}");
        // The release checked may have been replaced by a newer one since.
        assert!(
            err.ends_with(
                "A newer release may have just come out: check for updates again. \
                 Nothing was downloaded."
            ),
            "{err}"
        );
        assert_eq!(fs::read_dir(dest.path()).unwrap().count(), 0);
    }

    #[test]
    fn download_refuses_a_mismatch() {
        let zip = under(TOP, &SIX);
        let src = release_folder(&zip, Some(&sha(b"something else")));
        let dest = tempfile::tempdir().unwrap();
        let err = download(
            &ListBase::Folder(src.path().into()),
            "1.0.0",
            "1.0.1",
            dest.path(),
        )
        .unwrap_err();
        assert!(
            err.contains(&asset_name("1.0.1", crate::platform::current())),
            "{err}"
        );
        assert_eq!(fs::read_dir(dest.path()).unwrap().count(), 0);
    }

    #[test]
    fn download_refuses_a_version_not_newer() {
        let zip = under(TOP, &SIX);
        let src = release_folder(&zip, Some(&sha(&zip)));
        let base = ListBase::Folder(src.path().into());
        let dest = tempfile::tempdir().unwrap();
        for (current, version) in [("1.0.1", "1.0.1"), ("1.0.1", "1.0.0"), ("1.0.0", "../x")] {
            assert!(download(&base, current, version, dest.path()).is_err());
        }
        assert_eq!(fs::read_dir(dest.path()).unwrap().count(), 0);
    }

    #[test]
    fn sums_hash_finds_the_named_line() {
        let sums = "abc123  cartouche-1.0.1-windows-x64.zip\ndef456  latest.json\n";
        assert_eq!(
            sums_hash(sums, "cartouche-1.0.1-windows-x64.zip").as_deref(),
            Some("abc123")
        );
        assert_eq!(sums_hash(sums, "latest.json").as_deref(), Some("def456"));
        let star = "ABC123 *cartouche-1.0.1-windows-x64.zip\r\n";
        assert_eq!(
            sums_hash(star, "cartouche-1.0.1-windows-x64.zip").as_deref(),
            Some("abc123")
        );
        let bak = "abc123  cartouche-1.0.1-windows-x64.zip.bak\n";
        assert_eq!(sums_hash(bak, "cartouche-1.0.1-windows-x64.zip"), None);
        assert_eq!(sums_hash(sums, "missing.zip"), None);
    }

    #[test]
    fn read_release_accepts_the_release_layout() {
        let files = read_release(&under(TOP, &SIX)).unwrap();
        assert_eq!(files.len(), 6);
        let n = files.len();
        assert_eq!(files[n - 2].name, "cartouche-manager.exe");
        assert_eq!(files[n - 1].name, "cartouche.exe");
        assert_eq!(files[0].name, "README.md");
        assert_eq!(files[0].bytes, format!("{TOP}/README.md").into_bytes());
    }

    #[test]
    fn read_release_accepts_a_new_flat_file() {
        let mut names = SIX.to_vec();
        names.push("extra.dll");
        assert_eq!(read_release(&under(TOP, &names)).unwrap().len(), 7);
    }

    #[test]
    fn read_release_allows_the_top_folder_entry() {
        let mut names = vec![format!("{TOP}/")];
        names.extend(SIX.iter().map(|n| format!("{TOP}/{n}")));
        let refs: Vec<&str> = names.iter().map(String::as_str).collect();
        assert_eq!(read_release(&zip_of(&refs)).unwrap().len(), 6);
    }

    #[test]
    fn read_release_needs_the_exes_in_exact_case() {
        let names = ["README.md", "cartouche-manager.exe", "CARTOUCHE.EXE"];
        assert!(read_release(&under(TOP, &names)).is_err());
    }

    #[test]
    fn read_release_allows_names_that_only_look_reserved() {
        let mut names = SIX.to_vec();
        names.extend(["console.txt", "com10.txt", "swap-started.txt", "a.older"]);
        assert_eq!(read_release(&under(TOP, &names)).unwrap().len(), 10);
    }

    #[test]
    fn read_release_refuses_bad_layouts() {
        let with = |extra: &str| {
            let mut names = SIX.to_vec();
            names.push(extra);
            under(TOP, &names)
        };
        let cases: Vec<(&str, Vec<u8>)> = vec![
            ("subfolder file", with("x/y.txt")),
            ("subfolder entry", with("x/")),
            ("hidden", with(".hidden")),
            ("old", with("a.old")),
            ("space", with("a b")),
            ("dotdot backslash", with("..\\x")),
            ("colon", with("a:b")),
            ("trailing dot", with("cartouche.exe.")),
            ("trailing dot other", with("a.")),
            ("case duplicate exe", with("CARTOUCHE.EXE")),
            ("case duplicate file", with("readme.md")),
            ("upper old", with("a.OLD")),
            ("CON", with("CON")),
            ("nul lower", with("nul")),
            ("aux ext", with("aux.txt")),
            ("com1", with("Com1.log")),
            ("lpt9", with("LPT9")),
            ("swap-started", with("swap-started")),
            ("swap-done upper", with("SWAP-DONE")),
            ("versioned top", under("cartouche-1.0.1-windows-x64", &SIX)),
            ("lowercase top", under("cartouche", &SIX)),
            ("other top", under("Cartouche2", &SIX)),
            ("no top", zip_of(&SIX)),
            (
                "two tops",
                zip_of(&[
                    "Cartouche/cartouche.exe",
                    "Cartouche/cartouche-manager.exe",
                    "other/a.txt",
                ]),
            ),
            ("no cli", under(TOP, &SIX[..5])),
            ("no manager", under(TOP, &[SIX[0], SIX[5]])),
            ("33 files", {
                let extra: Vec<String> = (0..27).map(|i| format!("f{i}.txt")).collect();
                let mut v: Vec<&str> = SIX.to_vec();
                v.extend(extra.iter().map(String::as_str));
                under(TOP, &v)
            }),
            ("C: path", zip_of(&["C:/x"])),
            ("rooted path", zip_of(&["/x"])),
            ("bare dotdot", zip_of(&["Cartouche/..\\x"])),
        ];
        for (label, zip) in cases {
            assert!(read_release(&zip).is_err(), "{label} must refuse");
        }
        assert!(read_release(b"not a zip").is_err());
    }

    #[test]
    fn read_release_error_names_the_folder() {
        let err = read_release(&under("cartouche-1.0.1-windows-x64", &SIX))
            .err()
            .unwrap();
        assert!(err.contains("Cartouche/"), "{err}");
    }

    // --- apply and recover ---

    use std::collections::BTreeMap;
    use std::fs;

    const OLD: [(&str, &[u8]); 3] = [
        ("cartouche-manager.exe", b"old-m"),
        ("cartouche.exe", b"old-c"),
        ("INSTALL.txt", b"old-i"),
    ];

    fn zip_with(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, bytes) in entries {
            let options = zip::write::SimpleFileOptions::default();
            zip.start_file(*name, options).unwrap();
            zip.write_all(bytes).unwrap();
        }
        zip.finish().unwrap().into_inner()
    }

    fn new_release() -> Vec<u8> {
        zip_with(&[
            ("Cartouche/cartouche-manager.exe", b"new-m"),
            ("Cartouche/cartouche.exe", b"new-c"),
            ("Cartouche/INSTALL.txt", b"new-i"),
        ])
    }

    fn sha(bytes: &[u8]) -> String {
        use sha2::{Digest, Sha256};
        crate::net::hex(&Sha256::digest(bytes))
    }

    fn old_install() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        for (name, bytes) in OLD {
            fs::write(dir.path().join(name), bytes).unwrap();
        }
        dir
    }

    /// Every file and folder under `dir`, by relative path, with file contents.
    fn listing(dir: &Path) -> BTreeMap<String, Option<Vec<u8>>> {
        fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, Option<Vec<u8>>>) {
            for entry in fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                let rel = path
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .into_owned();
                if path.is_dir() {
                    out.insert(rel, None);
                    walk(root, &path, out);
                } else {
                    out.insert(rel, Some(fs::read(&path).unwrap()));
                }
            }
        }
        let mut out = BTreeMap::new();
        walk(dir, dir, &mut out);
        out
    }

    fn content(dir: &Path, name: &str) -> Vec<u8> {
        fs::read(dir.join(name)).unwrap()
    }

    fn assert_old(dir: &Path) {
        for (name, bytes) in OLD {
            assert_eq!(content(dir, name), bytes, "{name}");
        }
    }

    fn olds(dir: &Path) -> Vec<String> {
        fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|n| n.ends_with(".old"))
            .collect()
    }

    #[test]
    fn writable_probes_and_cleans_up() {
        let dir = tempfile::tempdir().unwrap();
        assert!(writable(dir.path()));
        assert!(fs::read_dir(dir.path()).unwrap().next().is_none());
        assert!(!writable(&dir.path().join("missing")));
    }

    #[test]
    fn apply_marks_names_new_to_the_install() {
        let dir = old_install();
        let zip = zip_with(&[
            ("Cartouche/extra.dll", b"new-x"),
            ("Cartouche/INSTALL.txt", b"new-i"),
            ("Cartouche/cartouche-manager.exe", b"new-m"),
            ("Cartouche/cartouche.exe", b"new-c"),
        ]);
        apply(dir.path(), &zip, &sha(&zip), "1.0.1").unwrap();
        let list = fs::read_to_string(dir.path().join(STAGING).join("swap-started")).unwrap();
        let lines: Vec<&str> = list.lines().collect();
        assert_eq!(
            lines,
            [
                "+extra.dll",
                "INSTALL.txt",
                "cartouche-manager.exe",
                "cartouche.exe"
            ]
        );
        assert_eq!(content(dir.path(), "extra.dll"), b"new-x");
    }

    #[test]
    fn apply_swaps_every_file_and_marks_done() {
        let dir = old_install();
        let zip = new_release();
        apply(dir.path(), &zip, &sha(&zip), "1.0.1").unwrap();
        assert_eq!(content(dir.path(), "cartouche-manager.exe"), b"new-m");
        assert_eq!(content(dir.path(), "cartouche.exe"), b"new-c");
        assert_eq!(content(dir.path(), "INSTALL.txt"), b"new-i");
        let staging = dir.path().join(STAGING);
        assert_eq!(
            fs::read_to_string(staging.join("swap-started")).unwrap(),
            "INSTALL.txt\ncartouche-manager.exe\ncartouche.exe\n"
        );
        assert!(staging.join("swap-done").is_file());
        assert!(!dir.path().join("INSTALL.txt.old").exists());
        // Only the markers stay in staging.
        assert_eq!(fs::read_dir(&staging).unwrap().count(), 2);
    }

    #[test]
    fn apply_refuses_a_bad_hash_and_changes_nothing() {
        let dir = old_install();
        let before = listing(dir.path());
        let zip = new_release();
        let err = apply(dir.path(), &zip, &sha(b"other"), "1.0.1").unwrap_err();
        assert!(err.contains("does not match"), "{err}");
        assert_eq!(listing(dir.path()), before);
    }

    #[test]
    fn apply_refuses_a_bad_layout_and_changes_nothing() {
        let dir = old_install();
        let before = listing(dir.path());
        let zip = zip_with(&[
            ("Cartouche/cartouche-manager.exe", b"new-m"),
            ("Cartouche/cartouche.exe", b"new-c"),
            ("Cartouche/sub/INSTALL.txt", b"new-i"),
        ]);
        assert!(apply(dir.path(), &zip, &sha(&zip), "1.0.1").is_err());
        assert_eq!(listing(dir.path()), before);
    }

    #[test]
    fn apply_keeps_files_the_release_lacks() {
        let dir = old_install();
        fs::write(dir.path().join("notes.txt"), b"mine").unwrap();
        let zip = new_release();
        apply(dir.path(), &zip, &sha(&zip), "1.0.1").unwrap();
        assert_eq!(content(dir.path(), "notes.txt"), b"mine");
    }

    #[test]
    fn apply_refuses_when_a_stale_old_cannot_be_removed() {
        let dir = old_install();
        let stale = dir.path().join("INSTALL.txt.old");
        fs::create_dir(&stale).unwrap();
        fs::write(stale.join("inside"), b"x").unwrap();
        let before = listing(dir.path());
        let zip = new_release();
        let err = apply(dir.path(), &zip, &sha(&zip), "1.0.1").unwrap_err();
        assert!(err.contains("INSTALL.txt.old"), "{err}");
        assert_eq!(listing(dir.path()), before);
    }

    #[test]
    fn a_failed_unpack_changes_nothing_outside_staging() {
        let dir = old_install();
        fs::write(dir.path().join(STAGING), b"in the way").unwrap();
        let zip = new_release();
        assert!(apply(dir.path(), &zip, &sha(&zip), "1.0.1").is_err());
        assert_old(dir.path());
        assert!(olds(dir.path()).is_empty());
    }

    #[test]
    fn swap_failure_on_the_last_file_restores_every_original() {
        let dir = old_install();
        let staged = dir.path().join(STAGING);
        fs::create_dir(&staged).unwrap();
        for (name, bytes) in [
            ("INSTALL.txt", b"new-i"),
            ("cartouche-manager.exe", b"new-m"),
            ("cartouche.exe", b"new-c"),
        ] {
            fs::write(staged.join(name), bytes).unwrap();
        }
        let names: Vec<String> = ["INSTALL.txt", "cartouche-manager.exe", "cartouche.exe"]
            .iter()
            .map(|n| n.to_string())
            .collect();
        let failing = |from: &Path, to: &Path| {
            if to.file_name().unwrap() == "cartouche.exe" {
                Err(std::io::Error::other("in use"))
            } else {
                fs::rename(from, to)
            }
        };
        assert!(swap_with(dir.path(), &staged, &names, &failing).is_err());
        assert_old(dir.path());
        assert!(olds(dir.path()).is_empty());
    }

    const LIST: [&str; 3] = ["INSTALL.txt", "cartouche-manager.exe", "cartouche.exe"];

    /// A staging folder whose `swap-started` lists `names`.
    fn started(dir: &Path, names: &[&str]) -> std::path::PathBuf {
        let staging = dir.join(STAGING);
        fs::create_dir(&staging).unwrap();
        let list: String = names.iter().map(|n| format!("{n}\n")).collect();
        fs::write(staging.join("swap-started"), list).unwrap();
        staging
    }

    fn interrupted(dir: &Path) -> std::path::PathBuf {
        started(dir, &LIST)
    }

    fn finished(dir: &Path) -> std::path::PathBuf {
        let staging = started(dir, &LIST);
        fs::write(staging.join("swap-done"), b"").unwrap();
        staging
    }

    #[test]
    fn recover_puts_back_an_interrupted_swap() {
        let dir = old_install();
        // Cut off with the manager moved aside and the new one still staged;
        // INSTALL.txt, listed first, was already swapped.
        let staging = interrupted(dir.path());
        fs::rename(
            dir.path().join("INSTALL.txt"),
            dir.path().join("INSTALL.txt.old"),
        )
        .unwrap();
        fs::write(dir.path().join("INSTALL.txt"), b"new-i").unwrap();
        fs::write(staging.join("cartouche.exe"), b"new-c").unwrap();
        fs::write(staging.join("cartouche-manager.exe"), b"new-m").unwrap();
        fs::rename(
            dir.path().join("cartouche-manager.exe"),
            dir.path().join("cartouche-manager.exe.old"),
        )
        .unwrap();
        assert_eq!(recover(dir.path()).unwrap(), Recovered::PutBack);
        assert_old(dir.path());
        assert!(olds(dir.path()).is_empty());
        assert!(!staging.exists());
    }

    #[test]
    fn recover_puts_back_files_already_swapped() {
        let dir = old_install();
        let staging = interrupted(dir.path());
        fs::write(staging.join("cartouche.exe"), b"new-c").unwrap();
        fs::write(staging.join("cartouche-manager.exe"), b"new-m").unwrap();
        fs::rename(
            dir.path().join("INSTALL.txt"),
            dir.path().join("INSTALL.txt.old"),
        )
        .unwrap();
        fs::write(dir.path().join("INSTALL.txt"), b"new-i").unwrap();
        assert_eq!(recover(dir.path()).unwrap(), Recovered::PutBack);
        assert_old(dir.path());
        assert!(olds(dir.path()).is_empty());
        assert!(!staging.exists());
    }

    #[test]
    fn recover_tidies_after_a_finished_swap() {
        let dir = old_install();
        let staging = finished(dir.path());
        fs::write(dir.path().join("cartouche.exe.old"), b"older").unwrap();
        fs::write(dir.path().join("INSTALL.txt.old"), b"older").unwrap();
        assert_eq!(recover(dir.path()).unwrap(), Recovered::Tidied);
        assert_old(dir.path());
        assert!(olds(dir.path()).is_empty());
        assert!(!staging.exists());
    }

    #[test]
    fn recover_with_nothing_to_do() {
        let dir = old_install();
        let before = listing(dir.path());
        assert_eq!(recover(dir.path()).unwrap(), Recovered::Nothing);
        assert_eq!(listing(dir.path()), before);
    }

    #[test]
    fn recover_leaves_unrelated_old_files() {
        let dir = old_install();
        fs::write(dir.path().join("unrelated.old"), b"theirs").unwrap();
        assert_eq!(recover(dir.path()).unwrap(), Recovered::Nothing);
        assert_eq!(content(dir.path(), "unrelated.old"), b"theirs");
        finished(dir.path());
        fs::write(dir.path().join("INSTALL.txt.old"), b"older").unwrap();
        assert_eq!(recover(dir.path()).unwrap(), Recovered::Tidied);
        assert!(!dir.path().join("INSTALL.txt.old").exists());
        assert_eq!(content(dir.path(), "unrelated.old"), b"theirs");
    }

    #[test]
    fn apply_leaves_unrelated_old_files() {
        let dir = old_install();
        fs::write(dir.path().join("unrelated.old"), b"theirs").unwrap();
        let zip = new_release();
        apply(dir.path(), &zip, &sha(&zip), "1.0.1").unwrap();
        assert_eq!(content(dir.path(), "unrelated.old"), b"theirs");
        assert_eq!(content(dir.path(), "cartouche.exe"), b"new-c");
    }

    #[test]
    fn recover_keeps_an_unmarked_file_without_old_or_staged_copy() {
        // As after an earlier recover put the old manager back but failed on
        // another name: no `.old`, no staged copy, old content in place.
        let dir = old_install();
        let staging = interrupted(dir.path());
        fs::write(staging.join("cartouche.exe"), b"new-c").unwrap();
        fs::write(staging.join("INSTALL.txt"), b"new-i").unwrap();
        assert_eq!(recover(dir.path()).unwrap(), Recovered::Nothing);
        assert_old(dir.path());
        assert!(!staging.exists());
    }

    #[test]
    fn recover_moves_back_a_new_file_already_placed() {
        let dir = old_install();
        let staging = started(
            dir.path(),
            &[
                "+extra.dll",
                "INSTALL.txt",
                "cartouche-manager.exe",
                "cartouche.exe",
            ],
        );
        fs::write(dir.path().join("extra.dll"), b"new-x").unwrap();
        for (name, bytes) in [
            ("INSTALL.txt", b"new-i"),
            ("cartouche-manager.exe", b"new-m"),
            ("cartouche.exe", b"new-c"),
        ] {
            fs::write(staging.join(name), bytes).unwrap();
        }
        assert_eq!(recover(dir.path()).unwrap(), Recovered::PutBack);
        assert!(!dir.path().join("extra.dll").exists());
        assert_old(dir.path());
        assert!(!staging.exists());
    }

    #[test]
    fn recover_with_a_swap_that_moved_nothing_yet() {
        let dir = old_install();
        let staging = interrupted(dir.path());
        for (name, bytes) in [
            ("INSTALL.txt", b"new-i"),
            ("cartouche-manager.exe", b"new-m"),
            ("cartouche.exe", b"new-c"),
        ] {
            fs::write(staging.join(name), bytes).unwrap();
        }
        assert_eq!(recover(dir.path()).unwrap(), Recovered::Nothing);
        assert_old(dir.path());
        assert!(!staging.exists());
    }

    #[test]
    fn recover_ignores_a_cut_off_list_line() {
        let dir = old_install();
        fs::write(dir.path().join("cartouche.e"), b"theirs").unwrap();
        let staging = dir.path().join(STAGING);
        fs::create_dir(&staging).unwrap();
        fs::write(staging.join("swap-started"), "INSTALL.txt\ncartouche.e").unwrap();
        fs::write(staging.join("INSTALL.txt"), b"new-i").unwrap();
        assert_eq!(recover(dir.path()).unwrap(), Recovered::Nothing);
        assert_eq!(content(dir.path(), "cartouche.e"), b"theirs");
        assert_old(dir.path());
    }

    /// A listed `.old` that can't be removed yet (as when an old program is
    /// still running) keeps the staging folder and its list for the next start;
    /// that is not an error.
    #[test]
    fn recover_keeps_staging_while_an_old_remains() {
        let dir = old_install();
        let staging = finished(dir.path());
        let held = dir.path().join("INSTALL.txt.old");
        fs::create_dir(&held).unwrap();
        fs::write(held.join("inside"), b"x").unwrap();
        fs::write(dir.path().join("cartouche.exe.old"), b"older").unwrap();
        assert_eq!(recover(dir.path()).unwrap(), Recovered::Tidied);
        assert!(!dir.path().join("cartouche.exe.old").exists());
        assert!(staging.join("swap-started").is_file());
        assert!(staging.join("swap-done").is_file());
        fs::remove_dir_all(&held).unwrap();
        assert_eq!(recover(dir.path()).unwrap(), Recovered::Tidied);
        assert!(!staging.exists());
    }
}

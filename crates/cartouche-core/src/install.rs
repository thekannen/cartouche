//! Install and uninstall `override.cfg` (spec §7).
//!
//! The target checks and the running check follow Worldmap MCP's
//! installer (`describe_target`,
//! `wonderdraft_running`; our MIT code, NOTICE.md). Everything here is
//! verified only by the unit tests below, on temporary folders; the live
//! install under `C:\Program Files` is Task 10.

use crate::settings::write_atomic;
use crate::state::StateDir;
use std::io;
use std::path::{Component, Path, PathBuf};

/// The first line of our `override.cfg` starts with this.
pub const MARKER: &str = "; written by cartouche";
pub const OVERRIDE: &str = "override.cfg";
/// The autoload name `override.cfg` gives the loader.
pub const AUTOLOAD_NAME: &str = "Cartouche";

/// The loader this binary was built with; install always copies this one.
const LOADER: &str = include_str!("../../../loader/loader.gd");

/// Where `override.cfg` goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// A folder holding `Wonderdraft*.exe` with a `.pck` of the same stem.
    Wonderdraft { exe: PathBuf },
    /// A stock Godot project folder (the test fixture).
    GodotProject { dir: PathBuf },
}

/// What `override.cfg` in the install folder is, by its first line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OverrideState {
    Absent,
    Ours,
    /// Someone else's. `head` is its first 5 lines, joined with `\n`.
    Foreign {
        head: String,
    },
}

#[derive(Debug, thiserror::Error)]
pub enum InstallError {
    #[error(
        "That folder is inside a macOS app bundle. This loader never puts files inside an \
         app bundle; it works on Windows only."
    )]
    MacBundle,
    #[error("{0}")]
    NotATarget(String),
    #[error(
        "Wonderdraft is running. Close it first: it reads override.cfg and the loader only \
         at startup."
    )]
    Running,
    /// Spec §7's refusal, word for word. `path` is the install folder.
    #[error(
        "There is already an `override.cfg` in {} that this loader didn't write. Wonderdraft \
         reads only one, so replacing it would switch off whatever it loads. Its first lines \
         are: {head}. Remove it or merge it by hand, then install again.",
        path.display()
    )]
    Foreign { path: PathBuf, head: String },
    /// Uninstall found an `override.cfg` that is not ours.
    #[error("This loader didn't write {}, so uninstall leaves it alone.", path.display())]
    NotOurs { path: PathBuf },
    #[error(
        "Cannot write {}. Under Program Files that needs administrator rights: run this once \
         from an administrator terminal.",
        .0.display()
    )]
    NeedsAdmin(PathBuf),
    /// Our marker is there, but so is a line we didn't write (a merged
    /// autoload, or a key before the first section). Rewriting or removing
    /// the file would drop it, so install and uninstall refuse.
    #[error(
        "{} starts with this loader's marker but also holds {line:?}, which this loader \
         didn't write. Installing or uninstalling would drop it, so nothing was changed. \
         Move that line out by hand (or delete the file), then try again.",
        path.display()
    )]
    Merged { path: PathBuf, line: String },
    /// The override-only step ran before `prepare` (spec §7's split).
    #[error(
        "Not ready to write override.cfg: {0}. Run `cartouche install` without --override-only \
         first; nothing was changed."
    )]
    NotPrepared(String),
    #[error("Cannot read or write a file: {0}")]
    Io(#[from] io::Error),
}

pub struct InstallOpts<'a> {
    /// Is Wonderdraft running? `running::wonderdraft_running` in the app;
    /// injected so tests never look at the real machine.
    pub running: &'a dyn Fn() -> bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallReport {
    pub target: Target,
    pub override_path: PathBuf,
    /// `override.cfg` already had exactly our text, so it was not written.
    pub unchanged: bool,
}

/// Is `dir` somewhere Godot 3.0 reads `override.cfg`? Looks at names only.
pub fn describe_target(dir: &Path) -> Result<Target, InstallError> {
    let in_bundle = dir.components().any(|c| match c {
        Component::Normal(name) => name.to_string_lossy().to_lowercase().ends_with(".app"),
        _ => false,
    });
    if in_bundle {
        return Err(InstallError::MacBundle);
    }
    if !dir.is_dir() {
        return Err(InstallError::NotATarget(format!(
            "{} is not a folder.",
            dir.display()
        )));
    }
    if dir.join("project.godot").is_file() {
        return Ok(Target::GodotProject {
            dir: dir.to_path_buf(),
        });
    }
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)?
        .map(|e| e.map(|e| e.path()))
        .collect::<io::Result<_>>()?;
    files.sort();
    for exe in files {
        if is_wonderdraft_exe(&exe) {
            return Ok(Target::Wonderdraft { exe });
        }
    }
    Err(InstallError::NotATarget(format!(
        "{} has neither project.godot nor a Wonderdraft executable with a .pck of the same \
         name beside it, so Wonderdraft would not read override.cfg there.",
        dir.display()
    )))
}

/// A Wonderdraft executable: `wonderdraft*.exe` (or `.x86_64`), any case,
/// with a `.pck` of the same name beside it. Install and the restart helper
/// both go by this rule.
pub fn is_wonderdraft_exe(exe: &Path) -> bool {
    let ext = lower(exe.extension());
    (ext == "exe" || ext == "x86_64")
        && lower(exe.file_stem()).starts_with("wonderdraft")
        && exe.is_file()
        && exe.with_extension("pck").is_file()
}

fn lower(part: Option<&std::ffi::OsStr>) -> String {
    part.map(|p| p.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

/// Reads `dir/override.cfg` and decides by its first line (UTF-8 BOM
/// stripped, CRLF accepted).
pub fn read_override(dir: &Path) -> io::Result<OverrideState> {
    let bytes = match std::fs::read(dir.join(OVERRIDE)) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(OverrideState::Absent),
        Err(e) => return Err(e),
    };
    let text = String::from_utf8_lossy(&bytes);
    let mut lines = strip_bom(&text).lines();
    let first = lines.next().unwrap_or("");
    Ok(if first.starts_with(MARKER) {
        OverrideState::Ours
    } else {
        let head: Vec<&str> = strip_bom(&text).lines().take(5).collect();
        OverrideState::Foreign {
            head: head.join("\n"),
        }
    })
}

/// What `prepare` did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prepared {
    pub target: Target,
    pub override_path: PathBuf,
    /// The loader copy in the state folder was missing or different, and is
    /// now this build's.
    pub loader_changed: bool,
}

/// The state folder's loader copy is exactly this build's loader. False when
/// it is missing, unreadable, or from another build (older or newer).
pub fn loader_is_current(state: &StateDir) -> bool {
    std::fs::read(state.loader_script()).is_ok_and(|bytes| bytes == LOADER.as_bytes())
}

/// `LOADER_VERSION` of the state folder's loader copy, if it has one.
pub fn installed_loader_version(state: &StateDir) -> Option<String> {
    let text = std::fs::read_to_string(state.loader_script()).ok()?;
    version_in(&text)
}

/// `LOADER_VERSION` of the loader this build installs.
pub fn loader_version() -> Option<String> {
    version_in(LOADER)
}

fn version_in(text: &str) -> Option<String> {
    let line = text
        .lines()
        .find(|line| line.starts_with("const LOADER_VERSION = \""))?;
    let rest = &line["const LOADER_VERSION = \"".len()..];
    Some(rest.split('"').next()?.to_string())
}

/// What `write_override_only` did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverrideWritten {
    pub target: Target,
    pub override_path: PathBuf,
    /// `override.cfg` already had exactly our text, so it was not written.
    pub unchanged: bool,
}

/// Install (spec §7): `prepare`, then the override-only step. Nothing in the
/// install folder changes before that last write.
pub fn install(
    dir: &Path,
    state: &StateDir,
    opts: &InstallOpts,
) -> Result<InstallReport, InstallError> {
    let prepared = prepare(dir, state, opts)?;
    let unchanged = write_step(dir, state)?;
    Ok(InstallReport {
        target: prepared.target,
        override_path: prepared.override_path,
        unchanged,
    })
}

/// The first, unelevated half of install. Order: describe the target, refuse
/// if Wonderdraft is running, read `override.cfg` and refuse a foreign or
/// merged one, copy the loader to the state folder. Writes only in the state
/// folder; reads the install folder.
pub fn prepare(dir: &Path, state: &StateDir, opts: &InstallOpts) -> Result<Prepared, InstallError> {
    let target = check_target(dir, opts.running)?;
    loader_autoload_path(state)?;
    let override_path = dir.join(OVERRIDE);
    match read_override(dir)? {
        OverrideState::Absent => {}
        OverrideState::Foreign { head } => {
            return Err(InstallError::Foreign {
                path: dir.to_path_buf(),
                head,
            })
        }
        // Refuse if a rewrite would drop a line we didn't write.
        OverrideState::Ours => check_own(&override_path, &read_lossy(&override_path)?)?,
    }
    let loader_changed = !loader_is_current(state);
    if loader_changed {
        write_atomic(&state.loader_script(), LOADER.as_bytes())?;
    }
    Ok(Prepared {
        target,
        override_path,
        loader_changed,
    })
}

/// The second half of install, the one run elevated (spec §7): works out our
/// `override.cfg` text from what `prepare` left in the state folder and
/// writes it if it differs. Reads the state folder; writes only
/// `override.cfg`. Refuses (`NotPrepared`) if `prepare` has not run (no
/// loader copy).
pub fn write_override_only(
    dir: &Path,
    state: &StateDir,
    running: &dyn Fn() -> bool,
) -> Result<OverrideWritten, InstallError> {
    let target = check_target(dir, running)?;
    let unchanged = write_step(dir, state)?;
    Ok(OverrideWritten {
        target,
        override_path: dir.join(OVERRIDE),
        unchanged,
    })
}

/// Uninstall's running check: refused while Wonderdraft runs, as install
/// is, though it only takes effect at the next start. Only a Wonderdraft
/// target checks the process; anything else is left to `uninstall`.
pub fn refuse_running(dir: &Path, running: &dyn Fn() -> bool) -> Result<(), InstallError> {
    if matches!(describe_target(dir), Ok(Target::Wonderdraft { .. })) && running() {
        return Err(InstallError::Running);
    }
    Ok(())
}

/// `describe_target`, then the running check. As in Worldmap MCP: only a
/// Wonderdraft target checks the process; a stock Godot project (the
/// fixture) is not Wonderdraft.
fn check_target(dir: &Path, running: &dyn Fn() -> bool) -> Result<Target, InstallError> {
    let target = describe_target(dir)?;
    if matches!(target, Target::Wonderdraft { .. }) && running() {
        return Err(InstallError::Running);
    }
    Ok(target)
}

/// Writes our `override.cfg` if its text differs; returns `unchanged`.
fn write_step(dir: &Path, state: &StateDir) -> Result<bool, InstallError> {
    let loader_path = loader_autoload_path(state)?;
    if !state.loader_script().is_file() {
        return Err(InstallError::NotPrepared(format!(
            "there is no loader copy at {}",
            state.loader_script().display()
        )));
    }
    let override_path = dir.join(OVERRIDE);
    let carried = match read_override(dir)? {
        OverrideState::Absent => String::new(),
        OverrideState::Foreign { head } => {
            return Err(InstallError::Foreign {
                path: dir.to_path_buf(),
                head,
            })
        }
        // Keep whatever other sections are already in ours.
        OverrideState::Ours => {
            let text = read_lossy(&override_path)?;
            check_own(&override_path, &text)?;
            carried_sections(&text)
        }
    };
    let wanted = override_text(&loader_path, &carried);
    let unchanged = match std::fs::read(&override_path) {
        Ok(existing) => existing == wanted.as_bytes(),
        Err(e) if e.kind() == io::ErrorKind::NotFound => false,
        Err(e) => return Err(e.into()),
    };
    if !unchanged {
        write_override(&override_path, wanted.as_bytes())?;
    }
    Ok(unchanged)
}

/// Where uninstall keeps a copy of our `override.cfg` when it held sections
/// the user added (`uninstall_drops`): the state folder, newest only.
pub fn removed_copy(state: &StateDir) -> PathBuf {
    state.root().join("removed-override.cfg")
}

/// If our `override.cfg` holds sections we didn't write, copies the whole
/// file to `removed_copy`. Run unelevated: an elevated process never writes
/// to the user's state folder (a link planted there could redirect it).
pub fn keep_removed_copy(dir: &Path, state: &StateDir) -> Result<(), InstallError> {
    if !uninstall_drops(dir)?.is_empty() {
        write_atomic(&removed_copy(state), &std::fs::read(dir.join(OVERRIDE))?)?;
    }
    Ok(())
}

/// Uninstall (spec §7): only our own `override.cfg`; ours is deleted. If it
/// held sections we didn't write, `keep_copy` copies it first
/// (`keep_removed_copy`); the elevated child is passed `false`, the manager
/// having kept the copy. Mods, settings and logs stay.
pub fn uninstall(dir: &Path, state: &StateDir, keep_copy: bool) -> Result<String, InstallError> {
    let path = dir.join(OVERRIDE);
    match read_override(dir)? {
        OverrideState::Absent => Ok(format!(
            "No {OVERRIDE} in {}; nothing to remove.",
            dir.display()
        )),
        OverrideState::Foreign { .. } => Err(InstallError::NotOurs { path }),
        OverrideState::Ours => {
            let text = read_lossy(&path)?;
            check_own(&path, &text)?;
            let drops = uninstall_drops(dir)?;
            if keep_copy {
                keep_removed_copy(dir, state)?;
            }
            let dropped = dropped_note(&drops, &removed_copy(state));
            std::fs::remove_file(&path).map_err(|e| admin(e, &path))?;
            Ok(format!(
                "Removed {}. Restart Wonderdraft to start it plain.{dropped}",
                path.display()
            ))
        }
    }
}

/// The named sections of our `override.cfg`, other than `[autoload]`, that
/// uninstall drops with it. Empty when the file is not ours (uninstall
/// changes nothing then). Uninstall names them rather than refusing:
/// `check_own` allows other sections in our file.
pub fn uninstall_drops(dir: &Path) -> Result<Vec<String>, InstallError> {
    if read_override(dir)? != OverrideState::Ours {
        return Ok(Vec::new());
    }
    let text = read_lossy(&dir.join(OVERRIDE))?;
    Ok(section_names(&text)
        .into_iter()
        .filter(|name| name != "autoload")
        .collect())
}

/// The names of the named sections in `text`, in order.
fn section_names(text: &str) -> Vec<String> {
    sections(text)
        .into_iter()
        .filter_map(|s| s.name.map(str::to_string))
        .collect()
}

/// The sentence uninstall adds for `uninstall_drops` (leading space); empty
/// if there are none.
pub fn dropped_note(names: &[String], copy: &Path) -> String {
    if names.is_empty() {
        return String::new();
    }
    let list: Vec<String> = names.iter().map(|n| format!("[{n}]")).collect();
    format!(
        " It also held {} {}, which this loader didn't write; a copy of the whole          file is at {}.",
        if names.len() == 1 {
            "section"
        } else {
            "sections"
        },
        list.join(", "),
        copy.display()
    )
}

/// The loader's path for the autoload line: absolute, `/` separators.
fn loader_autoload_path(state: &StateDir) -> Result<String, InstallError> {
    if !state.root().is_absolute() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "the state folder must be an absolute path",
        )
        .into());
    }
    let script = state.loader_script();
    let text = script.to_str().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "the state folder path is not valid Unicode",
        )
    })?;
    Ok(text.replace('\\', "/"))
}

/// Our `override.cfg` (spec §7's block), plus any carried sections.
fn override_text(loader: &str, carried: &str) -> String {
    let mut text = format!(
        "{MARKER}. Delete this file to start plain Wonderdraft.\n\
         ; It adds one autoload; it changes no program file.\n\
         \n\
         [autoload]\n\
         \n\
         {AUTOLOAD_NAME}=\"*{loader}\"\n"
    );
    if !carried.is_empty() {
        text.push('\n');
        text.push_str(carried);
    }
    text
}

fn read_lossy(path: &Path) -> io::Result<String> {
    Ok(String::from_utf8_lossy(&std::fs::read(path)?).into_owned())
}

/// Non-blank lines that are not `;` or `#` comments, trimmed.
fn entries<'a>(lines: &[&'a str]) -> Vec<&'a str> {
    lines
        .iter()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty() && !l.starts_with(';') && !l.starts_with('#'))
        .collect()
}

/// Our file may hold only comments before the first section and only our
/// `Cartouche=` line in `[autoload]`; anything else was merged in by hand.
fn check_own(path: &Path, text: &str) -> Result<(), InstallError> {
    for part in sections(text) {
        let found = match part.name {
            None => entries(&part.lines).into_iter().next(),
            Some("autoload") => entries(&part.lines[1..])
                .into_iter()
                .find(|line| line.split('=').next().unwrap_or("").trim() != AUTOLOAD_NAME),
            Some(_) => None,
        };
        if let Some(line) = found {
            return Err(InstallError::Merged {
                path: path.to_path_buf(),
                line: line.to_string(),
            });
        }
    }
    Ok(())
}

/// Writes `override.cfg.tmp` beside `override.cfg`, then renames it over
/// that (one folder, so one volume): the file is never truncated in place.
/// `PermissionDenied` (creating the temporary file under Program Files, or
/// replacing a read-only file) becomes `NeedsAdmin`. Verified by the unit
/// tests on temporary folders only.
fn write_override(path: &Path, bytes: &[u8]) -> Result<(), InstallError> {
    write_atomic(path, bytes).map_err(|e| admin(e, path))
}

fn admin(e: io::Error, path: &Path) -> InstallError {
    if e.kind() == io::ErrorKind::PermissionDenied {
        InstallError::NeedsAdmin(path.to_path_buf())
    } else {
        InstallError::Io(e)
    }
}

pub(crate) fn strip_bom(text: &str) -> &str {
    text.strip_prefix('\u{feff}').unwrap_or(text)
}

/// One `[section]` of an `override.cfg`: its name and its lines, header
/// first. Lines before the first header have no name.
pub(crate) struct Section<'a> {
    pub name: Option<&'a str>,
    pub lines: Vec<&'a str>,
}

/// Splits `text` (BOM stripped, CRLF or LF) into sections.
pub(crate) fn sections(text: &str) -> Vec<Section<'_>> {
    let mut out = vec![Section {
        name: None,
        lines: Vec::new(),
    }];
    for line in strip_bom(text).lines() {
        let trimmed = line.trim();
        if trimmed.len() >= 2 && trimmed.starts_with('[') && trimmed.ends_with(']') {
            out.push(Section {
                name: Some(trimmed[1..trimmed.len() - 1].trim()),
                lines: vec![line],
            });
        } else if let Some(last) = out.last_mut() {
            last.lines.push(line);
        }
    }
    out
}

/// Every named section other than `[autoload]`, each line unchanged, joined
/// with `\n` (a CRLF file's sections come out LF), trailing blank lines
/// dropped. Empty if there are none.
pub(crate) fn carried_sections(text: &str) -> String {
    let mut lines: Vec<&str> = sections(text)
        .into_iter()
        .filter(|s| s.name.is_some_and(|n| n != "autoload"))
        .flat_map(|s| s.lines)
        .collect();
    while lines.last().is_some_and(|l| l.trim().is_empty()) {
        lines.pop();
    }
    if lines.is_empty() {
        return String::new();
    }
    let mut out = lines.join("\n");
    out.push('\n');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn one_rule_names_a_wonderdraft_executable() {
        let t = tempfile::tempdir().unwrap();
        let file = |name: &str| {
            let path = t.path().join(name);
            fs::write(&path, b"x").unwrap();
            path
        };
        for (exe, pck, ok) in [
            ("Wonderdraft.exe", "Wonderdraft.pck", true),
            ("wonderdraft-1.1.exe", "wonderdraft-1.1.pck", true),
            ("Other.exe", "Other.pck", false),
            ("Wonderdraft2.exe", "", false),
        ] {
            let exe = file(exe);
            if !pck.is_empty() {
                file(pck);
            }
            assert_eq!(is_wonderdraft_exe(&exe), ok, "{}", exe.display());
        }
    }

    const FOREIGN: &str =
        "; my own override\n[autoload]\n\nOther=\"*C:/x.gd\"\n\n[display]\nwindow/size/width=1\n";
    const FOREIGN_HEAD: &str = "; my own override\n[autoload]\n\nOther=\"*C:/x.gd\"\n";

    fn not_running() -> bool {
        false
    }

    fn opts() -> InstallOpts<'static> {
        InstallOpts {
            running: &not_running,
        }
    }

    /// A temporary install folder with an empty Wonderdraft.exe and .pck, and
    /// a state folder beside it.
    fn setup() -> (tempfile::TempDir, PathBuf, StateDir) {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("Wonderdraft");
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("Wonderdraft.exe"), b"").unwrap();
        fs::write(dir.join("Wonderdraft.pck"), b"").unwrap();
        let state = StateDir::at(tmp.path().join("state"));
        (tmp, dir, state)
    }

    fn ours(state: &StateDir) -> String {
        format!(
            "{MARKER}. Delete this file to start plain Wonderdraft.\n\
             ; It adds one autoload; it changes no program file.\n\
             \n\
             [autoload]\n\
             \n\
             Cartouche=\"*{}/loader/loader.gd\"\n",
            state.state_string()
        )
    }

    fn crlf_bom(text: &str) -> String {
        format!("\u{feff}{}", text.replace('\n', "\r\n"))
    }

    fn set_readonly(path: &Path, on: bool) {
        let mut perms = fs::metadata(path).unwrap().permissions();
        perms.set_readonly(on);
        fs::set_permissions(path, perms).unwrap();
    }

    #[test]
    fn install_fresh_writes_marker_and_loader() {
        let (_t, dir, state) = setup();
        let report = install(&dir, &state, &opts()).unwrap();
        assert_eq!(
            report,
            InstallReport {
                target: Target::Wonderdraft {
                    exe: dir.join("Wonderdraft.exe")
                },
                override_path: dir.join(OVERRIDE),
                unchanged: false,
            }
        );
        let text = fs::read_to_string(dir.join(OVERRIDE)).unwrap();
        assert!(text.starts_with(MARKER));
        assert_eq!(text, ours(&state));
        assert_eq!(
            fs::read_to_string(state.loader_script()).unwrap(),
            include_str!("../../../loader/loader.gd")
        );
        assert_eq!(read_override(&dir).unwrap(), OverrideState::Ours);
        // Only override.cfg was added to the install folder.
        let mut names: Vec<String> = fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        assert_eq!(names, ["Wonderdraft.exe", "Wonderdraft.pck", OVERRIDE]);
    }

    #[test]
    fn install_is_idempotent() {
        let (_t, dir, state) = setup();
        assert!(!install(&dir, &state, &opts()).unwrap().unchanged);
        // A read-only override.cfg proves the second install does not write it.
        set_readonly(&dir.join(OVERRIDE), true);
        let second = install(&dir, &state, &opts());
        set_readonly(&dir.join(OVERRIDE), false);
        let second = second.unwrap();
        assert!(second.unchanged);
        assert_eq!(
            fs::read_to_string(dir.join(OVERRIDE)).unwrap(),
            ours(&state)
        );
    }

    #[test]
    fn refuses_foreign_unchanged() {
        let (_t, dir, state) = setup();
        let foreign = format!("{FOREIGN}line7\nline8\n");
        fs::write(dir.join(OVERRIDE), &foreign).unwrap();
        let err = install(&dir, &state, &opts()).unwrap_err();
        match &err {
            InstallError::Foreign { path, head } => {
                assert_eq!(path, &dir);
                assert_eq!(head, FOREIGN_HEAD);
            }
            other => panic!("expected Foreign, got {other:?}"),
        }
        let shown = err.to_string();
        assert!(shown.contains("Wonderdraft reads only one"));
        assert_eq!(
            shown,
            format!(
                "There is already an `override.cfg` in {} that this loader didn't write. \
                 Wonderdraft reads only one, so replacing it would switch off whatever it \
                 loads. Its first lines are: {FOREIGN_HEAD}. Remove it or merge it by hand, \
                 then install again.",
                dir.display()
            )
        );
        assert!(!shown.contains("line7"));
        assert_eq!(fs::read_to_string(dir.join(OVERRIDE)).unwrap(), foreign);
        // Nothing was touched in the state folder either.
        assert!(!state.root().exists());
    }

    #[test]
    fn detects_with_bom_and_crlf() {
        let (_t, dir, state) = setup();
        let path = dir.join(OVERRIDE);
        fs::write(&path, crlf_bom(&ours(&state))).unwrap();
        assert_eq!(read_override(&dir).unwrap(), OverrideState::Ours);
        fs::write(&path, crlf_bom(FOREIGN)).unwrap();
        assert_eq!(
            read_override(&dir).unwrap(),
            OverrideState::Foreign {
                head: FOREIGN_HEAD.into()
            }
        );
        // A marker that is not on the first line is not ours.
        fs::write(&path, format!("[autoload]\n{MARKER}\n")).unwrap();
        assert!(matches!(
            read_override(&dir).unwrap(),
            OverrideState::Foreign { .. }
        ));
        fs::remove_file(&path).unwrap();
        assert_eq!(read_override(&dir).unwrap(), OverrideState::Absent);

        // Our own file with BOM and CRLF is rewritten as plain LF, its other
        // sections carried without CR.
        let with_section = ours(&state) + "\n[display]\nwindow/size/width=1\n";
        fs::write(&path, crlf_bom(&with_section)).unwrap();
        let report = install(&dir, &state, &opts()).unwrap();
        assert!(!report.unchanged);
        assert_eq!(fs::read_to_string(&path).unwrap(), with_section);
    }

    #[test]
    fn refuses_app_bundle_path() {
        let tmp = tempfile::tempdir().unwrap();
        let state = StateDir::at(tmp.path().join("state"));
        for bundle in ["Wonderdraft.app", "Other.APP"] {
            let dir = tmp.path().join(bundle).join("Contents").join("MacOS");
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("Wonderdraft.exe"), b"").unwrap();
            fs::write(dir.join("Wonderdraft.pck"), b"").unwrap();
            assert!(matches!(
                describe_target(&dir),
                Err(InstallError::MacBundle)
            ));
            let err = install(&dir, &state, &opts()).unwrap_err();
            assert!(matches!(err, InstallError::MacBundle));
            assert!(err.to_string().contains("app bundle"));
            assert!(!dir.join(OVERRIDE).exists());
        }
        assert!(!state.root().exists());
    }

    #[test]
    fn describes_targets() {
        let (t, dir, _state) = setup();
        assert_eq!(
            describe_target(&dir).unwrap(),
            Target::Wonderdraft {
                exe: dir.join("Wonderdraft.exe")
            }
        );
        // An exe without a pack of the same stem is not a target.
        let lone = t.path().join("lone");
        fs::create_dir(&lone).unwrap();
        fs::write(lone.join("Wonderdraft.exe"), b"").unwrap();
        fs::write(lone.join("Other.pck"), b"").unwrap();
        assert!(matches!(
            describe_target(&lone),
            Err(InstallError::NotATarget(_))
        ));
        assert!(matches!(
            describe_target(&t.path().join("missing")),
            Err(InstallError::NotATarget(_))
        ));
        // A stock Godot project (the fixture).
        let project = t.path().join("project");
        fs::create_dir(&project).unwrap();
        fs::write(project.join("project.godot"), b"").unwrap();
        assert_eq!(
            describe_target(&project).unwrap(),
            Target::GodotProject {
                dir: project.clone()
            }
        );
    }

    #[test]
    fn refuses_when_running() {
        let (_t, dir, state) = setup();
        let o = InstallOpts { running: &|| true };
        let err = install(&dir, &state, &o).unwrap_err();
        assert!(matches!(err, InstallError::Running));
        assert!(err.to_string().contains("Wonderdraft is running"));
        assert!(!dir.join(OVERRIDE).exists());
        assert!(!state.root().exists());
    }

    #[test]
    fn uninstall_is_refused_while_wonderdraft_runs() {
        let (_t, dir, state) = setup();
        install(&dir, &state, &opts()).unwrap();
        let err = refuse_running(&dir, &|| true).unwrap_err();
        assert!(matches!(err, InstallError::Running));
        assert!(refuse_running(&dir, &not_running).is_ok());
        // A stock Godot project (the fixture) is not Wonderdraft.
        let game = _t.path().join("game");
        fs::create_dir(&game).unwrap();
        fs::write(
            game.join("project.godot"),
            "config_version=3
",
        )
        .unwrap();
        assert!(refuse_running(&game, &|| true).is_ok());
    }

    #[test]
    fn uninstall_removes_ours_and_absent_is_nothing() {
        let (_t, dir, state) = setup();
        install(&dir, &state, &opts()).unwrap();
        let said = uninstall(&dir, &state, true).unwrap();
        assert!(said.starts_with("Removed"), "{said}");
        assert!(!dir.join(OVERRIDE).exists());
        assert!(state.loader_script().is_file());
        let said = uninstall(&dir, &state, true).unwrap();
        assert!(said.contains("nothing to remove"), "{said}");
    }

    #[test]
    fn uninstall_refuses_foreign() {
        let (_t, dir, state) = setup();
        let path = dir.join(OVERRIDE);
        fs::write(&path, FOREIGN).unwrap();
        let err = uninstall(&dir, &state, true).unwrap_err();
        assert!(matches!(err, InstallError::NotOurs { .. }), "{err:?}");
        assert!(err.to_string().contains("didn't write"));
        assert_eq!(fs::read_to_string(&path).unwrap(), FOREIGN);
    }

    /// Another tool's own `override.cfg` (here one that starts a bridge
    /// script) is someone else's like any other: install refuses it and
    /// uninstall leaves it. Such a tool installs through Cartouche as a mod.
    #[test]
    fn another_tools_override_is_foreign() {
        let (_t, dir, state) = setup();
        let path = dir.join(OVERRIDE);
        let theirs = "; written by worldmap-mcp. Delete this file to remove\n\n[autoload]\n\nWorldmapMcpBridge=\"*C:/b.gd\"\n";
        fs::write(&path, theirs).unwrap();
        assert!(matches!(
            install(&dir, &state, &opts()),
            Err(InstallError::Foreign { .. })
        ));
        assert!(matches!(
            uninstall(&dir, &state, true),
            Err(InstallError::NotOurs { .. })
        ));
        assert_eq!(fs::read_to_string(&path).unwrap(), theirs);
        assert!(!state.root().exists());
    }

    // Windows only: elsewhere a read-only file in a writable folder can
    // still be replaced, so the install succeeds.
    #[cfg(windows)]
    #[test]
    fn permission_denied_maps_to_needs_admin() {
        let (_t, dir, state) = setup();
        let path = dir.join(OVERRIDE);
        // Our file, but different (an older loader path), and read-only: the
        // rewrite fails with PermissionDenied, as under Program Files
        // without administrator rights. (Rust's remove_file on Windows
        // ignores the read-only attribute, so uninstall can't be tested
        // this way.)
        let old = format!("{MARKER}. old\n\n[autoload]\n\nCartouche=\"*C:/old/loader.gd\"\n");
        fs::write(&path, &old).unwrap();
        set_readonly(&path, true);
        let installed = install(&dir, &state, &opts());
        set_readonly(&path, false);
        match installed {
            Err(InstallError::NeedsAdmin(p)) => assert_eq!(p, path),
            other => panic!("expected NeedsAdmin, got {other:?}"),
        }
        assert!(InstallError::NeedsAdmin(path.clone())
            .to_string()
            .contains("administrator"));
        assert_eq!(fs::read_to_string(&path).unwrap(), old);
    }

    #[test]
    fn refuses_to_drop_merged_autoload() {
        let (_t, dir, state) = setup();
        let path = dir.join(OVERRIDE);
        let merged_autoload = ours(&state) + "Other=\"*C:/other.gd\"\n";
        let merged_preamble =
            ours(&state).replacen("\n[autoload]", "\nconfig/name=\"x\"\n[autoload]", 1);
        for (merged, line) in [
            (&merged_autoload, "Other=\"*C:/other.gd\""),
            (&merged_preamble, "config/name=\"x\""),
        ] {
            fs::write(&path, merged).unwrap();
            for result in [
                install(&dir, &state, &opts()).map(|_| String::new()),
                uninstall(&dir, &state, true),
            ] {
                match result {
                    Err(InstallError::Merged { path: p, line: l }) => {
                        assert_eq!(p, path);
                        assert_eq!(l, line);
                    }
                    other => panic!("expected Merged, got {other:?}"),
                }
                assert_eq!(&fs::read_to_string(&path).unwrap(), merged);
            }
        }
        let shown = InstallError::Merged {
            path: path.clone(),
            line: "Other=x".into(),
        }
        .to_string();
        assert!(shown.contains("nothing was changed"), "{shown}");
        // Comments, blank lines and other sections are fine.
        let fine = ours(&state).replacen("\n[autoload]", "\n# note\n[autoload]\n; c", 1)
            + "\n[display]\nwindow/size/width=1\n";
        fs::write(&path, &fine).unwrap();
        install(&dir, &state, &opts()).unwrap();
        assert!(fs::read_to_string(&path)
            .unwrap()
            .ends_with("[display]\nwindow/size/width=1\n"));
    }

    /// Every file under `root` (relative path -> bytes); empty if missing.
    fn snapshot(root: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
        let mut out = std::collections::BTreeMap::new();
        let mut pending = vec![root.to_path_buf()];
        while let Some(folder) = pending.pop() {
            let Ok(entries) = fs::read_dir(&folder) else {
                continue;
            };
            for entry in entries {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    pending.push(path);
                } else {
                    let rel = path.strip_prefix(root).unwrap().to_path_buf();
                    out.insert(rel, fs::read(&path).unwrap());
                }
            }
        }
        out
    }

    #[test]
    fn prepare_writes_nothing_in_install_folder() {
        let (_t, dir, state) = setup();
        // Nothing there yet.
        let before = snapshot(&dir);
        let prepared = prepare(&dir, &state, &opts()).unwrap();
        assert_eq!(prepared.override_path, dir.join(OVERRIDE));
        assert_eq!(snapshot(&dir), before);
        assert!(state.loader_script().is_file());
        // Over an older file of ours: still nothing in the install folder.
        fs::write(
            dir.join(OVERRIDE),
            format!("{MARKER}. old\n\n[autoload]\n\nCartouche=\"*C:/old/loader.gd\"\n"),
        )
        .unwrap();
        let before = snapshot(&dir);
        prepare(&dir, &state, &opts()).unwrap();
        assert_eq!(snapshot(&dir), before);
    }

    #[test]
    fn override_only_writes_nothing_in_state_folder() {
        let (_t, dir, state) = setup();
        // Fresh: prepare, then the override-only step writes plain ours.
        prepare(&dir, &state, &opts()).unwrap();
        let before = snapshot(state.root());
        let done = write_override_only(&dir, &state, &not_running).unwrap();
        assert!(!done.unchanged);
        assert_eq!(snapshot(state.root()), before);
        assert_eq!(
            fs::read_to_string(dir.join(OVERRIDE)).unwrap(),
            ours(&state)
        );
        // Again: identical text, not written.
        assert!(
            write_override_only(&dir, &state, &not_running)
                .unwrap()
                .unchanged
        );
    }

    #[test]
    fn override_only_refuses_unprepared() {
        let (_t, dir, state) = setup();
        // No loader copy in the state folder yet.
        let err = write_override_only(&dir, &state, &not_running).unwrap_err();
        assert!(matches!(err, InstallError::NotPrepared(_)), "{err:?}");
        assert!(err.to_string().contains("--override-only"), "{err}");
        assert!(!dir.join(OVERRIDE).exists());
        assert!(!state.root().exists());

        // Foreign and running refuse as install does.
        fs::create_dir_all(state.loader_script().parent().unwrap()).unwrap();
        fs::write(state.loader_script(), b"extends Node\n").unwrap();
        fs::write(dir.join(OVERRIDE), FOREIGN).unwrap();
        assert!(matches!(
            write_override_only(&dir, &state, &not_running),
            Err(InstallError::Foreign { .. })
        ));
        assert!(matches!(
            write_override_only(&dir, &state, &|| true),
            Err(InstallError::Running)
        ));
        assert_eq!(fs::read_to_string(dir.join(OVERRIDE)).unwrap(), FOREIGN);
    }

    #[test]
    fn override_path_with_space_and_non_ascii() {
        let (t, dir, _) = setup();
        let state = StateDir::at(t.path().join("Zo\u{eb} Smith").join(".cartouche"));
        install(&dir, &state, &opts()).unwrap();
        let bytes = fs::read(dir.join(OVERRIDE)).unwrap();
        let text = String::from_utf8(bytes).expect("override.cfg is UTF-8");
        let line = format!("Cartouche=\"*{}/loader/loader.gd\"", state.state_string());
        assert!(text.lines().any(|l| l == line), "{text}");
        assert!(line.contains("Zo\u{eb} Smith/.cartouche/loader/loader.gd"));
        assert!(!text.contains('\\'));
        assert!(state.loader_script().is_file());
    }

    #[test]
    fn writes_override_by_rename_not_in_place() {
        // override.cfg hard-linked to another file: a rename replaces only
        // the folder entry; writing in place would change the other file too.
        let (t, dir, state) = setup();
        let path = dir.join(OVERRIDE);
        let other = t.path().join("other.cfg");
        let old = format!("{MARKER}. old\n\n[autoload]\n\nCartouche=\"*C:/old/loader.gd\"\n");
        fs::write(&other, &old).unwrap();
        fs::hard_link(&other, &path).unwrap();
        install(&dir, &state, &opts()).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), ours(&state));
        assert_eq!(fs::read_to_string(&other).unwrap(), old);
        assert!(!dir.join("override.cfg.tmp").exists());
    }

    #[test]
    fn uninstall_names_sections_it_drops() {
        let (_t, dir, state) = setup();
        let path = dir.join(OVERRIDE);
        // A plain file of ours with a hand-added section.
        let text = ours(&state) + "\n[display]\nwindow/size/width=1\n";
        fs::write(&path, &text).unwrap();
        assert_eq!(uninstall_drops(&dir).unwrap(), ["display"]);
        let said = uninstall(&dir, &state, true).unwrap();
        assert!(!path.exists());
        assert!(said.contains("[display]"), "{said}");
        // The user's lines are kept: a copy of the whole file, named.
        let copy = removed_copy(&state);
        assert_eq!(fs::read_to_string(&copy).unwrap(), text);
        assert!(said.contains(&copy.display().to_string()), "{said}");
        // Told the copy is kept (the elevated child): no write to the state
        // folder, the copy still named.
        fs::remove_file(&copy).unwrap();
        fs::write(&path, &text).unwrap();
        let said = uninstall(&dir, &state, false).unwrap();
        assert!(!copy.exists());
        assert!(said.contains(&copy.display().to_string()), "{said}");
        fs::write(&copy, &text).unwrap();
        // None: nothing named, no copy made.
        fs::remove_file(&copy).unwrap();
        install(&dir, &state, &opts()).unwrap();
        assert!(!uninstall(&dir, &state, true).unwrap().contains("section"));
        assert!(!copy.exists());
    }
}

//! The manager window's commands (spec §10). Each returns the whole
//! `Overview` the window draws, or the reason it refused as plain text.
//!
//! Every command that changes `settings.json` rewrites `plan.json` before it
//! returns, by the CLI's rule (`cartouche`, `replan_after_change`): for the
//! current executable's fingerprint, or, when none can be taken, as an empty
//! plan no install matches (sizes -2), so a stale plan never starts a mod the
//! owner switched off. Verified by the unit tests below, on temporary
//! folders; the window itself was checked by hand (task 8 report).

use crate::elevate::{self, ElevateError};
use crate::listing::{self, ListBase, Refresh};
use crate::packages::{self, ReleaseInfo, Staged};
use cartouche_core::fingerprint::{self, Fingerprint, Stamp};
use cartouche_core::install::{
    self, InstallError, InstallOpts, OverrideState, OverrideWritten, Target,
};
use cartouche_core::last_run::{self, LastRun};
use cartouche_core::launch;
use cartouche_core::listing::{self as core_listing, ModSource, Newer};
use cartouche_core::plan::{self, ModRow, Plan, RowStatus};
use cartouche_core::remove;
use cartouche_core::running;
use cartouche_core::self_update::{self, Downloaded, Recovered};
use cartouche_core::settings::{InstalledCompanion, Settings};
use cartouche_core::state::StateDir;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

type WriteOverride = dyn Fn(&Path, &StateDir, &dyn Fn() -> bool) -> Result<OverrideWritten, InstallError>
    + Send
    + Sync;
type Uninstall = dyn Fn(&Path, &StateDir) -> Result<String, InstallError> + Send + Sync;
type Elevate = dyn Fn(&[String]) -> Result<i32, ElevateError> + Send + Sync;
type Opener = dyn Fn(&Path) -> Result<(), String> + Send + Sync;
/// Starts a program (its executable, then the folder it runs in).
type Launch = dyn Fn(&Path, &Path) -> Result<(), String> + Send + Sync;
/// Moves a folder to the Recycle Bin (`trash::delete` in the app).
type Discard = dyn Fn(&Path) -> Result<(), String> + Send + Sync;
/// Reads a source's latest release manifest (`packages::latest_release`).
pub type FetchLatest = dyn Fn(&ModSource) -> Result<ReleaseInfo, String> + Send + Sync;

/// What the commands work on. Everything that touches the machine outside
/// the state folder is injected, so the tests never do.
pub struct Ctx {
    pub state: StateDir,
    /// `CARTOUCHE_EXE`: the executable the fingerprint is taken from, for a stock
    /// Godot project (the fixture), as `cartouche --exe`.
    pub exe_override: Option<PathBuf>,
    /// Offered on first run: `C:\Program Files\Wonderdraft` when
    /// `Wonderdraft.exe` is there, or on macOS `/Applications/Wonderdraft.app`
    /// when it is a Wonderdraft app (file names only).
    pub default_dir: Option<PathBuf>,
    pub running: Box<dyn Fn() -> bool + Send + Sync>,
    pub write_override: Box<WriteOverride>,
    pub uninstall: Box<Uninstall>,
    /// `elevate::run_elevated` in the app.
    pub elevate: Box<Elevate>,
    pub open: Box<Opener>,
    /// Starts Wonderdraft (`start_wonderdraft`).
    pub launch: Box<Launch>,
    /// Removes a mod's folders (`remove_mod`).
    pub discard: Box<Discard>,
    /// Where the community list is read from (`listing::list_base`).
    pub list_base: ListBase,
    /// Shared so the window can read releases without holding the context.
    pub latest: Arc<FetchLatest>,
    /// Where `latest.json` is read from (`app_update::update_base`).
    pub update_base: ListBase,
    /// The loader copy (its text's version) the overview failed to replace
    /// this session: said once, then not retried until Update Loader.
    pub refresh_failed: std::sync::Mutex<Option<String>>,
    /// The folder this manager runs from: where an update is applied.
    pub app_dir: PathBuf,
    /// The release Update now downloaded and checked, waiting to be applied.
    pub pending_update: Mutex<Option<Downloaded>>,
    /// Said by the first overview after start (an update put back), then gone.
    pub start_notice: Mutex<Option<String>>,
    /// A download runs, without the context held: a second one is refused.
    pub updating: AtomicBool,
    /// Can this process write in a folder (`self_update::writable`)?
    pub writable: Box<dyn Fn(&Path) -> bool + Send + Sync>,
    /// macOS runs this manager from a temporary copy (App Translocation).
    pub translocated: bool,
    /// Linux: dpkg lists the `cartouche` package, so Update now can
    /// install the next `.deb` over it.
    pub from_deb: bool,
    /// Where companion programs are kept (`companion::companion_root`);
    /// `None` when no usable folder exists, so none can be removed.
    pub companion_root: Option<PathBuf>,
}

/// What `override.cfg` in the install folder is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum LoaderState {
    Absent,
    Ours,
    Foreign { head: String },
}

/// One mod row (`plan::ModRow`, as the window shows it).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Row {
    pub id: String,
    pub name: String,
    pub version: Option<String>,
    pub supports: Vec<String>,
    pub enabled: bool,
    /// planned | forced | off | unsupported | unknown-version | broken
    pub status: String,
    pub status_text: String,
    pub can_force: bool,
    pub forced_for: Option<String>,
    pub problem: Option<String>,
    /// The loader's outcome for this mod at the last start.
    pub last_start: Option<String>,
    /// Where it was installed from: `Browse`, `GitHub link`, `Web link`,
    /// `ZIP file · <name>` or `Added by hand`.
    pub installed_from: String,
    /// How it ran, read with its switch: `loaded` | `forced` | `next-start`
    /// | `skipped` | `failed` | `off-loaded` | `off`.
    pub run_state: String,
    /// Why it was skipped or failed at the last start.
    pub run_detail: Option<String>,
    /// The community list removed it: the reason. It can't be switched on.
    pub blocked: Option<String>,
    /// Its GitHub `owner/name`: where it was installed from, else its
    /// `mod.json` `repo`.
    pub repo: Option<String>,
    /// The host `repo` is on (`GitHub`, the only one for now).
    pub repo_host: Option<String>,
    /// Its `mod.json` `docs` page (`https://`, checked when the mod loads).
    pub docs: Option<String>,
    /// Its `mod.json` icon as a `data:image/png;base64,` URL.
    pub icon: Option<String>,
    /// Why its declared icon can't be shown; the mod runs without one.
    pub icon_problem: Option<String>,
    /// A companion program of this mod is installed (`settings.companions`).
    pub has_companion: bool,
    /// Switching it on shows the first-use notice first.
    pub asks_notice: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Overview {
    pub state_dir: String,
    pub install_dir: Option<String>,
    /// Offered when no install folder is chosen yet.
    pub default_install_dir: Option<String>,
    /// `Wonderdraft` or `Godot project`.
    pub target: Option<String>,
    pub loader: LoaderState,
    /// The state folder's loader copy is this build's. Meaningful when
    /// `loader` is `Ours`: false means an older (or other) Cartouche
    /// installed it, and Install replaces it.
    pub loader_current: bool,
    /// Not current, and older than this build's (or unversioned): the
    /// overview replaces it once Wonderdraft is closed. False for a newer
    /// build's copy, which is left alone.
    pub loader_older: bool,
    /// `LOADER_VERSION` of the installed copy, and of this build's loader.
    pub installed_loader_version: Option<String>,
    pub loader_version: Option<String>,
    /// Why install would refuse (spec §7's text), or why the folder is not a target.
    pub refusal: Option<String>,
    /// A fingerprint could be taken.
    pub exe_known: bool,
    pub version: Option<String>,
    /// The last start saw a different executable fingerprint.
    pub version_changed: bool,
    pub rows: Vec<Row>,
    pub last_run: Option<LastRun>,
    /// What the last install or uninstall did.
    pub notice: Option<String>,
    /// A macOS app: Wonderdraft loads Cartouche only when Cartouche starts
    /// it (opening it from the Dock or Finder starts it plain).
    pub start_needed: bool,
    /// `start_wonderdraft` can start it: Wonderdraft is chosen and its
    /// executable is there.
    pub can_start: bool,
    /// Wonderdraft is running now.
    pub running: bool,
    /// `set_enabled` (or `force`) changed nothing: show the first-use notice,
    /// then `accept_notice` and ask again.
    pub needs_notice: bool,
}

pub type Answer = Result<Overview, String>;

/// Wonderdraft's folder is unchanged; the loader copy (install) or the copy
/// of a hand-edited override.cfg (uninstall) may already be written.
pub(crate) const DECLINED: &str =
    "Administrator permission was declined; Wonderdraft's folder was not \
     changed (Cartouche's own files in your profile may have been updated).";

impl Ctx {
    /// The real machine: `CARTOUCHE_STATE_DIR` or the profile's state folder,
    /// `CARTOUCHE_EXE` (absolute only), `tasklist`, `override.cfg` writes, UAC, Explorer.
    pub fn from_env() -> Result<Ctx, String> {
        let state = StateDir::resolve().map_err(|e| e.to_string())?;
        let exe_override = std::env::var_os("CARTOUCHE_EXE")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute());
        let default_dir = default_install_dir();
        Ok(Ctx {
            state,
            exe_override,
            default_dir,
            running: Box::new(running::wonderdraft_running),
            write_override: Box::new(|d: &Path, s: &StateDir, r: &dyn Fn() -> bool| {
                install::write_override_only(d, s, r)
            }),
            uninstall: Box::new(|d: &Path, s: &StateDir| install::uninstall(d, s, true)),
            elevate: Box::new(elevate::run_elevated),
            open: Box::new(explore),
            launch: Box::new(start_program),
            discard: Box::new(recycle),
            list_base: listing::list_base(),
            latest: Arc::new(packages::latest_release),
            update_base: cartouche_core::app_update::update_base(),
            refresh_failed: Default::default(),
            app_dir: app_dir()?,
            pending_update: Default::default(),
            start_notice: Default::default(),
            updating: Default::default(),
            writable: Box::new(self_update::writable),
            translocated: std::env::current_exe().is_ok_and(|exe| translocated(&exe)),
            from_deb: Path::new(DPKG_LIST).exists(),
            companion_root: cartouche_core::companion::companion_root().ok(),
        })
    }
}

/// Is `exe` inside a copy macOS made to run a downloaded app in place
/// (App Translocation)? Such a copy is read-only and goes away, so the path
/// the manager registers for Wonderdraft's Manage Mods… would go with it.
pub fn translocated(exe: &Path) -> bool {
    exe.components()
        .any(|c| c.as_os_str() == "AppTranslocation")
}

const TRANSLOCATED: &str =
    "Move Cartouche to Applications, then open it from there: macOS is running \
     it from a temporary copy, so Wonderdraft's Manage Mods… could not find it later.";

/// Where Wonderdraft usually is: `C:\Program Files\Wonderdraft` on
/// Windows, `/Applications/Wonderdraft.app` on macOS; `None` when it is not
/// there.
fn default_install_dir() -> Option<PathBuf> {
    if cfg!(target_os = "macos") {
        let app = PathBuf::from("/Applications/Wonderdraft.app");
        return matches!(install::describe_target(&app), Ok(Target::MacApp { .. })).then_some(app);
    }
    if cfg!(target_os = "linux") {
        // Where Wonderdraft's .deb installs it, and its ZIP says to put it.
        return wonderdraft_at(PathBuf::from("/opt/Wonderdraft"));
    }
    let program_files = PathBuf::from(r"C:\Program Files\Wonderdraft");
    program_files
        .join("Wonderdraft.exe")
        .is_file()
        .then_some(program_files)
}

/// `dir`, if it is a Wonderdraft folder (an executable and its pack).
fn wonderdraft_at(dir: PathBuf) -> Option<PathBuf> {
    matches!(
        install::describe_target(&dir),
        Ok(Target::Wonderdraft { .. })
    )
    .then_some(dir)
}

/// The program that shows a file or folder: Explorer on Windows, `open` on
/// macOS, `xdg-open` elsewhere.
const OPENER: &str = if cfg!(windows) {
    "explorer"
} else if cfg!(target_os = "macos") {
    "open"
} else {
    "xdg-open"
};

/// Starts `command` without waiting for it, and collects its exit on a
/// thread. Unix keeps an exited child as a zombie until its parent collects
/// it, and a zombie still counts as running for the restart helper's check:
/// Wonderdraft started from the window never seemed to quit (seen live on
/// macOS, 2026-12-12).
fn spawn_reaped(command: &mut std::process::Command) -> std::io::Result<()> {
    let mut child = command.spawn()?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

/// The folder of the running manager.
fn app_dir() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| format!("Cannot find the manager: {e}"))?;
    exe.parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| format!("{} has no folder.", exe.display()))
}

/// `ShellExecuteW` with the `open` verb: the default browser gets the
/// address as one string, with no command line to parse.
#[cfg(windows)]
fn open_url(url: &str) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    let url = cartouche_core::net::https_url(url)?;
    let wide = |s: &str| -> Vec<u16> {
        std::ffi::OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    };
    let (verb, file) = (wide("open"), wide(url.as_str()));
    // SAFETY: both strings are NUL-terminated and outlive the call; the
    // other pointers may be null.
    let code = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    } as isize;
    // Values above 32 mean success (ShellExecuteW's documented contract).
    if code > 32 {
        Ok(())
    } else {
        Err(format!("Cannot open {url} (Windows error {code})."))
    }
}

/// macOS and Linux: `open` (or `xdg-open`) gets the checked address as one
/// argument; no shell is involved.
#[cfg(not(windows))]
fn open_url(url: &str) -> Result<(), String> {
    let url = cartouche_core::net::https_url(url)?;
    spawn_reaped(std::process::Command::new(OPENER).arg(url.as_str()))
        .map_err(|e| format!("Cannot open {url}: {e}"))
}

/// Starts Wonderdraft from `exe` the way that loads Cartouche
/// (`launch::command`: in the executable's folder, and for an installed
/// macOS app with `--main-pack`), detached: it keeps running when the
/// manager closes. Its exit is collected (`spawn_reaped`).
/// What to ask for when no Wonderdraft is chosen yet: on Windows its folder,
/// on macOS the app.
const CHOOSE_FIRST: &str = if cfg!(target_os = "macos") {
    "Choose Wonderdraft first."
} else {
    "Choose the Wonderdraft folder first."
};

/// The folder Wonderdraft starts in: the install folder `dir` (for a stand-in
/// Godot project, the project), or for a macOS app its executable's folder.
fn working_dir(exe: &Path, dir: &Path) -> PathBuf {
    match exe.parent() {
        Some(folder) if launch::in_mac_app(exe) => folder.to_path_buf(),
        _ => dir.to_path_buf(),
    }
}

fn start_program(exe: &Path, dir: &Path) -> Result<(), String> {
    let state = StateDir::resolve().map_err(|e| e.to_string())?;
    let mut command = launch::command(exe, &state);
    command.current_dir(working_dir(exe, dir));
    spawn_reaped(&mut command).map_err(|e| format!("Cannot start {}: {e}", exe.display()))
}

/// Moves a file or folder to the Recycle Bin.
fn recycle(path: &Path) -> Result<(), String> {
    trash::delete(path).map_err(|e| e.to_string())
}

/// Opens a file or folder with Explorer (its default app for a file), or an
/// `https://` address in the default browser. Addresses never go through
/// `explorer.exe`, which splits its command line at commas: a mod's `docs`
/// address is the author's text.
fn explore(path: &Path) -> Result<(), String> {
    let text = path.to_string_lossy();
    if text.starts_with("https://") {
        return open_url(&text);
    }
    spawn_reaped(std::process::Command::new(OPENER).arg(path))
        .map_err(|e| format!("Cannot start {OPENER}: {e}"))
}

fn text(e: impl std::fmt::Display) -> String {
    e.to_string()
}

fn load(ctx: &Ctx) -> Result<Settings, String> {
    Settings::load(&ctx.state).map_err(text)
}

/// A mod id names one folder under `mods/`: no separators, no `.`/`..`.
fn check_id(id: &str) -> Result<(), String> {
    if id.is_empty() || id == "." || id == ".." || id.contains(['/', '\\', ':']) {
        return Err(format!("{id:?} is not a mod id."));
    }
    Ok(())
}

fn need_mod_folder(ctx: &Ctx, id: &str) -> Result<(), String> {
    let dir = ctx.state.mods().join(id);
    if dir.is_dir() {
        Ok(())
    } else {
        Err(format!("There is no mod folder {}.", dir.display()))
    }
}

fn absolute(path: &Path) -> PathBuf {
    std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf())
}

/// `CARTOUCHE_EXE`, else the stored executable, else the Wonderdraft executable
/// in the stored install folder (the CLI's `known_exe`).
fn known_exe(ctx: &Ctx, settings: &Settings) -> Option<PathBuf> {
    if let Some(exe) = &ctx.exe_override {
        return Some(exe.clone());
    }
    if let Some(exe) = &settings.exe_path {
        return Some(exe.clone());
    }
    match settings
        .install_dir
        .as_deref()
        .map(install::describe_target)
    {
        Some(Ok(target)) => target.exe().map(Path::to_path_buf),
        _ => None,
    }
}

fn current_fingerprint(ctx: &Ctx, settings: &Settings) -> Option<Fingerprint> {
    known_exe(ctx, settings).and_then(|exe| fingerprint::of(&exe).ok())
}

fn need_fingerprint(ctx: &Ctx, settings: &Settings) -> Result<Fingerprint, String> {
    match known_exe(ctx, settings) {
        None => Err(format!(
            "No Wonderdraft executable is known yet. {CHOOSE_FIRST}"
        )),
        Some(exe) => {
            fingerprint::of(&exe).map_err(|e| format!("Cannot read {}: {e}", exe.display()))
        }
    }
}

/// A fingerprint no install has (the CLI's `no_fingerprint`).
fn no_fingerprint() -> Fingerprint {
    let none = Stamp {
        name: String::new(),
        size: -2,
        mtime: -2,
    };
    Fingerprint {
        exe: none.clone(),
        pck: none,
    }
}

/// Rewrites `plan.json` for the current fingerprint, or as an empty plan
/// that starts nothing when no fingerprint can be taken or the plan cannot be
/// built. Errs only if `plan.json` cannot be written at all.
///
/// First switches off every mod the cached blocklist blocks (spec §10) and
/// saves that, so a lost cache or a lifted block never turns it back on.
fn replan(ctx: &Ctx, settings: &Settings) -> Result<(), String> {
    let mut settings = settings.clone();
    if switch_off_blocked(ctx, &mut settings) {
        settings.save(&ctx.state).map_err(text)?;
    }
    let settings = &settings;
    if let Some(fp) = current_fingerprint(ctx, settings) {
        if let Ok(plan) = plan::build(&ctx.state, settings, &fp) {
            return plan::write(&ctx.state, &plan).map_err(text);
        }
    }
    let empty = Plan {
        format: 1,
        made_by: format!("cartouche-manager {}", env!("CARGO_PKG_VERSION")),
        fingerprint: no_fingerprint(),
        wonderdraft_version: None,
        mods: Vec::new(),
    };
    plan::write(&ctx.state, &empty).map_err(text)
}

/// Switches off every mod the cached blocklist blocks (`plan::switch_off_blocked`).
/// True when anything changed. A mods folder that can't be read changes
/// nothing (plan building reports it).
fn switch_off_blocked(ctx: &Ctx, settings: &mut Settings) -> bool {
    let before = settings.clone();
    if plan::switch_off_blocked(&ctx.state, settings).is_err() {
        *settings = before;
        return false;
    }
    *settings != before
}

/// Looks after the recorded companion programs on every overview: removes
/// those the cached blocklist blocks (`plan::remove_blocked_companions`),
/// removes those whose mod is gone (a removal that failed earlier, tried
/// again), and puts back a folder an interrupted install left aside. Saves
/// the records it dropped. Returns the notices to show.
fn tend_companions(ctx: &Ctx, settings: &mut Settings) -> Vec<String> {
    let Some(root) = &ctx.companion_root else {
        return Vec::new();
    };
    let name_of = |id: &str| {
        cartouche_core::manifest::load(&ctx.state.mods().join(id))
            .map_or_else(|_| id.to_string(), |m| m.name)
    };
    let blocked = plan::remove_blocked_companions(&ctx.state, settings, root);
    let mut changed = !blocked.removed.is_empty();
    let mut notices: Vec<String> = blocked
        .removed
        .iter()
        .map(|c| {
            format!(
                "{}'s program was removed: {}. Anything set up to start it, such as a shortcut or another app's settings, will now fail.",
                name_of(&c.id),
                c.reason
            )
        })
        .collect();
    notices.extend(blocked.failed.iter().map(|(id, e)| {
        format!(
            "Could not remove {}'s program, which the community list blocked: {e}",
            name_of(id)
        )
    }));
    let failed: Vec<&String> = blocked.failed.iter().map(|(id, _)| id).collect();
    for id in settings.companions.keys().cloned().collect::<Vec<_>>() {
        if failed.contains(&&id) {
            continue;
        }
        if ctx.state.mods().join(&id).is_dir() {
            if let Err(e) = cartouche_core::companion::recover(root, &id) {
                notices.push(format!("{}'s program folder: {e}", name_of(&id)));
            }
            continue;
        }
        match cartouche_core::companion::remove(root, &id) {
            Ok(_) => {
                settings.companions.remove(&id);
                changed = true;
            }
            Err(e) => notices.push(format!(
                "The program of {id}, whose mod was removed, stays: {e}"
            )),
        }
    }
    if changed {
        if let Err(e) = settings.save(&ctx.state) {
            notices.push(format!("Could not save the removal of a program: {e}"));
        }
    }
    notices
}

/// Save the settings, rewrite the plan, return the new overview.
fn commit(ctx: &Ctx, settings: &Settings) -> Answer {
    settings.save(&ctx.state).map_err(text)?;
    replan(ctx, settings)?;
    overview(ctx)
}

/// Adds `notice`, keeping any notice the overview already carries.
fn with_notice(mut o: Overview, notice: String) -> Overview {
    o.notice = Some(match o.notice.take() {
        Some(earlier) => format!("{notice} {earlier}"),
        None => notice,
    });
    o
}

pub fn overview(ctx: &Ctx) -> Answer {
    let mut settings = load(ctx)?;
    let mut refusal = None;
    let mut target = None;
    let mut loader = LoaderState::Absent;
    let mut start_needed = false;
    if let Some(dir) = &settings.install_dir {
        match install::describe_target(dir) {
            Ok(Target::Wonderdraft { .. }) => target = Some("Wonderdraft".to_string()),
            Ok(Target::GodotProject { .. }) => target = Some("Godot project".to_string()),
            Ok(Target::MacApp { .. }) => {
                target = Some("Wonderdraft (macOS app)".to_string());
                start_needed = true;
            }
            Err(e) => refusal = Some(e.to_string()),
        }
        let folder = install::override_dir(dir, &ctx.state);
        match install::read_override(&folder) {
            Ok(OverrideState::Absent) => {}
            Ok(OverrideState::Ours) => loader = LoaderState::Ours,
            Ok(OverrideState::Foreign { head }) => {
                refusal = Some(
                    InstallError::Foreign {
                        path: folder.clone(),
                        head: head.clone(),
                    }
                    .to_string(),
                );
                loader = LoaderState::Foreign { head };
            }
            Err(e) => refusal = Some(format!("Cannot read override.cfg: {e}")),
        }
    }
    let can_start = settings.install_dir.is_some()
        && known_exe(ctx, &settings).is_some_and(|exe| exe.is_file());
    let fp = current_fingerprint(ctx, &settings);
    // A failed write here must not stop the window drawing: say so instead.
    let mut notice = refresh_loader(ctx, &settings, &loader);
    if let Some(said) = ctx.start_notice.lock().ok().and_then(|mut n| n.take()) {
        notice = Some(match notice {
            Some(later) => format!("{said} {later}"),
            None => said,
        });
    }
    if switch_off_blocked(ctx, &mut settings) {
        let failed: Vec<String> = [
            settings.save(&ctx.state).map_err(text),
            replan(ctx, &settings),
        ]
        .into_iter()
        .filter_map(Result::err)
        .collect();
        if !failed.is_empty() {
            notice = join_notice(
                notice,
                format!(
                    "Could not switch off a mod the community list removed: {}",
                    failed.join("; ")
                ),
            );
        }
    }
    if ctx.translocated {
        notice = join_notice(notice, TRANSLOCATED.to_string());
    }
    for said in tend_companions(ctx, &mut settings) {
        notice = join_notice(notice, said);
    }
    if let Some(fp) = &fp {
        if settings.detect_version(&ctx.state, fp) {
            let failed: Vec<String> = [
                replan(ctx, &settings),
                settings.save(&ctx.state).map_err(text),
            ]
            .into_iter()
            .filter_map(Result::err)
            .collect();
            if !failed.is_empty() {
                notice = join_notice(
                    notice,
                    format!(
                        "Detected Wonderdraft's version, but could not save it: {}",
                        failed.join("; ")
                    ),
                );
            }
        }
    }
    let version = fp
        .as_ref()
        .and_then(|fp| settings.version_for(fp))
        .map(str::to_string);
    let last = last_run::read(&ctx.state);
    let version_changed = matches!(
        (last.as_ref().and_then(|l| l.fingerprint.as_ref()), &fp),
        (Some(seen), Some(now)) if !seen.same_install(now)
    );
    let none = no_fingerprint();
    let scanned = plan::scan(&ctx.state, &settings, fp.as_ref().unwrap_or(&none))
        .map_err(|e| format!("Cannot read the mods folder: {e}"))?;
    let rows = scanned
        .iter()
        .map(|r| row(r, &settings, last.as_ref(), &ctx.state.mods()))
        .collect();
    Ok(Overview {
        state_dir: ctx.state.root().display().to_string(),
        install_dir: settings
            .install_dir
            .as_ref()
            .map(|d| d.display().to_string()),
        default_install_dir: match settings.install_dir {
            Some(_) => None,
            None => ctx.default_dir.as_ref().map(|d| d.display().to_string()),
        },
        target,
        loader,
        loader_current: install::loader_is_current(&ctx.state),
        loader_older: loader_is_older(&ctx.state),
        installed_loader_version: install::installed_loader_version(&ctx.state),
        loader_version: install::loader_version(),
        refusal,
        exe_known: fp.is_some(),
        version,
        version_changed,
        rows,
        last_run: last,
        notice,
        start_needed,
        can_start,
        running: (ctx.running)(),
        needs_notice: false,
    })
}

/// An older Cartouche's loader copy is replaced with this build's once
/// Wonderdraft is closed: the copy lives in the state folder, so this needs
/// no administrator rights, and `override.cfg` is left as it is. Only an
/// older copy (by `LOADER_VERSION`; a copy without one counts as older): a
/// newer build's copy stays. A failure is said once and not retried this
/// session; Update Loader tries again and reports.
fn refresh_loader(ctx: &Ctx, settings: &Settings, loader: &LoaderState) -> Option<String> {
    let dir = settings.install_dir.as_ref()?;
    if *loader != LoaderState::Ours || install::loader_is_current(&ctx.state) {
        return None;
    }
    let ours = install::loader_version()?;
    let installed = install::installed_loader_version(&ctx.state);
    let older = loader_is_older(&ctx.state);
    let failed_before = ctx
        .refresh_failed
        .lock()
        .is_ok_and(|f| f.is_some() && *f == installed);
    if !older || failed_before || (ctx.running)() {
        return None;
    }
    // Just checked: Wonderdraft is closed.
    let closed = || false;
    match install::prepare(dir, &ctx.state, &InstallOpts { running: &closed }) {
        Ok(p) if p.loader_changed => Some(format!(
            "Loader updated to {ours}. It runs the next time Wonderdraft starts."
        )),
        Ok(_) => None,
        Err(e) => {
            if let Ok(mut f) = ctx.refresh_failed.lock() {
                *f = Some(installed.unwrap_or_default());
            }
            Some(format!("Could not update the loader: {e}"))
        }
    }
}

/// The state folder's loader copy differs from this build's and is not
/// newer by `LOADER_VERSION`: older, the same version from another build
/// (development), or without a version. A newer build's copy is left alone.
fn loader_is_older(state: &StateDir) -> bool {
    let Some(ours) = install::loader_version() else {
        return false;
    };
    !install::loader_is_current(state)
        && install::installed_loader_version(state)
            .as_deref()
            .is_none_or(|v| !cartouche_core::app_update::is_newer(&ours, v))
}

/// Two notices, as one.
fn join_notice(first: Option<String>, then: String) -> Option<String> {
    Some(match first {
        Some(first) => format!("{first} {then}"),
        None => then,
    })
}

/// Is a newer Cartouche released? `current` is this build's version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AppUpdate {
    pub current: String,
    pub available: Option<String>,
    /// Update now can install it here (`update_target`); else the window
    /// offers only the release page.
    pub can_update_now: bool,
}

/// Reads `latest.json` from `base` (network: call without the context held).
pub fn app_update(base: &ListBase, can_update_now: bool) -> Result<AppUpdate, String> {
    let current = env!("CARGO_PKG_VERSION");
    let found = cartouche_core::app_update::check(base, current)?;
    Ok(AppUpdate {
        current: current.to_string(),
        available: found.map(|a| a.version),
        can_update_now,
    })
}

/// Opens a release's page; the address is built from a checked version.
pub fn open_release(ctx: &Ctx, version: &str) -> Result<(), String> {
    if !cartouche_core::app_update::valid_version(version) {
        return Err(format!("{version:?} is not a Cartouche version."));
    }
    let page = cartouche_core::app_update::release_page(version);
    (ctx.open)(Path::new(&page))
}

const UPDATE_RUNNING: &str = "An update is already in progress.";
const MANAGER_EXE: &str = "cartouche-manager.exe";
/// Where the `.deb` puts the manager.
const DEB_DIR: &str = "/usr/bin";
/// dpkg's file list for the installed `cartouche` package.
const DPKG_LIST: &str = "/var/lib/dpkg/info/cartouche.list";

/// What Update now replaces on this system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum UpdateTarget {
    /// The manager's folder, from the Windows zip.
    Folder,
    /// `Cartouche.app`, from the macOS zip.
    App(PathBuf),
    /// The installed `cartouche` package, from the `.deb`.
    Deb,
}

/// What Update now would replace here, or why it can't: on macOS the
/// manager must run from `Cartouche.app`, not a translocated copy; on Linux
/// from the `.deb` (`/usr/bin`).
pub(crate) fn update_target(ctx: &Ctx) -> Result<UpdateTarget, String> {
    let not_installed = || {
        format!(
            "Update now updates an installed Cartouche, and this one runs from {}. Get the \
             new version from the release page.",
            ctx.app_dir.display()
        )
    };
    match cartouche_core::platform::current() {
        "windows" => Ok(UpdateTarget::Folder),
        "macos" if ctx.translocated => Err(TRANSLOCATED.to_string()),
        "macos" => cartouche_core::mac_update::bundle_of(&ctx.app_dir)
            .map(UpdateTarget::App)
            .ok_or_else(not_installed),
        _ if ctx.app_dir == Path::new(DEB_DIR) && ctx.from_deb => Ok(UpdateTarget::Deb),
        _ => Err(not_installed()),
    }
}

/// Starts Update now's download: refused while one runs, or where it can't
/// install (`update_target`). Returns where from and the folder to save
/// into; the caller downloads without the context held, then calls
/// [`finish_app_update`].
pub fn begin_app_update(ctx: &Ctx) -> Result<(ListBase, PathBuf), String> {
    update_target(ctx)?;
    if ctx
        .updating
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return Err(UPDATE_RUNNING.to_string());
    }
    Ok((ctx.update_base.clone(), ctx.state.root().join("update")))
}

/// `self_update::download` on a plain thread of its own: reqwest's blocking
/// client must never run on (or be dropped by) a tokio worker.
pub fn download_detached(
    base: ListBase,
    version: String,
    dest: PathBuf,
) -> Result<Downloaded, String> {
    std::thread::Builder::new()
        .name("cartouche-self-update".into())
        .spawn(move || self_update::download(&base, env!("CARGO_PKG_VERSION"), &version, &dest))
        .map_err(text)?
        .join()
        .map_err(|_| "The download stopped unexpectedly.".to_string())?
}

/// Ends the download [`begin_app_update`] started, failed or not: a good
/// one waits for Update now. Returns its version.
pub fn finish_app_update(ctx: &Ctx, got: Result<Downloaded, String>) -> Result<String, String> {
    let stored = got.and_then(|got| {
        let version = got.version.clone();
        let mut pending = ctx.pending_update.lock().map_err(text)?;
        *pending = Some(got);
        Ok(version)
    });
    ctx.updating.store(false, Ordering::SeqCst);
    stored
}

/// UAC was declined for the update.
pub(crate) fn update_declined(app_dir: &Path) -> String {
    format!(
        "The update needs administrator rights for {}. Nothing was changed.",
        app_dir.display()
    )
}

/// Applies the downloaded release. On Windows, to the manager's folder:
/// in-process when that folder is writable, else `cartouche --state-dir
/// <abs> apply-update <dir> <zip> <sha256> <version>` elevated (one UAC
/// prompt, the installed `cartouche.exe`). On macOS it swaps
/// `Cartouche.app` (`mac_update`); on Linux it installs the `.deb` with
/// pkexec (`deb_update`). Returns what to start: the manager, or on macOS
/// the app. The download is used once: after a failure, Update now
/// downloads again.
pub fn apply_app_update(ctx: &Ctx) -> Result<PathBuf, String> {
    let target = update_target(ctx)?;
    if ctx.updating.load(Ordering::SeqCst) {
        return Err(UPDATE_RUNNING.to_string());
    }
    let got = ctx
        .pending_update
        .lock()
        .map_err(text)?
        .take()
        .ok_or_else(|| "Download the update first.".to_string())?;
    if target != UpdateTarget::Folder {
        let applied = apply_elsewhere(ctx, &target, &got);
        // A failed Linux install names the .deb for installing by hand, so
        // it stays (the next start clears the folder).
        if applied.is_ok() || target != UpdateTarget::Deb {
            let _ = std::fs::remove_file(&got.zip);
        }
        return applied;
    }
    let dir = &ctx.app_dir;
    let applied = if (ctx.writable)(dir) {
        std::fs::read(&got.zip)
            .map_err(|e| format!("Cannot read the downloaded update: {e}"))
            .and_then(|zip| self_update::apply(dir, &zip, &got.sha256, &got.version))
    } else {
        let args = vec![
            "--state-dir".into(),
            ctx.state.root().display().to_string(),
            "apply-update".into(),
            dir.display().to_string(),
            got.zip.display().to_string(),
            got.sha256.clone(),
            got.version.clone(),
        ];
        match (ctx.elevate)(&args) {
            Err(ElevateError::Cancelled) => Err(update_declined(dir)),
            // The zip is removed below, so the install/uninstall advice
            // (re-run the command by hand) would name a missing file.
            Ok(code) if code != 0 => Err(format!(
                "The update could not be installed (administrator step exit code {code}). \
                 Cartouche {} was kept. Try Update now again, or use Release page.",
                env!("CARGO_PKG_VERSION")
            )),
            ran => elevation_outcome(&args, ran),
        }
    };
    let _ = std::fs::remove_file(&got.zip);
    applied.map(|()| dir.join(MANAGER_EXE))
}

/// Update now on macOS and Linux; returns what to start.
#[cfg(target_os = "macos")]
fn apply_elsewhere(_: &Ctx, target: &UpdateTarget, got: &Downloaded) -> Result<PathBuf, String> {
    use cartouche_core::mac_update::{self, tools};
    let UpdateTarget::App(bundle) = target else {
        return Err("Update now on macOS replaces Cartouche.app.".into());
    };
    mac_update::apply(
        bundle,
        &got.zip,
        &got.version,
        &tools::unzip,
        &tools::verify,
    )?;
    Ok(bundle.clone())
}

/// Update now on macOS and Linux; returns what to start.
#[cfg(target_os = "linux")]
fn apply_elsewhere(ctx: &Ctx, target: &UpdateTarget, got: &Downloaded) -> Result<PathBuf, String> {
    use cartouche_core::deb_update::{self, tools};
    if *target != UpdateTarget::Deb {
        return Err("Update now on Linux installs the .deb.".into());
    }
    deb_update::apply(
        &got.zip,
        &got.version,
        &got.sha256,
        &tools::read_fields,
        &tools::run,
    )?;
    Ok(ctx.app_dir.join("cartouche-manager"))
}

#[cfg(windows)]
fn apply_elsewhere(_: &Ctx, _: &UpdateTarget, _: &Downloaded) -> Result<PathBuf, String> {
    Err("Update now on Windows replaces the manager's folder.".into())
}

/// The update was applied but the new manager did not start.
pub(crate) fn restart_failed(e: impl std::fmt::Display) -> String {
    format!(
        "Cartouche was updated, but the new version could not be started ({e}). \
         Close Cartouche and open it again."
    )
}

/// At start: puts back an update cut off mid-swap, or tidies a finished
/// one, when the manager's folder is writable (a protected folder waits for
/// the next elevated update). What it did goes in `start_notice`. The
/// downloaded zips go too. Called from the app's setup hook, which runs only
/// in the manager the single-instance plugin keeps, before any command.
pub fn recover_at_start(ctx: &Ctx) {
    let _ = std::fs::remove_dir_all(ctx.state.root().join("update"));
    // On macOS an interrupted swap leaves folders beside the app, never in
    // it; the folder probe below would write inside the signed app. Linux's
    // apt has nothing to recover. Tests act as Windows.
    if let Ok(UpdateTarget::App(bundle)) = update_target(ctx) {
        cartouche_core::mac_update::clean_leftovers(&bundle);
    }
    if !(cfg!(windows) || cfg!(test)) || !(ctx.writable)(&ctx.app_dir) {
        return;
    }
    let said = match self_update::recover(&ctx.app_dir) {
        Ok(Recovered::PutBack) => "An update was interrupted; the previous Cartouche was put \
                                   back. Restart Cartouche to make sure you are running it."
            .to_string(),
        Ok(_) => return,
        Err(why) => format!("Could not finish cleaning up after an update: {why}"),
    };
    if let Ok(mut notice) = ctx.start_notice.lock() {
        *notice = Some(said);
    }
}

/// `--wait-for <pid>`: the process id the restarted manager waits on.
pub fn wait_for_pid(args: &[String]) -> Option<u32> {
    match args {
        [flag, pid] if flag == "--wait-for" => pid.parse().ok(),
        _ => None,
    }
}

fn row(r: &ModRow, settings: &Settings, last: Option<&LastRun>, mods_dir: &Path) -> Row {
    let (status, status_text) = match &r.status {
        RowStatus::Planned => ("planned", "on".to_string()),
        RowStatus::Forced => (
            "forced",
            format!(
                "on: forced for {}",
                settings
                    .forced
                    .get(&r.id)
                    .map(String::as_str)
                    .unwrap_or("?")
            ),
        ),
        RowStatus::Off => ("off", "off".to_string()),
        RowStatus::Unsupported { version } => {
            ("unsupported", format!("off: not declared for {version}"))
        }
        RowStatus::UnknownVersion => (
            "unknown-version",
            "off: Wonderdraft's version is unknown".to_string(),
        ),
        RowStatus::Broken => (
            "broken",
            format!(
                "broken: {}",
                r.problem.as_deref().unwrap_or("unknown problem")
            ),
        ),
        RowStatus::Blocked { reason } => ("blocked", format!("blocked: {reason}")),
    };
    let manifest = r.manifest.as_ref();
    let (icon, icon_problem) = icon_of(&r.id, manifest, mods_dir);
    let blocked = match &r.status {
        RowStatus::Blocked { reason } => Some(reason.clone()),
        _ => None,
    };
    let last_start = last
        .and_then(|l| l.mods.iter().find(|m| m.id == r.id))
        .map(|m| m.outcome.clone());
    // Only a planned or forced mod starts next time; the status chip says
    // why any other one doesn't.
    let starts = matches!(status, "planned" | "forced");
    let (run_state, run_detail) = run_state(starts, last_start.as_deref());
    let repo = core_listing::source_repo(settings.sources.get(&r.id))
        .or_else(|| manifest.and_then(|m| m.repo.clone()));
    Row {
        id: r.id.clone(),
        name: manifest
            .map(|m| m.name.clone())
            .unwrap_or_else(|| r.id.clone()),
        version: manifest.map(|m| m.version.clone()),
        supports: manifest
            .map(|m| m.supported_wonderdraft.clone())
            .unwrap_or_default(),
        // A blocked mod never starts, so it shows off whatever settings say.
        enabled: r.enabled && blocked.is_none(),
        status: status.to_string(),
        status_text,
        can_force: matches!(r.status, RowStatus::Unsupported { .. }),
        forced_for: settings.forced.get(&r.id).cloned(),
        problem: r.problem.clone(),
        last_start: last_start.clone(),
        installed_from: installed_from(settings.sources.get(&r.id)),
        run_state: run_state.to_string(),
        run_detail,
        blocked,
        repo_host: repo.as_ref().map(|_| "GitHub".to_string()),
        repo,
        docs: manifest.and_then(|m| m.docs.clone()),
        icon,
        icon_problem,
        has_companion: settings.companions.contains_key(&r.id),
        asks_notice: core_listing::needs_notice(settings, &r.id),
    }
}

/// Where a mod was installed from, as the details panel says it.
fn installed_from(source: Option<&ModSource>) -> String {
    match source {
        Some(ModSource::Listed { .. }) => "Browse".to_string(),
        Some(link @ ModSource::Link { .. }) => {
            if core_listing::source_repo(Some(link)).is_some() {
                "GitHub link".to_string()
            } else {
                "Web link".to_string()
            }
        }
        Some(ModSource::Zip { file }) => format!("ZIP file · {file}"),
        // The command line never installs mods, so nothing recorded means a
        // folder copied into the mods folder.
        None => "Added by hand".to_string(),
    }
}

/// How a mod ran, read with whether it starts next time: the state and,
/// for `skipped` or `failed`, the reason.
fn run_state(starts: bool, outcome: Option<&str>) -> (&'static str, Option<String>) {
    let loaded = matches!(outcome, Some("started" | "forced"));
    if !starts {
        return (if loaded { "off-loaded" } else { "off" }, None);
    }
    match outcome {
        None => ("next-start", None),
        Some("started") => ("loaded", None),
        Some("forced") => ("forced", None),
        Some(other) => {
            let (kind, why) = other.split_once(": ").unwrap_or((other, ""));
            let why = (!why.is_empty()).then(|| why.to_string());
            match kind {
                "skipped" => ("skipped", why),
                "failed" => ("failed", why),
                // An outcome this build doesn't know: shown whole.
                _ => ("failed", Some(other.to_string())),
            }
        }
    }
}

/// A mod's icon as a data URL, or why it can't be shown. A broken mod has
/// no manifest, so neither.
fn icon_of(
    id: &str,
    manifest: Option<&cartouche_core::manifest::Manifest>,
    mods_dir: &Path,
) -> (Option<String>, Option<String>) {
    use base64::Engine;
    let Some(m) = manifest else {
        return (None, None);
    };
    match cartouche_core::manifest::icon_bytes(&mods_dir.join(id), m) {
        Ok(Some(bytes)) => (
            Some(format!(
                "data:image/png;base64,{}",
                base64::engine::general_purpose::STANDARD.encode(bytes)
            )),
            None,
        ),
        Ok(None) => (None, None),
        Err(problem) => (None, Some(problem)),
    }
}

/// Refuses a mod the community list blocks at its installed version.
fn refuse_blocked(ctx: &Ctx, settings: &Settings, id: &str) -> Result<(), String> {
    plan::refuse_blocked(&ctx.state, settings, id)
}

/// The overview, unchanged, asking for the first-use notice.
fn ask_notice(ctx: &Ctx) -> Answer {
    let mut o = overview(ctx)?;
    o.needs_notice = true;
    Ok(o)
}

/// Records that the owner accepted the first-use notice.
pub fn accept_notice(ctx: &Ctx) -> Answer {
    let mut settings = load(ctx)?;
    settings.notice_accepted = true;
    commit(ctx, &settings)
}

/// Rewrites the plan from the current settings and list cache (after a
/// list refresh, so newly blocked mods drop out).
pub fn replan_now(ctx: &Ctx) -> Result<(), String> {
    replan(ctx, &load(ctx)?)
}

/// One community-list entry on the Browse tab. Versions come lazily from
/// `browse_details`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BrowseEntry {
    pub id: String,
    pub name: String,
    pub author: String,
    pub description: String,
    pub repo: String,
    pub installed: bool,
    /// The list's `listed` date (YYYY-MM-DD), for sorting by newest.
    pub listed: String,
    /// GitHub stars and release ZIP downloads from the list's daily stats;
    /// `None` when the stats don't name this mod.
    pub stars: Option<u64>,
    pub downloads: Option<u64>,
    /// "Windows only" when the list says the mod doesn't run on this
    /// computer; `None` when it does (or the list says nothing).
    pub elsewhere: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BrowseView {
    pub entries: Vec<BrowseEntry>,
    /// Why the list may be old or missing.
    pub notice: Option<String>,
}

/// Browse after a list refresh (`listing::refresh`, run without the context
/// held): replans, so newly blocked mods drop out, and lists this app's
/// entries. An entry whose id or repo is malformed is left out.
pub fn browse_with(ctx: &Ctx, refreshed: Refresh) -> Result<BrowseView, String> {
    replan_now(ctx)?;
    let entries = refreshed
        .list
        .as_ref()
        .map(|list| {
            core_listing::wonderdraft_entries(list)
                .into_iter()
                .filter(|e| check_id(&e.id).is_ok() && listing::valid_repo(&e.repo))
                .map(|e| {
                    let counts = refreshed.stats.as_ref().and_then(|s| s.mods.get(&e.id));
                    BrowseEntry {
                        id: e.id.clone(),
                        name: e.name.clone(),
                        author: e.author.clone(),
                        description: e.description.clone(),
                        repo: e.repo.clone(),
                        installed: ctx.state.mods().join(&e.id).is_dir(),
                        listed: e.listed.clone(),
                        stars: counts.map(|c| c.stars),
                        downloads: counts.map(|c| c.downloads),
                        elsewhere: e
                            .platforms
                            .as_deref()
                            .filter(|p| !cartouche_core::platform::runs_here(Some(p)))
                            .map(cartouche_core::platform::label),
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(BrowseView {
        entries,
        notice: refreshed.notice,
    })
}

/// A listed repo's latest version and supported Wonderdraft versions.
pub fn browse_details(latest: &FetchLatest, repo: &str) -> Result<ReleaseInfo, String> {
    if !listing::valid_repo(repo) {
        return Err(format!("{repo:?} is not a GitHub owner/name."));
    }
    latest(&ModSource::Listed {
        repo: repo.to_string(),
    })
}

/// An installed mod whose source can say what its latest version is.
#[derive(Debug, Clone)]
pub struct Candidate {
    id: String,
    installed: String,
    source: ModSource,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UpdateInfo {
    pub id: String,
    pub installed: String,
    pub available: String,
    /// `newer` (dotted numbers, higher) | `different` (not comparable) |
    /// `program` (the same version, whose program the list has approved
    /// and the owner neither has nor declined).
    pub kind: String,
}

/// The update check's input: the candidates, the cached blocklist, and the
/// state folder the program offers are read from.
#[derive(Debug, Clone)]
pub struct Candidates {
    mods: Vec<Candidate>,
    blocklist: Option<core_listing::Blocklist>,
    state: StateDir,
}

/// Every installed mod with a recorded source that has a release manifest
/// (a listed repo, or a pasted manifest link; a ZIP link has none). A
/// blocked mod is kept: a block on one version moves users to the next
/// (spec §6), and `offers` drops a release that is itself blocked.
pub fn update_candidates(ctx: &Ctx) -> Result<Candidates, String> {
    let settings = load(ctx)?;
    let none = no_fingerprint();
    let fp = current_fingerprint(ctx, &settings).unwrap_or(none);
    let rows = plan::scan(&ctx.state, &settings, &fp)
        .map_err(|e| format!("Cannot read the mods folder: {e}"))?;
    let mods = rows
        .into_iter()
        .filter_map(|r| {
            let source = settings.sources.get(&r.id)?.clone();
            let no_manifest = match &source {
                ModSource::Link { url } => packages::is_zip_link(url),
                ModSource::Zip { .. } => true,
                ModSource::Listed { .. } => false,
            };
            if no_manifest {
                return None;
            }
            Some(Candidate {
                installed: r.manifest?.version,
                id: r.id,
                source,
            })
        })
        .collect();
    Ok(Candidates {
        mods,
        blocklist: core_listing::load_cache(&ctx.state).and_then(|c| c.blocklist),
        state: ctx.state.clone(),
    })
}

/// The updates on offer: only a newer or a different (not comparable)
/// version, never a downgrade, and never a version the blocklist blocks (a
/// `"*"` block offers nothing). A source that can't be read offers nothing.
/// The same version is offered when its program is waiting to be asked
/// about (`program_available`). Reads the network: call it without the
/// context held.
pub fn offers(candidates: Candidates, latest: &FetchLatest) -> Vec<UpdateInfo> {
    let Candidates {
        mods,
        blocklist,
        state,
    } = candidates;
    mods.into_iter()
        .filter_map(|c| {
            let release = latest(&c.source).ok()?;
            let available = release.version.clone();
            if blocklist.as_ref().is_some_and(|list| {
                // A release not yet downloaded has no files to match.
                core_listing::blocked_by(list, &c.id, Some(&c.source), &available, None).is_some()
            }) {
                return None;
            }
            let kind = match core_listing::compare_versions(&c.installed, &available) {
                Newer::Yes => "newer",
                Newer::Different => "different",
                Newer::No if program_available(&state, &c, &release) => "program",
                Newer::No => return None,
            };
            Some(UpdateInfo {
                id: c.id,
                installed: c.installed,
                available,
                kind: kind.to_string(),
            })
        })
        .collect()
}

/// Whether a listed mod's latest release is its installed version and has
/// a program the owner would be asked about now (`Offer`, `Changed`): one
/// approved after the mod was installed, or a new build. A declined or
/// installed one stays quiet.
fn program_available(state: &StateDir, c: &Candidate, release: &ReleaseInfo) -> bool {
    let ModSource::Listed { repo } = &c.source else {
        return false;
    };
    let Some(companion) = &release.companion else {
        return false;
    };
    let same = core_listing::compare_versions(&release.version, &c.installed) == Newer::No;
    same && matches!(
        packages::companion_state(state, repo, &c.id, &release.version, companion),
        Some((
            _,
            packages::OfferState::Offer | packages::OfferState::Changed
        ))
    )
}

/// What `prepare_mod` stages for an update: the mod's recorded source.
pub fn update_source(ctx: &Ctx, id: &str) -> Result<packages::Source, String> {
    check_id(id)?;
    need_mod_folder(ctx, id)?;
    match load(ctx)?.sources.get(id) {
        Some(ModSource::Listed { repo }) => Ok(packages::Source::Listed(repo.clone())),
        Some(ModSource::Link { url }) if !packages::is_zip_link(url) => {
            Ok(packages::Source::Url(url.clone()))
        }
        // A ZIP link has no release manifest, so no sha256 or version to check.
        Some(ModSource::Link { .. } | ModSource::Zip { .. }) | None => Err(format!(
            "{id} was installed from a ZIP file or copied in by hand, so there is nowhere to \
             update it from. Install the new version from its ZIP or link."
        )),
    }
}

/// Opens `https://github.com/<repo>` in the default browser, only for a
/// GitHub `owner/name`.
pub fn open_repo(ctx: &Ctx, repo: &str) -> Result<(), String> {
    if !listing::valid_repo(repo) {
        return Err(format!("{repo:?} is not a GitHub owner/name."));
    }
    (ctx.open)(Path::new(&format!("https://github.com/{repo}")))
}

/// Opens a mod's documentation page: `https://` only, no credentials.
pub fn open_docs(ctx: &Ctx, url: &str) -> Result<(), String> {
    let url = cartouche_core::net::https_url(url)?;
    (ctx.open)(Path::new(url.as_str()))
}

/// Removes an installed mod (to the Recycle Bin), and its `data` folder too
/// when `with_data`; deletes its companion folder; forgets it in settings
/// and rewrites `plan.json`.
pub fn remove_mod(ctx: &Ctx, id: &str, with_data: bool) -> Answer {
    check_id(id)?;
    if (ctx.running)() {
        return Err("Close Wonderdraft before removing a mod.".into());
    }
    let mut settings = load(ctx)?;
    let removed = remove::remove_mod(&ctx.state, &mut settings, id, with_data, &*ctx.discard)
        .map_err(text)?;
    let companion_kept = remove_companion(ctx, &mut settings, id);
    let overview = commit(ctx, &settings)?;
    let mut notice = format!("Removed {}: it is in the Recycle Bin.", removed.name);
    if let Some(why) = companion_kept {
        notice.push_str(&format!(" Its program stays: {why}"));
    }
    if removed.data_removed {
        notice.push_str(" Its saved data went with it.");
    } else if let Some(why) = removed.data_error {
        notice.push_str(&format!(" Its saved data stays: {why}"));
    } else if removed.data_kept {
        notice.push_str(&format!(
            " Its saved data stays in {}.",
            ctx.state.data().join(id).display()
        ));
    }
    Ok(with_notice(overview, notice))
}

/// Forgets a removed mod's companion decline. Its folder and record go in
/// the overview that follows (`tend_companions`), which says so if the
/// folder could not be deleted. Says why when there is no folder for
/// programs at all (the record then stays).
fn remove_companion(ctx: &Ctx, settings: &mut Settings, id: &str) -> Option<String> {
    settings.companion_declined.remove(id);
    (ctx.companion_root.is_none() && settings.companions.contains_key(id))
        .then(|| "Cartouche has no folder to keep programs in.".to_string())
}

/// The executable to store for `target`: `CARTOUCHE_EXE` wins (as `--exe`),
/// else Wonderdraft's own; a Godot project without `CARTOUCHE_EXE` keeps none.
fn exe_for(ctx: &Ctx, target: &Target) -> Option<PathBuf> {
    match (&ctx.exe_override, target) {
        (Some(exe), _) => Some(absolute(exe)),
        (None, target) => target.exe().map(Path::to_path_buf),
    }
}

pub fn set_install_dir(ctx: &Ctx, path: &str) -> Answer {
    let path = path.trim();
    if path.is_empty() {
        return Err("Choose a folder.".into());
    }
    let dir = absolute(Path::new(path));
    let target = install::describe_target(&dir).map_err(text)?;
    let mut settings = load(ctx)?;
    settings.install_dir = Some(dir);
    settings.exe_path = exe_for(ctx, &target);
    commit(ctx, &settings)
}

#[derive(Debug, Serialize)]
pub struct DeveloperOverview {
    pub preferences: cartouche_core::development::Preferences,
    pub report: String,
    pub has_logs: bool,
}

pub fn developer_overview(ctx: &Ctx) -> Result<DeveloperOverview, String> {
    use cartouche_core::development::Preferences;
    let preferences = Preferences::load(&ctx.state)?;
    let run = preferences.run_state(&ctx.state);
    let report = match run.as_ref().and_then(last_run::read) {
        Some(last) => {
            let version = last
                .version_setting
                .as_ref()
                .map_or("unknown", |found| found.value.as_str());
            let mut report = format!(
                "Wonderdraft {version}\nTest plan: {}\n",
                if last.plan_matched {
                    "matched"
                } else {
                    "did not match"
                }
            );
            for item in last.mods {
                let outcome = match item.outcome.as_str() {
                    "started" | "forced" => "Loaded (startup health unverified)",
                    other => other,
                };
                report.push_str(&format!("{}: {outcome}\n", item.id));
            }
            report.push_str("Open test logs for engine and script output.");
            report
        }
        None if run.is_some() => {
            "Waiting for the development loader report. Open test logs if startup failed.".into()
        }
        None => "No development run yet.".into(),
    };
    Ok(DeveloperOverview {
        preferences,
        report,
        has_logs: run.is_some(),
    })
}

fn is_project_folder(path: &Path) -> bool {
    path.is_absolute() && path.is_dir()
}

fn is_map_file(path: &Path) -> bool {
    path.is_absolute()
        && path.is_file()
        && path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("wonderdraft_map"))
}

/// Saves the Developer page's choices. The page always sends all of them, so
/// only a path that differs from the saved one is checked: a saved project or
/// map that has since been deleted must not block changing the others.
/// `run_developer` checks both again.
pub fn set_developer_options(
    ctx: &Ctx,
    project: Option<PathBuf>,
    map: Option<PathBuf>,
    include_other_mods: bool,
) -> Result<DeveloperOverview, String> {
    let mut preferences = cartouche_core::development::Preferences::load(&ctx.state)?;
    if project != preferences.project && project.as_deref().is_some_and(|p| !is_project_folder(p)) {
        return Err("Choose an existing local project folder.".into());
    }
    if map != preferences.map && map.as_deref().is_some_and(|p| !is_map_file(p)) {
        return Err("Choose an existing Wonderdraft map file.".into());
    }
    preferences.project = project;
    preferences.map = map;
    preferences.include_other_mods = include_other_mods;
    preferences.save(&ctx.state)?;
    developer_overview(ctx)
}

pub fn run_developer(ctx: &Ctx) -> Result<DeveloperOverview, String> {
    let mut preferences = cartouche_core::development::Preferences::load(&ctx.state)?;
    if (ctx.running)() {
        return Err("Close Wonderdraft before starting a development run.".into());
    }
    // The saved paths may have been deleted since they were chosen.
    if let Some(project) = preferences.project.as_deref() {
        if !is_project_folder(project) {
            return Err(format!(
                "The project folder {} no longer exists. Choose a local project again.",
                project.display()
            ));
        }
    }
    if let Some(map) = preferences.map.as_deref() {
        if !is_map_file(map) {
            return Err(format!(
                "The test map {} no longer exists. Choose another map or clear it.",
                map.display()
            ));
        }
    }
    let mut settings = load(ctx)?;
    let exe = known_exe(ctx, &settings).ok_or(CHOOSE_FIRST)?;
    let dir = install_dir(&settings)?;
    if !matches!(
        install::read_override(&install::override_dir(&dir, &ctx.state)),
        Ok(OverrideState::Ours)
    ) {
        return Err("Install Cartouche into Wonderdraft before starting a development run.".into());
    }
    let fingerprint = fingerprint::of(&exe).map_err(text)?;
    settings.detect_version(&ctx.state, &fingerprint);
    let prepared =
        cartouche_core::development::prepare(&ctx.state, &preferences, &fingerprint, &settings)?;
    let mut command = std::process::Command::new(&exe);
    // A macOS app reads override.cfg beside the pack it is started on.
    if let Some(pack) = cartouche_core::launch::main_pack(&exe, &ctx.state) {
        command.arg("--main-pack").arg(pack);
    }
    command
        .current_dir(working_dir(&exe, &dir))
        .env("CARTOUCHE_STATE_DIR", ctx.state.root())
        .env("CARTOUCHE_DEV_STATE_DIR", prepared.path())
        .stdout(
            std::fs::File::create(prepared.path().join("wonderdraft.stdout.txt")).map_err(text)?,
        )
        .stderr(
            std::fs::File::create(prepared.path().join("wonderdraft.stderr.txt")).map_err(text)?,
        );
    if let Some(map) = &preferences.map {
        let map_name = map.file_name().ok_or("The test map has no filename.")?;
        let map_folder = prepared.path().join("map");
        std::fs::create_dir(&map_folder).map_err(text)?;
        let copy = map_folder.join(map_name);
        std::fs::copy(map, &copy).map_err(text)?;
        command.arg(copy);
    }
    // Save the run pointer before launch. A failed launch remains diagnosable.
    let folder = prepared.keep();
    preferences.last_run = folder
        .file_name()
        .and_then(|name| name.to_str())
        .map(str::to_string);
    preferences.save(&ctx.state)?;
    // Keep the newest runs only; the one just made is the newest. A failure
    // here leaves old runs on disk and must not stop this run.
    let _ =
        cartouche_core::development::prune_runs(&ctx.state, cartouche_core::development::KEEP_RUNS);
    spawn_reaped(&mut command).map_err(text)?;
    developer_overview(ctx)
}

pub fn open_developer_logs(ctx: &Ctx) -> Result<(), String> {
    let preferences = cartouche_core::development::Preferences::load(&ctx.state)?;
    let run = preferences
        .run_state(&ctx.state)
        .ok_or("No development run yet.")?;
    (ctx.open)(run.root())
}

/// What became of a companion the owner chose to install with its mod.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CompanionResult {
    pub installed: bool,
    /// The companion's folder, once it is in place.
    pub folder: Option<String>,
    /// Why it is not installed (or not recorded); the mod is installed either way.
    pub problem: Option<String>,
}

/// `install_mod`'s answer to the window: the overview, plus what became of
/// the companion when one was to be installed (`None` otherwise).
#[derive(Debug, Serialize)]
pub struct InstallAnswer {
    #[serde(flatten)]
    pub overview: Overview,
    pub companion: Option<CompanionResult>,
    /// What the overview's notice says besides the install itself. Some of it
    /// is said only once, so the window repeats it after its own question.
    pub news: Option<String>,
}

/// A mod just installed: the overview, the companion's outcome if it is
/// already known, and the companion still to download (`finish_install`).
pub struct Installed {
    pub overview: Overview,
    pub news: Option<String>,
    pub companion: Option<CompanionResult>,
    pub job: Option<packages::CompanionJob>,
}

/// A companion that was not installed. The window says so once, before
/// `problem` (`companionOutcome`), so it carries no prefix of its own.
fn companion_failed(problem: String) -> CompanionResult {
    CompanionResult {
        installed: false,
        folder: None,
        problem: Some(problem.replace(" Nothing was installed.", "")),
    }
}

/// Installs a staged package and records its source (a ZIP by its file name).
/// An update keeps the mod's on/off setting and its data folder.
///
/// A companion the owner was asked about (`Offer`, `Changed`) is recorded as
/// declined without `with_companion`; with it, it becomes the returned job,
/// downloaded without the context held, then `finish_install`. A companion
/// problem never undoes the mod.
pub fn install_mod(ctx: &Ctx, staged: Staged, with_companion: bool) -> Result<Installed, String> {
    let mut settings = load(ctx)?;
    let Staged {
        package,
        source,
        companion,
    } = staged;
    let replacing = package.replacing;
    if replacing && (ctx.running)() {
        return Err(
            "Close Wonderdraft before replacing an installed mod, then reopen the package.".into(),
        );
    }
    let manifest = package.install(&ctx.state).map_err(text)?;
    if !replacing {
        settings.enabled.insert(manifest.id.clone(), false);
        settings.forced.remove(&manifest.id);
    }
    let repo = match &source {
        Some(ModSource::Listed { repo }) => Some(repo.clone()),
        _ => None,
    };
    match source {
        Some(source) => settings.sources.insert(manifest.id.clone(), source),
        None => settings.sources.remove(&manifest.id),
    };
    // Offer and Changed are asked; a Declined one is shown unticked, and
    // ticking it is an explicit yes. Unticked, a decline stays as it is.
    let asked = companion.filter(|(_, state)| match state {
        packages::OfferState::Offer | packages::OfferState::Changed => true,
        packages::OfferState::Declined => with_companion,
        _ => false,
    });
    let mut result = None;
    let mut job = None;
    if let (Some((companion, _)), Some(repo)) = (asked, repo) {
        match companion.sha256_hex() {
            Err(problem) => result = Some(companion_failed(problem)),
            Ok(hex) if !with_companion => {
                settings
                    .companion_declined
                    .insert(manifest.id.clone(), core_listing::hash_key(&hex));
            }
            Ok(hex) => match companion_job(ctx, &repo, &manifest, &companion, &hex) {
                Ok(url) => {
                    job = Some(packages::CompanionJob {
                        id: manifest.id.clone(),
                        version: manifest.version.clone(),
                        url,
                        sha256: hex,
                    })
                }
                Err(problem) => result = Some(companion_failed(problem)),
            },
        }
    }
    let overview = commit(ctx, &settings)?;
    let notice = if replacing {
        format!(
            "Updated {} to version {}. Restart Wonderdraft to apply.",
            manifest.name, manifest.version
        )
    } else {
        format!("Installed {}. Turn it on when you're ready.", manifest.name)
    };
    Ok(Installed {
        news: overview.notice.clone(),
        overview: with_notice(overview, notice),
        companion: result,
        job,
    })
}

/// The companion's download address, once it is checked again against the
/// cached list (`packages::list_verdict`, as the offer was: approved, and
/// neither it nor its mod blocked) and a folder for it exists.
fn companion_job(
    ctx: &Ctx,
    repo: &str,
    manifest: &cartouche_core::manifest::Manifest,
    companion: &core_listing::Companion,
    hex: &str,
) -> Result<reqwest::Url, String> {
    if ctx.companion_root.is_none() {
        return Err("Cartouche has no folder to keep programs in.".into());
    }
    let url = core_listing::check_companion(repo, companion)?;
    match packages::list_verdict(&ctx.state, repo, &manifest.id, &manifest.version, hex) {
        packages::ListVerdict::Approved => Ok(url),
        packages::ListVerdict::NotApproved => Err("the community list has not approved it.".into()),
        packages::ListVerdict::Blocked(reason) => {
            Err(format!("the community list blocks it: {reason}"))
        }
    }
}

/// Unpacks the downloaded companion (`fetched`, from
/// `packages::fetch_companion_detached`) into its folder and records it,
/// clearing any decline. The mod stays installed whatever happens here.
pub fn finish_install(
    ctx: &Ctx,
    installed: Installed,
    fetched: Option<Result<std::fs::File, String>>,
) -> InstallAnswer {
    let Installed {
        mut overview,
        news,
        mut companion,
        job,
    } = installed;
    if let (Some(job), Some(fetched)) = (job, fetched) {
        let placed = place_companion(ctx, &job, fetched);
        // The overview was drawn before the program was recorded.
        let recorded = load(ctx).is_ok_and(|s| s.companions.contains_key(&job.id));
        if let Some(row) = overview.rows.iter_mut().find(|r| r.id == job.id) {
            row.has_companion = recorded;
        }
        companion = Some(placed);
    }
    InstallAnswer {
        overview,
        companion,
        news,
    }
}

fn place_companion(
    ctx: &Ctx,
    job: &packages::CompanionJob,
    fetched: Result<std::fs::File, String>,
) -> CompanionResult {
    let Some(root) = &ctx.companion_root else {
        return companion_failed("Cartouche has no folder to keep programs in.".into());
    };
    let folder = match fetched
        .and_then(|file| cartouche_core::companion::install(root, &job.id, file).map_err(text))
    {
        Ok(folder) => folder,
        Err(problem) => return companion_failed(problem),
    };
    let recorded = load(ctx).and_then(|mut settings| {
        settings.companions.insert(
            job.id.clone(),
            InstalledCompanion {
                version: job.version.clone(),
                sha256: core_listing::hash_key(&job.sha256),
            },
        );
        settings.companion_declined.remove(&job.id);
        settings.save(&ctx.state).map_err(text)?;
        replan(ctx, &settings)
    });
    CompanionResult {
        installed: true,
        folder: Some(folder.display().to_string()),
        problem: recorded
            .err()
            .map(|e| format!("Its program is in place, but Cartouche could not record it: {e}")),
    }
}

/// Opens a mod's companion folder, only when it is a folder.
pub fn open_companion_folder(ctx: &Ctx, id: &str) -> Result<(), String> {
    check_id(id)?;
    let root = ctx
        .companion_root
        .as_ref()
        .ok_or("Cartouche has no folder to keep programs in.")?;
    let folder = cartouche_core::companion::folder(root, id);
    if !folder.is_dir() {
        return Err(format!("{id} has no program folder."));
    }
    (ctx.open)(&folder)
}

pub fn set_enabled(ctx: &Ctx, id: &str, on: bool) -> Answer {
    check_id(id)?;
    if on {
        need_mod_folder(ctx, id)?;
    }
    let mut settings = load(ctx)?;
    if on {
        refuse_blocked(ctx, &settings, id)?;
        if core_listing::needs_notice(&settings, id) {
            return ask_notice(ctx);
        }
    }
    settings.enabled.insert(id.to_string(), on);
    let overview = commit(ctx, &settings)?;
    // On, but not in the plan: say why, rather than "applies next start".
    let stays_off = overview
        .rows
        .iter()
        .find(|r| r.id == id && on && !matches!(r.status.as_str(), "planned" | "forced"))
        .map(|r| {
            let force = if r.can_force {
                " Use Force to try it anyway."
            } else {
                ""
            };
            format!("{} is on, but it stays {}.{force}", r.name, r.status_text)
        });
    Ok(match stays_off {
        Some(notice) => with_notice(overview, notice),
        None => overview,
    })
}

/// The fallback when detection found nothing: names this install's version
/// by hand, bound to the current fingerprint (`cartouche set-version`).
pub fn set_version(ctx: &Ctx, version: &str) -> Answer {
    let mut settings = load(ctx)?;
    let fp = need_fingerprint(ctx, &settings)?;
    settings.name_version(&fp, version)?;
    commit(ctx, &settings)
}

/// Turns the mod on for this exact version only (spec §5); it clears itself
/// when the version changes.
pub fn force(ctx: &Ctx, id: &str) -> Answer {
    check_id(id)?;
    let mut settings = load(ctx)?;
    let fp = need_fingerprint(ctx, &settings)?;
    settings.detect_version(&ctx.state, &fp);
    let Some(version) = settings.version_for(&fp).map(str::to_string) else {
        return Err(
            "Wonderdraft's version is unknown for this install, so there is no version to \
             force for. Start Wonderdraft to detect its version, or enter it on the Version line."
                .into(),
        );
    };
    need_mod_folder(ctx, id)?;
    refuse_blocked(ctx, &settings, id)?;
    if core_listing::needs_notice(&settings, id) {
        return ask_notice(ctx);
    }
    settings.forced.insert(id.to_string(), version);
    settings.enabled.insert(id.to_string(), true);
    commit(ctx, &settings)
}

pub fn unforce(ctx: &Ctx, id: &str) -> Answer {
    check_id(id)?;
    let mut settings = load(ctx)?;
    settings.forced.remove(id);
    commit(ctx, &settings)
}

fn install_dir(settings: &Settings) -> Result<PathBuf, String> {
    settings
        .install_dir
        .clone()
        .ok_or_else(|| CHOOSE_FIRST.to_string())
}

/// Runs `cartouche args...` elevated; `Ok` only when it exited 0.
fn elevated(ctx: &Ctx, args: Vec<String>) -> Result<(), String> {
    elevation_outcome(&args, (ctx.elevate)(&args))
}

/// What an elevated `cartouche args...` run came to.
fn elevation_outcome(args: &[String], ran: Result<i32, ElevateError>) -> Result<(), String> {
    match ran {
        Ok(0) => Ok(()),
        Ok(code) => Err(format!(
            "The administrator step failed (cartouche exit code {code}). To see why, run this from \
             an administrator terminal: cartouche {}",
            elevate::command_line(args)
        )),
        Err(ElevateError::Cancelled) => Err(DECLINED.to_string()),
        Err(e) => Err(e.to_string()),
    }
}

/// Install (spec §7), in two steps. First, unelevated and in-process: the
/// target and running checks, the loader copy, `settings.json`
/// and `plan.json` (state folder only). Then the `override.cfg` write,
/// in-process; only if that needs administrator rights does the manager run
/// `cartouche --state-dir <abs> install <dir> --override-only` elevated, which
/// writes that one file.
pub fn install(ctx: &Ctx) -> Answer {
    let dir = install_dir(&load(ctx)?)?;
    let running = || (ctx.running)();
    let opts = InstallOpts { running: &running };
    let prepared = install::prepare(&dir, &ctx.state, &opts).map_err(text)?;
    std::fs::create_dir_all(ctx.state.mods()).map_err(text)?;
    let mut settings = load(ctx)?;
    settings.exe_path = exe_for(ctx, &prepared.target).or(settings.exe_path);
    settings.save(&ctx.state).map_err(text)?;
    replan(ctx, &settings)?;
    let notice = match (ctx.write_override)(&dir, &ctx.state, &running) {
        Ok(done) if done.unchanged && prepared.loader_changed => {
            "Loader updated. Start Wonderdraft (or restart it) to use it."
        }
        Ok(done) if done.unchanged => "The loader is up to date; nothing changed.",
        Ok(_) if matches!(prepared.target, Target::MacApp { .. }) => {
            "Installed. On macOS, mods load when you start Wonderdraft from Cartouche."
        }
        Ok(_) => "Installed: override.cfg now starts the loader.",
        Err(InstallError::NeedsAdmin(_)) => {
            elevated(
                ctx,
                vec![
                    "--state-dir".into(),
                    ctx.state.root().display().to_string(),
                    "install".into(),
                    dir.display().to_string(),
                    "--override-only".into(),
                ],
            )?;
            "Installed (with administrator rights): override.cfg now starts the loader."
        }
        Err(e) => return Err(e.to_string()),
    };
    Ok(with_notice(overview(ctx)?, notice.to_string()))
}

/// Uninstall (spec §7): in-process; only if that needs administrator rights
/// does the manager run `cartouche --state-dir <abs> uninstall <dir>` elevated.
pub fn uninstall(ctx: &Ctx) -> Answer {
    let settings = load(ctx)?;
    let dir = install_dir(&settings)?;
    install::refuse_running(&dir, &|| (ctx.running)()).map_err(text)?;
    let notice = match (ctx.uninstall)(&dir, &ctx.state) {
        Ok(said) => said,
        Err(InstallError::NeedsAdmin(_)) => {
            // Read before the elevated child changes anything; it is a
            // separate process, so its own message is not seen here.
            let dropped = install::dropped_note(
                &install::uninstall_drops(&dir, &ctx.state).unwrap_or_default(),
                &install::removed_copy(&ctx.state),
            );
            // Kept here, unelevated: the elevated child writes only
            // override.cfg.
            install::keep_removed_copy(&dir, &ctx.state).map_err(|e| e.to_string())?;
            elevated(
                ctx,
                vec![
                    "--state-dir".into(),
                    ctx.state.root().display().to_string(),
                    "uninstall".into(),
                    dir.display().to_string(),
                    "--copy-kept".into(),
                ],
            )?;
            format!(
                "Uninstalled (with administrator rights). Restart Wonderdraft to start it \
                 plain.{dropped}"
            )
        }
        Err(e) => return Err(e.to_string()),
    };
    replan(ctx, &settings)?;
    Ok(with_notice(overview(ctx)?, notice))
}

pub fn open_log(ctx: &Ctx) -> Answer {
    let log = ctx.state.log();
    if !log.is_file() {
        return Err(format!(
            "There is no loader.log yet in {}: Wonderdraft has not started with the loader.",
            ctx.state.root().display()
        ));
    }
    (ctx.open)(&log)?;
    overview(ctx)
}

/// Starts Wonderdraft from the manager: the known executable, in its folder
/// (`start_program`; for an installed macOS app with `--main-pack`, the only
/// way it loads Cartouche there). Without the loader it starts plain, with
/// no mods.
pub fn start_wonderdraft(ctx: &Ctx) -> Answer {
    if (ctx.running)() {
        return Err("Wonderdraft is already running.".into());
    }
    let settings = load(ctx)?;
    let dir = install_dir(&settings)?;
    let exe = known_exe(ctx, &settings).ok_or(CHOOSE_FIRST)?;
    replan(ctx, &settings)?;
    (ctx.launch)(&exe, &dir)?;
    let mut o = overview(ctx)?;
    // It has only just been started; the running check may not see it yet.
    o.running = true;
    o.notice = Some(match o.loader {
        LoaderState::Ours => "Starting Wonderdraft…".to_string(),
        _ => "Starting Wonderdraft… The loader isn't installed, so it starts without mods."
            .to_string(),
    });
    Ok(o)
}

pub fn open_mods_folder(ctx: &Ctx) -> Answer {
    let mods = ctx.state.mods();
    std::fs::create_dir_all(&mods).map_err(text)?;
    (ctx.open)(&mods)?;
    overview(ctx)
}

/// The only addresses the window can open, by key. The webview has no
/// shell/opener plugin; it names a key and Rust opens the URL.
const LINKS: &[(&str, &str)] = &[
    ("repo", "https://github.com/thekannen/cartouche"),
    ("issue", "https://github.com/thekannen/cartouche/issues/new"),
    ("sponsor", "https://github.com/sponsors/thekannen"),
    (
        "docs-start",
        "https://knownframe.com/cartouche/docs/getting-started/",
    ),
    (
        "docs-mods",
        "https://knownframe.com/cartouche/docs/writing-mods/",
    ),
    (
        "docs-troubleshooting",
        "https://knownframe.com/cartouche/docs/troubleshooting/",
    ),
    // The modder overview: the developer page is for people writing mods.
    (
        "docs-dev",
        "https://knownframe.com/cartouche/docs/writing-mods/",
    ),
    (
        "changelog",
        "https://github.com/thekannen/cartouche/releases",
    ),
];

fn link_url(key: &str) -> Result<&'static str, String> {
    LINKS
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, url)| *url)
        .ok_or_else(|| format!("{key:?} is not a known link."))
}

/// Opens one allowlisted link in the system browser.
pub fn open_link(ctx: &Ctx, key: &str) -> Result<(), String> {
    (ctx.open)(Path::new(link_url(key)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cartouche_core::install;
    use std::collections::BTreeSet;
    use std::fs;
    use std::sync::{Arc, Mutex};

    /// A temp state folder, a temp install folder (a stock Godot project, as
    /// the fixture) and a stand-in executable the fingerprint is taken from.
    struct World {
        _tmp: tempfile::TempDir,
        state: PathBuf,
        dir: PathBuf,
        exe: PathBuf,
    }

    fn world() -> World {
        let tmp = tempfile::tempdir().unwrap();
        let state = tmp.path().join("state");
        let dir = tmp.path().join("game");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("project.godot"), "config_version=3\n").unwrap();
        let exe = tmp.path().join("Godot.exe");
        fs::write(&exe, b"not really an exe").unwrap();
        World {
            _tmp: tmp,
            state,
            dir,
            exe,
        }
    }

    fn ctx(w: &World) -> Ctx {
        Ctx {
            state: StateDir::at(w.state.clone()),
            exe_override: Some(w.exe.clone()),
            default_dir: None,
            running: Box::new(|| false),
            write_override: Box::new(|d: &Path, s: &StateDir, r: &dyn Fn() -> bool| {
                install::write_override_only(d, s, r)
            }),
            uninstall: Box::new(|d: &Path, s: &StateDir| install::uninstall(d, s, true)),
            elevate: Box::new(|_: &[String]| panic!("no elevation expected")),
            open: Box::new(|_: &Path| Ok(())),
            launch: Box::new(|_: &Path, _: &Path| Ok(())),
            discard: Box::new(|p: &Path| fs::remove_dir_all(p).map_err(|e| e.to_string())),
            // No list there: offline, nothing listed, nothing blocked.
            list_base: ListBase::Folder(w._tmp.path().join("no-list")),
            latest: Arc::new(|_: &ModSource| Err("offline".to_string())),
            update_base: ListBase::Folder(w._tmp.path().join("no-release")),
            refresh_failed: Default::default(),
            app_dir: w._tmp.path().join("app"),
            pending_update: Default::default(),
            start_notice: Default::default(),
            updating: Default::default(),
            writable: Box::new(|_: &Path| true),
            translocated: false,
            from_deb: false,
            companion_root: Some(w._tmp.path().join("companions")),
        }
    }

    #[test]
    fn start_wonderdraft_launches_the_known_exe_in_its_folder() {
        let w = world();
        let mut c = ctx(&w);
        let seen: Arc<std::sync::Mutex<Vec<(PathBuf, PathBuf)>>> = Default::default();
        let log = seen.clone();
        c.launch = Box::new(move |exe: &Path, dir: &Path| {
            log.lock()
                .unwrap()
                .push((exe.to_path_buf(), dir.to_path_buf()));
            Ok(())
        });
        set_install_dir(&c, &w.dir.to_string_lossy()).unwrap();
        let o = start_wonderdraft(&c).unwrap();
        assert_eq!(*seen.lock().unwrap(), vec![(w.exe.clone(), w.dir.clone())]);
        assert!(o.notice.unwrap().contains("Starting Wonderdraft"));
    }

    #[test]
    fn start_wonderdraft_refuses_when_it_is_running() {
        let w = world();
        let mut c = ctx(&w);
        set_install_dir(&c, &w.dir.to_string_lossy()).unwrap();
        c.running = Box::new(|| true);
        c.launch = Box::new(|_: &Path, _: &Path| panic!("no launch expected"));
        let err = start_wonderdraft(&c).unwrap_err();
        assert_eq!(err, "Wonderdraft is already running.");
    }

    #[test]
    fn start_wonderdraft_needs_the_folder() {
        let w = world();
        let mut c = ctx(&w);
        c.launch = Box::new(|_: &Path, _: &Path| panic!("no launch expected"));
        let err = start_wonderdraft(&c).unwrap_err();
        assert_eq!(err, CHOOSE_FIRST);
    }

    const NO_MODS: &str = r#"{"format":1,"mods":[]}"#;
    const NO_BLOCKS: &str = r#"{"format":1,"blocked":[]}"#;

    /// A list folder in the world's temp folder (never `CARTOUCHE_LIST_URL`).
    fn list_folder(w: &World, list: &str, blocked: &str) -> ListBase {
        let dir = w._tmp.path().join("list");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("mods.json"), list).unwrap();
        fs::write(dir.join("blocked.json"), blocked).unwrap();
        ListBase::Folder(dir)
    }

    const TINY_PNG: &[u8] = &[
        0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, b'r', b'e', b's', b't',
    ];

    /// A mod whose mod.json carries `extra` fields (JSON, after a comma).
    fn add_mod_with(w: &World, id: &str, extra: &str) -> std::path::PathBuf {
        let dir = w.state.join("mods").join(id);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("mod.json"),
            format!(
                r#"{{"id": "{id}", "name": "Mod {id}", "version": "1.0", "supported_wonderdraft": ["1.1.8.2"]{extra}}}"#
            ),
        )
        .unwrap();
        fs::write(
            dir.join("main.gd"),
            "extends Node
",
        )
        .unwrap();
        dir
    }

    #[test]
    fn row_carries_the_icon_as_a_data_url() {
        let w = world();
        let c = ctx(&w);
        let dir = add_mod_with(&w, "alpha", r#", "entry": "main.gd", "icon": "icon.png""#);
        fs::write(dir.join("icon.png"), TINY_PNG).unwrap();
        let o = overview(&c).unwrap();
        let icon = o.rows[0].icon.as_deref().unwrap();
        // The 8-byte PNG signature then "rest", in standard base64.
        assert_eq!(icon, "data:image/png;base64,iVBORw0KGgpyZXN0");
        assert_eq!(o.rows[0].icon_problem, None);
    }

    #[test]
    fn row_reports_a_missing_icon() {
        let w = world();
        let c = ctx(&w);
        add_mod_with(&w, "alpha", r#", "entry": "main.gd", "icon": "nope.png""#);
        let o = overview(&c).unwrap();
        assert_eq!(o.rows[0].icon, None);
        assert_eq!(
            o.rows[0].icon_problem.as_deref(),
            Some("icon nope.png not found")
        );
    }

    #[test]
    fn row_of_a_broken_mod_has_no_icon() {
        let w = world();
        let c = ctx(&w);
        let dir = add_mod_with(&w, "alpha", r#", "icon": "icon.png""#);
        fs::write(dir.join("icon.png"), TINY_PNG).unwrap();
        let o = overview(&c).unwrap();
        assert_eq!(o.rows[0].status, "broken");
        assert_eq!(
            (o.rows[0].icon.clone(), o.rows[0].icon_problem.clone()),
            (None, None)
        );
    }

    fn add_mod_version(w: &World, id: &str, version: &str) {
        let dir = w.state.join("mods").join(id);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("mod.json"),
            format!(
                r#"{{"id": "{id}", "name": "Mod {id}", "version": "{version}", "entry": "main.gd", "supported_wonderdraft": ["1.1.8.2"]}}"#
            ),
        )
        .unwrap();
        fs::write(dir.join("main.gd"), "extends Node\n").unwrap();
    }

    /// A mod package ZIP in the world's temp folder; returns its path.
    fn mod_zip(w: &World, id: &str, version: &str) -> String {
        mod_zip_with(w, id, version, "")
    }

    /// `mod_zip` with `extra` (`, "key": value` pairs) added to its mod.json.
    fn mod_zip_with(w: &World, id: &str, version: &str, extra: &str) -> String {
        use std::io::Write;
        let path = w._tmp.path().join(format!("{id}-{version}.zip"));
        let mut zip = zip::ZipWriter::new(fs::File::create(&path).unwrap());
        let options = zip::write::SimpleFileOptions::default();
        zip.start_file("mod.json", options).unwrap();
        write!(
            zip,
            r#"{{"id": "{id}", "name": "Mod {id}", "version": "{version}", "entry": "main.gd", "supported_wonderdraft": ["1.1.8.2"]{extra}}}"#
        )
        .unwrap();
        zip.start_file("main.gd", options).unwrap();
        zip.write_all(b"extends Node\n").unwrap();
        zip.finish().unwrap();
        path.to_string_lossy().into_owned()
    }

    fn staged(w: &World, c: &Ctx, id: &str, version: &str, source: Option<ModSource>) -> Staged {
        let file = fs::File::open(mod_zip(w, id, version)).unwrap();
        Staged {
            package: cartouche_core::package::stage(&c.state, file).unwrap(),
            source,
            companion: None,
        }
    }

    fn listed(repo: &str) -> ModSource {
        ModSource::Listed { repo: repo.into() }
    }

    /// `install_mod` without a companion, as most tests need it.
    fn install_plain(c: &Ctx, staged: Staged) -> Answer {
        install_mod(c, staged, false).map(|done| done.overview)
    }

    /// A companion ZIP with one file, named `entry`.
    fn companion_zip(entry: &str) -> Vec<u8> {
        use std::io::Write;
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        zip.start_file(entry, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(b"not really a program").unwrap();
        zip.finish().unwrap().into_inner()
    }

    fn hex_of(bytes: &[u8]) -> String {
        let far = std::time::Instant::now() + std::time::Duration::from_secs(30);
        let (_, digest) =
            cartouche_core::net::copy_capped(bytes, &mut std::io::sink(), far, u64::MAX).unwrap();
        cartouche_core::net::hex(&digest)
    }

    /// Approves `hex` for `x/hello` in the cached list (nothing blocked).
    fn approve(c: &Ctx, hex: &str) {
        list_cache(c, Some(hex), "");
    }

    /// Caches the list: `approved` (a hash for `x/hello`, or no companions
    /// file at all) and `blocked`, the blocklist's entries (JSON objects).
    fn list_cache(c: &Ctx, approved: Option<&str>, blocked: &str) {
        use cartouche_core::listing::{parse_blocklist, parse_companions, save_cache, ListCache};
        let companions = approved.map(|hex| {
            parse_companions(
                format!(
                    r#"{{"format":1,"approved":[{{"app":"wonderdraft","repo":"x/hello",
                    "sha256":"sha256:{hex}","date":"2026-12-06","by":"virustotal"}}]}}"#
                )
                .as_bytes(),
            )
            .unwrap()
        });
        let blocklist =
            parse_blocklist(format!(r#"{{"format":1,"blocked":[{blocked}]}}"#).as_bytes()).unwrap();
        save_cache(
            &c.state,
            &ListCache {
                fetched: 1,
                list: None,
                blocklist: Some(blocklist),
                companions,
            },
        )
        .unwrap();
    }

    /// `staged_with_companion`, staged in `state`.
    fn staged_in(w: &World, c: &Ctx, hex: &str, state: packages::OfferState) -> Staged {
        let mut s = staged_with_companion(w, c, hex);
        if let Some((_, staged_state)) = s.companion.as_mut() {
            *staged_state = state;
        }
        s
    }

    #[test]
    fn ticking_a_declined_companion_installs_it() {
        let w = world();
        let c = ctx(&w);
        let zip = companion_zip("tool.exe");
        let hex = hex_of(&zip);
        approve(&c, &hex);
        let mut settings = Settings::default();
        settings
            .companion_declined
            .insert("hello".into(), format!("sha256:{hex}"));
        settings.save(&c.state).unwrap();

        // Left unticked: the decline stays as it is.
        let s = staged_in(&w, &c, &hex, packages::OfferState::Declined);
        let answer = install_with(&c, s, false, Err("no download expected".into()));
        assert_eq!(answer.companion, None);
        assert_eq!(
            load(&c).unwrap().companion_declined.get("hello"),
            Some(&format!("sha256:{hex}"))
        );

        // Ticked: installed, and the decline is gone.
        let s = staged_in(&w, &c, &hex, packages::OfferState::Declined);
        let answer = install_with(&c, s, true, Ok(zip));
        assert!(answer.companion.unwrap().installed);
        let settings = load(&c).unwrap();
        assert!(settings.companions.contains_key("hello"));
        assert!(settings.companion_declined.is_empty());
    }

    #[test]
    fn states_not_offered_never_download() {
        use packages::OfferState::*;
        let w = world();
        let c = ctx(&w);
        let hex = "1".repeat(64);
        approve(&c, &hex);
        let folder = cartouche_core::companion::folder(c.companion_root.as_ref().unwrap(), "hello");
        for state in [Waiting, Blocked, OtherPlatform, Current] {
            let done = install_mod(&c, staged_in(&w, &c, &hex, state), true).unwrap();
            assert!(done.job.is_none(), "{state:?}");
            assert_eq!(done.companion, None, "{state:?}");
            let answer = finish_install(&c, done, None);
            assert_eq!(answer.companion, None, "{state:?}");
            assert!(!folder.exists(), "{state:?}");
            assert!(load(&c).unwrap().companions.is_empty(), "{state:?}");
            assert!(w.state.join("mods").join("hello").is_dir(), "{state:?}");
        }
    }

    #[test]
    fn install_checks_the_list_again() {
        let w = world();
        let c = ctx(&w);
        let zip = companion_zip("tool.exe");
        let hex = hex_of(&zip);
        let folder = cartouche_core::companion::folder(c.companion_root.as_ref().unwrap(), "hello");
        let by_hash = format!(
            r#"{{"app":"wonderdraft","id":"x","repo":"*","versions":"*",
            "hashes":["sha256:{hex}"],"reason":"Bad program","date":"2026-12-20"}}"#
        );
        let by_mod = r#"{"app":"wonderdraft","id":"hello","repo":"x/hello",
            "versions":["1.1"],"reason":"Bad mod","date":"2026-12-20"}"#;
        // Staged as an offer; the cached list changed before Install.
        let cases = [
            ("approval withdrawn", None, String::new(), "not approved"),
            ("hash blocked", Some(hex.as_str()), by_hash, "Bad program"),
            (
                "mod blocked",
                Some(hex.as_str()),
                by_mod.to_string(),
                "Bad mod",
            ),
        ];
        for (case, approved, blocked, says) in cases {
            list_cache(&c, approved, &blocked);
            let s = staged_with_companion(&w, &c, &hex);
            let done = install_mod(&c, s, true).unwrap();
            assert!(done.job.is_none(), "{case}");
            let answer = finish_install(&c, done, None);
            let result = answer.companion.unwrap();
            assert!(!result.installed, "{case}");
            let problem = result.problem.unwrap();
            assert!(problem.contains(says), "{case}: {problem}");
            assert!(!folder.exists(), "{case}");
            assert!(w.state.join("mods").join("hello").is_dir(), "{case}");
        }
    }

    /// `hello` 1.1 from the list, offering a companion with hash `hex`.
    fn staged_with_companion(w: &World, c: &Ctx, hex: &str) -> Staged {
        let mut s = staged(w, c, "hello", "1.1", Some(listed("x/hello")));
        s.companion = Some((
            cartouche_core::listing::Companion {
                download: "https://github.com/x/hello/releases/download/v1.1/tool.zip".into(),
                sha256: hex.into(),
                platform: cartouche_core::listing::companion_platforms_here()[0].into(),
            },
            packages::OfferState::Offer,
        ));
        s
    }

    /// The window's install, with the companion's bytes (or a download
    /// error) standing in for the network, through the same checks.
    fn install_with(
        c: &Ctx,
        s: Staged,
        with_companion: bool,
        bytes: Result<Vec<u8>, String>,
    ) -> InstallAnswer {
        let done = install_mod(c, s, with_companion).unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        let fetched = done.job.clone().map(|job| {
            bytes.and_then(|b| packages::stage_companion(&b[..], &job.sha256, deadline))
        });
        finish_install(c, done, fetched)
    }

    #[test]
    fn install_with_companion_records_it() {
        let w = world();
        let c = ctx(&w);
        let zip = companion_zip("tool.exe");
        let hex = hex_of(&zip);
        approve(&c, &hex);
        let mut settings = Settings::default();
        settings
            .companion_declined
            .insert("hello".into(), format!("sha256:{}", "9".repeat(64)));
        settings.save(&c.state).unwrap();

        let answer = install_with(&c, staged_with_companion(&w, &c, &hex), true, Ok(zip));
        let folder = cartouche_core::companion::folder(c.companion_root.as_ref().unwrap(), "hello");
        assert_eq!(
            answer.companion,
            Some(CompanionResult {
                installed: true,
                folder: Some(folder.display().to_string()),
                problem: None,
            })
        );
        assert!(folder.join("tool.exe").is_file());
        assert!(w.state.join("mods").join("hello").is_dir());
        let settings = load(&c).unwrap();
        assert_eq!(
            settings.companions.get("hello"),
            Some(&cartouche_core::settings::InstalledCompanion {
                version: "1.1".into(),
                sha256: format!("sha256:{hex}"),
            })
        );
        assert!(
            settings.companion_declined.is_empty(),
            "the decline is cleared"
        );
        // The window's answer is the overview plus the companion's outcome.
        let value = serde_json::to_value(&answer).unwrap();
        assert!(value["rows"].is_array());
        assert_eq!(value["companion"]["installed"], true);
        // The row says so, so the window can offer the Program folder.
        assert!(answer.overview.rows[0].has_companion);
        assert_eq!(value["rows"][0]["has_companion"], true);
    }

    #[test]
    fn a_row_without_a_companion_says_so() {
        let w = world();
        let c = ctx(&w);
        let o = install_plain(&c, staged(&w, &c, "alpha", "1.0", None)).unwrap();
        assert!(!o.rows[0].has_companion);
    }

    #[test]
    fn an_install_keeps_news_said_only_once() {
        let w = world();
        let c = ctx(&w);
        let s = staged(&w, &c, "hello", "1", None);
        *c.start_notice.lock().unwrap() = Some("Cartouche was put back.".into());
        let done = install_mod(&c, s, false).unwrap();
        let answer = finish_install(&c, done, None);
        assert_eq!(answer.news.as_deref(), Some("Cartouche was put back."));
        let notice = answer.overview.notice.unwrap();
        assert!(notice.starts_with("Installed") && notice.ends_with("Cartouche was put back."));

        let s = staged(&w, &c, "other", "1", None);
        let done = install_mod(&c, s, false).unwrap();
        assert_eq!(finish_install(&c, done, None).news, None);
    }

    #[test]
    fn install_without_companion_records_decline() {
        let w = world();
        let c = ctx(&w);
        let hex = "1".repeat(64);
        approve(&c, &hex);
        let s = staged_with_companion(&w, &c, &hex.to_uppercase());
        let answer = install_with(&c, s, false, Err("no download expected".into()));
        assert_eq!(answer.companion, None);
        assert!(w.state.join("mods").join("hello").is_dir());
        let settings = load(&c).unwrap();
        assert!(settings.companions.is_empty());
        assert_eq!(
            settings.companion_declined.get("hello"),
            Some(&format!("sha256:{hex}"))
        );
        let folder = cartouche_core::companion::folder(c.companion_root.as_ref().unwrap(), "hello");
        assert!(!folder.exists());
    }

    #[test]
    fn companion_download_failure_keeps_the_mod() {
        let w = world();
        let c = ctx(&w);
        let zip = companion_zip("tool.exe");
        let hex = hex_of(&zip);
        approve(&c, &hex);
        // A download that fails outright, then one with the wrong bytes.
        for bytes in [
            Err("The connection was reset.".to_string()),
            Ok(b"other".to_vec()),
        ] {
            let answer = install_with(&c, staged_with_companion(&w, &c, &hex), true, bytes);
            let result = answer.companion.unwrap();
            assert!(!result.installed);
            assert_eq!(result.folder, None);
            let problem = result.problem.unwrap();
            // The window adds the one prefix (`companionOutcome`).
            assert!(!problem.starts_with("Its program"), "{problem}");
            assert!(!problem.contains("Nothing was installed"), "{problem}");
            assert!(w.state.join("mods").join("hello").is_dir(), "the mod stays");
            assert_eq!(answer.overview.rows[0].id, "hello");
            assert!(load(&c).unwrap().companions.is_empty());
        }
    }

    #[test]
    fn refused_companion_zip_keeps_the_mod_and_says_why() {
        let w = world();
        let c = ctx(&w);
        let zip = companion_zip("../escape.exe");
        let hex = hex_of(&zip);
        approve(&c, &hex);
        let answer = install_with(&c, staged_with_companion(&w, &c, &hex), true, Ok(zip));
        let result = answer.companion.unwrap();
        assert!(!result.installed);
        let problem = result.problem.unwrap();
        assert!(!problem.starts_with("Its program"), "{problem}");
        assert!(w.state.join("mods").join("hello").is_dir());
        assert!(load(&c).unwrap().companions.is_empty());

        // No folder for programs at all: said, never a panic; the mod stays.
        let mut c = ctx(&w);
        c.companion_root = None;
        let answer = install_with(
            &c,
            staged_with_companion(&w, &c, &hex),
            true,
            Ok(Vec::new()),
        );
        let result = answer.companion.unwrap();
        assert!(!result.installed);
        assert!(result.problem.is_some());
        assert!(w.state.join("mods").join("hello").is_dir());
    }

    #[test]
    fn remove_mod_removes_companion() {
        let w = world();
        let c = ctx(&w);
        let zip = companion_zip("tool.exe");
        let hex = hex_of(&zip);
        approve(&c, &hex);
        install_with(&c, staged_with_companion(&w, &c, &hex), true, Ok(zip));
        let folder = cartouche_core::companion::folder(c.companion_root.as_ref().unwrap(), "hello");
        assert!(folder.is_dir());
        let mut settings = load(&c).unwrap();
        settings
            .companion_declined
            .insert("hello".into(), format!("sha256:{}", "9".repeat(64)));
        settings.save(&c.state).unwrap();

        remove_mod(&c, "hello", false).unwrap();
        assert!(!folder.exists());
        let settings = load(&c).unwrap();
        assert!(settings.companions.is_empty());
        assert!(settings.companion_declined.is_empty());
    }

    #[test]
    fn open_companion_folder_opens_only_a_folder() {
        let w = world();
        let mut c = ctx(&w);
        let opened = Arc::new(Mutex::new(Vec::<PathBuf>::new()));
        let log = opened.clone();
        c.open = Box::new(move |p: &Path| {
            log.lock().unwrap().push(p.to_path_buf());
            Ok(())
        });
        let root = c.companion_root.clone().unwrap();
        // Missing: nothing opens.
        assert!(open_companion_folder(&c, "hello").is_err());
        // A file where the folder would be: nothing opens.
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("hello"), "x").unwrap();
        assert!(open_companion_folder(&c, "hello").is_err());
        assert!(open_companion_folder(&c, "../hello").is_err());
        assert!(opened.lock().unwrap().is_empty());
        fs::remove_file(root.join("hello")).unwrap();
        fs::create_dir_all(root.join("hello")).unwrap();
        open_companion_folder(&c, "hello").unwrap();
        assert_eq!(*opened.lock().unwrap(), [root.join("hello")]);

        c.companion_root = None;
        assert!(open_companion_folder(&c, "hello").is_err());
    }

    fn check_updates(c: &Ctx) -> Result<Vec<UpdateInfo>, String> {
        Ok(offers(update_candidates(c)?, &*c.latest))
    }

    #[test]
    fn source_change_is_warned_and_recorded_on_install() {
        let w = world();
        let c = ctx(&w);
        let s = staged(&w, &c, "alpha", "1.0", Some(listed("x/a")));
        assert_eq!(packages::replaces_source(&c.state, &s), None, "new install");
        let o = install_plain(&c, s).unwrap();
        assert_eq!(load(&c).unwrap().sources.get("alpha"), Some(&listed("x/a")));
        assert_eq!(o.rows[0].installed_from, "Browse");

        // The same source in another case is no change.
        let s = staged(&w, &c, "alpha", "1.1", Some(listed("X/A")));
        assert_eq!(packages::replaces_source(&c.state, &s), None);

        let link = ModSource::Link {
            url: "https://example.com/a/mod.json".into(),
        };
        let s = staged(&w, &c, "alpha", "1.1", Some(link.clone()));
        assert_eq!(
            packages::replaces_source(&c.state, &s).as_deref(),
            Some(
                "This replaces Mod alpha from the community list (x/a) with one from \
                 https://example.com/a/mod.json."
            )
        );
        let o = install_plain(&c, s).unwrap();
        assert_eq!(load(&c).unwrap().sources.get("alpha"), Some(&link));
        assert_eq!(o.rows[0].installed_from, "Web link");

        // A local ZIP through the real preview: warned, and its file name is
        // recorded (never its path).
        let (s, preview) =
            packages::prepare(&c.state, packages::Source::Zip(mod_zip(&w, "alpha", "1.2")))
                .unwrap();
        let preview = serde_json::to_value(&preview).unwrap();
        assert_eq!(
            preview["replaces_source"],
            "This replaces Mod alpha from https://example.com/a/mod.json with one from a ZIP \
             file (alpha-1.2.zip)."
        );
        let o = install_plain(&c, s).unwrap();
        assert_eq!(
            load(&c).unwrap().sources.get("alpha"),
            Some(&ModSource::Zip {
                file: "alpha-1.2.zip".into()
            })
        );
        assert_eq!(o.rows[0].installed_from, "ZIP file · alpha-1.2.zip");
        assert_eq!(o.rows[0].version.as_deref(), Some("1.2"));

        // ZIP over ZIP: no warning.
        let s = staged(&w, &c, "alpha", "1.3", None);
        assert_eq!(packages::replaces_source(&c.state, &s), None);

        // A ZIP, then a listed one: warned, naming the
        // installed mod (its mod.json), not the incoming package.
        let installed = w.state.join("mods").join("alpha").join("mod.json");
        let text = fs::read_to_string(&installed)
            .unwrap()
            .replace("\"Mod alpha\"", "\"Old Alpha\"");
        fs::write(&installed, text).unwrap();
        let s = staged(&w, &c, "alpha", "1.3", Some(listed("x/a")));
        assert_eq!(
            packages::replaces_source(&c.state, &s).as_deref(),
            Some(
                "This replaces Old Alpha from a ZIP file (alpha-1.2.zip) with one from the \
                 community list (x/a)."
            )
        );
    }

    #[test]
    fn check_updates_offers_newer_only() {
        let w = world();
        let mut c = ctx(&w);
        add_mod_version(&w, "alpha", "1.2");
        add_mod_version(&w, "local", "1.0");
        add_mod_version(&w, "zipped", "1.0");
        let mut settings = load(&c).unwrap();
        settings.sources.insert("alpha".into(), listed("x/a"));
        // A ZIP link has no release manifest to read: never fetched.
        settings.sources.insert(
            "zipped".into(),
            ModSource::Link {
                url: "https://example.com/zipped.zip".into(),
            },
        );
        settings.save(&c.state).unwrap();
        let available = Arc::new(Mutex::new(String::new()));
        let seen = available.clone();
        c.latest = Arc::new(move |source: &ModSource| {
            assert_eq!(source, &listed("x/a"), "only mods with a manifest source");
            Ok(ReleaseInfo {
                version: seen.lock().unwrap().clone(),
                supported_wonderdraft: vec!["1.1.8.2".into()],
                docs: None,
                companion: None,
            })
        });
        let offer = |kind: &str, version: &str| UpdateInfo {
            id: "alpha".into(),
            installed: "1.2".into(),
            available: version.into(),
            kind: kind.into(),
        };
        *available.lock().unwrap() = "1.10".into();
        assert_eq!(check_updates(&c).unwrap(), vec![offer("newer", "1.10")]);
        *available.lock().unwrap() = "1.1".into();
        assert_eq!(check_updates(&c).unwrap(), vec![], "no downgrades");
        *available.lock().unwrap() = "1.2.0".into();
        assert_eq!(check_updates(&c).unwrap(), vec![], "the same version");
        *available.lock().unwrap() = "1.2-beta".into();
        assert_eq!(
            check_updates(&c).unwrap(),
            vec![offer("different", "1.2-beta")]
        );
        // A source that can't be read offers nothing rather than failing.
        c.latest = Arc::new(|_: &ModSource| Err("offline".to_string()));
        assert_eq!(check_updates(&c).unwrap(), vec![]);
    }

    /// An installed listed mod whose latest release (the same version) has
    /// a program the list approved after the mod was installed is offered as
    /// an update, unless that program was declined or is installed.
    #[test]
    fn check_updates_offers_a_program_approved_later() {
        let w = world();
        let mut c = ctx(&w);
        add_mod_version(&w, "hello", "1.1");
        let mut settings = load(&c).unwrap();
        settings.sources.insert("hello".into(), listed("x/hello"));
        settings.save(&c.state).unwrap();
        let hex = "4".repeat(64);
        let version = Arc::new(Mutex::new("1.1".to_string()));
        let seen = version.clone();
        let program = cartouche_core::listing::Companion {
            download: "https://github.com/x/hello/releases/download/v1.1/tool.zip".into(),
            sha256: hex.clone(),
            platform: cartouche_core::listing::companion_platforms_here()[0].into(),
        };
        c.latest = Arc::new(move |_: &ModSource| {
            Ok(ReleaseInfo {
                version: seen.lock().unwrap().clone(),
                supported_wonderdraft: vec!["1.1.8.2".into()],
                docs: None,
                companion: Some(program.clone()),
            })
        });
        let offer = |kind: &str, available: &str| UpdateInfo {
            id: "hello".into(),
            installed: "1.1".into(),
            available: available.into(),
            kind: kind.into(),
        };
        // Waiting for the list's check: nothing yet.
        list_cache(&c, None, "");
        assert_eq!(check_updates(&c).unwrap(), vec![]);
        // Approved later: offered.
        approve(&c, &hex);
        assert_eq!(check_updates(&c).unwrap(), vec![offer("program", "1.1")]);
        // A newer version stays a plain update.
        *version.lock().unwrap() = "1.2".into();
        assert_eq!(check_updates(&c).unwrap(), vec![offer("newer", "1.2")]);
        *version.lock().unwrap() = "1.1".into();
        // Declined: quiet.
        let mut settings = load(&c).unwrap();
        settings
            .companion_declined
            .insert("hello".into(), format!("sha256:{hex}"));
        settings.save(&c.state).unwrap();
        assert_eq!(check_updates(&c).unwrap(), vec![]);
        // Installed: quiet.
        settings.companion_declined.clear();
        settings.companions.insert(
            "hello".into(),
            cartouche_core::settings::InstalledCompanion {
                version: "1.1".into(),
                sha256: format!("sha256:{hex}"),
            },
        );
        settings.save(&c.state).unwrap();
        assert_eq!(check_updates(&c).unwrap(), vec![]);
        // Another program than the installed one, approved: offered again.
        settings.companions.get_mut("hello").unwrap().sha256 = format!("sha256:{}", "5".repeat(64));
        settings.save(&c.state).unwrap();
        assert_eq!(check_updates(&c).unwrap(), vec![offer("program", "1.1")]);
    }

    #[test]
    fn blocked_mod_switched_off_and_cannot_enable() {
        let w = world();
        let mut c = ctx(&w);
        add_mod(&w, "bad", "1.1.8.2");
        set_install_dir(&c, &dir_str(&w)).unwrap();
        detect_version(&w, &c, "1.1.8.2");
        accept_notice(&c).unwrap();
        set_enabled(&c, "bad", true).unwrap();
        assert_eq!(plan_ids(&w), ["bad"]);
        let mut settings = load(&c).unwrap();
        settings.forced.insert("bad".into(), "1.1.8.2".into());
        settings.sources.insert("bad".into(), listed("x/bad"));
        settings.save(&c.state).unwrap();
        // A newer version is out, but a blocked mod is offered no update.
        c.latest = Arc::new(|_: &ModSource| {
            Ok(ReleaseInfo {
                version: "9.0".into(),
                supported_wonderdraft: vec![],
                docs: None,
                companion: None,
            })
        });
        assert_eq!(check_updates(&c).unwrap().len(), 1);

        // The manager's start: refresh the list, then replan.
        c.list_base = list_folder(
            &w,
            NO_MODS,
            r#"{"format":1,"blocked":[{"app":"wonderdraft","id":"bad","repo":"*",
                "versions":"*","reason":"Sent map files away.","date":"2026-12-20"}]}"#,
        );
        listing::refresh(&c.state, &c.list_base);
        replan_now(&c).unwrap();
        assert!(
            plan_ids(&w).is_empty(),
            "a blocked mod drops out of the plan"
        );
        assert_eq!(check_updates(&c).unwrap(), vec![], "no update offered");
        let o = overview(&c).unwrap();
        let row = &o.rows[0];
        assert_eq!(row.status, "blocked");
        assert_eq!(row.blocked.as_deref(), Some("Sent map files away."));
        assert!(!row.enabled, "shown off");
        assert!(!row.can_force);

        let refused = "Mod bad was removed from the community list: Sent map files away.";
        assert_eq!(set_enabled(&c, "bad", true).unwrap_err(), refused);
        assert_eq!(force(&c, "bad").unwrap_err(), refused);
        set_enabled(&c, "bad", false).unwrap();
        assert!(plan_ids(&w).is_empty());
        assert!(w.state.join("mods").join("bad").is_dir(), "nothing deleted");
    }

    #[test]
    fn a_version_block_offers_the_next_version_and_it_stays_off() {
        let w = world();
        let mut c = ctx(&w);
        set_install_dir(&c, &dir_str(&w)).unwrap();
        detect_version(&w, &c, "1.1.8.2");
        install_plain(&c, staged(&w, &c, "bad", "1.0", Some(listed("x/bad")))).unwrap();
        accept_notice(&c).unwrap();
        set_enabled(&c, "bad", true).unwrap();
        let available = Arc::new(Mutex::new(String::from("1.1")));
        let seen = available.clone();
        c.latest = Arc::new(move |_: &ModSource| {
            Ok(ReleaseInfo {
                version: seen.lock().unwrap().clone(),
                supported_wonderdraft: vec!["1.1.8.2".into()],
                docs: None,
                companion: None,
            })
        });
        // Only 1.0 is blocked: the blocked row still gets the next version.
        c.list_base = list_folder(
            &w,
            NO_MODS,
            r#"{"format":1,"blocked":[{"app":"wonderdraft","id":"bad","repo":"*",
                "versions":["1.0"],"reason":"r","date":"2026-12-20"}]}"#,
        );
        listing::refresh(&c.state, &c.list_base);
        replan_now(&c).unwrap();
        assert_eq!(overview(&c).unwrap().rows[0].status, "blocked");
        assert_eq!(
            check_updates(&c).unwrap(),
            vec![UpdateInfo {
                id: "bad".into(),
                installed: "1.0".into(),
                available: "1.1".into(),
                kind: "newer".into(),
            }]
        );
        // A release that is itself blocked is not offered.
        *available.lock().unwrap() = "1.0.0".into();
        assert_eq!(check_updates(&c).unwrap(), vec![]);

        // Installing 1.1 leaves the mod off; the user can switch it on.
        let o = install_plain(&c, staged(&w, &c, "bad", "1.1", Some(listed("x/bad")))).unwrap();
        let row = &o.rows[0];
        assert_eq!(row.status, "off");
        assert!(!row.enabled, "not switched back on by the update");
        assert!(row.blocked.is_none());
        assert!(plan_ids(&w).is_empty());
        let o = set_enabled(&c, "bad", true).unwrap();
        assert!(o.rows[0].enabled);
        assert_eq!(plan_ids(&w), ["bad"]);
    }

    #[test]
    fn an_update_must_carry_the_id_it_updates() {
        let w = world();
        let c = ctx(&w);
        install_plain(&c, staged(&w, &c, "hello", "1.0", Some(listed("x/hello")))).unwrap();
        install_plain(&c, staged(&w, &c, "other", "1.0", None)).unwrap();
        let error = match packages::prepare_update(
            &c.state,
            packages::Source::Zip(mod_zip(&w, "other", "2.0")),
            "hello",
        ) {
            Err(error) => error,
            Ok(_) => panic!("an update for another mod was staged"),
        };
        assert_eq!(
            error,
            "This release is for the mod \"other\", not \"hello\", so it can't update \
             \"hello\". Nothing was installed."
        );
        let (_, preview) = packages::prepare_update(
            &c.state,
            packages::Source::Zip(mod_zip(&w, "hello", "1.1")),
            "hello",
        )
        .unwrap();
        assert_eq!(serde_json::to_value(&preview).unwrap()["version"], "1.1");
    }

    #[test]
    fn a_mod_for_another_system_is_refused_before_install() {
        let w = world();
        let c = ctx(&w);
        let here = cartouche_core::platform::current();
        let elsewhere = cartouche_core::platform::ALL
            .iter()
            .find(|p| **p != here)
            .unwrap();
        let zip = mod_zip_with(
            &w,
            "far",
            "1.0",
            &format!(r#", "platforms": ["{elsewhere}"]"#),
        );
        let error = match packages::prepare(&c.state, packages::Source::Zip(zip)) {
            Err(error) => error,
            Ok(_) => panic!("a mod for another system was staged"),
        };
        assert!(error.starts_with("Mod far runs on "), "{error}");
        assert!(error.ends_with("Nothing was installed."), "{error}");
        assert!(!c.state.mods().join("far").exists());

        // An update is refused the same way.
        install_plain(&c, staged(&w, &c, "near", "1.0", None)).unwrap();
        let zip = mod_zip_with(
            &w,
            "near",
            "2.0",
            &format!(r#", "platforms": ["{elsewhere}"]"#),
        );
        assert!(packages::prepare_update(&c.state, packages::Source::Zip(zip), "near").is_err());

        // Listing this system, or none, installs.
        let zip = mod_zip_with(&w, "here", "1.0", &format!(r#", "platforms": ["{here}"]"#));
        assert!(packages::prepare(&c.state, packages::Source::Zip(zip)).is_ok());
    }

    #[test]
    fn a_blocked_mod_stays_off_when_the_block_goes_away() {
        let w = world();
        let mut c = ctx(&w);
        add_mod(&w, "bad", "1.1.8.2");
        set_install_dir(&c, &dir_str(&w)).unwrap();
        detect_version(&w, &c, "1.1.8.2");
        accept_notice(&c).unwrap();
        set_enabled(&c, "bad", true).unwrap();
        let mut settings = load(&c).unwrap();
        settings.forced.insert("bad".into(), "1.1.8.2".into());
        // A GitHub source, so the block by id applies.
        settings.sources.insert("bad".into(), listed("x/bad"));
        settings.save(&c.state).unwrap();
        assert_eq!(plan_ids(&w), ["bad"]);

        c.list_base = list_folder(
            &w,
            NO_MODS,
            r#"{"format":1,"blocked":[{"app":"wonderdraft","id":"bad","repo":"*",
                "versions":"*","reason":"r","date":"2026-12-20"}]}"#,
        );
        listing::refresh(&c.state, &c.list_base);
        replan_now(&c).unwrap();
        let settings = load(&c).unwrap();
        assert_eq!(settings.enabled.get("bad"), Some(&false), "switched off");
        assert!(!settings.forced.contains_key("bad"), "force dropped");

        // The cache is lost (blocking fails open): the mod stays off.
        fs::remove_file(c.state.list_cache()).unwrap();
        replan_now(&c).unwrap();
        assert!(plan_ids(&w).is_empty());
        let o = overview(&c).unwrap();
        assert_eq!(o.rows[0].status, "off");
        assert!(!o.rows[0].enabled);
        assert!(w.state.join("mods").join("bad").is_dir(), "nothing deleted");
    }

    #[test]
    fn overview_switches_off_a_mod_blocked_by_the_cache() {
        let w = world();
        let c = ctx(&w);
        add_mod(&w, "bad", "1.1.8.2");
        set_install_dir(&c, &dir_str(&w)).unwrap();
        accept_notice(&c).unwrap();
        set_enabled(&c, "bad", true).unwrap();
        // A cache written elsewhere (the CLI, or an earlier run).
        let cache_blocking = |entry: String| {
            cartouche_core::listing::save_cache(
                &c.state,
                &cartouche_core::listing::ListCache {
                    fetched: 1,
                    list: None,
                    blocklist: Some(
                        cartouche_core::listing::parse_blocklist(
                            format!(r#"{{"format":1,"blocked":[{entry}]}}"#).as_bytes(),
                        )
                        .unwrap(),
                    ),
                    companions: None,
                },
            )
            .unwrap();
        };
        // Hand-installed (no source): its id alone doesn't block it.
        cache_blocking(
            r#"{"app":"wonderdraft","id":"bad","repo":"*","versions":"*",
            "reason":"r","date":"2026-12-20"}"#
                .into(),
        );
        overview(&c).unwrap();
        assert_eq!(load(&c).unwrap().enabled.get("bad"), Some(&true));
        // Its exact files do.
        let files = cartouche_core::hash::package_hash(&w.state.join("mods").join("bad")).unwrap();
        cache_blocking(format!(
            r#"{{"app":"wonderdraft","id":"bad","repo":"*","versions":"*",
            "hashes":["{files}"],"reason":"r","date":"2026-12-20"}}"#
        ));
        overview(&c).unwrap();
        assert_eq!(load(&c).unwrap().enabled.get("bad"), Some(&false));
    }

    #[test]
    fn blocked_companion_gives_a_notice() {
        let w = world();
        let c = ctx(&w);
        add_mod(&w, "bad", "1.1.8.2");
        set_install_dir(&c, &dir_str(&w)).unwrap();
        accept_notice(&c).unwrap();
        let hex = "2".repeat(64);
        let root = c.companion_root.clone().unwrap();
        let folder = cartouche_core::companion::folder(&root, "bad");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("tool.exe"), "x").unwrap();
        let mut settings = load(&c).unwrap();
        settings.companions.insert(
            "bad".into(),
            cartouche_core::settings::InstalledCompanion {
                version: "1.0".into(),
                sha256: format!("sha256:{hex}"),
            },
        );
        settings.save(&c.state).unwrap();
        // Not blocked: it stays and nothing is said.
        let o = overview(&c).unwrap();
        assert!(folder.is_dir());
        assert!(o
            .notice
            .as_deref()
            .unwrap_or("")
            .find("program was removed")
            .is_none());

        cartouche_core::listing::save_cache(
            &c.state,
            &cartouche_core::listing::ListCache {
                fetched: 1,
                list: None,
                blocklist: Some(
                    cartouche_core::listing::parse_blocklist(
                        format!(
                            r#"{{"format":1,"blocked":[{{"app":"wonderdraft","id":"x","repo":"*",
                            "versions":"*","hashes":["sha256:{hex}"],"reason":"Sent map files away","date":"2026-12-20"}}]}}"#
                        )
                        .as_bytes(),
                    )
                    .unwrap(),
                ),
                companions: None,
            },
        )
        .unwrap();
        let o = overview(&c).unwrap();
        assert!(!folder.exists());
        assert!(load(&c).unwrap().companions.is_empty());
        assert!(
            o.notice.as_deref().unwrap().contains(
                "Mod bad's program was removed: Sent map files away. Anything set up to start it, such as a shortcut or another app's settings, will now fail."
            ),
            "{:?}",
            o.notice
        );
    }

    /// Records a companion for `id` with a folder holding `tool.exe`.
    fn record_companion(c: &Ctx, id: &str) -> PathBuf {
        let folder = cartouche_core::companion::folder(c.companion_root.as_ref().unwrap(), id);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("tool.exe"), "x").unwrap();
        let mut settings = load(c).unwrap();
        settings.companions.insert(
            id.into(),
            cartouche_core::settings::InstalledCompanion {
                version: "1.0".into(),
                sha256: format!("sha256:{}", "3".repeat(64)),
            },
        );
        settings.save(&c.state).unwrap();
        folder
    }

    #[test]
    fn an_orphan_companion_record_is_cleaned_on_overview() {
        let w = world();
        let c = ctx(&w);
        add_mod(&w, "kept", "1.1.8.2");
        let kept = record_companion(&c, "kept");
        // Its mod went, but its folder could not be removed then.
        let orphan = record_companion(&c, "gone");
        overview(&c).unwrap();
        assert!(!orphan.exists());
        let settings = load(&c).unwrap();
        let left: Vec<_> = settings.companions.keys().collect();
        assert_eq!(left, ["kept"]);
        assert!(kept.join("tool.exe").is_file());
    }

    #[test]
    fn overview_restores_a_crash_left_program_folder() {
        let w = world();
        let c = ctx(&w);
        add_mod(&w, "hello", "1.1.8.2");
        let folder = record_companion(&c, "hello");
        let crashed = folder.with_file_name("hello.old-1");
        fs::rename(&folder, &crashed).unwrap();
        overview(&c).unwrap();
        assert!(folder.join("tool.exe").is_file());
        assert!(!crashed.exists());
        assert!(load(&c).unwrap().companions.contains_key("hello"));
        open_companion_folder(&c, "hello").unwrap();
    }

    #[test]
    fn first_enable_of_community_mod_needs_notice() {
        let w = world();
        let c = ctx(&w);
        add_mod(&w, "community", "1.1.8.2");
        add_mod(&w, "worldmap-mcp", "1.1.8.2");
        add_mod(&w, "example-hello", "1.1.8.2");
        let o = set_install_dir(&c, &dir_str(&w)).unwrap();
        let asks = |o: &Overview| {
            o.rows
                .iter()
                .find(|r| r.id == "community")
                .unwrap()
                .asks_notice
        };
        assert!(asks(&o));

        let o = set_enabled(&c, "community", true).unwrap();
        assert!(o.needs_notice);
        assert!(!o.rows.iter().find(|r| r.id == "community").unwrap().enabled);
        assert_eq!(load(&c).unwrap().enabled.get("community"), None);

        // Our ids alone don't count: no source, or another owner's.
        let set_source = |id: &str, source: Option<ModSource>| {
            let mut settings = load(&c).unwrap();
            match source {
                Some(source) => settings.sources.insert(id.into(), source),
                None => settings.sources.remove(id),
            };
            settings.save(&c.state).unwrap();
        };
        assert!(set_enabled(&c, "worldmap-mcp", true).unwrap().needs_notice);
        set_source("worldmap-mcp", Some(listed("someone/worldmap-mcp")));
        assert!(set_enabled(&c, "worldmap-mcp", true).unwrap().needs_notice);
        set_source(
            "example-hello",
            Some(ModSource::Link {
                url: "https://github.com/thekannen.evil/x/releases/download/v1/m.zip".into(),
            }),
        );
        assert!(set_enabled(&c, "example-hello", true).unwrap().needs_notice);
        assert_eq!(load(&c).unwrap().enabled.get("worldmap-mcp"), None);

        // Ours, from our repos, never need it.
        set_source("worldmap-mcp", Some(listed("TheKannen/worldmap-mcp")));
        set_source(
            "example-hello",
            Some(ModSource::Link {
                url: "https://github.com/thekannen/cartouche/releases/latest/download/mod.json"
                    .into(),
            }),
        );
        for id in ["worldmap-mcp", "example-hello"] {
            let o = set_enabled(&c, id, true).unwrap();
            assert!(!o.needs_notice, "{id}");
            assert!(o.rows.iter().find(|r| r.id == id).unwrap().enabled);
        }
        // Switching off never needs it.
        assert!(!set_enabled(&c, "community", false).unwrap().needs_notice);

        let o = accept_notice(&c).unwrap();
        assert!(!o.needs_notice);
        assert!(load(&c).unwrap().notice_accepted);
        let o = set_enabled(&c, "community", true).unwrap();
        assert!(!o.needs_notice);
        assert!(o.rows.iter().find(|r| r.id == "community").unwrap().enabled);
    }

    #[test]
    fn replacing_a_mod_while_wonderdraft_runs_changes_nothing() {
        let w = world();
        let mut c = ctx(&w);
        set_install_dir(&c, &dir_str(&w)).unwrap();
        detect_version(&w, &c, "1.1.8.2");
        install_plain(&c, staged(&w, &c, "hello", "1.0", Some(listed("x/hello")))).unwrap();
        accept_notice(&c).unwrap();
        set_enabled(&c, "hello", true).unwrap();
        let settings = fs::read(w.state.join("settings.json")).unwrap();
        let manifest = c.state.mods().join("hello").join("mod.json");
        let before = fs::read(&manifest).unwrap();

        c.running = Box::new(|| true);
        let update = staged(&w, &c, "hello", "1.1", Some(listed("x/hello")));
        let error = install_plain(&c, update).unwrap_err();
        assert!(error.contains("Close Wonderdraft"), "{error}");
        assert_eq!(fs::read(&manifest).unwrap(), before);
        assert_eq!(fs::read(w.state.join("settings.json")).unwrap(), settings);
        assert_eq!(plan_ids(&w), ["hello"]);
    }

    #[test]
    fn update_keeps_enabled_and_data() {
        let w = world();
        let c = ctx(&w);
        set_install_dir(&c, &dir_str(&w)).unwrap();
        detect_version(&w, &c, "1.1.8.2");
        install_plain(&c, staged(&w, &c, "hello", "1.0", Some(listed("x/hello")))).unwrap();
        accept_notice(&c).unwrap();
        set_enabled(&c, "hello", true).unwrap();
        let data = c.state.data().join("hello");
        fs::create_dir_all(&data).unwrap();
        fs::write(data.join("notes.txt"), "kept").unwrap();

        // The update stages from the recorded source.
        assert!(matches!(
            update_source(&c, "hello"),
            Ok(packages::Source::Listed(repo)) if repo == "x/hello"
        ));
        let o = install_plain(&c, staged(&w, &c, "hello", "1.1", Some(listed("x/hello")))).unwrap();
        let row = &o.rows[0];
        assert_eq!(row.version.as_deref(), Some("1.1"));
        assert!(row.enabled);
        assert_eq!(row.status, "planned");
        assert!(o
            .notice
            .unwrap()
            .contains("Updated Mod hello to version 1.1"));
        assert_eq!(load(&c).unwrap().enabled.get("hello"), Some(&true));
        assert_eq!(fs::read_to_string(data.join("notes.txt")).unwrap(), "kept");
        assert_eq!(plan_ids(&w), ["hello"]);

        // A mod from a ZIP file has no source to update from, and no offer.
        let zip = ModSource::Zip {
            file: "local-1.0.zip".into(),
        };
        install_plain(&c, staged(&w, &c, "local", "1.0", Some(zip))).unwrap();
        let error = update_source(&c, "local").unwrap_err();
        assert!(error.contains("from a ZIP file"), "{error}");
        assert!(!update_candidates(&c)
            .unwrap()
            .mods
            .iter()
            .any(|m| m.id == "local"));
        // One copied in by hand: the same.
        install_plain(&c, staged(&w, &c, "byhand", "1.0", None)).unwrap();
        assert_eq!(
            update_source(&c, "byhand").unwrap_err(),
            error.replacen("local", "byhand", 1)
        );
        // A ZIP link has no sha256 or version to check: refused the same way.
        install_plain(
            &c,
            staged(
                &w,
                &c,
                "zipped",
                "1.0",
                Some(ModSource::Link {
                    url: "https://example.com/zipped.ZIP".into(),
                }),
            ),
        )
        .unwrap();
        assert_eq!(
            update_source(&c, "zipped").unwrap_err(),
            error.replacen("local", "zipped", 1),
            "the same text as a local ZIP"
        );
        assert!(update_source(&c, "../x").is_err());
    }

    #[test]
    fn row_says_where_it_came_from() {
        let link = |url: &str| ModSource::Link { url: url.into() };
        assert_eq!(installed_from(Some(&listed("x/a"))), "Browse");
        assert_eq!(
            installed_from(Some(&link(
                "https://github.com/x/a/releases/latest/download/mod.json"
            ))),
            "GitHub link"
        );
        assert_eq!(
            installed_from(Some(&link("https://example.com/m.zip"))),
            "Web link"
        );
        assert_eq!(
            installed_from(Some(&ModSource::Zip {
                file: "a-1.zip".into()
            })),
            "ZIP file · a-1.zip"
        );
        assert_eq!(installed_from(None), "Added by hand");
    }

    #[test]
    fn row_names_the_repo_host() {
        let w = world();
        let c = ctx(&w);
        set_install_dir(&c, &dir_str(&w)).unwrap();
        let o = install_plain(&c, staged(&w, &c, "alpha", "1.0", Some(listed("x/a")))).unwrap();
        assert_eq!(o.rows[0].repo.as_deref(), Some("x/a"));
        assert_eq!(o.rows[0].repo_host.as_deref(), Some("GitHub"));
        let o = install_plain(&c, staged(&w, &c, "beta", "1.0", None)).unwrap();
        let beta = o.rows.iter().find(|r| r.id == "beta").unwrap();
        assert_eq!(beta.repo, None);
        assert_eq!(beta.repo_host, None);
    }

    #[test]
    fn run_state_reads_with_the_switch() {
        let cases: &[(bool, Option<&str>, &str, Option<&str>)] = &[
            (true, Some("started"), "loaded", None),
            (true, Some("forced"), "forced", None),
            (true, None, "next-start", None),
            (
                true,
                Some("skipped: not for 1.1.8.2"),
                "skipped",
                Some("not for 1.1.8.2"),
            ),
            (true, Some("failed: a: b"), "failed", Some("a: b")),
            (false, Some("started"), "off-loaded", None),
            (false, Some("forced"), "off-loaded", None),
            (false, None, "off", None),
            (false, Some("failed: y"), "off", None),
        ];
        for &(on, outcome, state, detail) in cases {
            let (s, d) = run_state(on, outcome);
            assert_eq!((s, d.as_deref()), (state, detail), "{on} {outcome:?}");
        }
    }

    #[test]
    fn open_repo_refuses_non_repo_strings() {
        let w = world();
        let mut c = ctx(&w);
        let opened = Arc::new(Mutex::new(Vec::<PathBuf>::new()));
        let log = opened.clone();
        c.open = Box::new(move |p: &Path| {
            log.lock().unwrap().push(p.to_path_buf());
            Ok(())
        });
        open_repo(&c, "x/a.b-c_d").unwrap();
        for bad in [
            "",
            "x",
            "x/",
            "x/a/b",
            "../a",
            "x/..",
            "x/.",
            "https://github.com/x/a",
            "x/a b",
            "x/a?y",
            "x\\a",
            "x/a#b",
        ] {
            assert!(open_repo(&c, bad).is_err(), "{bad}");
        }
        assert_eq!(
            *opened.lock().unwrap(),
            vec![PathBuf::from("https://github.com/x/a.b-c_d")]
        );
    }

    #[test]
    fn browse_shows_stars_and_downloads_where_the_stats_have_them() {
        let w = world();
        let mut c = ctx(&w);
        c.list_base = list_folder(
            &w,
            r#"{"format":1,"mods":[
              {"app":"wonderdraft","id":"a","name":"A","author":"x","description":"d",
               "repo":"x/a","listed":"2026-12-10"},
              {"app":"wonderdraft","id":"b","name":"B","author":"y","description":"e",
               "repo":"y/b","listed":"2026-12-11"}]}"#,
            NO_BLOCKS,
        );
        let ListBase::Folder(dir) = &c.list_base else {
            unreachable!()
        };
        fs::write(
            dir.join("stats.json"),
            format!(
                r#"{{"format":1,"updated":"{}T00:30:00Z","mods":{{"a":{{"stars":3,"downloads":41}}}}}}"#,
                cartouche_core::net::date(cartouche_core::net::now_secs())
            ),
        )
        .unwrap();
        let view = browse_with(&c, listing::refresh(&c.state, &c.list_base)).unwrap();
        let shown: Vec<(&str, Option<u64>, Option<u64>)> = view
            .entries
            .iter()
            .map(|e| (e.id.as_str(), e.stars, e.downloads))
            .collect();
        assert_eq!(shown, [("a", Some(3), Some(41)), ("b", None, None)]);
        assert_eq!(view.notice, None);
    }

    #[test]
    fn browse_labels_mods_for_other_systems() {
        let w = world();
        let mut c = ctx(&w);
        let here = cartouche_core::platform::current();
        let others: Vec<&str> = cartouche_core::platform::ALL
            .into_iter()
            .filter(|p| *p != here)
            .collect();
        let elsewhere = others[0];
        let (one, two) = (others[0], others[1]);
        c.list_base = list_folder(
            &w,
            &format!(
                r#"{{"format":1,"mods":[
              {{"app":"wonderdraft","id":"a","name":"A","author":"x","description":"d",
               "repo":"x/a","listed":"2026-12-10"}},
              {{"app":"wonderdraft","id":"b","name":"B","author":"y","description":"e",
               "repo":"y/b","listed":"2026-12-11","platforms":["{here}"]}},
              {{"app":"wonderdraft","id":"c","name":"C","author":"z","description":"f",
               "repo":"z/c","listed":"2026-12-12","platforms":["{elsewhere}"]}},
              {{"app":"wonderdraft","id":"d","name":"D","author":"z","description":"g",
               "repo":"z/d","listed":"2026-12-13","platforms":["{two}","{one}"]}}]}}"#
            ),
            NO_BLOCKS,
        );
        let view = browse_with(&c, listing::refresh(&c.state, &c.list_base)).unwrap();
        let shown: Vec<(&str, Option<&str>)> = view
            .entries
            .iter()
            .map(|e| (e.id.as_str(), e.elsewhere.as_deref()))
            .collect();
        // Not only "Windows only": whichever systems the entry names, in
        // display order (Windows, macOS, Linux).
        let names = |p: &str| match p {
            "windows" => "Windows",
            "macos" => "macOS",
            _ => "Linux",
        };
        let label = format!("{} only", names(elsewhere));
        let both = format!("{} and {} only", names(one), names(two));
        assert_eq!(
            shown,
            [
                ("a", None),
                ("b", None),
                ("c", Some(label.as_str())),
                ("d", Some(both.as_str()))
            ]
        );
    }

    #[test]
    fn browse_lists_wonderdraft_entries_and_marks_installed() {
        let w = world();
        let mut c = ctx(&w);
        add_mod(&w, "a", "1.1.8.2");
        c.list_base = list_folder(
            &w,
            r#"{"format":1,"mods":[
              {"app":"wonderdraft","id":"a","name":"A","author":"x","description":"d",
               "repo":"x/a","listed":"2026-12-10"},
              {"app":"wonderdraft","id":"b","name":"B","author":"y","description":"e",
               "repo":"y/b","listed":"2026-12-11"},
              {"app":"dungeondraft","id":"c","name":"C","author":"z","description":"f",
               "repo":"z/c","listed":"2026-12-12"},
              {"app":"wonderdraft","id":"d","name":"D","author":"z","description":"g",
               "repo":"../d","listed":"2026-12-12"}]}"#,
            NO_BLOCKS,
        );
        let view = browse_with(&c, listing::refresh(&c.state, &c.list_base)).unwrap();
        assert_eq!(view.notice, None);
        let shown: Vec<(&str, bool)> = view
            .entries
            .iter()
            .map(|e| (e.id.as_str(), e.installed))
            .collect();
        assert_eq!(shown, [("a", true), ("b", false)]);
        let json = serde_json::to_value(&view.entries[1]).unwrap();
        assert_eq!(
            json,
            serde_json::json!({"id":"b","name":"B","author":"y","description":"e",
                               "repo":"y/b","installed":false,"listed":"2026-12-11",
                               "stars":null,"downloads":null,"elsewhere":null})
        );

        // No list and no cache: nothing to show, and it says why.
        c.list_base = ListBase::Folder(w._tmp.path().join("gone"));
        fs::remove_file(c.state.list_cache()).unwrap();
        let view = browse_with(&c, listing::refresh(&c.state, &c.list_base)).unwrap();
        assert!(view.entries.is_empty());
        assert_eq!(
            view.notice.as_deref(),
            Some("Couldn't check the community list.")
        );

        // Details come from the injected fetcher, for valid repos only.
        let latest: &FetchLatest = &|source: &ModSource| {
            assert_eq!(source, &listed("y/b"));
            Ok(ReleaseInfo {
                version: "2.0".into(),
                supported_wonderdraft: vec!["1.1.8.2".into()],
                docs: None,
                companion: None,
            })
        };
        let details = browse_details(latest, "y/b").unwrap();
        assert_eq!(
            serde_json::to_value(&details).unwrap(),
            serde_json::json!({"version":"2.0","supported_wonderdraft":["1.1.8.2"],"docs":null})
        );
        assert!(browse_details(latest, "../b").is_err());
    }

    fn add_mod(w: &World, id: &str, supports: &str) {
        let dir = w.state.join("mods").join(id);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("mod.json"),
            format!(
                r#"{{"id": "{id}", "name": "Mod {id}", "version": "0.1.0", "entry": "main.gd", "supported_wonderdraft": ["{supports}"]}}"#
            ),
        )
        .unwrap();
        fs::write(dir.join("main.gd"), "extends Node\n").unwrap();
    }

    fn plan(w: &World) -> serde_json::Value {
        serde_json::from_slice(&fs::read(w.state.join("plan.json")).unwrap()).unwrap()
    }

    fn plan_ids(w: &World) -> Vec<String> {
        plan(w)["mods"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| m["id"].as_str().unwrap().to_string())
            .collect()
    }

    /// Every path under `root`, relative, with each file's bytes.
    fn snapshot(root: &Path) -> BTreeSet<(String, Vec<u8>)> {
        let mut out = BTreeSet::new();
        fn walk(root: &Path, dir: &Path, out: &mut BTreeSet<(String, Vec<u8>)>) {
            let Ok(entries) = fs::read_dir(dir) else {
                return;
            };
            for e in entries {
                let p = e.unwrap().path();
                let rel = p.strip_prefix(root).unwrap().to_string_lossy().into_owned();
                if p.is_dir() {
                    out.insert((rel + "/", Vec::new()));
                    walk(root, &p, out);
                } else {
                    out.insert((rel, fs::read(&p).unwrap()));
                }
            }
        }
        walk(root, root, &mut out);
        out
    }

    fn dir_str(w: &World) -> String {
        w.dir.to_string_lossy().into_owned()
    }

    #[test]
    fn an_older_loader_copy_is_flagged_and_reinstall_says_it_updated() {
        let w = world();
        let c = ctx(&w);
        set_install_dir(&c, &dir_str(&w)).unwrap();
        let o = install(&c).unwrap();
        assert!(o.loader_current);
        let notice = o.notice.unwrap_or_default();
        assert!(notice.starts_with("Installed"), "{notice}");

        // The copy an older Cartouche installed, while Wonderdraft runs (so
        // the overview can't replace it).
        write_old_loader(&c);
        let open = Arc::new(std::sync::atomic::AtomicBool::new(true));
        let seen = open.clone();
        let mut c = c;
        c.running = Box::new(move || seen.load(std::sync::atomic::Ordering::SeqCst));
        let o = overview(&c).unwrap();
        assert!(!o.loader_current);
        assert_eq!(o.installed_loader_version.as_deref(), Some("0.9.0"));
        assert_eq!(o.loader_version, install::loader_version());

        open.store(false, std::sync::atomic::Ordering::SeqCst);
        write_old_loader(&c);
        let o = install(&c).unwrap();
        assert!(o.loader_current);
        let notice = o.notice.unwrap_or_default();
        assert!(notice.starts_with("Loader updated"), "{notice}");

        // Nothing to change.
        let notice = install(&c).unwrap().notice.unwrap_or_default();
        assert!(notice.contains("up to date"), "{notice}");
    }

    fn write_old_loader(c: &Ctx) {
        fs::write(
            c.state.loader_script(),
            "extends Node\nconst LOADER_VERSION = \"0.9.0\"\n",
        )
        .unwrap();
    }

    #[test]
    fn an_older_loader_copy_refreshes_itself_once_wonderdraft_is_closed() {
        let w = world();
        let open = Arc::new(std::sync::atomic::AtomicBool::new(true));
        let seen = open.clone();
        let mut c = ctx(&w);
        set_install_dir(&c, &dir_str(&w)).unwrap();
        install(&c).unwrap();
        let cfg = fs::read(w.dir.join("override.cfg")).unwrap();
        c.running = Box::new(move || seen.load(std::sync::atomic::Ordering::SeqCst));
        write_old_loader(&c);

        // Wonderdraft is open: flagged, untouched, quiet.
        let o = overview(&c).unwrap();
        assert!(!o.loader_current);
        assert!(o.loader_older);
        assert_eq!(o.notice, None);

        // Closed: the overview puts this build's loader in place and says so.
        open.store(false, std::sync::atomic::Ordering::SeqCst);
        let o = overview(&c).unwrap();
        assert!(o.loader_current);
        let notice = o.notice.unwrap_or_default();
        assert!(notice.starts_with("Loader updated to"), "{notice}");
        assert_eq!(fs::read(w.dir.join("override.cfg")).unwrap(), cfg);

        // Once only.
        assert_eq!(overview(&c).unwrap().notice, None);
    }

    #[test]
    fn a_same_version_copy_from_another_build_is_replaced() {
        let w = world();
        let c = ctx(&w);
        set_install_dir(&c, &dir_str(&w)).unwrap();
        install(&c).unwrap();
        let ours = install::loader_version().unwrap();
        fs::write(
            c.state.loader_script(),
            format!("extends Node\nconst LOADER_VERSION = \"{ours}\"\n# another build\n"),
        )
        .unwrap();
        let o = overview(&c).unwrap();
        assert!(o.loader_current);
        let notice = o.notice.unwrap_or_default();
        assert!(notice.starts_with("Loader updated to"), "{notice}");
    }

    #[test]
    fn a_newer_loader_copy_is_left_alone() {
        let w = world();
        let c = ctx(&w);
        set_install_dir(&c, &dir_str(&w)).unwrap();
        install(&c).unwrap();
        let newer = "extends Node\nconst LOADER_VERSION = \"99.0.0\"\n";
        fs::write(c.state.loader_script(), newer).unwrap();
        let o = overview(&c).unwrap();
        assert!(!o.loader_current);
        assert!(!o.loader_older);
        assert_eq!(o.notice, None);
        assert_eq!(fs::read_to_string(c.state.loader_script()).unwrap(), newer);
    }

    #[test]
    fn a_failed_loader_refresh_is_said_once_and_not_retried() {
        let w = world();
        let c = ctx(&w);
        set_install_dir(&c, &dir_str(&w)).unwrap();
        install(&c).unwrap();
        write_old_loader(&c);
        // The folder is no longer a target: prepare refuses.
        fs::remove_file(w.dir.join("project.godot")).unwrap();
        let o = overview(&c).unwrap();
        assert!(!o.loader_current);
        let notice = o.notice.unwrap_or_default();
        assert!(
            notice.starts_with("Could not update the loader"),
            "{notice}"
        );
        assert_eq!(overview(&c).unwrap().notice, None);
    }

    #[test]
    fn the_overview_writes_no_loader_when_none_is_installed() {
        let w = world();
        let c = ctx(&w);
        set_install_dir(&c, &dir_str(&w)).unwrap();
        let o = overview(&c).unwrap();
        assert_eq!(o.loader, LoaderState::Absent);
        assert!(!c.state.loader_script().exists());
    }

    #[test]
    fn app_update_names_a_newer_release_only() {
        let w = world();
        let dir = w._tmp.path().join("release");
        fs::create_dir_all(&dir).unwrap();
        let base = ListBase::Folder(dir.clone());
        fs::write(
            dir.join("latest.json"),
            r#"{"format":1,"version":"99.0.0"}"#,
        )
        .unwrap();
        let found = app_update(&base, true).unwrap();
        assert_eq!(found.current, env!("CARGO_PKG_VERSION"));
        assert_eq!(found.available.as_deref(), Some("99.0.0"));
        fs::write(
            dir.join("latest.json"),
            format!(
                r#"{{"format":1,"version":"{}"}}"#,
                env!("CARGO_PKG_VERSION")
            ),
        )
        .unwrap();
        assert_eq!(app_update(&base, true).unwrap().available, None);
        fs::remove_file(dir.join("latest.json")).unwrap();
        assert!(app_update(&base, true).is_err());
    }

    #[test]
    fn open_release_opens_only_a_checked_versions_page() {
        let w = world();
        let opened = Arc::new(Mutex::new(Vec::<PathBuf>::new()));
        let log = opened.clone();
        let mut c = ctx(&w);
        c.open = Box::new(move |p: &Path| {
            log.lock().unwrap().push(p.to_path_buf());
            Ok(())
        });
        open_release(&c, "1.2.0").unwrap();
        assert!(open_release(&c, "1.2.0/../../x").is_err());
        assert!(open_release(&c, "https://example.com").is_err());
        assert_eq!(
            *opened.lock().unwrap(),
            vec![PathBuf::from(
                "https://github.com/thekannen/cartouche/releases/tag/v1.2.0"
            )]
        );
    }

    #[test]
    fn overview_lists_rows_and_loader_state() {
        let w = world();
        let c = ctx(&w);
        add_mod(&w, "hello", "1.1.8.2");
        add_mod(&w, "other", "1.1.8.2");

        // Nothing chosen yet.
        let o = overview(&c).unwrap();
        assert_eq!(o.install_dir, None);
        assert_eq!(o.loader, LoaderState::Absent);
        assert_eq!(o.rows.len(), 2);

        let o = set_install_dir(&c, &dir_str(&w)).unwrap();
        assert_eq!(o.install_dir.as_deref(), Some(dir_str(&w).as_str()));
        assert_eq!(o.loader, LoaderState::Absent);
        assert_eq!(o.refusal, None);
        assert_eq!(o.version, None, "a new install has no version name");
        let ids: Vec<&str> = o.rows.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(ids, ["hello", "other"]);
        let hello = &o.rows[0];
        assert!(!hello.enabled, "mods default off");
        assert_eq!(hello.status, "off");
        assert_eq!(hello.name, "Mod hello");
        assert_eq!(hello.version.as_deref(), Some("0.1.0"));
        assert_eq!(hello.supports, ["1.1.8.2"]);
        assert_eq!(hello.last_start, None);

        let o = install(&c).unwrap();
        assert_eq!(o.loader, LoaderState::Ours);

        // A file someone else wrote: the loader line shows §7's refusal.
        fs::write(
            w.dir.join("override.cfg"),
            "[autoload]\nOther=\"*res://x.gd\"\n",
        )
        .unwrap();
        let o = overview(&c).unwrap();
        assert_eq!(
            o.loader,
            LoaderState::Foreign {
                head: "[autoload]\nOther=\"*res://x.gd\"".into()
            }
        );
        let refusal = o.refusal.unwrap();
        assert!(
            refusal.contains("that this loader didn't write"),
            "{refusal}"
        );
    }

    #[test]
    fn overview_reads_last_run() {
        let w = world();
        let c = ctx(&w);
        add_mod(&w, "hello", "1.1.8.2");
        set_install_dir(&c, &dir_str(&w)).unwrap();
        fs::create_dir_all(&w.state).unwrap();
        fs::write(
            w.state.join("last_run.json"),
            r#"{"format": 1, "time": 5, "plan_matched": true,
                "fingerprint": {"exe": {"name": "Other.exe", "size": 1, "mtime": 1},
                                "pck": {"name": "Other.pck", "size": -1, "mtime": -1}},
                "version_setting": {"key": "application/config/version", "value": "1.1.8.2"},
                "mods": [{"id": "hello", "outcome": "started"}]}"#,
        )
        .unwrap();
        let o = overview(&c).unwrap();
        assert_eq!(o.rows[0].last_start.as_deref(), Some("started"));
        assert_eq!(o.version, None);
        assert!(o.version_changed, "the last start saw another executable");
        assert!(o.last_run.is_some());
    }

    fn detect_version(w: &World, c: &Ctx, version: &str) -> Overview {
        let fingerprint = fingerprint::of(&w.exe).unwrap();
        fs::write(
            w.state.join("last_run.json"),
            serde_json::to_vec(&serde_json::json!({
                "format": 1, "time": 5, "plan_matched": false,
                "fingerprint": fingerprint,
                "version_setting": {"key": "global.VERSION", "value": version},
            }))
            .unwrap(),
        )
        .unwrap();
        overview(c).unwrap()
    }

    #[test]
    fn remove_mod_takes_it_out_of_the_plan_and_settings() {
        let w = world();
        let c = ctx(&w);
        add_mod(&w, "hello", "1.1.8.2");
        add_mod(&w, "other", "1.1.8.2");
        fs::create_dir_all(w.state.join("data").join("hello")).unwrap();
        set_install_dir(&c, &dir_str(&w)).unwrap();
        accept_notice(&c).unwrap();
        detect_version(&w, &c, "1.1.8.2");
        set_enabled(&c, "hello", true).unwrap();
        set_enabled(&c, "other", true).unwrap();
        assert_eq!(plan_ids(&w), ["hello", "other"]);

        let o = remove_mod(&c, "hello", false).unwrap();
        assert_eq!(plan_ids(&w), ["other"]);
        assert_eq!(
            o.rows.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
            ["other"]
        );
        assert!(!w.state.join("mods").join("hello").exists());
        assert!(w.state.join("data").join("hello").is_dir(), "data kept");
        let notice = o.notice.unwrap();
        assert!(notice.starts_with("Removed Mod hello"), "{notice}");
        assert!(notice.contains("saved data stays"), "{notice}");
        let settings: serde_json::Value =
            serde_json::from_slice(&fs::read(w.state.join("settings.json")).unwrap()).unwrap();
        assert!(settings["enabled"].get("hello").is_none());

        let o = remove_mod(&c, "other", true).unwrap();
        assert!(plan_ids(&w).is_empty());
        assert!(o.rows.is_empty());
        assert!(remove_mod(&c, "other", true).is_err(), "already gone");
        assert!(remove_mod(&c, "../x", true).is_err(), "not a mod id");
    }

    #[test]
    fn remove_mod_refuses_while_wonderdraft_runs() {
        let w = world();
        let mut c = ctx(&w);
        add_mod(&w, "hello", "1.1.8.2");
        c.running = Box::new(|| true);
        let err = remove_mod(&c, "hello", false).unwrap_err();
        assert!(err.contains("Close Wonderdraft"), "{err}");
        assert!(w.state.join("mods").join("hello").is_dir());
    }

    #[test]
    fn rows_carry_repo_and_docs() {
        let w = world();
        let c = ctx(&w);
        add_mod(&w, "hello", "1.1.8.2");
        let path = w.state.join("mods").join("hello").join("mod.json");
        let mut m: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        m["repo"] = "someone/hello".into();
        m["docs"] = "https://example.com/hello".into();
        fs::write(&path, m.to_string()).unwrap();
        let o = overview(&c).unwrap();
        assert_eq!(o.rows[0].repo.as_deref(), Some("someone/hello"));
        assert_eq!(o.rows[0].docs.as_deref(), Some("https://example.com/hello"));

        // The source it was installed from wins over mod.json's repo.
        let mut settings = load(&c).unwrap();
        settings.sources.insert(
            "hello".into(),
            ModSource::Listed {
                repo: "list/hello".into(),
            },
        );
        settings.save(&c.state).unwrap();
        assert_eq!(
            overview(&c).unwrap().rows[0].repo.as_deref(),
            Some("list/hello")
        );
    }

    #[test]
    fn open_docs_opens_https_only() {
        let w = world();
        let opened = Arc::new(Mutex::new(Vec::new()));
        let seen = opened.clone();
        let mut c = ctx(&w);
        c.open = Box::new(move |p: &Path| {
            seen.lock().unwrap().push(p.display().to_string());
            Ok(())
        });
        open_docs(&c, "https://example.com/docs").unwrap();
        for bad in [
            "http://example.com/",
            "file:///C:/Windows",
            r"C:\Windows",
            "https://u:p@example.com/",
        ] {
            assert!(open_docs(&c, bad).is_err(), "{bad}");
        }
        assert_eq!(*opened.lock().unwrap(), ["https://example.com/docs"]);
    }

    #[test]
    fn set_enabled_rewrites_plan() {
        let w = world();
        let c = ctx(&w);
        add_mod(&w, "hello", "1.1.8.2");
        set_install_dir(&c, &dir_str(&w)).unwrap();
        accept_notice(&c).unwrap();
        let o = set_enabled(&c, "hello", true).unwrap();
        assert_eq!(o.rows[0].status, "unknown-version");
        assert!(plan_ids(&w).is_empty());

        let o = detect_version(&w, &c, "1.1.8.2");
        assert_eq!(o.version.as_deref(), Some("1.1.8.2"));
        assert_eq!(o.rows[0].status, "planned");
        assert_eq!(plan_ids(&w), ["hello"]);
        let settings: serde_json::Value =
            serde_json::from_slice(&fs::read(w.state.join("settings.json")).unwrap()).unwrap();
        assert_eq!(settings["enabled"]["hello"], true);

        set_enabled(&c, "hello", false).unwrap();
        assert!(plan_ids(&w).is_empty());

        // No fingerprint can be taken: the plan becomes one that starts nothing.
        set_enabled(&c, "hello", true).unwrap();
        assert_eq!(plan_ids(&w), ["hello"]);
        fs::remove_file(&w.exe).unwrap();
        set_enabled(&c, "hello", true).unwrap();
        assert!(plan_ids(&w).is_empty());
        assert_eq!(plan(&w)["fingerprint"]["exe"]["size"], -2);

        assert!(set_enabled(&c, "nope", true).is_err(), "no such mod folder");
        assert!(set_enabled(&c, "../x", false).is_err(), "not a mod id");
    }

    #[test]
    fn force_requires_known_version() {
        let w = world();
        let c = ctx(&w);
        add_mod(&w, "hello", "1.1.8.2");
        set_install_dir(&c, &dir_str(&w)).unwrap();
        accept_notice(&c).unwrap();

        let err = force(&c, "hello").unwrap_err();
        assert!(err.contains("version is unknown"), "{err}");
        let settings: serde_json::Value =
            serde_json::from_slice(&fs::read(w.state.join("settings.json")).unwrap()).unwrap();
        assert!(settings["forced"].as_object().unwrap().is_empty());

        let o = detect_version(&w, &c, "1.1.9.0");
        // Switched on but not loaded: the notice says so, not "applies".
        let on = set_enabled(&c, "hello", true).unwrap();
        let notice = on.notice.unwrap_or_default();
        assert!(
            notice.contains("stays off: not declared for 1.1.9.0"),
            "{notice}"
        );
        assert!(notice.contains("Force"), "{notice}");
        let o2 = overview(&c).unwrap();
        assert_eq!(o.version.as_deref(), Some("1.1.9.0"));
        assert_eq!(o2.rows[0].status, "unsupported");
        assert_eq!(o2.rows[0].status_text, "off: not declared for 1.1.9.0");
        assert!(o2.rows[0].can_force);
        assert!(plan_ids(&w).is_empty());

        let o = force(&c, "hello").unwrap();
        assert_eq!(o.rows[0].status, "forced");
        assert_eq!(o.rows[0].forced_for.as_deref(), Some("1.1.9.0"));
        assert_eq!(plan(&w)["mods"][0]["forced"], true);

        let o = unforce(&c, "hello").unwrap();
        assert_eq!(o.rows[0].status, "unsupported");
        assert!(plan_ids(&w).is_empty());
    }

    #[test]
    fn a_version_named_by_hand_is_bound_to_this_install_and_plans() {
        let w = world();
        let c = ctx(&w);
        add_mod(&w, "hello", "1.1.8.2");
        set_install_dir(&c, &dir_str(&w)).unwrap();
        accept_notice(&c).unwrap();
        set_enabled(&c, "hello", true).unwrap();
        assert!(plan_ids(&w).is_empty());

        let o = set_version(&c, " 1.1.8.2 ").unwrap();
        assert_eq!(o.version.as_deref(), Some("1.1.8.2"));
        assert_eq!(plan_ids(&w), ["hello"]);
        let settings = load(&c).unwrap();
        assert_eq!(settings.versions.len(), 1);
        assert_eq!(
            settings.versions[0].fingerprint,
            fingerprint::of(&w.exe).unwrap()
        );
        assert!(set_version(&c, "").is_err());

        // Detection still wins for the same install when it reports a value.
        let o = detect_version(&w, &c, "1.1.9.0");
        assert_eq!(o.version.as_deref(), Some("1.1.9.0"));
    }

    #[test]
    fn overview_still_draws_when_saving_a_detected_version_fails() {
        let w = world();
        let c = ctx(&w);
        add_mod(&w, "hello", "1.1.8.2");
        set_install_dir(&c, &dir_str(&w)).unwrap();
        // plan.json can't be replaced; on Windows, nor can settings.json.
        let _ = fs::remove_file(w.state.join("plan.json"));
        fs::create_dir(w.state.join("plan.json")).unwrap();
        #[cfg(windows)]
        let _held = {
            use std::os::windows::fs::OpenOptionsExt;
            const FILE_SHARE_READ: u32 = 1;
            fs::OpenOptions::new()
                .read(true)
                .share_mode(FILE_SHARE_READ)
                .open(w.state.join("settings.json"))
                .unwrap()
        };
        let o = detect_version(&w, &c, "1.1.8.2");
        assert_eq!(o.version.as_deref(), Some("1.1.8.2"));
        assert_eq!(o.rows.len(), 1);
        let notice = o.notice.unwrap();
        assert!(notice.contains("could not"), "{notice}");
    }

    fn needs_admin(c: &mut Ctx) {
        c.write_override = Box::new(|d: &Path, _: &StateDir, _: &dyn Fn() -> bool| {
            Err(InstallError::NeedsAdmin(d.join("override.cfg")))
        });
        c.uninstall = Box::new(|d: &Path, _: &StateDir| {
            Err(InstallError::NeedsAdmin(d.join("override.cfg")))
        });
    }

    #[test]
    fn cancelled_elevation_reports_and_changes_nothing() {
        let w = world();
        add_mod(&w, "hello", "1.1.8.2");
        let c = ctx(&w);
        set_install_dir(&c, &dir_str(&w)).unwrap();
        accept_notice(&c).unwrap();
        detect_version(&w, &c, "1.1.8.2");
        set_enabled(&c, "hello", true).unwrap();
        install(&c).unwrap();
        // An older loader's file that install would rewrite.
        let old = "; written by cartouche. old\n\n[autoload]\n\nCartouche=\"*C:/old/loader.gd\"\n";
        fs::write(w.dir.join("override.cfg"), old).unwrap();

        let mut c = ctx(&w);
        needs_admin(&mut c);
        let asked = Arc::new(Mutex::new(Vec::<Vec<String>>::new()));
        let log = asked.clone();
        c.elevate = Box::new(move |args: &[String]| {
            log.lock().unwrap().push(args.to_vec());
            Err(ElevateError::Cancelled)
        });

        let state_before = snapshot(&w.state);
        let err = install(&c).unwrap_err();
        assert_eq!(
            err,
            "Administrator permission was declined; Wonderdraft's folder was not changed (Cartouche's own files in your profile may have been updated)."
        );
        assert_eq!(snapshot(&w.state), state_before, "state folder unchanged");
        assert_eq!(fs::read_to_string(w.dir.join("override.cfg")).unwrap(), old);

        let err = uninstall(&c).unwrap_err();
        assert_eq!(
            err,
            "Administrator permission was declined; Wonderdraft's folder was not changed (Cartouche's own files in your profile may have been updated)."
        );
        assert_eq!(snapshot(&w.state), state_before, "state folder unchanged");
        assert_eq!(fs::read_to_string(w.dir.join("override.cfg")).unwrap(), old);

        // Only the override write and the uninstall were asked for elevated,
        // with every profile path explicit.
        let state = w.state.to_string_lossy().into_owned();
        let asked = asked.lock().unwrap();
        assert_eq!(
            *asked,
            vec![
                vec![
                    "--state-dir".to_string(),
                    state.clone(),
                    "install".into(),
                    dir_str(&w),
                    "--override-only".into()
                ],
                vec![
                    "--state-dir".to_string(),
                    state,
                    "uninstall".into(),
                    dir_str(&w),
                    "--copy-kept".into()
                ],
            ]
        );
    }

    #[test]
    fn elevated_step_runs_only_on_needs_admin() {
        let w = world();
        add_mod(&w, "hello", "1.1.8.2");
        let mut c = ctx(&w);
        set_install_dir(&c, &dir_str(&w)).unwrap();
        // The elevated child does the write (here: the in-process function).
        needs_admin(&mut c);
        let state = w.state.clone();
        c.elevate = Box::new(move |args: &[String]| {
            assert_eq!(args[2], "install");
            install::write_override_only(Path::new(&args[3]), &StateDir::at(state.clone()), &|| {
                false
            })
            .map(|_| 0)
            .map_err(|_| ElevateError::Failed(1))
        });
        let o = install(&c).unwrap();
        assert_eq!(o.loader, LoaderState::Ours);

        // A failing elevated step says so.
        c.elevate = Box::new(|_: &[String]| Ok(1));
        let err = uninstall(&c).unwrap_err();
        assert!(err.contains("exit code 1"), "{err}");
    }

    /// Uninstall needs administrator rights; the elevated child is the
    /// in-process core uninstall.
    fn elevated_uninstall(w: &World) -> Ctx {
        let mut c = ctx(w);
        needs_admin(&mut c);
        c.elevate = Box::new(move |args: &[String]| {
            assert_eq!(args[2], "uninstall");
            // The elevated child writes only override.cfg: the manager has
            // already kept the copy, unelevated.
            assert_eq!(args.last().map(String::as_str), Some("--copy-kept"));
            let state = StateDir::at(PathBuf::from(&args[1]));
            install::uninstall(Path::new(&args[3]), &state, false)
                .map(|_| 0)
                .map_err(|_| ElevateError::Failed(1))
        });
        c
    }

    #[test]
    fn uninstall_refuses_while_wonderdraft_runs() {
        let w = world();
        let wd = w._tmp.path().join("Wonderdraft");
        fs::create_dir_all(&wd).unwrap();
        fs::write(wd.join("Wonderdraft.exe"), b"").unwrap();
        fs::write(wd.join("Wonderdraft.pck"), b"").unwrap();
        let mut c = ctx(&w);
        set_install_dir(&c, &wd.to_string_lossy()).unwrap();
        install(&c).unwrap();
        c.running = Box::new(|| true);
        c.elevate = Box::new(|_: &[String]| panic!("no elevation expected"));
        let err = uninstall(&c).unwrap_err();
        assert!(err.contains("Wonderdraft is running"), "{err}");
        assert!(wd.join("override.cfg").is_file());
    }

    #[test]
    fn elevated_uninstall_says_what_it_did() {
        // A hand-added section is named, elevated too.
        let w = world();
        let c = ctx(&w);
        set_install_dir(&c, &dir_str(&w)).unwrap();
        install(&c).unwrap();
        let path = w.dir.join("override.cfg");
        let text = fs::read_to_string(&path).unwrap() + "\n[display]\nwindow/size/width=1\n";
        fs::write(&path, text).unwrap();
        let notice = uninstall(&elevated_uninstall(&w)).unwrap().notice.unwrap();
        assert!(notice.contains("[display]"), "{notice}");
        // The elevated child kept the user's lines where the notice says.
        let copy = install::removed_copy(&c.state);
        assert!(fs::read_to_string(&copy).unwrap().contains("[display]"));
        assert!(notice.contains(&copy.display().to_string()), "{notice}");
        assert!(notice.contains("administrator"), "{notice}");
        assert!(notice.contains("plain"), "{notice}");
    }

    #[test]
    fn a_translocated_manager_says_to_move_it() {
        assert!(translocated(Path::new(
            "/private/var/folders/x/T/AppTranslocation/ABC/d/Cartouche.app/Contents/MacOS/cartouche-manager"
        )));
        assert!(!translocated(Path::new(
            "/Applications/Cartouche.app/Contents/MacOS/cartouche-manager"
        )));
        let w = world();
        let mut c = ctx(&w);
        assert!(overview(&c).unwrap().notice.is_none());
        c.translocated = true;
        assert!(overview(&c)
            .unwrap()
            .notice
            .unwrap()
            .contains("Move Cartouche to Applications"));
    }

    #[test]
    fn start_wonderdraft_reports_running_and_can_start() {
        let w = world();
        let c = ctx(&w);
        assert!(!overview(&c).unwrap().can_start);
        set_install_dir(&c, &dir_str(&w)).unwrap();
        let before = overview(&c).unwrap();
        assert!(before.can_start && !before.running);
        assert!(!before.start_needed, "a Godot project starts as it is");
        let o = start_wonderdraft(&c).unwrap();
        assert!(o.running, "just started");
    }

    #[cfg(unix)]
    #[test]
    fn start_of_a_mac_app_uses_the_install() {
        let tmp = tempfile::tempdir().unwrap();
        let app = tmp.path().join("Wonderdraft.app");
        let macos = app.join("Contents/MacOS");
        fs::create_dir_all(&macos).unwrap();
        fs::create_dir_all(app.join("Contents/Resources")).unwrap();
        fs::write(macos.join("Wonderdraft"), b"exe").unwrap();
        fs::write(app.join("Contents/Resources/Wonderdraft.pck"), b"pck").unwrap();
        let w = world();
        let mut c = Ctx {
            exe_override: None,
            ..ctx(&w)
        };
        c.state = StateDir::at(tmp.path().join("state"));
        let state = c.state.clone();
        let linked = Arc::new(Mutex::new(Vec::new()));
        let seen = linked.clone();
        c.launch = Box::new(move |exe: &Path, _: &Path| {
            seen.lock()
                .unwrap()
                .push(launch::main_pack(exe, &state).is_some());
            Ok(())
        });
        let o = set_install_dir(&c, &app.display().to_string()).unwrap();
        assert!(o.start_needed);
        assert!(start_wonderdraft(&c)
            .unwrap()
            .notice
            .unwrap()
            .contains("without mods"));
        install(&c).unwrap();
        start_wonderdraft(&c).unwrap();
        assert_eq!(*linked.lock().unwrap(), vec![false, true]);
    }

    #[test]
    fn install_refusal_changes_nothing_in_the_install_folder() {
        let w = world();
        let c = ctx(&w);
        set_install_dir(&c, &dir_str(&w)).unwrap();
        fs::write(
            w.dir.join("override.cfg"),
            "[autoload]\nX=\"*res://x.gd\"\n",
        )
        .unwrap();
        let before = snapshot(&w.dir);
        let err = install(&c).unwrap_err();
        assert!(err.contains("that this loader didn't write"), "{err}");
        assert_eq!(snapshot(&w.dir), before);
    }

    #[test]
    fn set_install_dir_refuses_a_non_target() {
        let w = world();
        let c = ctx(&w);
        let err = set_install_dir(&c, &w.state.to_string_lossy()).unwrap_err();
        assert!(
            err.contains("is not a folder") || err.contains("neither"),
            "{err}"
        );
        assert!(!w.state.join("settings.json").exists());
    }

    #[test]
    fn open_commands_open_state_paths() {
        let w = world();
        let mut c = ctx(&w);
        let opened = Arc::new(Mutex::new(Vec::<PathBuf>::new()));
        let log = opened.clone();
        c.open = Box::new(move |p: &Path| {
            log.lock().unwrap().push(p.to_path_buf());
            Ok(())
        });
        assert!(open_log(&c).unwrap_err().contains("no loader.log"));
        fs::create_dir_all(&w.state).unwrap();
        fs::write(w.state.join("loader.log"), "x\n").unwrap();
        open_log(&c).unwrap();
        open_mods_folder(&c).unwrap();
        assert_eq!(
            *opened.lock().unwrap(),
            vec![w.state.join("loader.log"), w.state.join("mods")]
        );
    }

    #[test]
    fn links_cover_every_window_link() {
        let html = include_str!("../../ui/index.html");
        let keys: Vec<&str> = html
            .split("data-link=\"")
            .skip(1)
            .map(|rest| rest.split('"').next().unwrap())
            .collect();
        assert!(keys.len() >= 5, "found {keys:?}");
        for key in keys {
            assert!(link_url(key).is_ok(), "{key} is not in LINKS");
        }
        assert!(
            !html.contains("class=\"soon\""),
            "a link still says Coming soon"
        );
    }

    #[test]
    fn docs_links_are_live_pages() {
        let docs = "https://knownframe.com/cartouche/docs/";
        assert_eq!(
            link_url("docs-start").unwrap(),
            format!("{docs}getting-started/")
        );
        assert_eq!(
            link_url("docs-mods").unwrap(),
            format!("{docs}writing-mods/")
        );
        assert_eq!(
            link_url("docs-troubleshooting").unwrap(),
            format!("{docs}troubleshooting/")
        );
        assert_eq!(
            link_url("docs-dev").unwrap(),
            format!("{docs}writing-mods/")
        );
        assert_eq!(
            link_url("changelog").unwrap(),
            "https://github.com/thekannen/cartouche/releases"
        );
    }

    #[test]
    fn open_link_allows_only_known_keys() {
        let w = world();
        let mut c = ctx(&w);
        let opened = Arc::new(Mutex::new(Vec::<PathBuf>::new()));
        let log = opened.clone();
        c.open = Box::new(move |p: &Path| {
            log.lock().unwrap().push(p.to_path_buf());
            Ok(())
        });
        open_link(&c, "repo").unwrap();
        assert!(open_link(&c, "https://example.com")
            .unwrap_err()
            .contains("not a known link"));
        assert!(open_link(&c, "").is_err());
        assert_eq!(
            *opened.lock().unwrap(),
            vec![PathBuf::from("https://github.com/thekannen/cartouche")]
        );
        assert!(LINKS.iter().all(|(_, u)| u.starts_with("https://")));
    }

    // ---- In-app update (apply, restart, recover) ----

    #[cfg(windows)]
    const NEXT: &str = "9.9.9";

    /// A release zip for `NEXT` whose files hold `new <name>`.
    #[cfg(windows)]
    fn release_zip() -> Vec<u8> {
        use std::io::Write;
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for name in ["cartouche-manager.exe", "cartouche.exe"] {
            zip.start_file(
                format!("Cartouche/{name}"),
                zip::write::SimpleFileOptions::default(),
            )
            .unwrap();
            zip.write_all(format!("new {name}").as_bytes()).unwrap();
        }
        zip.finish().unwrap().into_inner()
    }

    /// `app_dir` holds the old programs; a downloaded release is pending.
    #[cfg(windows)]
    fn pending_release(c: &Ctx) -> PathBuf {
        use sha2::{Digest, Sha256};
        fs::create_dir_all(&c.app_dir).unwrap();
        for name in ["cartouche-manager.exe", "cartouche.exe"] {
            fs::write(c.app_dir.join(name), format!("old {name}")).unwrap();
        }
        let bytes = release_zip();
        let dest = c.state.root().join("update");
        fs::create_dir_all(&dest).unwrap();
        let zip = dest.join(self_update::zip_name(NEXT));
        fs::write(&zip, &bytes).unwrap();
        let sha256 = Sha256::digest(&bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        *c.pending_update.lock().unwrap() = Some(self_update::Downloaded {
            zip: zip.clone(),
            sha256,
            version: NEXT.to_string(),
        });
        zip
    }

    fn manager_text(c: &Ctx) -> String {
        fs::read_to_string(c.app_dir.join("cartouche-manager.exe")).unwrap()
    }

    /// Outside Windows, Update now needs an installed Cartouche: the app on
    /// macOS (not a translocated copy), the `.deb`'s `/usr/bin` on Linux.
    #[cfg(not(windows))]
    #[test]
    fn update_now_needs_an_installed_cartouche() {
        let w = world();
        let mut c = ctx(&w);
        assert!(begin_app_update(&c).unwrap_err().contains("release page"));
        assert!(apply_app_update(&c).unwrap_err().contains("release page"));
        if cfg!(target_os = "macos") {
            let app = PathBuf::from("/Applications/Cartouche.app");
            c.app_dir = app.join("Contents/MacOS");
            assert_eq!(update_target(&c), Ok(UpdateTarget::App(app)));
        } else {
            c.app_dir = PathBuf::from("/usr/bin");
            assert!(
                update_target(&c).is_err(),
                "in /usr/bin but not installed by dpkg"
            );
            c.from_deb = true;
            assert_eq!(update_target(&c), Ok(UpdateTarget::Deb));
        }
        assert!(
            apply_app_update(&c)
                .unwrap_err()
                .contains("Download the update first"),
            "with a target, only the missing download stops it"
        );
        if cfg!(target_os = "macos") {
            c.translocated = true;
            assert!(update_target(&c)
                .unwrap_err()
                .contains("Move Cartouche to Applications"));
        }
    }

    // Update now is Windows-only (the release zip is the Windows build).
    #[cfg(windows)]
    #[test]
    fn apply_app_update_runs_in_process_when_writable() {
        let w = world();
        let c = ctx(&w);
        let zip = pending_release(&c);
        let started = apply_app_update(&c).unwrap();
        assert_eq!(started, c.app_dir.join("cartouche-manager.exe"));
        assert_eq!(manager_text(&c), "new cartouche-manager.exe");
        assert_eq!(
            fs::read_to_string(c.app_dir.join("cartouche.exe")).unwrap(),
            "new cartouche.exe"
        );
        assert!(c.pending_update.lock().unwrap().is_none());
        assert!(!zip.exists(), "the downloaded zip is removed");
    }

    /// `app_dir` is not writable: one elevated `apply-update`, its args
    /// recorded.
    #[cfg(windows)]
    fn apply_elevated(w: &World, app_dir: PathBuf) -> (Ctx, Vec<Vec<String>>) {
        let mut c = ctx(w);
        c.app_dir = app_dir;
        c.writable = Box::new(|_: &Path| false);
        pending_release(&c);
        let seen: Arc<Mutex<Vec<Vec<String>>>> = Default::default();
        let log = seen.clone();
        c.elevate = Box::new(move |args: &[String]| {
            log.lock().unwrap().push(args.to_vec());
            Ok(0)
        });
        let started = apply_app_update(&c).unwrap();
        assert_eq!(started, c.app_dir.join("cartouche-manager.exe"));
        let calls = seen.lock().unwrap().clone();
        (c, calls)
    }

    // Update now is Windows-only (the release zip is the Windows build).
    #[cfg(windows)]
    #[test]
    fn apply_app_update_elevates_once_when_not_writable() {
        let w = world();
        let (c, calls) = apply_elevated(&w, w._tmp.path().join("app"));
        assert_eq!(calls.len(), 1, "{calls:?}");
        let args = &calls[0];
        assert_eq!(args[0], "--state-dir");
        assert_eq!(args[1], c.state.root().display().to_string());
        assert_eq!(args[2], "apply-update");
        assert_eq!(args[3], c.app_dir.display().to_string());
        assert_eq!(args[6], NEXT);
        assert_eq!(args.len(), 7, "{args:?}");
        assert!(c.pending_update.lock().unwrap().is_none());
    }

    // Update now is Windows-only (the release zip is the Windows build).
    #[cfg(windows)]
    #[test]
    fn apply_app_update_elevated_quotes_a_folder_with_a_space() {
        let w = world();
        let app = w._tmp.path().join("Program Files").join("Cartouche");
        let (c, calls) = apply_elevated(&w, app);
        let args = &calls[0];
        assert!(args.contains(&c.app_dir.display().to_string()), "{args:?}");
        let line = elevate::command_line(args);
        let quoted = format!("\"{}\"", c.app_dir.display());
        assert!(line.contains(&quoted), "{line}");
    }

    // Update now is Windows-only (the release zip is the Windows build).
    #[cfg(windows)]
    #[test]
    fn apply_app_update_declined_changes_nothing() {
        let w = world();
        let mut c = ctx(&w);
        c.writable = Box::new(|_: &Path| false);
        pending_release(&c);
        c.elevate = Box::new(|_: &[String]| Err(ElevateError::Cancelled));
        let err = apply_app_update(&c).unwrap_err();
        assert_eq!(err, update_declined(&c.app_dir));
        assert!(err.contains("Nothing was changed"), "{err}");
        assert_eq!(manager_text(&c), "old cartouche-manager.exe");
        assert!(!c.app_dir.join(self_update::STAGING).exists());
    }

    // Update now is Windows-only (the release zip is the Windows build).
    #[cfg(windows)]
    #[test]
    fn apply_app_update_elevated_failure_says_the_old_version_was_kept() {
        let w = world();
        let mut c = ctx(&w);
        c.writable = Box::new(|_: &Path| false);
        let zip = pending_release(&c);
        c.elevate = Box::new(|_: &[String]| Ok(3));
        let err = apply_app_update(&c).unwrap_err();
        assert_eq!(
            err,
            format!(
                "The update could not be installed (administrator step exit code 3). \
                 Cartouche {} was kept. Try Update now again, or use Release page.",
                env!("CARGO_PKG_VERSION")
            )
        );
        assert!(!err.contains("administrator terminal"), "{err}");
        assert!(!zip.exists(), "the downloaded zip is removed");
    }

    #[test]
    fn restart_failed_reads_as_one_sentence_pair() {
        assert_eq!(
            restart_failed("access denied"),
            "Cartouche was updated, but the new version could not be started (access denied). \
             Close Cartouche and open it again."
        );
    }

    // Update now is Windows-only (the release zip is the Windows build).
    #[cfg(windows)]
    #[test]
    fn apply_app_update_without_a_download_refuses() {
        let w = world();
        let c = ctx(&w);
        let err = apply_app_update(&c).unwrap_err();
        assert!(err.contains("Download"), "{err}");
    }

    // Update now is Windows-only (the release zip is the Windows build).
    #[cfg(windows)]
    #[test]
    fn a_failed_apply_keeps_the_old_programs() {
        let w = world();
        let c = ctx(&w);
        pending_release(&c);
        c.pending_update.lock().unwrap().as_mut().unwrap().sha256 = "00".repeat(32);
        let err = apply_app_update(&c).unwrap_err();
        assert!(err.contains("SHA-256"), "{err}");
        assert_eq!(manager_text(&c), "old cartouche-manager.exe");
        // Cleared: Update now runs the whole flow again.
        assert!(c.pending_update.lock().unwrap().is_none());
    }

    // Update now is Windows-only (the release zip is the Windows build).
    #[cfg(windows)]
    #[test]
    fn a_second_update_is_refused_while_one_runs() {
        let w = world();
        let c = ctx(&w);
        c.updating.store(true, Ordering::SeqCst);
        assert_eq!(
            begin_app_update(&c).unwrap_err(),
            "An update is already in progress."
        );
        pending_release(&c);
        assert_eq!(
            apply_app_update(&c).unwrap_err(),
            "An update is already in progress."
        );
    }

    // Update now is Windows-only (the release zip is the Windows build).
    #[cfg(windows)]
    #[test]
    fn a_download_sets_and_clears_the_update_flag() {
        let w = world();
        let c = ctx(&w);
        let (base, dest) = begin_app_update(&c).unwrap();
        assert_eq!(base, c.update_base);
        assert_eq!(dest, c.state.root().join("update"));
        assert!(c.updating.load(Ordering::SeqCst));
        // A failed download clears it and stores nothing.
        let err = finish_app_update(&c, Err("offline".into())).unwrap_err();
        assert_eq!(err, "offline");
        assert!(!c.updating.load(Ordering::SeqCst));
        assert!(c.pending_update.lock().unwrap().is_none());
        // A good one is stored for Update now.
        begin_app_update(&c).unwrap();
        let got = self_update::Downloaded {
            zip: dest.join("x.zip"),
            sha256: "ab".into(),
            version: NEXT.into(),
        };
        assert_eq!(finish_app_update(&c, Ok(got)).unwrap(), NEXT);
        assert!(!c.updating.load(Ordering::SeqCst));
        assert!(c.pending_update.lock().unwrap().is_some());
    }

    #[test]
    fn start_notice_is_shown_once() {
        let w = world();
        let c = ctx(&w);
        *c.start_notice.lock().unwrap() = Some("Said once.".into());
        let first = overview(&c).unwrap().notice.unwrap();
        assert!(first.contains("Said once."), "{first}");
        assert_eq!(overview(&c).unwrap().notice, None);
    }

    #[test]
    fn recover_at_start_puts_back_an_interrupted_update() {
        let w = world();
        let c = ctx(&w);
        fs::create_dir_all(c.app_dir.join(self_update::STAGING)).unwrap();
        // Cut off mid-swap: the manager was moved aside, its new copy not in.
        fs::write(
            c.app_dir.join(self_update::STAGING).join("swap-started"),
            "cartouche-manager.exe\n",
        )
        .unwrap();
        fs::write(
            c.app_dir
                .join(self_update::STAGING)
                .join("cartouche-manager.exe"),
            "new",
        )
        .unwrap();
        fs::write(c.app_dir.join("cartouche-manager.exe.old"), "old").unwrap();
        recover_at_start(&c);
        assert_eq!(manager_text(&c), "old");
        assert_eq!(
            c.start_notice.lock().unwrap().as_deref(),
            Some(
                "An update was interrupted; the previous Cartouche was put back. \
                 Restart Cartouche to make sure you are running it."
            )
        );
    }

    #[test]
    fn recover_at_start_notice_reaches_the_first_overview() {
        let w = world();
        let c = ctx(&w);
        fs::create_dir_all(c.app_dir.join(self_update::STAGING)).unwrap();
        fs::write(
            c.app_dir.join(self_update::STAGING).join("swap-started"),
            "cartouche-manager.exe
",
        )
        .unwrap();
        fs::write(c.app_dir.join("cartouche-manager.exe.old"), "old").unwrap();
        let zip = c.state.root().join("update").join("left.zip");
        fs::create_dir_all(zip.parent().unwrap()).unwrap();
        fs::write(&zip, b"").unwrap();
        recover_at_start(&c);
        assert!(!zip.exists(), "downloaded zips go at start");
        let notice = overview(&c).unwrap().notice.unwrap();
        assert!(notice.contains("was put back"), "{notice}");
        assert_eq!(overview(&c).unwrap().notice, None);
    }

    #[test]
    fn recover_at_start_skips_a_folder_it_cannot_write() {
        let w = world();
        let mut c = ctx(&w);
        c.writable = Box::new(|_: &Path| false);
        fs::create_dir_all(&c.app_dir).unwrap();
        fs::write(c.app_dir.join("cartouche-manager.exe.old"), "old").unwrap();
        recover_at_start(&c);
        assert!(c.app_dir.join("cartouche-manager.exe.old").exists());
        assert!(c.start_notice.lock().unwrap().is_none());
    }

    #[test]
    fn a_linux_wonderdraft_folder_is_found() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("Wonderdraft");
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("Wonderdraft.x86_64"), b"").unwrap();
        assert_eq!(
            wonderdraft_at(dir.clone()),
            None,
            "no pack: not Wonderdraft"
        );
        fs::write(dir.join("Wonderdraft.pck"), b"").unwrap();
        assert_eq!(wonderdraft_at(dir.clone()), Some(dir));
    }

    #[test]
    fn wonderdraft_starts_in_its_folder_or_its_app_executables() {
        let game = Path::new("/games/stand-in");
        let godot = Path::new("/opt/godot/godot.exe");
        assert_eq!(
            working_dir(godot, game),
            game,
            "a stand-in starts in its project"
        );
        let exe = Path::new("/Applications/Wonderdraft.app/Contents/MacOS/Wonderdraft");
        assert_eq!(
            working_dir(exe, Path::new("/Applications/Wonderdraft.app")),
            exe.parent().unwrap()
        );
    }

    #[test]
    fn wait_for_reads_only_its_own_arguments() {
        let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(wait_for_pid(&args(&["--wait-for", "42"])), Some(42));
        assert_eq!(wait_for_pid(&args(&[])), None);
        assert_eq!(wait_for_pid(&args(&["--wait-for", "x"])), None);
        assert_eq!(wait_for_pid(&args(&["--other", "42"])), None);
    }

    /// Saved Developer choices whose project and map have been deleted.
    fn stale_developer(w: &World) -> (Ctx, PathBuf, PathBuf) {
        let c = ctx(w);
        let project = w._tmp.path().join("deleted-project");
        let map = w._tmp.path().join("deleted.wonderdraft_map");
        cartouche_core::development::Preferences {
            project: Some(project.clone()),
            map: Some(map.clone()),
            ..Default::default()
        }
        .save(&c.state)
        .unwrap();
        (c, project, map)
    }

    fn developer_choices(c: &Ctx) -> (Option<PathBuf>, Option<PathBuf>, bool) {
        let saved = cartouche_core::development::Preferences::load(&c.state).unwrap();
        (saved.project, saved.map, saved.include_other_mods)
    }

    #[test]
    fn deleted_developer_paths_can_each_be_corrected() {
        let w = world();
        let (c, old_project, old_map) = stale_developer(&w);
        let project = w._tmp.path().join("project");
        fs::create_dir(&project).unwrap();
        let map = w._tmp.path().join("test.wonderdraft_map");
        fs::write(&map, b"map").unwrap();

        // Each change starts from both paths missing, as the page sends it.
        for (new_project, new_map, include) in [
            (Some(project), Some(old_map.clone()), false),
            (Some(old_project.clone()), None, false),
            (Some(old_project.clone()), Some(map), false),
            (Some(old_project), Some(old_map), true),
        ] {
            stale_developer(&w);
            set_developer_options(&c, new_project.clone(), new_map.clone(), include).unwrap();
            assert_eq!(developer_choices(&c), (new_project, new_map, include));
        }
    }

    #[test]
    fn newly_chosen_invalid_developer_paths_are_refused() {
        let w = world();
        let (c, old_project, old_map) = stale_developer(&w);
        let before = developer_choices(&c);
        let not_a_map = w._tmp.path().join("notes.txt");
        fs::write(&not_a_map, b"text").unwrap();

        for bad in [
            w._tmp.path().join("missing"),
            not_a_map.clone(),
            PathBuf::from("relative"),
        ] {
            let error =
                set_developer_options(&c, Some(bad), Some(old_map.clone()), true).unwrap_err();
            assert_eq!(error, "Choose an existing local project folder.");
        }
        for bad in [
            w._tmp.path().join("missing.wonderdraft_map"),
            not_a_map,
            PathBuf::from("relative.wonderdraft_map"),
        ] {
            let error =
                set_developer_options(&c, Some(old_project.clone()), Some(bad), true).unwrap_err();
            assert_eq!(error, "Choose an existing Wonderdraft map file.");
        }
        assert_eq!(developer_choices(&c), before);
    }

    #[test]
    fn a_development_run_names_a_deleted_path_and_creates_nothing() {
        let w = world();
        let (c, old_project, old_map) = stale_developer(&w);
        let error = run_developer(&c).unwrap_err();
        assert!(
            error.contains(&old_project.display().to_string()),
            "{error}"
        );
        assert!(error.contains("no longer exists"), "{error}");

        fs::create_dir(&old_project).unwrap();
        let error = run_developer(&c).unwrap_err();
        assert!(error.contains(&old_map.display().to_string()), "{error}");
        assert!(error.contains("no longer exists"), "{error}");
        assert!(!c.state.root().join("development").exists());
    }
}

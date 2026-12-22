//! `cartouche`: the command line of Cartouche, an unofficial mod manager for Wonderdraft
//! (spec §7). Windows, macOS and Linux.
//!
//! Exit codes: 0 ok, 1 refused (the reason on stderr; `check-listing` prints
//! one line per problem on stdout), 2 usage. Every command
//! that changes `settings.json` rewrites `plan.json`: for the Wonderdraft
//! executable's fingerprint (`--exe`, or the one `install` stored), or, when
//! that cannot be taken, as an empty plan that starts nothing. Verified by
//! the end-to-end fixture cases in `tools/fixture.py` (stock Godot 3.0.6);
//! untested against a live Wonderdraft (Task 10).

mod listing;
mod restart;

use cartouche_core::fingerprint::{self, Fingerprint, Stamp};
use cartouche_core::install::{self, InstallOpts, OverrideState, Target};
use cartouche_core::listing::{self as core_listing, APP};
use cartouche_core::net;
use cartouche_core::plan::{self, ModRow, Plan, RowStatus};
use cartouche_core::settings::Settings;
use cartouche_core::state::StateDir;
use cartouche_core::{hash, last_run, launch, manifest, remove, running};
use clap::{Parser, Subcommand};
use std::fmt::Display;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "cartouche",
    version,
    about = "Cartouche: a free, unofficial mod manager for Wonderdraft"
)]
struct Cli {
    /// The state folder (absolute). Default: CARTOUCHE_STATE_DIR, else
    /// %USERPROFILE%\.cartouche on Windows and ~/.cartouche on macOS and Linux.
    #[arg(long, global = true, value_name = "PATH")]
    state_dir: Option<PathBuf>,
    /// The Wonderdraft executable the install fingerprint is taken from.
    /// `install` stores it in settings.json.
    #[arg(long, global = true, value_name = "PATH")]
    exe: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Copy the loader to the state folder and write override.cfg in DIR.
    Install {
        dir: PathBuf,
        /// Only write override.cfg, from what an earlier `install` left in the
        /// state folder; writes nothing else (the elevated step).
        #[arg(long)]
        override_only: bool,
    },
    /// Remove our override.cfg from DIR.
    Uninstall {
        dir: PathBuf,
        /// The caller already copied a hand-edited override.cfg to the state
        /// folder (the manager, before it runs this elevated).
        #[arg(long, hide = true)]
        copy_kept: bool,
    },
    /// Start Wonderdraft with Cartouche (on macOS, the way that loads it;
    /// opening the app from the Dock or Finder starts it plain).
    Launch,
    /// Show what is installed in DIR, the version, the mods and the last run.
    Status { dir: PathBuf },
    /// Name the current install's Wonderdraft version by hand (from its Help
    /// box), when starting Wonderdraft did not detect it.
    SetVersion { version: String },
    /// Switch a mod on.
    Enable { id: String },
    /// Switch a mod off.
    Disable { id: String },
    /// Start a mod on the current, unlisted version anyway (this version only).
    Force { id: String },
    /// Undo `force`.
    Unforce { id: String },
    /// Check a mod folder before sharing it, without running or installing it.
    Validate { dir: PathBuf },
    /// Remove an installed mod: to the Recycle Bin, unless --permanent.
    /// Its saved data (data\ID) stays unless --data.
    Remove {
        id: String,
        /// Also remove the mod's saved data folder.
        #[arg(long)]
        data: bool,
        /// Delete instead of moving to the Recycle Bin.
        #[arg(long)]
        permanent: bool,
    },
    /// Print a mod's hash.
    Hash { id: String },
    #[command(hide = true)]
    RestartAfterExit { pid: u32, nonce: u64 },
    /// The manager's self-update step, run elevated when the install folder
    /// needs administrator rights. Takes no state folder.
    #[command(hide = true)]
    ApplyUpdate {
        install: PathBuf,
        zip: PathBuf,
        sha256: String,
        version: String,
    },
    /// Rewrite plan.json.
    Plan,
    /// Read the community list and blocklist (CARTOUCHE_LIST_URL overrides
    /// where from), switch off installed mods it blocks, rewrite plan.json.
    RefreshList,
    /// The community list's checks for a mod's latest GitHub release.
    /// Exit 0 when it passes, 1 with one line per problem.
    CheckListing {
        /// The mod's GitHub repo, as `owner/name`.
        repo: String,
        /// The id the list entry gives; the release's must match.
        #[arg(long)]
        id: Option<String>,
        /// The list entry's platforms, comma separated (windows,macos,linux);
        /// leave out when the entry has none. The release's must match.
        #[arg(long, value_delimiter = ',')]
        platforms: Option<Vec<String>>,
    },
}

enum Fail {
    Refused(String),
    Usage(String),
    /// Exit 1; what went wrong is already printed.
    Printed,
}

fn refused(e: impl Display) -> Fail {
    Fail::Refused(e.to_string())
}

type Done = Result<(), Fail>;

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(Fail::Refused(why)) => {
            eprintln!("cartouche: {why}");
            ExitCode::from(1)
        }
        Err(Fail::Usage(why)) => {
            eprintln!("cartouche: {why}");
            ExitCode::from(2)
        }
        Err(Fail::Printed) => ExitCode::from(1),
    }
}

fn run(cli: Cli) -> Done {
    // Commands that read no state run without one: the community list's
    // check runs on a Linux runner with no USERPROFILE.
    match &cli.command {
        Command::Validate { dir } => return validate(dir),
        Command::CheckListing {
            repo,
            id,
            platforms,
        } => return check_listing(repo, id.as_deref(), platforms.as_deref()),
        Command::ApplyUpdate {
            install,
            zip,
            sha256,
            version,
        } => return apply_update(install, zip, sha256, version),
        _ => {}
    }
    let state = state_dir(cli.state_dir.as_deref())?;
    let exe = cli.exe.as_deref();
    match cli.command {
        Command::Install { dir, override_only } => {
            if override_only {
                install_override_only(&dir, &state)
            } else {
                install_full(&dir, &state, exe)
            }
        }
        Command::Uninstall { dir, copy_kept } => {
            install::refuse_running(&dir, &running::wonderdraft_running).map_err(refused)?;
            let said = install::uninstall(&dir, &state, !copy_kept).map_err(refused)?;
            println!("{said}");
            Ok(())
        }
        Command::Launch => launch(&state, exe),
        Command::Status { dir } => {
            status(&dir, &state, exe);
            Ok(())
        }
        Command::SetVersion { version } => set_version(&state, exe, &version),
        Command::Enable { id } => enable(&state, exe, &id),
        Command::Disable { id } => {
            check_id(&id)?;
            change(&state, exe, |s| {
                s.enabled.insert(id.clone(), false);
                format!("{id} is off.")
            })
        }
        Command::Force { id } => force(&state, exe, &id),
        Command::Unforce { id } => {
            check_id(&id)?;
            change(&state, exe, |s| match s.forced.remove(&id) {
                Some(v) => format!("{id} is no longer forced for Wonderdraft {v}."),
                None => format!("{id} was not forced."),
            })
        }
        Command::Remove {
            id,
            data,
            permanent,
        } => remove(&state, exe, &id, data, permanent),
        Command::Hash { id } => {
            check_id(&id)?;
            let dir = state.mods().join(&id);
            if !dir.is_dir() {
                return Err(refused(format!(
                    "There is no mod folder {}.",
                    dir.display()
                )));
            }
            println!("{}", hash::mod_hash(&dir).map_err(refused)?);
            Ok(())
        }
        Command::RestartAfterExit { pid, nonce } => {
            restart::after_exit(&state, pid, nonce).map_err(refused)
        }
        Command::RefreshList => refresh_list(&state, exe),
        Command::Validate { .. } | Command::CheckListing { .. } | Command::ApplyUpdate { .. } => {
            unreachable!("run before the state folder")
        }
        Command::Plan => {
            let settings = Settings::load(&state).map_err(refused)?;
            let fp = need_fingerprint(exe, &settings)?;
            println!("{}", replan(&state, &settings, &fp)?);
            Ok(())
        }
    }
}

fn remove(state: &StateDir, exe: Option<&Path>, id: &str, data: bool, permanent: bool) -> Done {
    let mut out = std::io::stdout();
    remove_with(
        state,
        exe,
        id,
        data,
        permanent,
        &running::wonderdraft_running,
        &mut out,
    )
}

/// `remove`, with the running check passed in and the report written to
/// `out` (the tests give a fake check and a buffer).
fn remove_with(
    state: &StateDir,
    exe: Option<&Path>,
    id: &str,
    data: bool,
    permanent: bool,
    running: &dyn Fn() -> bool,
    out: &mut dyn std::io::Write,
) -> Done {
    check_id(id)?;
    if running() {
        return Err(refused("Close Wonderdraft before removing a mod."));
    }
    let recycle = |p: &Path| trash::delete(p).map_err(|e| e.to_string());
    let delete = |p: &Path| std::fs::remove_dir_all(p).map_err(|e| e.to_string());
    let discard: remove::Discard = if permanent { &delete } else { &recycle };
    let mut settings = Settings::load(state).map_err(refused)?;
    let removed = remove::remove_mod(state, &mut settings, id, data, discard).map_err(refused)?;
    settings.save(state).map_err(refused)?;
    let summary = replan_after_change(state, exe, &settings)?;
    let place = if permanent {
        "deleted"
    } else {
        "moved to the Recycle Bin"
    };
    let mut lines = vec![format!("Removed {} ({id}): {place}.", removed.name)];
    if removed.data_removed {
        lines.push("Its saved data was removed too.".to_string());
    } else if let Some(why) = &removed.data_error {
        eprintln!("cartouche: its saved data stays: {why}");
    } else if removed.data_kept {
        lines.push(format!(
            "Its saved data stays in {} (--data removes it).",
            state.data().join(id).display()
        ));
    }
    lines.push(summary);
    for line in lines {
        writeln!(out, "{line}").map_err(refused)?;
    }
    if removed.data_error.is_some() {
        return Err(Fail::Printed);
    }
    Ok(())
}

/// Checks a mod folder before it is shared. Reads no state.
fn validate(dir: &Path) -> Done {
    // The manifest first, then the files a package would hold:
    // version-control metadata is left out, as a ZIP leaves it out.
    let dir = absolute(dir);
    let manifest = manifest::check_package(&dir).map_err(refused)?;
    let digest = hash::package_hash(&dir).map_err(refused)?;
    println!(
        "{} {}: package checks passed ({digest})",
        manifest.id, manifest.version
    );
    if let Some(folder) = manifest::folder_mismatch(&dir, &manifest) {
        println!(
            "note: the folder is named {folder:?}; installed, it is named {:?} after the id \
             (a ZIP may hold it under any one top-level folder).",
            manifest.id
        );
    }
    if let Err(problem) = manifest::icon_bytes(&dir, &manifest) {
        println!("warning: {problem} (the mod runs without an icon)");
    }
    Ok(())
}

/// `--state-dir` (absolute only, so the elevated run never needs
/// %USERPROFILE%), else `StateDir::resolve`.
/// The downloaded zip is capped at 64 MiB upstream; refuse a bigger file.
const MAX_UPDATE_ZIP: u64 = 64 * 1024 * 1024;

fn apply_update(install: &Path, zip: &Path, sha256: &str, version: &str) -> Done {
    let size = std::fs::metadata(zip)
        .map_err(|e| refused(format!("Cannot read {}: {e}", zip.display())))?
        .len();
    if size > MAX_UPDATE_ZIP {
        return Err(refused(format!(
            "{} is larger than 64 MiB; refusing it.",
            zip.display()
        )));
    }
    let bytes =
        std::fs::read(zip).map_err(|e| refused(format!("Cannot read {}: {e}", zip.display())))?;
    cartouche_core::self_update::apply(install, &bytes, sha256, version).map_err(refused)
}

fn state_dir(given: Option<&Path>) -> Result<StateDir, Fail> {
    match given {
        Some(path) if path.is_absolute() => Ok(StateDir::at(path.to_path_buf())),
        Some(path) => Err(Fail::Usage(format!(
            "--state-dir must be an absolute path, not {}",
            path.display()
        ))),
        None => StateDir::resolve().map_err(refused),
    }
}

/// A mod id names one folder under `mods/`: no separators, no `.`/`..`.
fn check_id(id: &str) -> Done {
    if id.is_empty() || id == "." || id == ".." || id.contains(['/', '\\', ':']) {
        return Err(Fail::Usage(format!("{id:?} is not a mod id")));
    }
    Ok(())
}

fn absolute(path: &Path) -> PathBuf {
    std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf())
}

/// `--exe`, else the stored executable, else the Wonderdraft executable in
/// the stored install folder.
fn known_exe(exe: Option<&Path>, settings: &Settings) -> Option<PathBuf> {
    if let Some(exe) = exe {
        return Some(exe.to_path_buf());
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

/// Starts Wonderdraft (not waiting for it) from the known executable.
fn launch(state: &StateDir, exe: Option<&Path>) -> Done {
    let settings = Settings::load(state).map_err(refused)?;
    let exe = known_exe(exe, &settings).ok_or_else(|| {
        refused("No Wonderdraft executable is known; install first or pass --exe.")
    })?;
    if running::wonderdraft_running() {
        return Err(refused("Wonderdraft is already running."));
    }
    let mut command = launch::command(&exe, state);
    let with = if launch::main_pack(&exe, state).is_some() || !launch::in_mac_app(&exe) {
        "with Cartouche"
    } else {
        "plain (Cartouche is not installed for this app)"
    };
    command
        .spawn()
        .map_err(|e| refused(format!("Could not start {}: {e}", exe.display())))?;
    println!("Started Wonderdraft {with}.");
    Ok(())
}

fn fingerprint_of(exe: &Path) -> Result<Fingerprint, Fail> {
    fingerprint::of(exe).map_err(|e| refused(format!("Cannot read {}: {e}", exe.display())))
}

fn need_fingerprint(exe: Option<&Path>, settings: &Settings) -> Result<Fingerprint, Fail> {
    match known_exe(exe, settings) {
        Some(exe) => fingerprint_of(&exe),
        None => Err(refused(
            "No Wonderdraft executable is known: pass --exe PATH, or run `cartouche install DIR` \
             first.",
        )),
    }
}

/// Builds and writes `plan.json`; returns a one-line summary.
fn replan(state: &StateDir, settings: &Settings, fp: &Fingerprint) -> Result<String, Fail> {
    let mut settings = settings.clone();
    let detected = settings.detect_version(state, fp);
    let plan = plan::build(state, &settings, fp).map_err(refused)?;
    plan::write(state, &plan).map_err(refused)?;
    if detected {
        settings.save(state).map_err(refused)?;
    }
    Ok(summary(&plan))
}

fn summary(plan: &Plan) -> String {
    match &plan.wonderdraft_version {
        None => "plan.json: no mods (Wonderdraft's version is unknown for this install; start Wonderdraft to detect it, then run `cartouche plan`, or name it with `cartouche set-version V`)."
            .to_string(),
        Some(v) if plan.mods.is_empty() => format!("plan.json: no mods for Wonderdraft {v}."),
        Some(v) => {
            let ids: Vec<String> = plan
                .mods
                .iter()
                .map(|m| {
                    if m.forced {
                        format!("{} (forced)", m.id)
                    } else {
                        m.id.clone()
                    }
                })
                .collect();
            format!("plan.json: for Wonderdraft {v}: {}.", ids.join(", "))
        }
    }
}

/// After a settings change: rewrites `plan.json` for the current
/// fingerprint. If no fingerprint can be taken (no executable known, or it
/// cannot be read) or the plan cannot be built, writes an empty plan whose
/// fingerprint no install has (sizes -2), so the loader starts nothing, and
/// says why on stderr: a stale plan must never keep starting a mod the owner
/// switched off. Refuses only if `plan.json` cannot be written at all.
/// Returns the line to print on stdout.
fn replan_after_change(
    state: &StateDir,
    exe: Option<&Path>,
    settings: &Settings,
) -> Result<String, Fail> {
    let why = match known_exe(exe, settings) {
        None => {
            "no Wonderdraft executable is known (pass --exe PATH, or run `cartouche install DIR`)"
                .to_string()
        }
        Some(exe) => match fingerprint::of(&exe) {
            Err(e) => format!("cannot read {}: {e}", exe.display()),
            Ok(fp) => match replan(state, settings, &fp) {
                Ok(summary) => return Ok(summary),
                Err(Fail::Refused(why) | Fail::Usage(why)) => why,
                Err(Fail::Printed) => "the plan could not be built".to_string(),
            },
        },
    };
    let empty = Plan {
        format: 1,
        made_by: format!("cartouche {}", env!("CARGO_PKG_VERSION")),
        fingerprint: no_fingerprint(),
        wonderdraft_version: None,
        mods: Vec::new(),
    };
    plan::write(state, &empty).map_err(refused)?;
    eprintln!("cartouche: {why}; plan.json now starts nothing.");
    Ok(
        "plan.json: starts nothing until `cartouche plan` can take Wonderdraft's fingerprint."
            .to_string(),
    )
}

/// Load settings, apply `edit`, save, print what it says, rewrite the plan.
fn change(
    state: &StateDir,
    exe: Option<&Path>,
    edit: impl FnOnce(&mut Settings) -> String,
) -> Done {
    let mut settings = Settings::load(state).map_err(refused)?;
    let said = edit(&mut settings);
    settings.save(state).map_err(refused)?;
    println!("{said}");
    println!("{}", replan_after_change(state, exe, &settings)?);
    Ok(())
}

fn describe(target: &Target) -> (&'static str, String) {
    match target {
        Target::Wonderdraft { exe } => ("Wonderdraft", format!("exe: {}", exe.display())),
        Target::GodotProject { dir } => ("Godot project", format!("path: {}", dir.display())),
        Target::MacApp { app, exe, .. } => (
            "Wonderdraft (macOS app)",
            format!("app: {}\n  exe: {}", app.display(), exe.display()),
        ),
    }
}

fn print_target(target: &Target) {
    let (kind, detail) = describe(target);
    println!("target: {kind}");
    println!("  {detail}");
}

/// Both halves (spec §7): `prepare` and the settings/plan writes (state
/// folder only), then the override-only write (install folder only).
fn install_full(dir: &Path, state: &StateDir, exe: Option<&Path>) -> Done {
    let running = running::wonderdraft_running;
    let opts = InstallOpts { running: &running };
    let prepared = install::prepare(dir, state, &opts).map_err(refused)?;
    // Where the owner drops mod folders.
    std::fs::create_dir_all(state.mods()).map_err(refused)?;
    let mut settings = Settings::load(state).map_err(refused)?;
    settings.install_dir = Some(absolute(dir));
    match (exe, &prepared.target) {
        (Some(exe), _) => settings.exe_path = Some(absolute(exe)),
        (None, target) => {
            if let Some(exe) = target.exe() {
                settings.exe_path = Some(exe.to_path_buf());
            }
        }
    }
    if let Some(exe) = &settings.exe_path {
        fingerprint_of(exe)?;
    }
    settings.save(state).map_err(refused)?;
    let planned = replan_after_change(state, exe, &settings)?;
    let done = install::write_override_only(dir, state, &running).map_err(refused)?;
    print_target(&prepared.target);
    println!(
        "override.cfg: {}",
        if done.unchanged {
            "unchanged"
        } else {
            "written"
        }
    );
    println!(
        "loader: {}",
        if prepared.loader_changed {
            "updated"
        } else {
            "up to date"
        }
    );
    println!("{planned}");
    Ok(())
}

/// The elevated half: writes only `override.cfg`.
fn install_override_only(dir: &Path, state: &StateDir) -> Done {
    let running = running::wonderdraft_running;
    let done = install::write_override_only(dir, state, &running).map_err(refused)?;
    print_target(&done.target);
    println!(
        "override.cfg: {}",
        if done.unchanged {
            "unchanged"
        } else {
            "written"
        }
    );
    Ok(())
}

fn set_version(state: &StateDir, exe: Option<&Path>, version: &str) -> Done {
    if version.trim().is_empty() {
        return Err(Fail::Usage("the version must not be empty".into()));
    }
    let mut settings = Settings::load(state).map_err(refused)?;
    let fp = need_fingerprint(exe, &settings)?;
    // The replan below takes the reported version over a name given by hand,
    // so refuse rather than claim a change that doesn't stick.
    if let Some(found) = Settings::reported_version(state, &fp) {
        if found != version.trim() {
            return Err(refused(format!(
                "{} reported its version as {found} at its last start, so it can't be named by \
                 hand. Nothing was changed.",
                fp.exe.name
            )));
        }
    }
    settings.name_version(&fp, version).map_err(refused)?;
    settings.save(state).map_err(refused)?;
    println!(
        "{} is now named Wonderdraft {}.",
        fp.exe.name,
        version.trim()
    );
    println!("{}", replan_after_change(state, exe, &settings)?);
    Ok(())
}

/// Refuses a blocked mod; prints the first-use notice (spec §10) once, the
/// first time a mod that isn't ours is switched on, and records it.
fn allow_on(state: &StateDir, settings: &mut Settings, id: &str) -> Done {
    plan::refuse_blocked(state, settings, id).map_err(Fail::Refused)?;
    if core_listing::needs_notice(settings, id) {
        println!("{}", core_listing::NOTICE);
        settings.notice_accepted = true;
    }
    Ok(())
}

fn need_mod_folder(state: &StateDir, id: &str) -> Done {
    if !state.mods().join(id).is_dir() {
        return Err(refused(format!(
            "There is no mod folder {}.",
            state.mods().join(id).display()
        )));
    }
    Ok(())
}

fn enable(state: &StateDir, exe: Option<&Path>, id: &str) -> Done {
    check_id(id)?;
    need_mod_folder(state, id)?;
    let mut settings = Settings::load(state).map_err(refused)?;
    allow_on(state, &mut settings, id)?;
    settings.enabled.insert(id.to_string(), true);
    settings.save(state).map_err(refused)?;
    println!("{id} is on.");
    println!("{}", replan_after_change(state, exe, &settings)?);
    Ok(())
}

/// Reads the list and blocklist into the cache, switches off (and unforces)
/// every installed mod the blocklist blocks, and rewrites the plan. Refuses
/// (exit 1) when the list couldn't be read or cached, after applying the
/// cached copy anyway, and when the mods folder can't be read to switch
/// blocked mods off.
fn refresh_list(state: &StateDir, exe: Option<&Path>) -> Done {
    let got = net::refresh(state, &net::list_base());
    let mods = got
        .list
        .as_ref()
        .map_or(0, |list| core_listing::wonderdraft_entries(list).len());
    let blocked = core_listing::load_cache(state)
        .and_then(|cache| cache.blocklist)
        .map_or(0, |b| b.blocked.iter().filter(|e| e.app == APP).count());
    println!(
        "community list: {mods} mod{}, {blocked} blocked{}.",
        if mods == 1 { "" } else { "s" },
        if got.fresh { "" } else { " (cached copy)" }
    );
    let mut settings = Settings::load(state).map_err(refused)?;
    let mut failed = None;
    match plan::switch_off_blocked(state, &mut settings) {
        Ok(found) => {
            for m in &found {
                println!(
                    "{} ({}) was removed from the community list: {} It is off.",
                    m.name,
                    m.id,
                    with_stop(&m.reason)
                );
            }
        }
        Err(e) => {
            failed = Some(format!(
                "cannot read the mods folder, so blocked mods may still be on: {e}"
            ))
        }
    }
    settings.save(state).map_err(refused)?;
    println!("{}", replan_after_change(state, exe, &settings)?);
    match (failed, got.notice) {
        (Some(failed), Some(notice)) => Err(Fail::Refused(format!("{failed} {notice}"))),
        (Some(why), None) | (None, Some(why)) => Err(Fail::Refused(why)),
        (None, None) => Ok(()),
    }
}

/// `text`, ending in a full stop.
fn with_stop(text: &str) -> String {
    let text = text.trim();
    if text.ends_with(['.', '!', '?']) {
        text.to_string()
    } else {
        format!("{text}.")
    }
}

fn check_listing(repo: &str, id: Option<&str>, platforms: Option<&[String]>) -> Done {
    if !core_listing::valid_repo(repo) {
        return Err(Fail::Usage(format!("{repo:?} is not a GitHub owner/name")));
    }
    match listing::check_listing(repo, id, platforms) {
        Ok(passed) => {
            println!(
                "{repo}: listing checks passed for {} {}.",
                passed.id, passed.version
            );
            for (hash, url) in &passed.companions {
                println!("companion: {hash} {url}");
            }
            Ok(())
        }
        Err(problems) => {
            for problem in problems {
                println!("{problem}");
            }
            Err(Fail::Printed)
        }
    }
}

fn force(state: &StateDir, exe: Option<&Path>, id: &str) -> Done {
    check_id(id)?;
    let mut settings = Settings::load(state).map_err(refused)?;
    let fp = need_fingerprint(exe, &settings)?;
    settings.detect_version(state, &fp);
    let Some(version) = settings.version_for(&fp).map(str::to_string) else {
        return Err(refused(
            "Wonderdraft's version is unknown for this install, so there is no version to \
             force for. Start Wonderdraft to detect its version, or run `cartouche set-version V`.",
        ));
    };
    need_mod_folder(state, id)?;
    allow_on(state, &mut settings, id)?;
    settings.forced.insert(id.to_string(), version.clone());
    settings.enabled.insert(id.to_string(), true);
    settings.save(state).map_err(refused)?;
    println!(
        "{id} is on and forced for Wonderdraft {version} only; it stops when the version \
         changes. The log and status say `forced`."
    );
    println!("{}", replan_after_change(state, exe, &settings)?);
    Ok(())
}

fn status_name(status: &RowStatus) -> String {
    match status {
        RowStatus::Planned => "Planned".into(),
        RowStatus::Forced => "Forced".into(),
        RowStatus::Off => "Off".into(),
        RowStatus::Unsupported { version } => format!("Unsupported ({version})"),
        RowStatus::UnknownVersion => "UnknownVersion".into(),
        RowStatus::Broken => "Broken".into(),
        RowStatus::Blocked { reason } => format!("Blocked ({reason})"),
    }
}

/// A fingerprint no install has: rows for an unknown executable come out
/// as if the version were unknown, which it is.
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

/// Plain text; never refuses (exit 0).
fn status(dir: &Path, state: &StateDir, exe: Option<&Path>) {
    println!("state folder: {}", state.root().display());
    let target = install::describe_target(dir);
    match &target {
        Ok(target) => print_target(target),
        Err(e) => {
            println!("target: none");
            println!("  {e}");
        }
    }

    let folder = install::override_dir(dir, state);
    if folder != dir {
        println!("override.cfg folder: {}", folder.display());
    }
    match install::read_override(&folder) {
        Ok(OverrideState::Absent) => println!("override.cfg: absent"),
        Ok(OverrideState::Ours) => println!("override.cfg: ours"),
        Ok(OverrideState::Foreign { head }) => {
            println!("override.cfg: foreign");
            println!("  this loader didn't write it; install refuses. Its first lines:");
            for line in head.lines() {
                println!("    {line}");
            }
        }
        Err(e) => println!("override.cfg: cannot read it ({e})"),
    }

    let mut settings = match Settings::load(state) {
        Ok(settings) => settings,
        Err(e) => {
            println!("settings: {e}");
            Settings::default()
        }
    };
    let last = last_run::read(state);
    let exe = known_exe(exe, &settings).or_else(|| match &target {
        Ok(target) => target.exe().map(Path::to_path_buf),
        _ => None,
    });
    let fp = match &exe {
        None => {
            println!("version: unknown");
            println!("  no Wonderdraft executable is known; pass --exe PATH");
            None
        }
        Some(exe) => match fingerprint::of(exe) {
            Err(e) => {
                println!("version: unknown");
                println!("  cannot read {}: {e}", exe.display());
                None
            }
            Ok(fp) => {
                settings.detect_version(state, &fp);
                match settings.version_for(&fp) {
                    Some(v) => println!("version: {v}"),
                    None => {
                        println!("version: unknown");
                        println!("  Start Wonderdraft to detect its version, then run `cartouche plan` (or `cartouche set-version V` with the version in its Help box).");
                    }
                }
                Some(fp)
            }
        },
    };

    println!("mods:");
    let current = fp.unwrap_or_else(no_fingerprint);
    match plan::scan(state, &settings, &current) {
        Ok(rows) if rows.is_empty() => println!("  (none)"),
        Ok(rows) => rows.iter().for_each(print_row),
        Err(e) => println!("  cannot read the mods folder: {e}"),
    }

    match last {
        Some(last) => {
            println!("last run: {} (Unix time)", last.time);
            println!(
                "  plan matched: {}",
                if last.plan_matched { "yes" } else { "no" }
            );
            if last.mods.is_empty() {
                println!("  no mods started");
            }
            for m in &last.mods {
                println!("  {}: {}", m.id, m.outcome);
                if !m.detail.is_empty() {
                    println!("    {}", m.detail);
                }
            }
        }
        None if state.last_run().exists() => {
            println!("last run: last_run.json could not be read");
        }
        None => println!("last run: none yet"),
    }
}

fn print_row(row: &ModRow) {
    let version = row
        .manifest
        .as_ref()
        .map(|m| m.version.as_str())
        .unwrap_or("-");
    println!("  {}  {}  {}", row.id, version, status_name(&row.status));
    if let Some(problem) = &row.problem {
        println!("    problem: {problem}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const MANIFEST: &str = r#"{"id": "good", "name": "Good", "version": "0.1.0",
  "entry": "main.gd", "supported_wonderdraft": ["1.1.8.2"]}"#;

    /// A state folder with mod `good` (on) and its saved data.
    fn state() -> (tempfile::TempDir, StateDir) {
        let tmp = tempfile::tempdir().unwrap();
        let state = StateDir::at(tmp.path().join("state"));
        let mod_dir = state.mods().join("good");
        fs::create_dir_all(&mod_dir).unwrap();
        fs::write(mod_dir.join("mod.json"), MANIFEST).unwrap();
        fs::write(mod_dir.join("main.gd"), "extends Node\n").unwrap();
        fs::create_dir_all(state.data().join("good")).unwrap();
        let mut settings = Settings::default();
        settings.enabled.insert("good".into(), true);
        settings.save(&state).unwrap();
        (tmp, state)
    }

    fn closed() -> bool {
        false
    }

    fn open() -> bool {
        true
    }

    // The running check is passed in, so these do not depend on whether
    // Wonderdraft happens to be open on the machine running the tests.

    #[test]
    fn remove_permanent_takes_the_mod_out_and_keeps_its_data() {
        let (_tmp, state) = state();
        let mut out = Vec::new();
        assert!(remove_with(&state, None, "good", false, true, &closed, &mut out).is_ok());
        let said = String::from_utf8(out).unwrap();
        assert!(said.contains("Removed Good (good): deleted."), "{said}");
        assert!(said.contains("saved data stays"), "{said}");
        assert!(!state.mods().join("good").exists());
        assert!(state.data().join("good").is_dir());
        assert_eq!(Settings::load(&state).unwrap().enabled.get("good"), None);
        // Gone now: refused.
        let again = remove_with(&state, None, "good", false, true, &closed, &mut Vec::new());
        assert!(matches!(again, Err(Fail::Refused(_))));
    }

    #[test]
    fn remove_permanent_with_data_removes_both() {
        let (_tmp, state) = state();
        let mut out = Vec::new();
        assert!(remove_with(&state, None, "good", true, true, &closed, &mut out).is_ok());
        assert!(String::from_utf8(out)
            .unwrap()
            .contains("saved data was removed too"));
        assert!(!state.mods().join("good").exists());
        assert!(!state.data().join("good").exists());
    }

    #[test]
    fn remove_refuses_while_wonderdraft_runs_and_changes_nothing() {
        let (_tmp, state) = state();
        let got = remove_with(&state, None, "good", true, true, &open, &mut Vec::new());
        match got {
            Err(Fail::Refused(why)) => assert_eq!(why, "Close Wonderdraft before removing a mod."),
            _ => panic!("expected the running refusal"),
        }
        assert!(state.mods().join("good").is_dir());
        assert!(state.data().join("good").is_dir());
        assert_eq!(
            Settings::load(&state).unwrap().enabled.get("good"),
            Some(&true)
        );
    }
}

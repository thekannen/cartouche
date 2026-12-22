//! The mod manager window (spec §10). Unofficial; not made or supported by
//! Megasploot.
//!
//! Package downloads run in Rust. The webview has no HTTP or shell plugin.

// No console window behind the manager in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod elevate;
mod listing;
mod packages;

use commands::{Answer, Ctx};
use std::sync::Mutex;
use tauri::{Manager, State};

type Shared<'a> = State<'a, Mutex<Ctx>>;

/// Runs one command with the context locked, so two clicks never interleave.
fn with<T>(ctx: Shared<'_>, f: impl FnOnce(&Ctx) -> Result<T, String>) -> Result<T, String> {
    let ctx = ctx
        .lock()
        .map_err(|_| "The manager hit an internal error; restart it.".to_string())?;
    f(&ctx)
}

#[tauri::command(async)]
fn overview(ctx: Shared<'_>) -> Answer {
    with(ctx, commands::overview)
}

/// Returns once the list refresh at start is over, so the window can redraw
/// from it. An event could be sent before the window listens. It waits on the
/// blocking pool: other commands need the async workers meanwhile.
#[tauri::command]
async fn wait_start_list(refresh: State<'_, listing::StartRefresh>) -> Result<(), String> {
    let refresh = refresh.inner().clone();
    tauri::async_runtime::spawn_blocking(move || refresh.wait(listing::START_WAIT))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command(async)]
fn set_install_dir(ctx: Shared<'_>, path: String) -> Answer {
    with(ctx, |c| commands::set_install_dir(c, &path))
}

#[tauri::command(async)]
fn set_version(ctx: Shared<'_>, version: String) -> Answer {
    with(ctx, |c| commands::set_version(c, &version))
}

#[tauri::command(async)]
fn set_enabled(ctx: Shared<'_>, id: String, on: bool) -> Answer {
    with(ctx, |c| commands::set_enabled(c, &id, on))
}

#[tauri::command(async)]
fn force(ctx: Shared<'_>, id: String) -> Answer {
    with(ctx, |c| commands::force(c, &id))
}

#[tauri::command(async)]
fn unforce(ctx: Shared<'_>, id: String) -> Answer {
    with(ctx, |c| commands::unforce(c, &id))
}

#[tauri::command(async)]
fn install(ctx: Shared<'_>) -> Answer {
    with(ctx, commands::install)
}

#[tauri::command(async)]
fn uninstall(ctx: Shared<'_>) -> Answer {
    with(ctx, commands::uninstall)
}

#[tauri::command(async)]
fn open_log(ctx: Shared<'_>) -> Answer {
    with(ctx, commands::open_log)
}

#[tauri::command(async)]
fn start_wonderdraft(ctx: Shared<'_>) -> Answer {
    with(ctx, commands::start_wonderdraft)
}

#[tauri::command(async)]
fn open_mods_folder(ctx: Shared<'_>) -> Answer {
    with(ctx, commands::open_mods_folder)
}

#[tauri::command(async)]
fn open_link(ctx: Shared<'_>, key: String) -> Result<(), String> {
    with(ctx, |c| commands::open_link(c, &key))
}

type PendingMod<'a> = State<'a, Mutex<packages::Pending<packages::Staged>>>;

/// Downloads run on a thread of their own (never reqwest's blocking client on
/// a tokio worker) and without the `pending` lock, so Cancel never waits.
#[tauri::command(async)]
fn prepare_mod(
    ctx: Shared<'_>,
    pending: PendingMod<'_>,
    source: packages::Source,
) -> Result<packages::Preview, String> {
    let state = ctx.lock().map_err(|e| e.to_string())?.state.clone();
    packages::fetch_into(&pending, || packages::prepare_detached(state, source))
}

/// Stages an update from the mod's recorded source, as `prepare_mod` does,
/// refusing a package for another mod id.
#[tauri::command(async)]
fn prepare_update(
    ctx: Shared<'_>,
    pending: PendingMod<'_>,
    id: String,
) -> Result<packages::Preview, String> {
    let (state, source) = with(ctx, |c| {
        Ok((c.state.clone(), commands::update_source(c, &id)?))
    })?;
    packages::fetch_into(&pending, || {
        packages::prepare_update_detached(state, source, id)
    })
}

/// The state folder and list address, read without keeping the context.
fn list_place(
    ctx: &Shared<'_>,
) -> Result<(cartouche_core::state::StateDir, listing::ListBase), String> {
    let ctx = ctx
        .lock()
        .map_err(|_| "The manager hit an internal error; restart it.".to_string())?;
    Ok((ctx.state.clone(), ctx.list_base.clone()))
}

/// Refreshes the community list (network, without the context held), then
/// replans and lists the entries.
#[tauri::command(async)]
fn browse(ctx: Shared<'_>) -> Result<commands::BrowseView, String> {
    let (state, base) = list_place(&ctx)?;
    let refreshed = listing::refresh(&state, &base);
    with(ctx, |c| commands::browse_with(c, refreshed))
}

/// Is a newer Cartouche released? Reads `latest.json` without the context held.
#[tauri::command(async)]
fn check_app_update(ctx: Shared<'_>) -> Result<commands::AppUpdate, String> {
    let (base, can) = with(ctx, |c| {
        Ok((c.update_base.clone(), commands::update_target(c).is_ok()))
    })?;
    commands::app_update(&base, can)
}

/// Update now, first step: downloads and checks the release (network,
/// without the context held). Returns its version.
#[tauri::command(async)]
fn download_app_update(ctx: Shared<'_>, version: String) -> Result<String, String> {
    let (base, dest) = with(ctx.clone(), commands::begin_app_update)?;
    let got = commands::download_detached(base, version, dest);
    with(ctx, |c| commands::finish_app_update(c, got))
}

/// Update now, second step: applies the download (UAC when the folder needs
/// it), starts the new manager, which waits for this one, and exits.
#[tauri::command(async)]
fn apply_app_update(app: tauri::AppHandle, ctx: Shared<'_>) -> Result<(), String> {
    let manager = with(ctx, commands::apply_app_update)?;
    restart(&manager).map_err(commands::restart_failed)?;
    app.exit(0);
    Ok(())
}

/// Starts `manager --wait-for <this process>`, with no console window. A
/// macOS app (`….app`) is started with `open -n`, so macOS launches it as an
/// app.
fn restart(manager: &std::path::Path) -> std::io::Result<()> {
    let pid = std::process::id().to_string();
    if manager.extension().is_some_and(|e| e == "app") {
        return std::process::Command::new("/usr/bin/open")
            .arg("-n")
            .arg(manager)
            .args(["--args", "--wait-for", &pid])
            .status()
            .and_then(|status| {
                status
                    .success()
                    .then_some(())
                    .ok_or_else(|| std::io::Error::other(format!("open exited with {status}")))
            });
    }
    let mut command = std::process::Command::new(manager);
    command.args(["--wait-for", &pid]);
    if let Some(dir) = manager.parent() {
        command.current_dir(dir);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command.spawn().map(|_| ())
}

/// Waits up to 30 s for process `pid` to exit (the manager being replaced);
/// if it can't be waited on, carries on.
#[cfg(windows)]
fn wait_for_exit(pid: u32) {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE,
    };
    // SAFETY: the handle is checked for null and closed after the wait.
    unsafe {
        let process = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
        if process.is_null() {
            return;
        }
        WaitForSingleObject(process, 30_000);
        CloseHandle(process);
    }
}

/// Waits up to 30 s for process `pid` to exit (the manager being replaced),
/// asking `ps` every 100 ms; if it can't ask, carries on. A zombie counts
/// as gone: a manager Wonderdraft started is never reaped while Wonderdraft
/// runs, yet it has exited and let go of the single-instance lock.
#[cfg(not(windows))]
fn wait_for_exit(pid: u32) {
    let pid = pid.to_string();
    for _ in 0..300 {
        let alive = std::process::Command::new("/bin/ps")
            .args(["-o", "stat=", "-p", &pid])
            .stderr(std::process::Stdio::null())
            .output()
            .is_ok_and(|out| still_running(out.status.success(), &out.stdout));
        if !alive {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

/// From `ps -o stat= -p <pid>`: listed and not a zombie (`Z`).
#[cfg(not(windows))]
fn still_running(listed: bool, stat: &[u8]) -> bool {
    let stat = String::from_utf8_lossy(stat);
    let stat = stat.trim();
    listed && !stat.is_empty() && !stat.starts_with('Z')
}

#[tauri::command(async)]
fn open_release(ctx: Shared<'_>, version: String) -> Result<(), String> {
    with(ctx, |c| commands::open_release(c, &version))
}

#[tauri::command(async)]
fn browse_details(ctx: Shared<'_>, repo: String) -> Result<packages::ReleaseInfo, String> {
    let latest = with(ctx, |c| Ok(c.latest.clone()))?;
    commands::browse_details(&*latest, &repo)
}

#[tauri::command(async)]
fn check_updates(ctx: Shared<'_>) -> Result<Vec<commands::UpdateInfo>, String> {
    let (candidates, latest) = with(ctx, |c| {
        Ok((commands::update_candidates(c)?, c.latest.clone()))
    })?;
    Ok(commands::offers(candidates, &*latest))
}

#[tauri::command(async)]
fn accept_notice(ctx: Shared<'_>) -> Answer {
    with(ctx, commands::accept_notice)
}

#[tauri::command(async)]
fn open_repo(ctx: Shared<'_>, repo: String) -> Result<(), String> {
    with(ctx, |c| commands::open_repo(c, &repo))
}

#[tauri::command(async)]
fn open_docs(ctx: Shared<'_>, url: String) -> Result<(), String> {
    with(ctx, |c| commands::open_docs(c, &url))
}

#[tauri::command(async)]
fn remove_mod(ctx: Shared<'_>, id: String, with_data: bool) -> Answer {
    with(ctx, |c| commands::remove_mod(c, &id, with_data))
}

#[tauri::command(async)]
fn discard_mod(pending: PendingMod<'_>) -> Result<(), String> {
    pending.lock().map_err(|e| e.to_string())?.discard();
    Ok(())
}

/// Installs the staged mod; then, when the owner ticked its companion
/// (`with_companion`, absent = no), downloads it without the context held
/// and puts it in its folder. A companion problem never undoes the mod.
#[tauri::command(async)]
fn install_mod(
    ctx: Shared<'_>,
    pending: PendingMod<'_>,
    with_companion: Option<bool>,
) -> Result<commands::InstallAnswer, String> {
    let staged = pending
        .lock()
        .map_err(|e| e.to_string())?
        .take()
        .ok_or_else(|| "Choose a mod package first.".to_string())?;
    let installed = with(ctx.clone(), |c| {
        commands::install_mod(c, staged, with_companion.unwrap_or(false))
    })?;
    let fetched = installed
        .job
        .clone()
        .map(packages::fetch_companion_detached);
    with(ctx, |c| Ok(commands::finish_install(c, installed, fetched)))
}

/// Opens a mod's companion folder in Explorer (a folder only, never a file).
#[tauri::command(async)]
fn open_companion_folder(ctx: Shared<'_>, id: String) -> Result<(), String> {
    with(ctx, |c| commands::open_companion_folder(c, &id))
}

type DeveloperAnswer = Result<commands::DeveloperOverview, String>;

#[tauri::command(async)]
fn developer_overview(ctx: Shared<'_>) -> DeveloperAnswer {
    with(ctx, commands::developer_overview)
}

#[tauri::command(async)]
fn set_developer_options(
    ctx: Shared<'_>,
    project: Option<std::path::PathBuf>,
    map: Option<std::path::PathBuf>,
    include_other_mods: bool,
) -> DeveloperAnswer {
    with(ctx, |c| {
        commands::set_developer_options(c, project, map, include_other_mods)
    })
}

#[tauri::command(async)]
fn run_developer(ctx: Shared<'_>) -> DeveloperAnswer {
    with(ctx, commands::run_developer)
}

#[tauri::command(async)]
fn open_developer_logs(ctx: Shared<'_>) -> Result<(), String> {
    with(ctx, commands::open_developer_logs)
}

fn main() {
    // Restarted by an update: the old manager must be gone first, or the
    // single-instance plugin hands over to it.
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(pid) = commands::wait_for_pid(&args) {
        wait_for_exit(pid);
    }
    let ctx = match Ctx::from_env() {
        Ok(ctx) => ctx,
        Err(why) => {
            eprintln!("cartouche-manager: {why}");
            std::process::exit(1);
        }
    };
    let state = ctx.state.clone();
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .setup(move |app| {
            // Here, not before the builder: the single-instance plugin has
            // already sent a second launch away, so only the surviving
            // manager touches its folder and the downloaded update, and no
            // command has run yet.
            let shared: Shared<'_> = app.state();
            if let Err(error) = with(shared, |c| {
                commands::recover_at_start(c);
                Ok(())
            }) {
                eprintln!("cartouche-manager: could not check for an interrupted update: {error}");
            }
            if let Err(error) = std::env::current_exe().and_then(|exe| state.register_manager(&exe))
            {
                eprintln!(
                    "cartouche-manager: could not register the Wonderdraft menu launcher: {error}"
                );
            }
            // Refresh the community list at start, off the window's thread and
            // without the context held, then replan so blocked mods drop out.
            let handle = app.handle().clone();
            // Dropped when the thread ends, however it ends.
            let refreshing = app.state::<listing::StartRefresh>().begin();
            let spawned = std::thread::Builder::new()
                .name("cartouche-start-list".into())
                .spawn(move || {
                    let _refreshing = refreshing;
                    let shared: Shared<'_> = handle.state();
                    let Ok((state, base)) = list_place(&shared) else {
                        return;
                    };
                    listing::refresh(&state, &base);
                    if let Err(error) = with(shared, commands::replan_now) {
                        eprintln!(
                            "cartouche-manager: could not replan after the list refresh: {error}"
                        );
                    }
                });
            if let Err(error) = spawned {
                eprintln!("cartouche-manager: could not refresh the community list: {error}");
            }
            Ok(())
        })
        .plugin(tauri_plugin_dialog::init())
        .manage(Mutex::new(ctx))
        .manage(listing::StartRefresh::default())
        .manage(Mutex::new(packages::Pending::<packages::Staged>::default()))
        .invoke_handler(tauri::generate_handler![
            overview,
            wait_start_list,
            set_install_dir,
            set_version,
            set_enabled,
            force,
            unforce,
            install,
            uninstall,
            open_log,
            prepare_mod,
            discard_mod,
            install_mod,
            developer_overview,
            set_developer_options,
            run_developer,
            open_developer_logs,
            open_mods_folder,
            start_wonderdraft,
            open_link,
            prepare_update,
            browse,
            browse_details,
            check_updates,
            check_app_update,
            open_release,
            download_app_update,
            apply_app_update,
            accept_notice,
            open_repo,
            open_docs,
            remove_mod,
            open_companion_folder
        ])
        .run(tauri::generate_context!())
        .expect("error while running the mod manager");
}

#[cfg(all(test, not(windows)))]
mod tests {
    use super::*;

    #[test]
    fn a_zombie_has_exited() {
        assert!(still_running(true, b"S+\n"));
        assert!(still_running(true, b"R"));
        assert!(!still_running(true, b"Z+\n"));
        assert!(!still_running(true, b""));
        assert!(!still_running(false, b""));
    }

    #[test]
    fn waiting_ends_when_the_process_exits() {
        let mut child = std::process::Command::new("/bin/sleep")
            .arg("0.3")
            .spawn()
            .unwrap();
        let pid = child.id();
        // Reaped on another thread, as a real parent would; an unreaped
        // child would stay a zombie, which also counts as gone.
        let reaper = std::thread::spawn(move || child.wait());
        let started = std::time::Instant::now();
        wait_for_exit(pid);
        assert!(started.elapsed() < std::time::Duration::from_secs(5));
        reaper.join().unwrap().unwrap();
    }
}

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
    let base = with(ctx, |c| Ok(c.update_base.clone()))?;
    commands::app_update(&base)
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

#[tauri::command(async)]
fn install_mod(ctx: Shared<'_>, pending: PendingMod<'_>) -> Answer {
    let staged = pending
        .lock()
        .map_err(|e| e.to_string())?
        .take()
        .ok_or_else(|| "Choose a mod package first.".to_string())?;
    with(ctx, |ctx| commands::install_mod(ctx, staged))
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
            if let Err(error) = std::env::current_exe().and_then(|exe| state.register_manager(&exe))
            {
                eprintln!(
                    "cartouche-manager: could not register the Wonderdraft menu launcher: {error}"
                );
            }
            // Refresh the community list at start, off the window's thread and
            // without the context held, then replan so blocked mods drop out.
            let handle = app.handle().clone();
            let spawned = std::thread::Builder::new()
                .name("cartouche-start-list".into())
                .spawn(move || {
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
        .manage(Mutex::new(packages::Pending::<packages::Staged>::default()))
        .invoke_handler(tauri::generate_handler![
            overview,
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
            open_link,
            prepare_update,
            browse,
            browse_details,
            check_updates,
            check_app_update,
            open_release,
            accept_notice,
            open_repo,
            open_docs,
            remove_mod
        ])
        .run(tauri::generate_context!())
        .expect("error while running the mod manager");
}

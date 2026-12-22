//! `cartouche` run as a process on temporary folders: a settings change never
//! leaves a plan.json that still starts a mod the owner switched off.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const MANIFEST: &str = r#"{"id": "good", "name": "Good", "version": "0.1.0",
  "entry": "main.gd", "supported_wonderdraft": ["1.1.8.2"]}"#;

fn cartouche(state: &Path, args: &[&str]) -> Output {
    cartouche_with(state, args, &[])
}

/// `cartouche` with these environment variables set (and no others of ours).
fn cartouche_with(state: &Path, args: &[&str], env: &[(&str, &Path)]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_cartouche"));
    command
        .arg("--state-dir")
        .arg(state)
        .args(args)
        .env_remove("CARTOUCHE_STATE_DIR")
        .env_remove("CARTOUCHE_LIST_URL")
        .env_remove("CARTOUCHE_CHECK_OFFLINE_DIR");
    for (key, value) in env {
        command.env(key, value);
    }
    command.output().unwrap()
}

fn ok(out: &Output) {
    assert!(
        out.status.success(),
        "exit {:?}\nstdout: {}\nstderr: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

/// A state folder with mod `good`, and a fake executable (a plain file).
fn setup() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let state = tmp.path().join("state");
    let mod_dir = state.join("mods").join("good");
    fs::create_dir_all(&mod_dir).unwrap();
    fs::write(mod_dir.join("mod.json"), MANIFEST).unwrap();
    fs::write(mod_dir.join("main.gd"), "extends Node\n").unwrap();
    let exe = tmp.path().join("Wonderdraft.exe");
    fs::write(&exe, b"fake").unwrap();
    (tmp, state, exe)
}

fn plan(state: &Path) -> serde_json::Value {
    serde_json::from_slice(&fs::read(state.join("plan.json")).unwrap()).unwrap()
}

fn plan_ids(state: &Path) -> Vec<String> {
    plan(state)["mods"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["id"].as_str().unwrap().to_string())
        .collect()
}

fn report_version(state: &Path, exe: &Path, version: &str) {
    let fingerprint = cartouche_core::fingerprint::of(exe).unwrap();
    fs::write(
        state.join("last_run.json"),
        serde_json::to_vec(&serde_json::json!({
            "format": 1, "time": 5, "plan_matched": false,
            "fingerprint": fingerprint,
            "version_setting": {"key": "global.VERSION", "value": version},
        }))
        .unwrap(),
    )
    .unwrap();
}

/// `good` planned for the fake exe.
fn planned(state: &Path, exe: &Path) {
    report_version(state, exe, "1.1.8.2");
    let exe = exe.to_str().unwrap();
    ok(&cartouche(state, &["--exe", exe, "enable", "good"]));
    assert_eq!(plan_ids(state), ["good"]);
}

/// The empty plan written when no fingerprint can be taken: no mods, and a
/// fingerprint no real file has (sizes -2), so the loader starts nothing.
fn assert_never_matching(state: &Path) {
    let plan = plan(state);
    assert_eq!(plan["format"], 1);
    assert!(plan["mods"].as_array().unwrap().is_empty(), "{plan}");
    assert_eq!(plan["fingerprint"]["exe"]["size"], -2, "{plan}");
    assert_eq!(plan["fingerprint"]["pck"]["size"], -2, "{plan}");
}

fn enabled(state: &Path, id: &str) -> Option<bool> {
    let s: serde_json::Value =
        serde_json::from_slice(&fs::read(state.join("settings.json")).unwrap()).unwrap();
    s["enabled"][id].as_bool()
}

#[test]
fn disable_with_no_exe_known_empties_the_plan() {
    let (_t, state, exe) = setup();
    planned(&state, &exe);
    // No --exe and none stored (only install stores one).
    let out = cartouche(&state, &["disable", "good"]);
    ok(&out);
    assert_eq!(enabled(&state, "good"), Some(false));
    assert_never_matching(&state);
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(said.contains("plan.json"), "{said}");
}

#[test]
fn disable_with_unreadable_exe_empties_the_plan() {
    let (t, state, exe) = setup();
    // install stores the exe (a Godot project target, as in the fixture).
    let project = t.path().join("project");
    fs::create_dir(&project).unwrap();
    fs::write(project.join("project.godot"), b"").unwrap();
    ok(&cartouche(
        &state,
        &[
            "--exe",
            exe.to_str().unwrap(),
            "install",
            project.to_str().unwrap(),
        ],
    ));
    report_version(&state, &exe, "1.1.8.2");
    ok(&cartouche(&state, &["enable", "good"]));
    assert_eq!(plan_ids(&state), ["good"]);
    // The stored exe moves away.
    fs::remove_file(&exe).unwrap();
    let out = cartouche(&state, &["disable", "good"]);
    ok(&out);
    assert_eq!(enabled(&state, "good"), Some(false));
    assert_never_matching(&state);
}

#[test]
fn enable_with_exe_still_plans() {
    let (_t, state, exe) = setup();
    planned(&state, &exe);
    ok(&cartouche(
        &state,
        &["--exe", exe.to_str().unwrap(), "disable", "good"],
    ));
    assert!(plan_ids(&state).is_empty());
    assert_eq!(plan(&state)["fingerprint"]["exe"]["size"], 4);
}

#[test]
fn disable_that_cannot_plan_empties_the_plan() {
    let (t, state, exe) = setup();
    planned(&state, &exe);
    // The mods folder becomes unreadable as a folder: plan::build fails
    // after settings.json is saved.
    fs::rename(state.join("mods"), t.path().join("mods-away")).unwrap();
    fs::write(state.join("mods"), b"not a folder").unwrap();
    let out = cartouche(&state, &["--exe", exe.to_str().unwrap(), "disable", "good"]);
    ok(&out);
    let s: serde_json::Value =
        serde_json::from_slice(&fs::read(state.join("settings.json")).unwrap()).unwrap();
    assert_eq!(s["enabled"]["good"], false);
    assert_never_matching(&state);
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(said.contains("plan.json"), "{said}");
}

/// `--help` introduces the project as the spec does (§3).
#[test]
fn help_introduces_cartouche() {
    let state = tempfile::tempdir().unwrap();
    let out = cartouche(state.path(), &["--help"]);
    ok(&out);
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("Cartouche: a free, unofficial mod manager for Wonderdraft"),
        "{text}"
    );
}

#[test]
fn validate_refuses_bundled_wonderdraft_and_accepts_a_mod_with_its_own_art() {
    let (_tmp, state, _exe) = setup();
    let package = state.join("mods").join("good");
    let assets = package.join("assets");
    fs::create_dir(&assets).unwrap();
    fs::write(assets.join("my-art.png"), b"fixture art").unwrap();

    let args = ["validate", package.to_str().unwrap()];
    ok(&cartouche(&state, &args));
    assert!(!state.join("settings.json").exists());
    assert!(!state.join("plan.json").exists());

    fs::write(
        assets.join("WONDERDRAFT.PCK"),
        b"fixture, no Wonderdraft data",
    )
    .unwrap();
    let out = cartouche(&state, &args);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("Wonderdraft installation file"));
}

#[test]
fn set_version_names_the_current_install_when_detection_found_nothing() {
    let (_t, state, exe) = setup();
    let exe = exe.to_str().unwrap();
    ok(&cartouche(&state, &["--exe", exe, "enable", "good"]));
    assert!(plan_ids(&state).is_empty(), "no version known yet");
    let out = cartouche(&state, &["--exe", exe, "set-version", "1.1.8.2"]);
    ok(&out);
    assert!(String::from_utf8_lossy(&out.stdout).contains("Wonderdraft 1.1.8.2"));
    assert_eq!(plan_ids(&state), ["good"]);
    let s: serde_json::Value =
        serde_json::from_slice(&fs::read(state.join("settings.json")).unwrap()).unwrap();
    let fingerprint = cartouche_core::fingerprint::of(Path::new(exe)).unwrap();
    assert_eq!(s["versions"].as_array().unwrap().len(), 1);
    assert_eq!(s["versions"][0]["version"], "1.1.8.2");
    assert_eq!(
        s["versions"][0]["fingerprint"],
        serde_json::to_value(&fingerprint).unwrap()
    );
    // An empty name is a usage error.
    let out = cartouche(&state, &["--exe", exe, "set-version", " "]);
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn set_version_refuses_to_rename_a_detected_version() {
    let (_t, state, exe) = setup();
    planned(&state, &exe);
    let exe = exe.to_str().unwrap();
    let before = fs::read(state.join("settings.json")).unwrap();
    let out = cartouche(&state, &["--exe", exe, "set-version", "1.2.0"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty(), "it claims no change");
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(
        said.contains("1.1.8.2") && said.contains("Nothing was changed"),
        "{said}"
    );
    assert_eq!(fs::read(state.join("settings.json")).unwrap(), before);
    assert_eq!(plan_ids(&state), ["good"]);
    // Naming it what was detected is no contradiction.
    ok(&cartouche(
        &state,
        &["--exe", exe, "set-version", "1.1.8.2"],
    ));
}

#[test]
fn set_version_that_cannot_plan_empties_the_plan() {
    let (t, state, exe) = setup();
    planned(&state, &exe);
    fs::remove_file(state.join("last_run.json")).unwrap();
    fs::rename(state.join("mods"), t.path().join("mods-away")).unwrap();
    fs::write(state.join("mods"), b"not a folder").unwrap();
    let out = cartouche(
        &state,
        &["--exe", exe.to_str().unwrap(), "set-version", "1.1.9.0"],
    );
    ok(&out);
    let s: serde_json::Value =
        serde_json::from_slice(&fs::read(state.join("settings.json")).unwrap()).unwrap();
    assert_eq!(s["versions"][0]["version"], "1.1.9.0");
    assert_never_matching(&state);
}

#[test]
fn validate_checks_a_git_checkout_with_any_folder_name() {
    let (tmp, state, _exe) = setup();
    let checkout = tmp.path().join("good-main");
    fs::create_dir(&checkout).unwrap();
    fs::write(checkout.join("mod.json"), MANIFEST).unwrap();
    fs::write(checkout.join("main.gd"), "extends Node\n").unwrap();
    // A normal checkout: Git metadata past the 5000-file cap, a pack file
    // named like a Wonderdraft file, other VCS folders.
    let objects = checkout.join(".git").join("objects");
    fs::create_dir_all(&objects).unwrap();
    for i in 0..5100 {
        fs::write(objects.join(format!("{i:05}")), b"x").unwrap();
    }
    fs::write(checkout.join(".git").join("Wonderdraft.pck"), b"fixture").unwrap();
    fs::create_dir(checkout.join(".hg")).unwrap();
    fs::write(checkout.join(".hg").join("store"), b"x").unwrap();

    let out = cartouche(&state, &["validate", checkout.to_str().unwrap()]);
    ok(&out);
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(said.contains("good 0.1.0: package checks passed"), "{said}");
    assert!(
        said.contains("folder") && said.contains("good-main"),
        "{said}"
    );
    assert!(!said.contains("  "), "no run of spaces in the note: {said}");

    // The digest is that of the same files without the VCS metadata.
    let clean = tmp.path().join("good");
    fs::create_dir(&clean).unwrap();
    fs::write(clean.join("mod.json"), MANIFEST).unwrap();
    fs::write(clean.join("main.gd"), "extends Node\n").unwrap();
    let digest = cartouche_core::hash::mod_hash(&clean).unwrap();
    assert!(said.contains(&digest), "{said}");

    // The manifest is checked first: a broken one is reported as such.
    fs::write(checkout.join("mod.json"), "{ nope").unwrap();
    let out = cartouche(&state, &["validate", checkout.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(said.contains("mod.json"), "{said}");
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

const NOTICE_START: &str = "Mods are made by other people";

#[test]
fn refresh_list_then_plan_excludes_blocked() {
    let (t, state, exe) = setup();
    planned(&state, &exe);
    let exe = exe.to_str().unwrap();
    let list = t.path().join("list");
    fs::create_dir(&list).unwrap();
    fs::write(
        list.join("mods.json"),
        r#"{"format":1,"mods":[{"app":"wonderdraft","id":"other","name":"Other",
        "author":"x","description":"d","repo":"x/other","listed":"2026-12-10"}]}"#,
    )
    .unwrap();
    // `good` was installed by hand (no recorded source): its id alone doesn't
    // block it, so the entry lists its files, as `cartouche validate` prints
    // them (spec §12.3).
    let out = cartouche(
        &state,
        &[
            "validate",
            state.join("mods").join("good").to_str().unwrap(),
        ],
    );
    ok(&out);
    let said = stdout(&out);
    let files = said
        .split_once("(sha256:")
        .and_then(|(_, rest)| rest.split_once(')'))
        .map(|(hex, _)| format!("sha256:{hex}"))
        .unwrap_or_else(|| panic!("no hash in {said}"));
    let env = [("CARTOUCHE_LIST_URL", list.as_path())];
    fs::write(
        list.join("blocked.json"),
        r#"{"format":1,"blocked":[{"app":"wonderdraft","id":"good","repo":"*",
        "versions":"*","reason":"Sent map files away.","date":"2026-12-20"}]}"#,
    )
    .unwrap();
    ok(&cartouche_with(
        &state,
        &["--exe", exe, "refresh-list"],
        &env,
    ));
    assert_eq!(plan_ids(&state), ["good"], "not blocked by id alone");
    assert_eq!(enabled(&state, "good"), Some(true));

    fs::write(
        list.join("blocked.json"),
        format!(
            r#"{{"format":1,"blocked":[{{"app":"wonderdraft","id":"good","repo":"*",
            "versions":"*","hashes":["{files}"],"reason":"Sent map files away.",
            "date":"2026-12-20"}}]}}"#
        ),
    )
    .unwrap();

    let out = cartouche_with(&state, &["--exe", exe, "refresh-list"], &env);
    ok(&out);
    let said = stdout(&out);
    assert!(said.contains("1 mod"), "{said}");
    assert!(said.contains("1 blocked"), "{said}");
    assert!(
        said.contains("Good") && said.contains("Sent map files away."),
        "{said}"
    );
    assert!(plan_ids(&state).is_empty());
    assert_eq!(enabled(&state, "good"), Some(false));
    assert!(state.join("list-cache.json").is_file());

    // The cache keeps it out of later plans, and it can't be switched back on.
    ok(&cartouche(&state, &["--exe", exe, "plan"]));
    assert!(plan_ids(&state).is_empty());
    for command in ["enable", "force"] {
        let out = cartouche(&state, &["--exe", exe, command, "good"]);
        assert_eq!(out.status.code(), Some(1), "{command}");
        assert!(
            stderr(&out).contains("Good was removed from the community list: Sent map files away."),
            "{command}: {}",
            stderr(&out)
        );
    }
    assert_eq!(enabled(&state, "good"), Some(false));

    // An unreadable list: the cache still applies, and the exit says so.
    let missing = t.path().join("nowhere");
    let out = cartouche_with(
        &state,
        &["--exe", exe, "refresh-list"],
        &[("CARTOUCHE_LIST_URL", missing.as_path())],
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(
        stderr(&out).contains("Couldn't check the community list"),
        "{}",
        stderr(&out)
    );
    assert!(plan_ids(&state).is_empty());
}

/// Switching off blocked mods that can't read the mods folder exits 1.
#[test]
fn refresh_list_that_cannot_read_the_mods_folder_exits_1() {
    let (t, state, exe) = setup();
    let exe = exe.to_str().unwrap();
    fs::remove_dir_all(state.join("mods")).unwrap();
    // `mods` is a file, so reading it as a folder fails (not NotFound).
    fs::write(state.join("mods"), "not a folder").unwrap();
    let list = t.path().join("list");
    fs::create_dir(&list).unwrap();
    fs::write(list.join("mods.json"), r#"{"format":1,"mods":[]}"#).unwrap();
    fs::write(list.join("blocked.json"), r#"{"format":1,"blocked":[]}"#).unwrap();
    let out = cartouche_with(
        &state,
        &["--exe", exe, "refresh-list"],
        &[("CARTOUCHE_LIST_URL", list.as_path())],
    );
    assert_eq!(out.status.code(), Some(1), "{}", stdout(&out));
    assert!(
        stderr(&out).contains("cannot read the mods folder"),
        "{}",
        stderr(&out)
    );
}

#[test]
fn enable_prints_notice_once() {
    let (_t, state, exe) = setup();
    let exe = exe.to_str().unwrap();
    let out = cartouche(&state, &["--exe", exe, "enable", "good"]);
    ok(&out);
    assert!(stdout(&out).contains(NOTICE_START), "{}", stdout(&out));
    let s: serde_json::Value =
        serde_json::from_slice(&fs::read(state.join("settings.json")).unwrap()).unwrap();
    assert_eq!(s["notice_accepted"], true);
    ok(&cartouche(&state, &["--exe", exe, "disable", "good"]));
    let out = cartouche(&state, &["--exe", exe, "enable", "good"]);
    ok(&out);
    assert!(!stdout(&out).contains(NOTICE_START), "{}", stdout(&out));
}

const HELLO: &str = r#"{"id":"hello","name":"Hello","version":"1","entry":"main.gd","supported_wonderdraft":["1.1.8.2"]}"#;

/// An offline release folder: `mod.json` and the ZIP it names.
fn release_dir(extra: &[(&str, &str)], download: &str) -> tempfile::TempDir {
    use sha2::Digest;
    use std::io::Write;
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let mut entries = vec![("hello/mod.json", HELLO), ("hello/main.gd", "extends Node")];
    entries.extend_from_slice(extra);
    for (path, text) in entries {
        zip.start_file(path, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(text.as_bytes()).unwrap();
    }
    let bytes = zip.finish().unwrap().into_inner();
    let digest: String = sha2::Sha256::digest(&bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("hello.zip"), &bytes).unwrap();
    let mut manifest: serde_json::Value = serde_json::from_str(HELLO).unwrap();
    manifest["download"] = download.into();
    manifest["sha256"] = digest.into();
    fs::write(
        dir.path().join("mod.json"),
        serde_json::to_vec(&manifest).unwrap(),
    )
    .unwrap();
    dir
}

const DOWNLOAD: &str = "https://github.com/x/hello/releases/download/v1/hello.zip";

fn check_listing(release: &Path, args: &[&str]) -> Output {
    let state = tempfile::tempdir().unwrap();
    let mut all = vec!["check-listing"];
    all.extend_from_slice(args);
    cartouche_with(
        state.path(),
        &all,
        &[("CARTOUCHE_CHECK_OFFLINE_DIR", release)],
    )
}

const COMPANION_DOWNLOAD: &str =
    "https://github.com/x/hello/releases/download/v1/hello-companion.zip";

/// A release folder that declares a companion: `companion.zip` holds `bytes`,
/// and the manifest names `declared` (or the bytes' own hash) as its sha256.
fn release_with_companion(bytes: &[u8], declared: Option<&str>) -> tempfile::TempDir {
    use sha2::Digest;
    let dir = release_dir(&[], DOWNLOAD);
    let real: String = sha2::Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let mut manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(dir.path().join("mod.json")).unwrap()).unwrap();
    manifest["companion"] = serde_json::json!({
        "download": COMPANION_DOWNLOAD,
        "sha256": declared.unwrap_or(&real),
        "platform": "windows-x64",
    });
    fs::write(
        dir.path().join("mod.json"),
        serde_json::to_vec(&manifest).unwrap(),
    )
    .unwrap();
    fs::write(dir.path().join("companion.zip"), bytes).unwrap();
    dir
}

fn a_zip() -> Vec<u8> {
    use std::io::Write;
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    zip.start_file("tool.exe", zip::write::SimpleFileOptions::default())
        .unwrap();
    zip.write_all(b"fixture").unwrap();
    zip.finish().unwrap().into_inner()
}

#[cfg(debug_assertions)]
#[test]
fn check_listing_prints_the_companion() {
    use sha2::Digest;
    let bytes = a_zip();
    let release = release_with_companion(&bytes, None);
    let out = check_listing(release.path(), &["x/hello", "--id", "hello"]);
    ok(&out);
    let hex: String = sha2::Sha256::digest(&bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let line = format!("companion: sha256:{hex} {COMPANION_DOWNLOAD}");
    let said = stdout(&out);
    assert_eq!(said.lines().filter(|l| *l == line).count(), 1, "{said}");
}

#[cfg(debug_assertions)]
#[test]
fn check_listing_refuses_a_companion_hash_mismatch() {
    let release = release_with_companion(&a_zip(), Some(&"0".repeat(64)));
    let out = check_listing(release.path(), &["x/hello", "--id", "hello"]);
    assert_eq!(out.status.code(), Some(1));
    let said = stdout(&out);
    assert!(
        said.lines()
            .any(|l| l.contains("companion") && l.contains("sha256")),
        "{said}"
    );
    assert!(!said.contains("companion: sha256:"), "{said}");
}

#[cfg(debug_assertions)]
#[test]
fn check_listing_refuses_a_companion_that_is_not_a_zip() {
    let release = release_with_companion(b"not a zip at all", None);
    let out = check_listing(release.path(), &["x/hello", "--id", "hello"]);
    assert_eq!(out.status.code(), Some(1));
    let said = stdout(&out);
    assert!(
        said.lines()
            .any(|l| l.contains("companion") && l.contains("ZIP")),
        "{said}"
    );
    assert!(!said.contains("companion: sha256:"), "{said}");
}

#[cfg(debug_assertions)]
#[test]
fn check_listing_refuses_a_malformed_companion() {
    let release = release_with_companion(&a_zip(), None);
    let path = release.path().join("mod.json");
    let mut manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    manifest["companion"]
        .as_object_mut()
        .unwrap()
        .remove("platform");
    fs::write(&path, serde_json::to_vec(&manifest).unwrap()).unwrap();
    let out = check_listing(release.path(), &["x/hello", "--id", "hello"]);
    assert_eq!(out.status.code(), Some(1));
    let said = stdout(&out);
    assert!(
        said.lines()
            .any(|l| l.contains("companion") && l.contains("platform")),
        "{said}"
    );
    assert!(!said.contains("companion: sha256:"), "{said}");
}

/// A release with a Windows build in `companion` and a Linux build in
/// `companions`: both are fetched (by file name, offline) and printed.
#[cfg(debug_assertions)]
#[test]
fn check_listing_prints_every_companion_build() {
    use sha2::Digest;
    let windows = a_zip();
    let release = release_with_companion(&windows, None);
    let linux = {
        use std::io::Write;
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        zip.start_file(
            "tool",
            zip::write::SimpleFileOptions::default().unix_permissions(0o755),
        )
        .unwrap();
        zip.write_all(b"linux fixture").unwrap();
        zip.finish().unwrap().into_inner()
    };
    let hex = |bytes: &[u8]| -> String {
        sha2::Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    let linux_download = "https://github.com/x/hello/releases/download/v1/hello-linux.zip";
    fs::write(release.path().join("hello-linux.zip"), &linux).unwrap();
    let path = release.path().join("mod.json");
    let mut manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    manifest["companions"] = serde_json::json!([
        manifest["companion"].clone(),
        {"download": linux_download, "sha256": hex(&linux), "platform": "linux-x64"},
    ]);
    fs::write(&path, serde_json::to_vec(&manifest).unwrap()).unwrap();
    let out = check_listing(release.path(), &["x/hello", "--id", "hello"]);
    ok(&out);
    let said = stdout(&out);
    let lines: Vec<&str> = said
        .lines()
        .filter(|l| l.starts_with("companion: "))
        .collect();
    assert_eq!(
        lines,
        [
            format!("companion: sha256:{} {COMPANION_DOWNLOAD}", hex(&windows)),
            format!("companion: sha256:{} {linux_download}", hex(&linux)),
        ],
        "{said}"
    );
}

#[cfg(debug_assertions)]
#[test]
fn check_listing_without_companion_prints_no_line() {
    let release = release_dir(&[], DOWNLOAD);
    let out = check_listing(release.path(), &["x/hello", "--id", "hello"]);
    ok(&out);
    assert!(!stdout(&out).contains("companion"), "{}", stdout(&out));
}

/// The offline folder is honoured only in debug builds (`cargo test --release` skips these).
#[cfg(debug_assertions)]
#[test]
fn check_listing_passes_a_good_release_offline() {
    let release = release_dir(&[], DOWNLOAD);
    let out = check_listing(release.path(), &["x/hello", "--id", "hello"]);
    ok(&out);
    assert!(stdout(&out).contains("passed"), "{}", stdout(&out));
}

/// The list entry's platforms must match the release's (here: none).
#[cfg(debug_assertions)]
#[test]
fn check_listing_compares_platforms() {
    let release = release_dir(&[], DOWNLOAD);
    let out = check_listing(
        release.path(),
        &["x/hello", "--id", "hello", "--platforms", "windows,linux"],
    );
    assert_eq!(out.status.code(), Some(1));
    let said = stdout(&out);
    assert!(
        said.contains("platforms windows, linux") && said.contains("every system"),
        "{said}"
    );
    let out = check_listing(
        release.path(),
        &["x/hello", "--id", "hello", "--platforms", "bsd"],
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(stdout(&out).contains("not one of"), "{}", stdout(&out));
}

#[cfg(debug_assertions)]
#[test]
fn check_listing_refuses_native_code_and_other_repos_with_exit_1() {
    let release = release_dir(&[("hello/bin/tool.DLL", "fixture")], DOWNLOAD);
    let out = check_listing(release.path(), &["x/hello"]);
    assert_eq!(out.status.code(), Some(1));
    let said = stdout(&out);
    assert!(
        said.lines().any(|l| l.contains("hello/bin/tool.DLL")),
        "{said}"
    );

    let elsewhere = release_dir(
        &[],
        "https://github.com/x/other/releases/download/v1/hello.zip",
    );
    let out = check_listing(elsewhere.path(), &["x/hello"]);
    assert_eq!(out.status.code(), Some(1));
    let said = stdout(&out);
    assert_eq!(said.lines().count(), 1, "{said}");
    assert!(said.contains("outside"), "{said}");

    let release = release_dir(&[], DOWNLOAD);
    let out = check_listing(release.path(), &["x/hello", "--id", "other"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stdout(&out).contains("other"), "{}", stdout(&out));
}

#[test]
fn check_listing_usage_errors_exit_2() {
    let release = release_dir(&[], DOWNLOAD);
    assert_eq!(check_listing(release.path(), &[]).status.code(), Some(2));
    let out = check_listing(release.path(), &["not-a-repo"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("owner/name"), "{}", stderr(&out));
}

// What `remove` does is tested in-process (src/main.rs), with the running
// check passed in: here, only what holds whether or not Wonderdraft is open
// on this machine.
#[test]
fn remove_checks_its_argument_first_and_never_succeeds_on_a_missing_mod() {
    let (_tmp, state, _exe) = setup();
    let bad = cartouche(&state, &["remove", "../x", "--permanent"]);
    assert_eq!(bad.status.code(), Some(2));
    let missing = cartouche(&state, &["remove", "nothing-here", "--permanent"]);
    assert_eq!(missing.status.code(), Some(1));
    assert!(state.join("mods").join("good").is_dir());
}

/// The manager's elevated child runs exactly these argv (commands.rs
/// `install` and `uninstall`): `--state-dir <abs> install <dir>
/// --override-only` and `--state-dir <abs> uninstall <dir> --copy-kept`. Here on a
/// stand-in Godot project in a folder with a space and a non-English
/// character (no running check applies to a Godot project).
#[test]
fn the_elevated_install_and_uninstall_argv_work() {
    let (tmp, state, exe) = setup();
    let game = tmp.path().join("Spiele Ü").join("game");
    fs::create_dir_all(&game).unwrap();
    fs::write(game.join("project.godot"), "config_version=3\n").unwrap();
    let game_arg = game.to_str().unwrap();
    let exe_arg = exe.to_str().unwrap();
    let config = game.join("override.cfg");

    // A full install first prepares the loader copy, as the manager does.
    ok(&cartouche(&state, &["--exe", exe_arg, "install", game_arg]));
    assert!(state.join("loader").join("loader.gd").is_file());
    fs::remove_file(&config).unwrap();

    let out = cartouche(&state, &["install", game_arg, "--override-only"]);
    ok(&out);
    let text = fs::read_to_string(&config).unwrap();
    assert!(text.starts_with("; written by cartouche"), "{text}");
    let loader = state
        .join("loader")
        .join("loader.gd")
        .to_str()
        .unwrap()
        .replace('\\', "/");
    assert!(text.contains(&format!("=\"*{loader}\"")), "{text}");

    let out = cartouche(&state, &["uninstall", game_arg, "--copy-kept"]);
    ok(&out);
    assert!(!config.exists());
    assert!(stdout(&out).contains("Removed"), "{}", stdout(&out));
}

#[test]
fn validate_warns_about_a_missing_icon() {
    let (_tmp, state, _exe) = setup();
    let package = state.join("mods").join("good");
    fs::write(
        package.join("mod.json"),
        MANIFEST.replace("\"entry\"", "\"icon\": \"nope.png\", \"entry\""),
    )
    .unwrap();
    let out = cartouche(&state, &["validate", package.to_str().unwrap()]);
    ok(&out);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("warning: icon nope.png not found (the mod runs without an icon)"),
        "{stdout}"
    );
}

/// `cartouche` with no state folder and no profile, as on a Linux CI runner:
/// no `--state-dir`, `CARTOUCHE_STATE_DIR` or `USERPROFILE`.
fn cartouche_without_profile(args: &[&str], env: &[(&str, &Path)]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_cartouche"));
    command
        .args(args)
        .env_remove("CARTOUCHE_STATE_DIR")
        .env_remove("USERPROFILE")
        .env_remove("CARTOUCHE_LIST_URL")
        .env_remove("CARTOUCHE_CHECK_OFFLINE_DIR");
    for (key, value) in env {
        command.env(key, value);
    }
    command.output().unwrap()
}

/// The community list's check runs `check-listing` on a Linux runner, where
/// USERPROFILE is unset; it reads no state, so it must not need any.
#[cfg(debug_assertions)]
#[test]
fn check_listing_needs_no_state_folder() {
    let release = release_dir(&[], DOWNLOAD);
    let out = cartouche_without_profile(
        &["check-listing", "x/hello", "--id", "hello"],
        &[("CARTOUCHE_CHECK_OFFLINE_DIR", release.path())],
    );
    ok(&out);
    assert!(stdout(&out).contains("passed"), "{}", stdout(&out));
}

/// A mod author checks a folder before sharing it: no state is read.
#[test]
fn validate_needs_no_state_folder() {
    let (_tmp, state, _exe) = setup();
    let dir = state.join("mods").join("good");
    let out = cartouche_without_profile(&["validate", dir.to_str().unwrap()], &[]);
    ok(&out);
    assert!(
        stdout(&out).contains("package checks passed"),
        "{}",
        stdout(&out)
    );
}

const RELEASE_FILES: [&str; 6] = [
    "README.md",
    "LICENSE",
    "NOTICE.md",
    "loader.zip",
    "cartouche-manager.exe",
    "cartouche.exe",
];

/// A release zip for 1.0.1 whose files each contain their own name.
fn release_zip() -> Vec<u8> {
    use std::io::Write;
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for name in RELEASE_FILES {
        zip.start_file(
            format!("Cartouche/{name}"),
            zip::write::SimpleFileOptions::default(),
        )
        .unwrap();
        zip.write_all(name.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

/// An install folder holding the old files, and the zip on disk.
fn update_setup() -> (tempfile::TempDir, PathBuf, PathBuf, Vec<u8>) {
    let tmp = tempfile::tempdir().unwrap();
    let install = tmp.path().join("install");
    fs::create_dir(&install).unwrap();
    for name in RELEASE_FILES {
        fs::write(install.join(name), b"old").unwrap();
    }
    let bytes = release_zip();
    let zip_path = tmp.path().join("cartouche-1.0.1-windows-x64.zip");
    fs::write(&zip_path, &bytes).unwrap();
    (tmp, install, zip_path, bytes)
}

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[test]
fn apply_update_swaps_files() {
    let (tmp, install, zip_path, bytes) = update_setup();
    let out = cartouche(
        &tmp.path().join("state"),
        &[
            "apply-update",
            install.to_str().unwrap(),
            zip_path.to_str().unwrap(),
            &sha256_hex(&bytes),
            "1.0.1",
        ],
    );
    ok(&out);
    assert!(out.stdout.is_empty());
    for name in RELEASE_FILES {
        assert_eq!(fs::read(install.join(name)).unwrap(), name.as_bytes());
    }
}

#[test]
fn apply_update_refuses_a_bad_hash() {
    let (tmp, install, zip_path, _) = update_setup();
    let out = cartouche(
        &tmp.path().join("state"),
        &[
            "apply-update",
            install.to_str().unwrap(),
            zip_path.to_str().unwrap(),
            &"0".repeat(64),
            "1.0.1",
        ],
    );
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.starts_with("cartouche: "), "{err}");
    assert!(err.contains("does not match"), "{err}");
    for name in RELEASE_FILES {
        assert_eq!(fs::read(install.join(name)).unwrap(), b"old");
    }
}

#[test]
fn apply_update_is_not_in_help() {
    let (tmp, ..) = update_setup();
    let out = cartouche(&tmp.path().join("state"), &["--help"]);
    ok(&out);
    assert!(!String::from_utf8_lossy(&out.stdout).contains("apply-update"));
}

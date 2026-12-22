//! Listed releases for the window (mod directory spec §6, §10, §12). The
//! rules and data types live in `cartouche_core::listing`; the list fetch
//! and the HTTPS and deadline helpers in `cartouche_core::net`, shared with
//! the CLI. HTTP runs on a plain thread under the existing total deadline.

use crate::packages::{self, Release};
use cartouche_core::listing as core;
pub(crate) use cartouche_core::listing::{check_download, listed_manifest_url, valid_repo};
pub use cartouche_core::net::{list_base, refresh, ListBase, Refresh};
use cartouche_core::state::StateDir;
use std::{
    collections::HashMap,
    sync::{Arc, Condvar, Mutex, PoisonError},
    time::{Duration, Instant},
};

const MANIFEST_TTL: Duration = Duration::from_secs(60 * 60);

/// The mod id the cached list gives `repo` (any case), when `repo` is a
/// Wonderdraft entry of it.
pub fn listed_id(state: &StateDir, repo: &str) -> Option<String> {
    let list = core::load_cache(state)?.list?;
    core::wonderdraft_entries(&list)
        .iter()
        .find(|entry| entry.repo.eq_ignore_ascii_case(repo))
        .map(|entry| entry.id.clone())
}

#[derive(Default)]
pub(crate) struct ManifestCache {
    entries: HashMap<String, (Instant, Release)>,
}

impl ManifestCache {
    fn get(&self, repo: &str, now: Instant) -> Option<Release> {
        let (at, release) = self.entries.get(&repo.to_ascii_lowercase())?;
        (now.saturating_duration_since(*at) < MANIFEST_TTL).then(|| release.clone())
    }

    fn insert(&mut self, repo: &str, now: Instant, release: Release) {
        self.entries
            .insert(repo.to_ascii_lowercase(), (now, release));
    }
}

static MANIFESTS: Mutex<Option<ManifestCache>> = Mutex::new(None);

/// The author's latest release manifest, cached in memory for an hour. The
/// cache lock is not held while fetching.
pub fn latest_manifest(repo: &str) -> Result<Release, String> {
    latest_manifest_by(repo, Instant::now() + packages::TOTAL_DOWNLOAD_TIME)
}

/// `latest_manifest` within the caller's deadline.
pub fn latest_manifest_by(repo: &str, deadline: Instant) -> Result<Release, String> {
    if !valid_repo(repo) {
        return Err(format!("{repo} is not a GitHub owner/name."));
    }
    let internal = || "The manager hit an internal error; restart it.".to_string();
    {
        let mut guard = MANIFESTS.lock().map_err(|_| internal())?;
        let cache = guard.get_or_insert_with(ManifestCache::default);
        if let Some(release) = cache.get(repo, Instant::now()) {
            return Ok(release);
        }
    }
    let owned = repo.to_string();
    let release = std::thread::Builder::new()
        .name("cartouche-manifest".into())
        .spawn(move || {
            packages::fetch_release(
                &packages::http_client()?,
                &listed_manifest_url(&owned),
                deadline,
            )
        })
        .map_err(|e| e.to_string())?
        .join()
        .unwrap_or_else(|_| Err("Reading the release failed unexpectedly.".into()))?;
    let mut guard = MANIFESTS.lock().map_err(|_| internal())?;
    guard
        .get_or_insert_with(ManifestCache::default)
        .insert(repo, Instant::now(), release.clone());
    Ok(release)
}

/// The longest the window waits for the list refresh at start.
pub const START_WAIT: Duration = Duration::from_secs(120);

/// Whether the community list's refresh at start is still going.
#[derive(Clone, Default)]
pub struct StartRefresh(Arc<(Mutex<bool>, Condvar)>);

/// The refresh is over when this is dropped.
pub struct Refreshing(StartRefresh);

impl StartRefresh {
    pub fn begin(&self) -> Refreshing {
        self.set(true);
        Refreshing(self.clone())
    }

    /// Returns when no refresh is going, or after `longest`.
    pub fn wait(&self, longest: Duration) {
        let (going, changed) = &*self.0;
        let going = going.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = changed.wait_timeout_while(going, longest, |going| *going);
    }

    fn set(&self, on: bool) {
        let (going, changed) = &*self.0;
        *going.lock().unwrap_or_else(PoisonError::into_inner) = on;
        changed.notify_all();
    }
}

impl Drop for Refreshing {
    fn drop(&mut self) {
        self.0.set(false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::packages::Release;
    use cartouche_core::listing::{self, ListCache};
    use cartouche_core::net::now_secs;
    use cartouche_core::state::StateDir;

    const LIST: &str = r#"{"format":1,"mods":[{"app":"wonderdraft","id":"a","name":"A",
        "author":"x","description":"d","repo":"x/a","listed":"2026-12-10"}]}"#;

    fn fresh_state() -> (tempfile::TempDir, StateDir) {
        let dir = tempfile::tempdir().unwrap();
        let state = StateDir::at(dir.path().join("state"));
        (dir, state)
    }

    fn release(download: &str) -> Release {
        serde_json::from_str(&format!(
            r#"{{"id":"a","name":"A","version":"1","entry":"main.gd",
            "supported_wonderdraft":["1.1.8.2"],"download":"{download}",
            "sha256":"{}"}}"#,
            "ab".repeat(32)
        ))
        .unwrap()
    }

    #[test]
    fn waiting_ends_with_the_refresh_at_start() {
        let refresh = StartRefresh::default();
        let long = Duration::from_secs(60);
        let started = Instant::now();
        refresh.wait(long); // nothing going

        let going = refresh.begin();
        refresh.wait(Duration::from_millis(20)); // gives up, still going
        let over = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let ending = over.clone();
        let thread = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(50));
            ending.store(true, std::sync::atomic::Ordering::SeqCst);
            drop(going);
        });
        refresh.wait(long);
        assert!(over.load(std::sync::atomic::Ordering::SeqCst), "it waited");
        assert!(thread.join().is_ok());
        assert!(started.elapsed() < long);
    }

    /// The same-repo rule itself is tested in core (`check_download`).
    #[test]
    fn listed_download_must_be_same_repo() {
        let ok = "https://github.com/X/A/releases/download/v1/a.zip";
        // Checked on the parsed release, before any download: this host
        // would fail (or hang) if it were fetched.
        let error =
            crate::packages::listed_target("x/a", "a", release("https://127.0.0.1:9/a.zip"))
                .unwrap_err();
        assert!(error.contains("x/a"), "{error}");
        let target = crate::packages::listed_target("x/a", "a", release(ok)).unwrap();
        assert_eq!(target.url().as_str(), ok);
    }

    /// A release that declares another mod's id is refused before any
    /// download, so it can't replace that mod.
    #[test]
    fn a_listed_release_must_carry_the_listed_id() {
        let ok = "https://github.com/x/a/releases/download/v1/a.zip";
        let error = crate::packages::listed_target("x/a", "b", release(ok)).unwrap_err();
        assert_eq!(
            error,
            "The latest release in x/a is for the mod \"a\", but the community list lists \
             x/a as \"b\". Nothing was installed."
        );
    }

    #[test]
    fn manifests_are_cached_for_an_hour() {
        let mut cache = ManifestCache::default();
        let t0 = std::time::Instant::now();
        let hour = |secs| t0 + std::time::Duration::from_secs(secs);
        assert!(cache.get("x/a", t0).is_none());
        cache.insert(
            "X/A",
            t0,
            release("https://github.com/x/a/releases/download/v1/a.zip"),
        );
        assert!(cache.get("x/a", t0).is_some(), "any case");
        assert!(cache.get("x/a", hour(3599)).is_some());
        assert!(cache.get("x/a", hour(3601)).is_none(), "expired");
        assert!(cache.get("y/b", t0).is_none());
    }

    #[test]
    fn only_entries_on_the_list_count_as_listed() {
        let (_s, state) = fresh_state();
        let cache = ListCache {
            fetched: now_secs(),
            list: Some(listing::parse_list(LIST.as_bytes()).unwrap()),
            blocklist: None,
            companions: None,
        };
        listing::save_cache(&state, &cache).unwrap();
        assert_eq!(listed_id(&state, "x/a").as_deref(), Some("a"));
        assert_eq!(listed_id(&state, "X/A").as_deref(), Some("a"));
        assert_eq!(listed_id(&state, "x/other"), None);
        // prepare refuses a repo that isn't listed before any network use.
        let error =
            match crate::packages::prepare(&state, crate::packages::Source::Listed("y/b".into())) {
                Err(error) => error,
                Ok(_) => panic!("an unlisted repo was accepted"),
            };
        assert!(error.contains("isn't on the community list"), "{error}");
        let (_t, empty) = fresh_state();
        assert_eq!(listed_id(&empty, "x/a"), None);
    }
}

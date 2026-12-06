//! Downloads and the community list fetch, shared by the manager and the CLI
//! (mod directory spec §6, §12). Only the HTTPS client itself needs the
//! `net` feature; URL rules, capped copies, digests and reading the list from
//! a folder work without it, so core's tests need no network.

use crate::listing::{self, Blocklist, Companions, ListCache, ListError, ModList, Stats};
use crate::state::StateDir;
use sha2::{Digest, Sha256};
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use url::Url;

/// One deadline for a whole URL install: the manifest, the ZIP, connect and body.
pub const TOTAL_DOWNLOAD_TIME: Duration = Duration::from_secs(120);

const DEFAULT_BASE: &str = "https://raw.githubusercontent.com/thekannen/cartouche-mods/main/";
const LIST_FILE: &str = "mods.json";
const BLOCKED_FILE: &str = "blocked.json";
/// The approved companions live on their own branch of the list repository.
pub const COMPANIONS_BASE: &str =
    "https://raw.githubusercontent.com/thekannen/cartouche-mods/companions/";
const COMPANIONS_FILE: &str = "companions.json";
const MAX_LIST_BYTES: u64 = 1024 * 1024;
/// Stars and downloads live on their own branch, written daily by a
/// workflow; the list on main is never rewritten for them.
const STATS_FILE: &str = "stats.json";
const STATS_BASE: &str = "https://raw.githubusercontent.com/thekannen/cartouche-mods/stats/";
const MAX_STATS_BYTES: u64 = 256 * 1024;
/// Stats are cosmetic: they get their own short wait, after the list.
const STATS_TIME: Duration = Duration::from_secs(10);
/// Stats from a workflow that stopped running are hidden, not shown frozen.
const STATS_MAX_AGE_SECS: u64 = 14 * 24 * 60 * 60;

pub fn https_url(value: &str) -> Result<Url, String> {
    let url = Url::parse(value.trim()).map_err(text)?;
    if url.scheme() != "https"
        || !url.has_host()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err("Enter an HTTPS URL without embedded credentials.".into());
    }
    Ok(url)
}

#[cfg(feature = "net")]
pub use reqwest::blocking::Client;

#[cfg(feature = "net")]
pub fn http_client() -> Result<Client, String> {
    Client::builder()
        .https_only(true)
        .connect_timeout(Duration::from_secs(10))
        .user_agent(concat!("Cartouche/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(text)
}

#[cfg(feature = "net")]
pub fn response(
    client: &Client,
    url: &Url,
    deadline: Instant,
) -> Result<reqwest::blocking::Response, String> {
    response_with(client, url, &[], deadline)
}

/// `response` with extra request headers (the GitHub API's, for example).
#[cfg(feature = "net")]
pub fn response_with(
    client: &Client,
    url: &Url,
    headers: &[(&str, &str)],
    deadline: Instant,
) -> Result<reqwest::blocking::Response, String> {
    send(client, url, headers, deadline)?
        .error_for_status()
        .map_err(text)
}

/// Sends a GET; an HTTP error status is still `Ok`.
#[cfg(feature = "net")]
fn send(
    client: &Client,
    url: &Url,
    headers: &[(&str, &str)],
    deadline: Instant,
) -> Result<reqwest::blocking::Response, String> {
    // The total deadline relies on reqwest 0.13's per-request timeout also
    // bounding the body reads (blocking client: each read waits at most the
    // time left); `copy_capped` re-checks the deadline between reads.
    let mut request = client.get(url.clone()).timeout(remaining(deadline)?);
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    request.send().map_err(text)
}

/// A failed fetch: the HTTP status when the server answered with an error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FetchError {
    pub status: Option<u16>,
    pub message: String,
}

/// `fetch`, keeping the HTTP status of an error answer (404, say).
#[cfg(feature = "net")]
pub fn fetch_status(
    client: &Client,
    url: &Url,
    headers: &[(&str, &str)],
    deadline: Instant,
    cap: u64,
) -> Result<Vec<u8>, FetchError> {
    let failed = |message: String| FetchError {
        status: None,
        message,
    };
    let answer = send(client, url, headers, deadline).map_err(failed)?;
    let status = answer.status();
    let answer = answer.error_for_status().map_err(|e| FetchError {
        status: Some(status.as_u16()),
        message: text(e),
    })?;
    let mut bytes = Vec::new();
    copy_capped(answer, &mut bytes, deadline, cap).map_err(failed)?;
    Ok(bytes)
}

/// Reads at most `cap` bytes from `url` before `deadline`.
#[cfg(feature = "net")]
pub fn fetch(
    client: &Client,
    url: &Url,
    headers: &[(&str, &str)],
    deadline: Instant,
    cap: u64,
) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    copy_capped(
        response_with(client, url, headers, deadline)?,
        &mut bytes,
        deadline,
        cap,
    )?;
    Ok(bytes)
}

fn remaining(deadline: Instant) -> Result<Duration, String> {
    deadline
        .checked_duration_since(Instant::now())
        .filter(|left| !left.is_zero())
        .ok_or_else(|| {
            format!(
                "The download did not finish within {} seconds.",
                TOTAL_DOWNLOAD_TIME.as_secs()
            )
        })
}

/// Copies at most `cap` bytes before `deadline`, returning the count and the
/// SHA-256 of what was copied.
pub fn copy_capped(
    mut from: impl Read,
    to: &mut impl Write,
    deadline: Instant,
    cap: u64,
) -> Result<(u64, [u8; 32]), String> {
    let mut digest = Sha256::new();
    let mut buffer = vec![0u8; 64 * 1024];
    let mut count = 0u64;
    loop {
        remaining(deadline)?;
        let read = match from.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => read,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(text(error)),
        };
        count += read as u64;
        if count > cap {
            return Err(format!("The download exceeds {}.", size(cap)));
        }
        digest.update(&buffer[..read]);
        to.write_all(&buffer[..read]).map_err(text)?;
    }
    Ok((count, digest.finalize().into()))
}

fn size(bytes: u64) -> String {
    if bytes >= 1024 * 1024 {
        format!("{} MiB", bytes / (1024 * 1024))
    } else if bytes >= 1024 {
        format!("{} KiB", bytes / 1024)
    } else {
        format!("{bytes} bytes")
    }
}

/// Checks `actual` against the manifest's `expected` sha256; `what` names the
/// download in the message ("ZIP", "companion").
pub fn check_digest(expected: Option<&str>, actual: &[u8; 32], what: &str) -> Result<(), String> {
    match expected {
        Some(expected) if !expected.eq_ignore_ascii_case(&hex(actual)) => Err(format!(
            "The downloaded {what} does not match the release manifest's sha256. Nothing was installed."
        )),
        _ => Ok(()),
    }
}

/// Lowercase hex.
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn text(error: impl std::fmt::Display) -> String {
    error.to_string()
}

/// Where the list lives: a web address, or a local folder (development, tests).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListBase {
    Https(Url),
    Folder(PathBuf),
}

/// `CARTOUCHE_LIST_URL` (an `https://` URL or an absolute folder) or the
/// built-in address. Anything else in the variable is ignored.
pub fn list_base() -> ListBase {
    let over = std::env::var("CARTOUCHE_LIST_URL").ok();
    parse_base(over.as_deref())
}

/// Where `stats.json` is read: the stats branch for the built-in list, else
/// beside the list `CARTOUCHE_LIST_URL` names (tests and private lists).
pub fn stats_base(list: &ListBase) -> ListBase {
    if *list == parse_base(None) {
        ListBase::Https(Url::parse(STATS_BASE).expect("built-in address"))
    } else {
        list.clone()
    }
}

/// Where `companions.json` is read: `CARTOUCHE_COMPANIONS_URL` (an `https://`
/// URL or an absolute folder) if set, else the companions branch for the
/// built-in list, else beside the list `CARTOUCHE_LIST_URL` names.
pub fn companions_base(list: &ListBase) -> ListBase {
    let over = std::env::var("CARTOUCHE_COMPANIONS_URL").ok();
    companions_base_from(list, over.as_deref())
}

fn companions_base_from(list: &ListBase, over: Option<&str>) -> ListBase {
    if over.is_some_and(|v| !v.trim().is_empty()) {
        parse_base_or(over, COMPANIONS_BASE)
    } else if *list == parse_base(None) {
        ListBase::Https(Url::parse(COMPANIONS_BASE).expect("built-in address"))
    } else {
        list.clone()
    }
}

fn parse_base(value: Option<&str>) -> ListBase {
    parse_base_or(value, DEFAULT_BASE)
}

/// An `https://` URL (given a trailing `/`) or an absolute folder from
/// `value`, else `default` (a built-in `https://` address ending in `/`).
pub(crate) fn parse_base_or(value: Option<&str>, default: &str) -> ListBase {
    let default = || ListBase::Https(Url::parse(default).expect("built-in address"));
    let Some(value) = value.map(str::trim).filter(|v| !v.is_empty()) else {
        return default();
    };
    if value.to_ascii_lowercase().starts_with("https://") {
        return match https_url(value) {
            Ok(mut url) => {
                if !url.path().ends_with('/') {
                    url.set_path(&format!("{}/", url.path()));
                }
                ListBase::Https(url)
            }
            Err(_) => default(),
        };
    }
    let path = PathBuf::from(value);
    if path.is_absolute() {
        ListBase::Folder(path)
    } else {
        default()
    }
}

/// What a refresh read. The blocklist takes effect through the cache, which
/// plan building reads (`plan::scan`).
#[derive(Debug, Default)]
pub struct Refresh {
    pub list: Option<ModList>,
    pub notice: Option<String>,
    /// Both files were read just now (the cache may still have failed to save).
    pub fresh: bool,
    /// Stars and downloads: read just now, else the cached copy. Cosmetic,
    /// so a failure never adds a notice.
    pub stats: Option<Stats>,
}

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// `YYYY-MM-DD` (UTC) of a Unix time.
pub fn date(secs: u64) -> String {
    let z = (secs / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

fn fetch_bytes(base: &ListBase, file: &str, deadline: Instant) -> Result<Vec<u8>, String> {
    fetch_file(base, file, deadline, MAX_LIST_BYTES).map_err(|e| {
        if e == TOO_LARGE {
            "The community list is too large.".into()
        } else {
            e
        }
    })
}

const TOO_LARGE: &str = "The file is too large.";

/// Reads at most `cap` bytes of `file` under `base` before `deadline`.
pub(crate) fn fetch_file(
    base: &ListBase,
    file: &str,
    deadline: Instant,
    cap: u64,
) -> Result<Vec<u8>, String> {
    match base {
        ListBase::Folder(dir) => {
            let mut bytes = Vec::new();
            std::fs::File::open(dir.join(file))
                .and_then(|f| f.take(cap + 1).read_to_end(&mut bytes))
                .map_err(text)?;
            if bytes.len() as u64 > cap {
                return Err(TOO_LARGE.into());
            }
            Ok(bytes)
        }
        #[cfg(feature = "net")]
        ListBase::Https(url) => {
            let url = url.join(file).map_err(text)?;
            fetch(&http_client()?, &url, &[], deadline, cap)
        }
        #[cfg(not(feature = "net"))]
        ListBase::Https(_) => {
            let _ = deadline;
            Err("This build of Cartouche has no network access.".into())
        }
    }
}

fn read_list(base: &ListBase, deadline: Instant) -> Result<ModList, String> {
    let bytes = fetch_bytes(base, LIST_FILE, deadline)?;
    listing::parse_list(&bytes).map_err(text)
}

fn read_stats(base: &ListBase, deadline: Instant) -> Result<Stats, String> {
    let bytes = fetch_file(&stats_base(base), STATS_FILE, deadline, MAX_STATS_BYTES)?;
    listing::parse_stats(&bytes).map_err(text)
}

/// `stats` unless its `updated` day is more than two weeks before `now`.
fn current(stats: Stats, now: u64) -> Option<Stats> {
    let cutoff = date(now.saturating_sub(STATS_MAX_AGE_SECS));
    let day = stats.updated.get(..10)?;
    (day.len() == 10 && day.as_bytes()[4] == b'-' && day >= cutoff.as_str()).then_some(stats)
}

/// Fresh stats are cached; otherwise the cached copy, if any. Either way,
/// only if current.
fn settle_stats(state: &StateDir, read: Option<Result<Stats, String>>, now: u64) -> Option<Stats> {
    let stats = match read {
        Some(Ok(stats)) => {
            let _ = listing::save_stats(state, &stats);
            Some(stats)
        }
        _ => listing::load_stats(state),
    };
    stats.and_then(|s| current(s, now))
}

/// Reads the stats on a thread of their own, so the list never waits on them.
fn start_stats(base: &ListBase, deadline: Instant) -> Option<Receiver<Result<Stats, String>>> {
    let (send, receive) = channel();
    let base = base.clone();
    std::thread::Builder::new()
        .name("cartouche-stats".into())
        .spawn(move || {
            let _ = send.send(read_stats(&base, deadline));
        })
        .ok()
        .map(|_| receive)
}

/// The stats read, or `None` once `deadline` has passed.
fn wait_stats(
    pending: Option<Receiver<Result<Stats, String>>>,
    deadline: Instant,
) -> Option<Result<Stats, String>> {
    pending?
        .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        .ok()
}

fn read_blocklist(base: &ListBase, deadline: Instant) -> Result<Blocklist, String> {
    let bytes = fetch_bytes(base, BLOCKED_FILE, deadline)?;
    listing::parse_blocklist(&bytes).map_err(text)
}

/// The approved companions, or the reason they could not be read.
fn read_companions(base: &ListBase, deadline: Instant) -> Result<Companions, String> {
    let bytes = fetch_bytes(&companions_base(base), COMPANIONS_FILE, deadline)?;
    listing::parse_companions(&bytes).map_err(text)
}

/// When exactly one of the two files read: saves that half into the cache
/// and keeps the other half from the old cache, so a broken mods.json can't
/// stop new blocks reaching users. The cache's `fetched` is the blocklist's
/// age: now when blocked.json read, else the old cache's. The notice names
/// the file that failed. `None` when both or neither read.
fn save_partial(
    state: &StateDir,
    old: Option<&ListCache>,
    list: &Result<ModList, String>,
    blocklist: &Result<Blocklist, String>,
    companions: &Option<Companions>,
    format: &str,
) -> Option<Refresh> {
    let (cache, file, error, kept) = match (list, blocklist) {
        (Ok(list), Err(error)) => (
            ListCache {
                fetched: old.map_or_else(now_secs, |c| c.fetched),
                list: Some(list.clone()),
                blocklist: old.and_then(|c| c.blocklist.clone()),
                companions: companions.clone(),
            },
            BLOCKED_FILE,
            error,
            old.and_then(|c| c.blocklist.as_ref()).is_some(),
        ),
        (Err(error), Ok(blocklist)) => (
            ListCache {
                fetched: now_secs(),
                list: old.and_then(|c| c.list.clone()),
                blocklist: Some(blocklist.clone()),
                companions: companions.clone(),
            },
            LIST_FILE,
            error,
            old.and_then(|c| c.list.as_ref()).is_some(),
        ),
        _ => return None,
    };
    let since = old.map(|c| date(c.fetched)).unwrap_or_default();
    let mut notice = match (error == format, file == LIST_FILE, kept) {
        (true, _, _) => format.to_string(),
        (false, true, true) => format!(
            "Couldn't read the community list's {file}; showing the copy from {since}. \
             The blocklist was updated."
        ),
        (false, true, false) => {
            format!("Couldn't read the community list's {file}. The blocklist was updated.")
        }
        (false, false, true) => format!(
            "Couldn't read the community list's {file}; using the blocklist from {since}.{}",
            if listing::cache_is_stale(&cache, now_secs()) {
                " That copy is more than 7 days old, so newly removed mods may not be blocked."
            } else {
                ""
            }
        ),
        (false, false, false) => {
            format!("Couldn't read the community list's {file}, so no mods are blocked.")
        }
    };
    if listing::save_cache(state, &cache).is_err() {
        notice.push_str(" Couldn't save the community list for offline use.");
    }
    Some(Refresh {
        list: cache.list,
        notice: Some(notice),
        fresh: false,
        stats: None,
    })
}

/// Reads the list and the blocklist from `base`, on a thread of its own.
/// Whatever can't be read falls back to the cached copy (fail open: with no
/// cache nothing is blocked). When only one file reads, that half is saved
/// (`save_partial`); when both read, the whole cache is rewritten.
///
/// Stars and downloads are read alongside on their own thread, with a short
/// wait of their own that starts only after the list and blocklist are read
/// and saved: a slow stats file never holds up the blocklist.
pub fn refresh(state: &StateDir, base: &ListBase) -> Refresh {
    let pending = start_stats(base, Instant::now() + STATS_TIME);
    let mut refreshed = refresh_list(state, base);
    let read = wait_stats(pending, Instant::now() + STATS_TIME);
    refreshed.stats = settle_stats(state, read, now_secs());
    refreshed
}

fn refresh_list(state: &StateDir, base: &ListBase) -> Refresh {
    let deadline = Instant::now() + TOTAL_DOWNLOAD_TIME;
    let fetched = std::thread::scope(|scope| {
        std::thread::Builder::new()
            .name("cartouche-list".into())
            .spawn_scoped(scope, || {
                (
                    read_list(base, deadline),
                    read_blocklist(base, deadline),
                    read_companions(base, deadline),
                )
            })
            .ok()
            .and_then(|handle| handle.join().ok())
    });
    let (list, blocklist, companions) = fetched.unwrap_or_else(|| {
        let failed = "The list could not be read.".to_string();
        (Err(failed.clone()), Err(failed.clone()), Err(failed))
    });
    // Fail closed: unread or malformed approvals approve nothing, and never
    // change the list's own outcome.
    let companions = companions.ok();
    let cache = listing::load_cache(state);
    if let (Ok(list), Ok(blocklist)) = (&list, &blocklist) {
        let fresh = ListCache {
            fetched: now_secs(),
            list: Some(list.clone()),
            blocklist: Some(blocklist.clone()),
            companions,
        };
        let notice = listing::save_cache(state, &fresh)
            .err()
            .map(|_| "Couldn't save the community list for offline use.".to_string());
        return Refresh {
            list: fresh.list,
            notice,
            fresh: true,
            stats: None,
        };
    }
    let format = ListError::Format.to_string();
    if let Some(partial) = save_partial(
        state,
        cache.as_ref(),
        &list,
        &blocklist,
        &companions,
        &format,
    ) {
        return partial;
    }
    let format_error = [list.as_ref().err(), blocklist.as_ref().err()]
        .into_iter()
        .flatten()
        .any(|e| *e == format);
    let notice = match (format_error, &cache) {
        (true, _) => format,
        (false, Some(cache)) => format!(
            "Couldn't check the community list; using the copy from {}.{}",
            date(cache.fetched),
            if listing::cache_is_stale(cache, now_secs()) {
                " That copy is more than 7 days old, so newly removed mods may not be blocked."
            } else {
                ""
            }
        ),
        (false, None) => "Couldn't check the community list.".to_string(),
    };
    Refresh {
        list: list
            .ok()
            .or_else(|| cache.as_ref().and_then(|c| c.list.clone())),
        notice: Some(notice),
        fresh: false,
        stats: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::listing::{self, ListCache};

    #[test]
    fn accepts_release_urls_and_refuses_insecure_or_credentialed_urls() {
        assert!(
            https_url("https://github.com/modder/mod/releases/latest/download/mod.json").is_ok()
        );
        assert!(https_url("http://example.com/mod.zip").is_err());
        assert!(https_url("file:///mod.zip").is_err());
        assert!(https_url("https://user:secret@example.com/mod.zip").is_err());
    }

    fn far() -> Instant {
        Instant::now() + Duration::from_secs(60)
    }

    #[test]
    fn downloaded_bytes_must_match_the_release_sha256() {
        let mut out = Vec::new();
        let (count, digest) = copy_capped(&b"zip bytes"[..], &mut out, far(), 1024).unwrap();
        assert_eq!(count, 9);
        assert_eq!(out, b"zip bytes");
        let right = hex(&Sha256::digest(b"zip bytes"));
        assert!(check_digest(Some(&right), &digest, "ZIP").is_ok());
        assert!(check_digest(None, &digest, "ZIP").is_ok());
        let error = check_digest(Some(&"0".repeat(64)), &digest, "ZIP").unwrap_err();
        assert!(error.contains("sha256"), "{error}");
        assert!(error.contains("downloaded ZIP"), "{error}");
        let error = check_digest(Some(&"0".repeat(64)), &digest, "companion").unwrap_err();
        assert!(error.contains("downloaded companion"), "{error}");
    }

    #[test]
    fn copy_refuses_more_than_the_cap() {
        let mut out = Vec::new();
        let error = copy_capped(&[7u8; 100][..], &mut out, far(), 99).unwrap_err();
        assert!(error.contains("exceeds"), "{error}");
    }

    /// One byte every 20 ms, forever: each read is quick, the whole is not.
    struct Trickle;
    impl Read for Trickle {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            std::thread::sleep(Duration::from_millis(20));
            buf[0] = 1;
            Ok(1)
        }
    }

    #[test]
    fn copy_stops_at_the_overall_deadline_even_when_each_read_is_quick() {
        let started = Instant::now();
        let deadline = started + Duration::from_millis(200);
        let error = copy_capped(Trickle, &mut io::sink(), deadline, u64::MAX).unwrap_err();
        assert!(error.contains("did not finish"), "{error}");
        assert!(started.elapsed() < Duration::from_secs(2));
    }

    const LIST: &str = r#"{"format":1,"mods":[{"app":"wonderdraft","id":"a","name":"A",
        "author":"x","description":"d","repo":"x/a","listed":"2026-12-10"}]}"#;
    const BLOCKED: &str = r#"{"format":1,"blocked":[{"app":"wonderdraft","id":"b",
        "repo":"*","versions":"*","reason":"r","date":"2026-12-20"}]}"#;

    fn folder(list: &str, blocked: &str) -> (tempfile::TempDir, ListBase) {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("mods.json"), list).unwrap();
        std::fs::write(dir.path().join("blocked.json"), blocked).unwrap();
        let base = ListBase::Folder(dir.path().to_path_buf());
        (dir, base)
    }

    fn fresh_state() -> (tempfile::TempDir, StateDir) {
        let dir = tempfile::tempdir().unwrap();
        let state = StateDir::at(dir.path().join("state"));
        (dir, state)
    }

    /// A stats file written today.
    fn stats_json() -> String {
        format!(
            r#"{{"format":1,"updated":"{}T00:30:00Z","mods":{{"a":{{"stars":3,"downloads":41}}}}}}"#,
            date(now_secs())
        )
    }

    fn stats_on(day: &str) -> Stats {
        let text = format!(r#"{{"format":1,"updated":"{day}T00:30:00Z","mods":{{}}}}"#);
        listing::parse_stats(text.as_bytes()).unwrap()
    }

    /// 2026-12-06T00:00:00Z
    const DEC_6: u64 = 1_796_515_200;

    #[test]
    fn stats_older_than_two_weeks_are_hidden() {
        assert!(current(stats_on("2026-11-22"), DEC_6).is_some());
        assert!(current(stats_on("2026-11-21"), DEC_6).is_none());
        assert!(current(stats_on("garbage"), DEC_6).is_none());
        let (_s, state) = fresh_state();
        assert!(settle_stats(&state, Some(Ok(stats_on("2026-10-01"))), DEC_6).is_none());
    }

    #[test]
    fn the_stats_wait_gives_up_at_its_own_deadline() {
        let (_tx, rx) = std::sync::mpsc::channel::<Result<Stats, String>>();
        let started = Instant::now();
        assert!(wait_stats(Some(rx), started + Duration::from_millis(200)).is_none());
        assert!(started.elapsed() < Duration::from_secs(2));
    }

    #[test]
    fn reads_stats_with_the_list_and_caches_them() {
        let (dir, base) = folder(LIST, BLOCKED);
        std::fs::write(dir.path().join("stats.json"), stats_json()).unwrap();
        let (_s, state) = fresh_state();
        let got = refresh(&state, &base);
        let stats = got.stats.unwrap();
        assert_eq!(
            stats.mods["a"],
            listing::ModStats {
                stars: 3,
                downloads: 41
            }
        );
        assert!(got.notice.is_none());
        assert_eq!(listing::load_stats(&state).unwrap().mods["a"].downloads, 41);
    }

    #[test]
    fn missing_or_broken_stats_keep_the_cached_copy_without_a_notice() {
        for broken in [
            None,
            Some(r#"{"format":2,"updated":"x","mods":{}}"#),
            Some("not json"),
        ] {
            let (dir, base) = folder(LIST, BLOCKED);
            if let Some(text) = broken {
                std::fs::write(dir.path().join("stats.json"), text).unwrap();
            }
            let (_s, state) = fresh_state();
            listing::save_stats(
                &state,
                &listing::parse_stats(stats_json().as_bytes()).unwrap(),
            )
            .unwrap();
            let got = refresh(&state, &base);
            assert!(got.fresh, "{broken:?}");
            assert!(got.notice.is_none(), "{broken:?}: {:?}", got.notice);
            assert_eq!(got.stats.unwrap().mods["a"].stars, 3, "{broken:?}");
        }
    }

    #[test]
    fn no_stats_anywhere_is_none() {
        let (_keep, base) = folder(LIST, BLOCKED);
        let (_s, state) = fresh_state();
        assert!(refresh(&state, &base).stats.is_none());
    }

    #[test]
    fn stats_come_from_the_stats_branch_unless_the_list_is_overridden() {
        let default = parse_base(None);
        assert_eq!(
            stats_base(&default),
            ListBase::Https(
                Url::parse("https://raw.githubusercontent.com/thekannen/cartouche-mods/stats/")
                    .unwrap()
            )
        );
        let folder = ListBase::Folder(PathBuf::from("C:/lists/test"));
        assert_eq!(stats_base(&folder), folder);
        let other = parse_base(Some("https://example.test/list/"));
        assert_eq!(stats_base(&other), other);
    }

    #[test]
    fn reads_list_from_folder() {
        let (_keep, base) = folder(LIST, BLOCKED);
        let (_s, state) = fresh_state();
        let got = refresh(&state, &base);
        assert!(got.fresh);
        assert_eq!(got.list.unwrap().mods[0].id, "a");
        assert!(got.notice.is_none());
        let cache = listing::load_cache(&state).unwrap();
        assert!(cache.list.is_some());
        assert_eq!(cache.blocklist.unwrap().blocked[0].id, "b");
    }

    #[test]
    fn list_fetch_failure_keeps_cache() {
        let (_s, state) = fresh_state();
        let cached = ListCache {
            fetched: 1_000_000,
            list: Some(listing::parse_list(LIST.as_bytes()).unwrap()),
            blocklist: Some(listing::parse_blocklist(BLOCKED.as_bytes()).unwrap()),
            companions: None,
        };
        listing::save_cache(&state, &cached).unwrap();
        let missing = tempfile::tempdir().unwrap();
        let base = ListBase::Folder(missing.path().join("nowhere"));
        let got = refresh(&state, &base);
        assert!(!got.fresh);
        assert_eq!(got.list, cached.list);
        let notice = got.notice.unwrap();
        assert!(
            notice.contains("using the copy from 1970-01-12"),
            "{notice}"
        );
        assert_eq!(listing::load_cache(&state), Some(cached));
    }

    const OLD_LIST: &str = r#"{"format":1,"mods":[{"app":"wonderdraft","id":"old","name":"O",
        "author":"x","description":"d","repo":"x/old","listed":"2026-12-01"}]}"#;
    const OLD_BLOCKED: &str = r#"{"format":1,"blocked":[]}"#;

    fn old_cache(state: &StateDir) -> ListCache {
        let cached = ListCache {
            fetched: 1_000_000,
            list: Some(listing::parse_list(OLD_LIST.as_bytes()).unwrap()),
            blocklist: Some(listing::parse_blocklist(OLD_BLOCKED.as_bytes()).unwrap()),
            companions: None,
        };
        listing::save_cache(state, &cached).unwrap();
        cached
    }

    /// A broken mods.json can't stop new blocks reaching users.
    #[test]
    fn a_broken_list_still_saves_new_blocks() {
        let (_keep, base) = folder("{ not json", BLOCKED);
        let (_s, state) = fresh_state();
        let cached = old_cache(&state);
        let got = refresh(&state, &base);
        assert!(!got.fresh);
        assert_eq!(got.list, cached.list, "the old list is kept");
        let notice = got.notice.unwrap();
        assert!(notice.contains("mods.json"), "{notice}");
        assert!(!notice.contains("blocked.json"), "{notice}");
        let saved = listing::load_cache(&state).unwrap();
        assert_eq!(saved.list, cached.list);
        assert_eq!(
            saved.blocklist.unwrap().blocked[0].id,
            "b",
            "new blocks saved"
        );
        assert!(saved.fetched > cached.fetched, "the blocklist is current");
    }

    #[test]
    fn a_broken_blocklist_keeps_the_old_blocks_and_saves_the_new_list() {
        let (_keep, base) = folder(LIST, "{ not json");
        let (_s, state) = fresh_state();
        let cached = old_cache(&state);
        let got = refresh(&state, &base);
        assert!(!got.fresh);
        assert_eq!(got.list.as_ref().unwrap().mods[0].id, "a");
        let notice = got.notice.unwrap();
        assert!(notice.contains("blocked.json"), "{notice}");
        assert!(notice.contains("1970-01-12"), "{notice}");
        let saved = listing::load_cache(&state).unwrap();
        assert_eq!(saved.list.unwrap().mods[0].id, "a");
        assert_eq!(saved.blocklist, cached.blocklist, "old blocks kept");
        assert_eq!(saved.fetched, cached.fetched, "the blocklist's age is kept");
    }

    #[test]
    fn no_cache_no_list_blocks_nothing() {
        let (_s, state) = fresh_state();
        let missing = tempfile::tempdir().unwrap();
        let base = ListBase::Folder(missing.path().join("nowhere"));
        let got = refresh(&state, &base);
        assert!(got.list.is_none());
        assert_eq!(got.notice.unwrap(), "Couldn't check the community list.");
        assert!(listing::load_cache(&state).is_none());
    }

    #[test]
    fn refuses_list_format_2() {
        let (_keep, base) = folder(r#"{"format":2,"mods":[]}"#, BLOCKED);
        let (_s, state) = fresh_state();
        let got = refresh(&state, &base);
        assert!(got.list.is_none());
        let notice = got.notice.unwrap();
        assert!(
            notice.contains("Update Cartouche to read the community list"),
            "{notice}"
        );
    }

    #[test]
    fn a_stale_cache_warns_and_a_fresh_one_does_not() {
        let (_s, state) = fresh_state();
        let missing = tempfile::tempdir().unwrap();
        let base = ListBase::Folder(missing.path().join("nowhere"));
        let mut cache = ListCache {
            fetched: now_secs() - 8 * 24 * 60 * 60,
            list: Some(listing::parse_list(LIST.as_bytes()).unwrap()),
            blocklist: None,
            companions: None,
        };
        listing::save_cache(&state, &cache).unwrap();
        let notice = refresh(&state, &base).notice.unwrap();
        assert!(notice.contains("more than 7 days old"), "{notice}");
        cache.fetched = now_secs();
        listing::save_cache(&state, &cache).unwrap();
        let notice = refresh(&state, &base).notice.unwrap();
        assert!(!notice.contains("7 days"), "{notice}");
    }

    #[test]
    fn dates_come_from_unix_seconds() {
        assert_eq!(date(0), "1970-01-01");
        assert_eq!(date(1_796_342_400), "2026-12-04");
    }

    #[test]
    fn the_base_is_built_in_unless_overridden() {
        let ListBase::Https(url) = parse_base(None) else {
            panic!("default is a web address");
        };
        assert_eq!(url.as_str(), DEFAULT_BASE);
        let ListBase::Https(url) = parse_base(Some("https://example.com/list")) else {
            panic!("https override");
        };
        assert_eq!(url.as_str(), "https://example.com/list/");
        assert!(
            matches!(parse_base(Some("http://example.com/")), ListBase::Https(u) if u.as_str() == DEFAULT_BASE)
        );
        assert!(matches!(
            parse_base(Some("relative/dir")),
            ListBase::Https(_)
        ));
        let abs = std::env::temp_dir();
        assert_eq!(
            parse_base(Some(abs.to_str().unwrap())),
            ListBase::Folder(abs)
        );
    }

    const COMPANIONS: &str = r#"{"format":1,"approved":[{"app":"wonderdraft","repo":"x/hello",
        "sha256":"sha256:abababababababababababababababababababababababababababababababab",
        "date":"2026-12-06","by":"virustotal"}]}"#;

    #[test]
    fn refresh_reads_companions() {
        let (keep, base) = folder(LIST, BLOCKED);
        std::fs::write(keep.path().join("companions.json"), COMPANIONS).unwrap();
        let (_s, state) = fresh_state();
        let got = refresh(&state, &base);
        assert!(got.fresh);
        let cache = listing::load_cache(&state).unwrap();
        let companions = cache.companions.unwrap();
        assert_eq!(companions.approved[0].repo, "x/hello");
    }

    #[test]
    fn malformed_companions_is_none_and_list_still_refreshes() {
        let (keep, base) = folder(LIST, BLOCKED);
        std::fs::write(keep.path().join("companions.json"), "{ not json").unwrap();
        let (_s, state) = fresh_state();
        let got = refresh(&state, &base);
        assert!(got.fresh);
        assert_eq!(got.notice, None);
        let cache = listing::load_cache(&state).unwrap();
        assert!(cache.list.is_some());
        assert!(cache.blocklist.is_some());
        assert_eq!(cache.companions, None);
    }

    #[test]
    fn missing_companions_is_none() {
        let (_keep, base) = folder(LIST, BLOCKED);
        let (_s, state) = fresh_state();
        let got = refresh(&state, &base);
        assert!(got.fresh);
        assert_eq!(listing::load_cache(&state).unwrap().companions, None);
    }

    #[test]
    fn a_read_failure_drops_cached_approvals_but_not_the_list() {
        let (_keep, base) = folder(LIST, BLOCKED);
        let (_s, state) = fresh_state();
        let mut cached = old_cache(&state);
        cached.companions = Some(listing::parse_companions(COMPANIONS.as_bytes()).unwrap());
        listing::save_cache(&state, &cached).unwrap();
        refresh(&state, &base);
        assert_eq!(listing::load_cache(&state).unwrap().companions, None);
    }
}

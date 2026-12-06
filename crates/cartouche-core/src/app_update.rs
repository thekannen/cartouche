//! Is a newer Cartouche released? Each release carries `latest.json`
//! (`{"format":1,"version":"X.Y.Z"}`), read from the newest release's
//! downloads. The check only tells: the release page link is built here from
//! the version, never taken from the file, and nothing is downloaded or run.
//! Update now (`self_update::download`) is what downloads, and only on request.

use crate::net::{self, ListBase};
use serde::Deserialize;
use std::time::{Duration, Instant};

/// Where the newest release's files are downloaded from.
const DEFAULT_BASE: &str = "https://github.com/thekannen/cartouche/releases/latest/download/";
/// Each release's page is `RELEASE_PAGE` + `v<version>`.
const RELEASE_PAGE: &str = "https://github.com/thekannen/cartouche/releases/tag/v";
pub const LATEST_FILE: &str = "latest.json";
/// `latest.json` is a few dozen bytes; anything much larger is not ours.
const MAX_LATEST_BYTES: u64 = 4 * 1024;
const MAX_VERSION_LEN: usize = 32;
const CHECK_TIME: Duration = Duration::from_secs(20);

/// `CARTOUCHE_UPDATE_URL` (an `https://` URL or an absolute folder holding
/// `latest.json`, for development and tests) or the newest release's
/// downloads. Anything else in the variable is ignored.
pub fn update_base() -> ListBase {
    let over = std::env::var("CARTOUCHE_UPDATE_URL").ok();
    net::parse_base_or(over.as_deref(), DEFAULT_BASE)
}

#[derive(Deserialize)]
struct Latest {
    format: u32,
    version: String,
}

/// The version `latest.json` names, checked: format 1, and a version of
/// three dotted numbers without leading zeros, with an optional
/// `-prerelease`.
pub fn parse_latest(bytes: &[u8]) -> Result<String, String> {
    let latest: Latest =
        serde_json::from_slice(bytes).map_err(|e| format!("{LATEST_FILE} is not readable: {e}"))?;
    if latest.format != 1 {
        return Err(format!(
            "{LATEST_FILE} has format {}; this Cartouche reads format 1.",
            latest.format
        ));
    }
    if !valid_version(&latest.version) {
        return Err(format!(
            "{LATEST_FILE} names no version Cartouche can read."
        ));
    }
    Ok(latest.version)
}

/// A version `latest.json` may name (see `parse_latest`).
pub fn valid_version(version: &str) -> bool {
    version.len() <= MAX_VERSION_LEN && parts(version).is_some()
}

/// Three dotted numbers and the prerelease's dot-separated parts
/// (ASCII letters, digits and `-`), or `None`.
fn parts(version: &str) -> Option<(Vec<u64>, Vec<&str>)> {
    let (numbers, pre) = match version.split_once('-') {
        Some((n, p)) => (n, Some(p)),
        None => (version, None),
    };
    // Digits only, and no leading zero (semver's rule).
    let number = |p: &str| {
        let digits = !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit());
        (digits && (p == "0" || !p.starts_with('0')))
            .then(|| p.parse::<u64>().ok())
            .flatten()
    };
    let numbers: Vec<u64> = numbers.split('.').map(number).collect::<Option<_>>()?;
    if numbers.len() != 3 {
        return None;
    }
    let pre: Vec<&str> = match pre {
        None => Vec::new(),
        Some(p) => p.split('.').collect(),
    };
    let good = |p: &&str| {
        !p.is_empty()
            && p.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            && (!p.bytes().all(|b| b.is_ascii_digit()) || number(p).is_some())
    };
    pre.iter().all(good).then_some((numbers, pre))
}

/// `available` is a later release than `current`. Dotted numbers compare
/// numerically (missing parts are zero); at equal numbers a prerelease
/// (`1.1.0-rc.1`) comes before the release (`1.1.0`), and prereleases
/// compare part by part, numbers numerically. Unparsable versions are
/// never newer.
pub fn is_newer(current: &str, available: &str) -> bool {
    use std::cmp::Ordering;
    let (Some((mut a, a_pre)), Some((mut b, b_pre))) = (parts(current), parts(available)) else {
        return false;
    };
    let n = a.len().max(b.len());
    a.resize(n, 0);
    b.resize(n, 0);
    let order = a
        .cmp(&b)
        .then_with(|| match (a_pre.is_empty(), b_pre.is_empty()) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Greater,
            (false, true) => Ordering::Less,
            (false, false) => {
                let one = |x: &str, y: &str| match (x.parse::<u64>(), y.parse::<u64>()) {
                    (Ok(x), Ok(y)) => x.cmp(&y),
                    (Ok(_), Err(_)) => Ordering::Less,
                    (Err(_), Ok(_)) => Ordering::Greater,
                    (Err(_), Err(_)) => x.cmp(y),
                };
                a_pre
                    .iter()
                    .zip(&b_pre)
                    .map(|(x, y)| one(x, y))
                    .find(|o| o.is_ne())
                    .unwrap_or_else(|| a_pre.len().cmp(&b_pre.len()))
            }
        });
    order.is_lt()
}

/// The release's page, where the user downloads it.
pub fn release_page(version: &str) -> String {
    format!("{RELEASE_PAGE}{version}")
}

/// What the check found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Available {
    pub version: String,
    pub page: String,
}

/// Reads `latest.json` from `base`: `Some` when it names a release later
/// than `current`.
pub fn check(base: &ListBase, current: &str) -> Result<Option<Available>, String> {
    let bytes = net::fetch_file(
        base,
        LATEST_FILE,
        Instant::now() + CHECK_TIME,
        MAX_LATEST_BYTES,
    )?;
    let version = parse_latest(&bytes)?;
    Ok(is_newer(current, &version).then(|| Available {
        page: release_page(&version),
        version,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn parse_latest_reads_a_checked_version() {
        assert_eq!(
            parse_latest(br#"{"format":1,"version":"1.2.0"}"#),
            Ok("1.2.0".to_string())
        );
        assert_eq!(
            parse_latest(br#"{"format":1,"version":"1.2.0-rc.1","notes":"x"}"#),
            Ok("1.2.0-rc.1".to_string())
        );
    }

    #[test]
    fn parse_latest_refuses_other_formats_and_odd_versions() {
        for bad in [
            &br#"{"format":2,"version":"1.2.0"}"#[..],
            br#"{"version":"1.2.0"}"#,
            br#"{"format":1,"version":"1"}"#,
            br#"{"format":1,"version":"v1.2.0"}"#,
            br#"{"format":1,"version":"1.2.0/../x"}"#,
            br#"{"format":1,"version":"1..2"}"#,
            br#"{"format":1,"version":"1.2.0-"}"#,
            br#"{"format":1,"version":"1.2.3.4.5"}"#,
            br#"{"format":1,"version":"1.2"}"#,
            br#"{"format":1,"version":"1.2.0.0"}"#,
            br#"{"format":1,"version":"01.2.0"}"#,
            br#"{"format":1,"version":"1.2.0-rc.01"}"#,
            br#"{"format":1,"version":"99999999999999999999.0.0"}"#,
            br#"{"format":1,"version":"1.2.0-rc 1"}"#,
            br#"{"format":1,"version":"1.2.0-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}"#,
            b"not json",
        ] {
            assert!(
                parse_latest(bad).is_err(),
                "{}",
                String::from_utf8_lossy(bad)
            );
        }
    }

    #[test]
    fn is_newer_orders_releases_and_prereleases() {
        assert!(is_newer("1.0.0", "1.0.1"));
        assert!(is_newer("1.9.0", "1.10.0"));
        assert!(!is_newer("1.0.0", "1.0.0"));
        assert!(!is_newer("1.0", "1.0.1"));
        assert!(!is_newer("1.1.0", "1.0.9"));
        assert!(is_newer("1.1.0-rc.1", "1.1.0"));
        assert!(!is_newer("1.1.0", "1.1.0-rc.1"));
        assert!(is_newer("1.1.0-rc.2", "1.1.0-rc.10"));
        assert!(is_newer("1.1.0-beta", "1.1.0-rc"));
        assert!(is_newer("1.0.0", "1.1.0-rc.1"));
        assert!(!is_newer("1.0.0", "garbage"));
        assert!(!is_newer("garbage", "1.0.0"));
    }

    #[test]
    fn release_page_is_built_from_the_version() {
        assert_eq!(
            release_page("1.2.0"),
            "https://github.com/thekannen/cartouche/releases/tag/v1.2.0"
        );
    }

    #[test]
    fn the_default_base_is_the_newest_releases_downloads() {
        let ListBase::Https(url) = net::parse_base_or(None, DEFAULT_BASE) else {
            panic!("expected the built-in address");
        };
        assert_eq!(
            url.join(LATEST_FILE).unwrap().as_str(),
            "https://github.com/thekannen/cartouche/releases/latest/download/latest.json"
        );
    }

    fn folder_with(text: &[u8]) -> (tempfile::TempDir, ListBase) {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(LATEST_FILE), text).unwrap();
        let base = ListBase::Folder(PathBuf::from(dir.path()));
        (dir, base)
    }

    #[test]
    fn check_names_a_newer_release_with_its_page() {
        let (_dir, base) = folder_with(br#"{"format":1,"version":"1.1.0"}"#);
        assert_eq!(
            check(&base, "1.0.0"),
            Ok(Some(Available {
                version: "1.1.0".into(),
                page: "https://github.com/thekannen/cartouche/releases/tag/v1.1.0".into(),
            }))
        );
    }

    #[test]
    fn check_is_quiet_when_current_or_ahead() {
        let (_dir, base) = folder_with(br#"{"format":1,"version":"1.0.0"}"#);
        assert_eq!(check(&base, "1.0.0"), Ok(None));
        assert_eq!(check(&base, "1.1.0"), Ok(None));
    }

    #[test]
    fn check_fails_on_a_missing_bad_or_large_file() {
        let dir = tempfile::tempdir().unwrap();
        let missing = ListBase::Folder(dir.path().join("none"));
        assert!(check(&missing, "1.0.0").is_err());
        let (_d1, bad) = folder_with(b"{}");
        assert!(check(&bad, "1.0.0").is_err());
        let mut big = br#"{"format":1,"version":"9.0.0","pad":""#.to_vec();
        big.extend(std::iter::repeat_n(b'x', 8 * 1024));
        big.extend(br#""}"#);
        let (_d2, large) = folder_with(&big);
        assert!(check(&large, "1.0.0").is_err());
    }
}

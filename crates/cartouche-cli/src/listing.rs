//! `cartouche check-listing`: the automated checks the community list runs
//! on every pull request (mod directory spec §7, §12.8). The release checks
//! themselves are `cartouche_core::listing::check_release`; this file only
//! fetches what they read, and asks GitHub about the licence and README.
//! The checks catch mistakes, not malice.

use cartouche_core::companion;
use cartouche_core::listing::{
    self, check_companion, check_download, check_release, check_release_manifest, check_zip_opens,
    hash_key,
};
use cartouche_core::net::{self, Client, FetchError, TOTAL_DOWNLOAD_TIME};
use cartouche_core::package::{MAX_ARCHIVE_BYTES, MAX_MANIFEST_BYTES};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Instant;
use url::Url;

/// What passed: the release's id and version.
pub struct Passed {
    pub id: String,
    pub version: String,
    /// The release's companion builds: each one's `hash_key` and download
    /// address, in the release's order.
    pub companions: Vec<(String, Url)>,
}

/// Where the release comes from: GitHub, or (debug builds only, for tests)
/// a folder holding `mod.json` and the ZIP its `download` names.
enum Source {
    Github(Client),
    Offline(PathBuf),
}

/// `CARTOUCHE_CHECK_OFFLINE_DIR`, honoured only in debug builds.
fn offline_dir() -> Option<PathBuf> {
    #[cfg(debug_assertions)]
    {
        std::env::var_os("CARTOUCHE_CHECK_OFFLINE_DIR")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    }
    #[cfg(not(debug_assertions))]
    {
        None
    }
}

fn deadline() -> Instant {
    Instant::now() + TOTAL_DOWNLOAD_TIME
}

fn read_capped(path: &Path, cap: u64) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .and_then(|f| f.take(cap + 1).read_to_end(&mut bytes))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if bytes.len() as u64 > cap {
        return Err(format!("{} is too large.", path.display()));
    }
    Ok(bytes)
}

/// Runs every check on `repo`'s latest release. `Err` holds one line per
/// problem. `repo` must already be a valid `owner/name`.
pub fn check_listing(
    repo: &str,
    id: Option<&str>,
    platforms: Option<&[String]>,
) -> Result<Passed, Vec<String>> {
    let source = match offline_dir() {
        Some(dir) => {
            eprintln!(
                "cartouche: reading the release from {} (CARTOUCHE_CHECK_OFFLINE_DIR); the licence and README are not checked.",
                dir.display()
            );
            Source::Offline(dir)
        }
        None => Source::Github(net::http_client().map_err(|e| vec![e])?),
    };

    let manifest_url = listing::listed_manifest_url(repo);
    let manifest = match &source {
        Source::Offline(dir) => read_capped(&dir.join("mod.json"), MAX_MANIFEST_BYTES),
        Source::Github(client) => {
            net::fetch(client, &manifest_url, &[], deadline(), MAX_MANIFEST_BYTES)
        }
    }
    .map_err(|e| {
        vec![format!(
            "Couldn't read the latest release's mod.json ({manifest_url}): {e}"
        )]
    })?;

    let (release, problems) = check_release_manifest(&manifest, repo, id);
    let Some(release) = release else {
        return Err(problems);
    };
    // Nothing is fetched from a download outside the repo's releases.
    let Ok(download) = check_download(repo, &release.download) else {
        return Err(problems);
    };
    let zip = match &source {
        Source::Offline(dir) => {
            let name = download
                .path_segments()
                .and_then(|mut s| s.next_back())
                .unwrap_or_default()
                .to_string();
            read_capped(&dir.join(name), MAX_ARCHIVE_BYTES)
        }
        Source::Github(client) => net::fetch(client, &download, &[], deadline(), MAX_ARCHIVE_BYTES),
    };
    let mut problems = match zip {
        Ok(zip) => check_release(&manifest, &zip, repo, id),
        Err(e) => {
            let mut problems = problems;
            problems.push(format!("Couldn't download the ZIP ({download}): {e}"));
            problems
        }
    };
    problems.extend(listing::platforms_problem(
        platforms,
        release.manifest.platforms.as_deref(),
    ));

    let mut companions = Vec::new();
    for c in &release.companions {
        // A companion that `check_release_manifest` refused is reported there.
        if let (Ok(url), Ok(hex)) = (check_companion(repo, c), c.sha256_hex()) {
            match fetch_companion(&source, &url, &hex) {
                Ok(()) => companions.push((hash_key(&hex), url)),
                Err(e) => problems.push(e),
            }
        }
    }

    if let Source::Github(client) = &source {
        problems.extend(repo_problems(client, repo));
    }
    if problems.is_empty() {
        Ok(Passed {
            id: release.manifest.id,
            version: release.manifest.version,
            companions,
        })
    } else {
        Err(problems)
    }
}

/// An offline release folder's copy of a companion: the file named as the
/// download's last path segment, else `companion.zip`.
fn offline_companion(dir: &Path, url: &Url) -> PathBuf {
    url.path_segments()
        .and_then(|mut s| s.next_back())
        .map(|name| dir.join(name))
        .filter(|path| path.is_file())
        .unwrap_or_else(|| dir.join("companion.zip"))
}

/// Fetches the companion's ZIP, checks its sha256 against `hex` and that it
/// opens as a ZIP.
fn fetch_companion(source: &Source, url: &Url, hex: &str) -> Result<(), String> {
    let mut bytes = Vec::new();
    let from: Box<dyn Read> = match source {
        Source::Offline(dir) => Box::new(
            std::fs::File::open(offline_companion(dir, url))
                .map_err(|e| format!("Couldn't read the companion ({url}): {e}"))?,
        ),
        Source::Github(client) => Box::new(
            net::response(client, url, deadline())
                .map_err(|e| format!("Couldn't download the companion ({url}): {e}"))?,
        ),
    };
    let (_, digest) =
        net::copy_capped(from, &mut bytes, deadline(), companion::MAX_COMPANION_BYTES)
            .map_err(|e| format!("Couldn't download the companion ({url}): {e}"))?;
    net::check_digest(Some(hex), &digest, "companion")?;
    check_zip_opens(&bytes)
}

/// The licence (GitHub's detected SPDX id, on the OSI list) and the README,
/// through GitHub's API (`GITHUB_TOKEN` when set, for the rate limit).
fn repo_problems(client: &Client, repo: &str) -> Vec<String> {
    let token = std::env::var("GITHUB_TOKEN")
        .ok()
        .filter(|t| !t.trim().is_empty())
        .map(|t| format!("Bearer {}", t.trim()));
    let mut headers = vec![
        ("Accept", "application/vnd.github+json"),
        ("X-GitHub-Api-Version", "2022-11-28"),
    ];
    if let Some(token) = &token {
        headers.push(("Authorization", token.as_str()));
    }
    let api = |what: &str| {
        let url = format!("https://api.github.com/repos/{repo}/{what}");
        let url = net::https_url(&url).map_err(|message| FetchError {
            status: None,
            message,
        })?;
        net::fetch_status(client, &url, &headers, deadline(), MAX_MANIFEST_BYTES * 16)
    };
    repo_problems_from(api("license"), api("readme"))
}

/// The licence and README problems from GitHub's two answers. "Not found"
/// is the HTTP 404 status, never a match on the error's text.
fn repo_problems_from(
    licence: Result<Vec<u8>, FetchError>,
    readme: Result<Vec<u8>, FetchError>,
) -> Vec<String> {
    let not_found = |e: &FetchError| e.status == Some(404);
    let mut problems = Vec::new();
    match licence {
        Ok(body) => problems.extend(listing::licence_problem(&body)),
        Err(e) if not_found(&e) => {
            problems.push("GitHub detected no licence in the repo.".to_string())
        }
        Err(e) => problems.push(format!(
            "Couldn't read the repo's licence from GitHub: {}",
            e.message
        )),
    }
    match readme {
        Ok(_) => {}
        Err(e) if not_found(&e) => problems.push("The repo has no README.".to_string()),
        Err(e) => problems.push(format!(
            "Couldn't check the repo's README on GitHub: {}",
            e.message
        )),
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    fn failed(status: Option<u16>, message: &str) -> FetchError {
        FetchError {
            status,
            message: message.to_string(),
        }
    }

    /// "Not found" comes from the HTTP status, never from the error's text.
    #[test]
    fn not_found_is_the_404_status() {
        let problems = repo_problems_from(
            Err(failed(Some(404), "HTTP status client error")),
            Err(failed(Some(404), "HTTP status client error")),
        );
        assert_eq!(
            problems,
            [
                "GitHub detected no licence in the repo.",
                "The repo has no README."
            ]
        );
        let problems = repo_problems_from(
            Err(failed(Some(500), "error 404 in the text")),
            Err(failed(None, "timed out after 404 ms")),
        );
        assert_eq!(
            problems,
            [
                "Couldn't read the repo's licence from GitHub: error 404 in the text",
                "Couldn't check the repo's README on GitHub: timed out after 404 ms"
            ]
        );
        let problems =
            repo_problems_from(Ok(br#"{"license":{"spdx_id":"MIT"}}"#.to_vec()), Ok(vec![]));
        assert!(problems.is_empty(), "{problems:?}");
    }
}

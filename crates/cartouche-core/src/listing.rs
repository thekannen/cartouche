//! The community list, the blocklist, version comparison and the listing
//! checks (mod directory spec §6, §7, §12). Pure data and rules: fetching
//! lives in `net`.

use crate::manifest::Manifest;
use crate::settings::{write_atomic, Settings};
use crate::state::StateDir;
use serde::{Deserialize, Serialize};
use url::Url;

/// The program this build manages. Entries for any other app are skipped.
pub const APP: &str = "wonderdraft";

const FORMAT: u32 = 1;
const STALE_AFTER_SECS: u64 = 7 * 24 * 60 * 60;

#[derive(Debug, thiserror::Error)]
pub enum ListError {
    #[error("Update Cartouche to read the community list")]
    Format,
    #[error("The community list is not valid: {0}")]
    Invalid(#[from] serde_json::Error),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListEntry {
    pub app: String,
    pub id: String,
    pub name: String,
    pub author: String,
    pub description: String,
    pub repo: String,
    pub listed: String,
    /// Optional: the systems the mod runs on, as its release `mod.json` says
    /// (`platform`). None means every system.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub platforms: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModList {
    pub format: u32,
    pub mods: Vec<ListEntry>,
}

/// `"*"` (every version) or a list of exact versions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Versions {
    All,
    Exact(Vec<String>),
}

impl Serialize for Versions {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Versions::All => s.serialize_str("*"),
            Versions::Exact(v) => v.serialize(s),
        }
    }
}

impl<'de> Deserialize<'de> for Versions {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Raw {
            One(String),
            Many(Vec<String>),
        }
        match Raw::deserialize(d)? {
            Raw::One(s) if s == "*" => Ok(Versions::All),
            Raw::One(_) => Err(serde::de::Error::custom(
                "versions must be \"*\" or a list of versions",
            )),
            Raw::Many(v) => Ok(Versions::Exact(v)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockEntry {
    pub app: String,
    pub id: String,
    pub repo: String,
    pub versions: Versions,
    #[serde(default)]
    pub hashes: Vec<String>,
    pub reason: String,
    pub date: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Blocklist {
    pub format: u32,
    pub blocked: Vec<BlockEntry>,
}

/// One companion build the community list approves: a repo and the exact
/// hash of the file Cartouche downloads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Approval {
    pub app: String,
    pub repo: String,
    pub sha256: String,
    pub date: String,
    /// `"virustotal"` or `"maintainer"`.
    pub by: String,
    #[serde(default)]
    pub note: String,
}

/// The list's `companions.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Companions {
    pub format: u32,
    pub approved: Vec<Approval>,
}

fn is_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10
        && b.iter().enumerate().all(|(i, c)| {
            if i == 4 || i == 7 {
                *c == b'-'
            } else {
                c.is_ascii_digit()
            }
        })
}

fn check_approval(a: &Approval) -> Result<(), String> {
    let hex = a.sha256.strip_prefix("sha256:").unwrap_or("");
    if hex.len() != 64 || !hex.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f')) {
        return Err(format!(
            "{}: sha256 must be \"sha256:\" and 64 lowercase hex digits.",
            a.repo
        ));
    }
    match a.by.as_str() {
        "virustotal" => {}
        "maintainer" if !a.note.trim().is_empty() => {}
        "maintainer" => return Err(format!("{}: a maintainer approval needs a note.", a.repo)),
        other => return Err(format!("{}: \"{other}\" is not a valid approver.", a.repo)),
    }
    if !is_date(&a.date) {
        return Err(format!("{}: date must be YYYY-MM-DD.", a.repo));
    }
    Ok(())
}

/// Any invalid entry makes the whole file an error, so it approves nothing.
pub fn parse_companions(bytes: &[u8]) -> Result<Companions, ListError> {
    check_format(bytes)?;
    let list: Companions = serde_json::from_slice(bytes)?;
    for entry in &list.approved {
        check_approval(entry).map_err(|m| ListError::Invalid(serde::de::Error::custom(m)))?;
    }
    Ok(list)
}

/// Whether the list approves this repo's companion with this exact hash
/// (any spelling of it). With no list read, nothing is approved.
pub fn is_approved(list: Option<&Companions>, repo: &str, sha256_hex: &str) -> bool {
    let key = hash_key(sha256_hex);
    list.is_some_and(|l| {
        l.approved.iter().any(|a| {
            a.app == APP && a.repo.eq_ignore_ascii_case(repo.trim()) && hash_key(&a.sha256) == key
        })
    })
}

/// The blocklist entry that names this companion's hash, for this app.
pub fn companion_blocked<'a>(list: &'a Blocklist, sha256_hex: &str) -> Option<&'a BlockEntry> {
    let key = hash_key(sha256_hex);
    list.blocked
        .iter()
        .filter(|e| e.app == APP)
        .find(|e| e.hashes.iter().any(|h| hash_key(h) == key))
}

fn check_format(bytes: &[u8]) -> Result<(), ListError> {
    let value: serde_json::Value = serde_json::from_slice(bytes)?;
    match value.get("format").and_then(|f| f.as_u64()) {
        Some(f) if f == u64::from(FORMAT) => Ok(()),
        _ => Err(ListError::Format),
    }
}

/// A listed mod's GitHub stars and release ZIP downloads, from the list's
/// daily `stats.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModStats {
    pub stars: u64,
    pub downloads: u64,
}

/// The community list's `stats.json`: per mod id, written once a day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stats {
    pub format: u32,
    pub updated: String,
    pub mods: std::collections::BTreeMap<String, ModStats>,
}

/// `stats.json`'s own format number, apart from the list's.
const STATS_FORMAT: u64 = 1;

pub fn parse_stats(bytes: &[u8]) -> Result<Stats, ListError> {
    let value: serde_json::Value = serde_json::from_slice(bytes)?;
    if value.get("format").and_then(|f| f.as_u64()) != Some(STATS_FORMAT) {
        return Err(ListError::Format);
    }
    Ok(serde_json::from_value(value)?)
}

pub fn load_stats(state: &StateDir) -> Option<Stats> {
    let bytes = std::fs::read(state.stats_cache()).ok()?;
    serde_json::from_slice(&bytes).ok()
}

pub fn save_stats(state: &StateDir, stats: &Stats) -> std::io::Result<()> {
    let bytes = serde_json::to_vec_pretty(stats).map_err(std::io::Error::other)?;
    write_atomic(&state.stats_cache(), &bytes)
}

pub fn parse_list(bytes: &[u8]) -> Result<ModList, ListError> {
    check_format(bytes)?;
    Ok(serde_json::from_slice(bytes)?)
}

pub fn parse_blocklist(bytes: &[u8]) -> Result<Blocklist, ListError> {
    check_format(bytes)?;
    Ok(serde_json::from_slice(bytes)?)
}

/// The entries for this app (`APP`).
pub fn wonderdraft_entries(list: &ModList) -> Vec<&ListEntry> {
    list.mods.iter().filter(|e| e.app == APP).collect()
}

/// Where an installed mod came from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum ModSource {
    Listed {
        repo: String,
    },
    Link {
        url: String,
    },
    /// A ZIP chosen on disk: its file name only, never its path.
    Zip {
        file: String,
    },
}

/// The GitHub `owner/name` a source names: a listed repo, or a pasted
/// `https://github.com/owner/name/...` link.
pub fn source_repo(source: Option<&ModSource>) -> Option<String> {
    match source? {
        ModSource::Listed { repo } => Some(repo.clone()),
        ModSource::Zip { .. } => None,
        ModSource::Link { url } => {
            let rest = url.strip_prefix("https://github.com/")?;
            let mut parts = rest.split('/');
            let owner = parts.next().filter(|s| !s.is_empty())?;
            let name = parts.next()?;
            let name = name.split(['?', '#']).next().unwrap_or("");
            let name = name.strip_suffix(".git").unwrap_or(name);
            if name.is_empty() {
                return None;
            }
            let owner = owner.split(['?', '#']).next().unwrap_or("");
            if owner.is_empty() {
                return None;
            }
            Some(format!("{owner}/{name}"))
        }
    }
}

/// Hashes compare as text, trimmed and with lower-case hex.
fn same_hash(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
}

/// The blocklist entry that blocks this mod, if any (spec §12.3). By files,
/// any mod: `package_hash` (the mod folder's `hash::package_hash`; `None`
/// when not computed) is in the entry's `hashes`. By name, GitHub sources
/// only: the recorded source is a listed repo or a `github.com` link, the id
/// matches, the entry's repo is `"*"` or that repo, and `versions` covers
/// `version`. A mod with no recorded source, or a link on another host, is
/// matched by files only: ids are not namespaced, so an id alone would catch
/// developers' working copies and unrelated mods.
pub fn blocked_by<'a>(
    list: &'a Blocklist,
    id: &str,
    source: Option<&ModSource>,
    version: &str,
    package_hash: Option<&str>,
) -> Option<&'a BlockEntry> {
    let repo = source_repo(source);
    list.blocked.iter().filter(|e| e.app == APP).find(|e| {
        let by_files = package_hash.is_some_and(|h| e.hashes.iter().any(|x| same_hash(x, h)));
        let by_name = repo.as_deref().is_some_and(|r| {
            e.id == id
                && match &e.versions {
                    Versions::All => true,
                    Versions::Exact(v) => v.iter().any(|x| same_version(x, version)),
                }
                && (e.repo == "*" || r.eq_ignore_ascii_case(&e.repo))
        });
        by_files || by_name
    })
}

/// Whether any entry for this app can match by files, so a caller knows
/// whether a mod's package hash is worth computing.
pub fn has_hashes(list: &Blocklist) -> bool {
    list.blocked
        .iter()
        .any(|e| e.app == APP && !e.hashes.is_empty())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Newer {
    Yes,
    Different,
    No,
}

fn dotted(v: &str) -> Option<Vec<u64>> {
    v.split('.').map(|p| p.parse::<u64>().ok()).collect()
}

/// Zero-padded dotted numbers when both parse, otherwise trimmed text.
fn version_order(a: &str, b: &str) -> Option<std::cmp::Ordering> {
    let (mut a, mut b) = (dotted(a.trim())?, dotted(b.trim())?);
    let n = a.len().max(b.len());
    a.resize(n, 0);
    b.resize(n, 0);
    Some(a.cmp(&b))
}

fn same_version(a: &str, b: &str) -> bool {
    match version_order(a, b) {
        Some(o) => o.is_eq(),
        None => a.trim() == b.trim(),
    }
}

/// Dotted numbers compare numerically (missing parts are zero). Anything
/// else is `Different` when the text differs, `No` when it is the same.
pub fn compare_versions(installed: &str, available: &str) -> Newer {
    match version_order(installed, available) {
        Some(o) if o.is_lt() => Newer::Yes,
        Some(_) => Newer::No,
        None if same_version(installed, available) => Newer::No,
        None => Newer::Different,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListCache {
    pub fetched: u64,
    pub list: Option<ModList>,
    pub blocklist: Option<Blocklist>,
    /// The approved companions; `None` when `companions.json` could not be
    /// read, so nothing is approved.
    #[serde(default)]
    pub companions: Option<Companions>,
}

pub fn load_cache(state: &StateDir) -> Option<ListCache> {
    let bytes = std::fs::read(state.list_cache()).ok()?;
    serde_json::from_slice(&bytes).ok()
}

pub fn save_cache(state: &StateDir, cache: &ListCache) -> std::io::Result<()> {
    let bytes = serde_json::to_vec_pretty(cache).map_err(std::io::Error::other)?;
    write_atomic(&state.list_cache(), &bytes)
}

pub fn cache_is_stale(cache: &ListCache, now: u64) -> bool {
    now.saturating_sub(cache.fetched) > STALE_AFTER_SECS
}

/// The first-use notice (spec §10), shown once before the first mod that
/// isn't ours is switched on. The manager's window shows the same text.
pub const NOTICE: &str = "Mods are made by other people and run inside Wonderdraft with full access to your computer, like Wonderdraft itself. Only turn on mods from authors you trust. A listed mod's first version was read before listing; its updates were not. Cartouche and its owner are not responsible for what mods do.";

/// Our own mods: switching them on needs no first-use notice, but only when
/// installed from one of our GitHub repos (`OUR_OWNER`); the id alone doesn't count.
const OURS: &[&str] = &["worldmap-mcp", "example-hello"];
const OUR_OWNER: &str = "thekannen";

pub fn is_ours(settings: &Settings, id: &str) -> bool {
    OURS.contains(&id)
        && match settings.sources.get(id) {
            Some(ModSource::Listed { repo }) => repo
                .split_once('/')
                .is_some_and(|(owner, _)| owner.eq_ignore_ascii_case(OUR_OWNER)),
            Some(ModSource::Link { url }) => url
                .to_ascii_lowercase()
                .starts_with(&format!("https://github.com/{OUR_OWNER}/")),
            Some(ModSource::Zip { .. }) | None => false,
        }
}

/// Switching on a mod that isn't ours (and isn't on already) needs the
/// first-use notice accepted once.
pub fn needs_notice(settings: &Settings, id: &str) -> bool {
    !settings.notice_accepted
        && !is_ours(settings, id)
        && !settings.enabled.get(id).copied().unwrap_or(false)
}

/// `owner/name` with GitHub's characters only, so a list entry can't steer
/// a request to another path.
pub fn valid_repo(repo: &str) -> bool {
    let mut parts = repo.split('/');
    let (Some(owner), Some(name), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    let ok = |part: &str| {
        !part.is_empty()
            && part != "."
            && part != ".."
            && part
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
    };
    ok(owner) && ok(name)
}

/// `https://github.com/<repo>/releases/latest/download/mod.json`
pub fn listed_manifest_url(repo: &str) -> Url {
    let mut url = Url::parse("https://github.com/").expect("constant address");
    if let Ok(mut path) = url.path_segments_mut() {
        path.clear().extend(
            repo.split('/')
                .chain(["releases", "latest", "download", "mod.json"]),
        );
    }
    url
}

/// A listed release's ZIP must be a GitHub release download of the same repo
/// (owner and name compared without case). Pure: no network.
pub fn check_download(repo: &str, download: &str) -> Result<Url, String> {
    let refused = || {
        format!("The release for {repo} points its download outside {repo}'s GitHub releases. Nothing was installed.")
    };
    let url = crate::net::https_url(download).map_err(|_| refused())?;
    let prefix = format!("/{repo}/releases/download/").to_ascii_lowercase();
    if url.host_str() != Some("github.com")
        || url.port().is_some()
        || !url.path().to_ascii_lowercase().starts_with(&prefix)
    {
        return Err(refused());
    }
    Ok(url)
}

/// A release's `mod.json` asset: the mod's manifest plus where its ZIP is
/// and the ZIP's SHA-256 (spec §6).
///
/// Its programs: `companion` (one build; the only field Cartouche 1.2.0 and
/// earlier read) and `companions` (a list, one build per platform). Both
/// are read, `companion` first. A build that is not a valid `Companion`
/// costs the mod nothing: it is left out, with the reason in
/// `companion_problems`, which the listing checks (`check_release_manifest`)
/// report. A second build for the same platform is left out too, unless it
/// is the same build (the usual way to keep `companion` for older Cartouche).
#[derive(Debug, Clone, Deserialize)]
#[serde(from = "RawRelease")]
pub struct Release {
    pub manifest: Manifest,
    pub download: String,
    pub sha256: Option<String>,
    /// Every readable build, one per platform, `companion` first.
    pub companions: Vec<Companion>,
    /// Why a build was given but left out.
    pub companion_problems: Vec<String>,
}

/// A `Release` as written, its companions not yet read.
#[derive(Deserialize)]
struct RawRelease {
    #[serde(flatten)]
    manifest: Manifest,
    download: String,
    sha256: Option<String>,
    #[serde(default)]
    companion: Option<serde_json::Value>,
    #[serde(default)]
    companions: Option<serde_json::Value>,
}

impl From<RawRelease> for Release {
    fn from(raw: RawRelease) -> Self {
        let mut companions: Vec<Companion> = Vec::new();
        let mut companion_problems = Vec::new();
        let mut take = |value: serde_json::Value, field: &str| match serde_json::from_value::<
            Companion,
        >(value)
        {
            Err(e) => companion_problems.push(format!("The release's {field} is not valid: {e}")),
            Ok(c) => match companions.iter().find(|have| have.platform == c.platform) {
                None => companions.push(c),
                Some(have) if *have == c => {}
                Some(_) => companion_problems.push(format!(
                    "The release offers two different companions for {}; only the first is used.",
                    c.platform
                )),
            },
        };
        if let Some(value) = raw.companion {
            take(value, "companion");
        }
        match raw.companions {
            None => {}
            Some(serde_json::Value::Array(list)) => {
                for value in list {
                    take(value, "companions entry");
                }
            }
            Some(_) => companion_problems
                .push("The release's companions must be a list of companions.".to_string()),
        }
        Release {
            manifest: raw.manifest,
            download: raw.download,
            sha256: raw.sha256,
            companions,
            companion_problems,
        }
    }
}

impl Release {
    /// The build for this computer (`companion_platforms_here`, in that
    /// order of preference); else the first build, which then does not run
    /// here; `None` when the release offers no program.
    pub fn companion(&self) -> Option<&Companion> {
        companion_platforms_here()
            .iter()
            .find_map(|p| self.companions.iter().find(|c| c.platform == *p))
            .or_else(|| self.companions.first())
    }
}

/// The platforms a companion program may be built for.
pub const COMPANION_PLATFORMS: [&str; 5] = [
    "windows-x64",
    "linux-x64",
    "macos-arm64",
    "macos-x64",
    "macos-universal",
];

/// The companion platforms that run on this computer, best first. Windows
/// and Linux Cartouche are x64 builds; on a Mac, a build for its own
/// processor comes before a universal one.
pub fn companion_platforms_here() -> &'static [&'static str] {
    companion_platforms_on(crate::platform::current(), std::env::consts::ARCH)
}

/// `companion_platforms_here` for `system` (as `platform::current` names
/// it) and `arch` (as `std::env::consts::ARCH` does).
pub fn companion_platforms_on(system: &str, arch: &str) -> &'static [&'static str] {
    match (system, arch) {
        ("windows", _) => &["windows-x64"],
        ("macos", "aarch64") => &["macos-arm64", "macos-universal"],
        ("macos", _) => &["macos-x64", "macos-universal"],
        _ => &["linux-x64"],
    }
}

/// Whether a companion built for `platform` runs on this computer.
pub fn companion_runs_here(platform: &str) -> bool {
    companion_platforms_here().contains(&platform)
}

/// A program a release may offer alongside its mod: where its ZIP is, the
/// ZIP's SHA-256, and the platform it runs on (one of `COMPANION_PLATFORMS`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Companion {
    pub download: String,
    pub sha256: String,
    pub platform: String,
}

impl Companion {
    /// The companion's `sha256`, lowercase, when it is 64 hex digits.
    pub fn sha256_hex(&self) -> Result<String, String> {
        Some(self.sha256.trim().to_ascii_lowercase())
            .filter(|value| value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit()))
            .ok_or_else(|| {
                "The companion needs \"sha256\": the ZIP's SHA-256 as 64 hex digits.".to_string()
            })
    }
}

/// A companion's problem, if any: a well-formed hash, a known platform, and
/// a download in `repo`'s GitHub releases. Pure: no network.
pub fn check_companion(repo: &str, c: &Companion) -> Result<Url, String> {
    c.sha256_hex()?;
    if !COMPANION_PLATFORMS.contains(&c.platform.as_str()) {
        return Err(format!(
            "The companion is for {:?}, not one of {}.",
            c.platform,
            COMPANION_PLATFORMS.join(", ")
        ));
    }
    check_download(repo, &c.download)
}

/// Whether `bytes` open as a ZIP (the central directory is read; nothing is
/// extracted).
pub fn check_zip_opens(bytes: &[u8]) -> Result<(), String> {
    zip::ZipArchive::new(std::io::Cursor::new(bytes))
        .map(|_| ())
        .map_err(|e| format!("The companion's ZIP can't be read: {e}"))
}

/// A hash as `"sha256:<64 lowercase hex>"`, from bare hex (any case, any
/// surrounding whitespace) or an already prefixed spelling.
pub fn hash_key(hex: &str) -> String {
    let hex = hex.trim();
    let hex = match hex.get(..7) {
        Some(prefix) if prefix.eq_ignore_ascii_case("sha256:") => &hex[7..],
        _ => hex,
    };
    format!("sha256:{}", hex.trim().to_ascii_lowercase())
}

impl Release {
    /// The release's `sha256`, lowercase, when it is 64 hex digits.
    pub fn sha256_hex(&self) -> Result<String, String> {
        self.sha256
            .as_deref()
            .map(|value| value.trim().to_ascii_lowercase())
            .filter(|value| value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit()))
            .ok_or_else(|| {
                "The release manifest needs \"sha256\": the ZIP's SHA-256 as 64 hex digits."
                    .to_string()
            })
    }
}

/// Licences GitHub may detect that the listing accepts (spec §12.8), by SPDX id.
pub const OSI_LICENCES: &[&str] = &[
    "MIT",
    "Apache-2.0",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "GPL-2.0",
    "GPL-3.0",
    "LGPL-2.1",
    "LGPL-3.0",
    "MPL-2.0",
    "ISC",
    "Unlicense",
    "Zlib",
    "AGPL-3.0",
    "EPL-2.0",
];

/// What is wrong with the licence in a GitHub `/repos/<repo>/license`
/// answer, if anything.
pub fn licence_problem(body: &[u8]) -> Option<String> {
    let value: serde_json::Value = match serde_json::from_slice(body) {
        Ok(value) => value,
        Err(e) => return Some(format!("GitHub's licence answer is not valid: {e}")),
    };
    match value
        .get("license")
        .and_then(|l| l.get("spdx_id"))
        .and_then(|s| s.as_str())
    {
        Some(id) if OSI_LICENCES.contains(&id) => None,
        Some(id) => Some(format!(
            "The repo's licence ({id}) is not one the list accepts: {}.",
            OSI_LICENCES.join(", ")
        )),
        None => Some("GitHub detected no licence in the repo.".to_string()),
    }
}

/// Files a listed ZIP must not contain: programs and native libraries
/// (spec §12.8), compared without case.
pub const NATIVE_EXTENSIONS: &[&str] = &[
    ".exe", ".dll", ".so", ".dylib", ".gdnlib", ".gdns", ".pck", ".jar",
];

/// The release-only listing checks (spec §7, §12.8), one line per problem;
/// none means it passes. `manifest` is the release's `mod.json` asset, `zip`
/// the ZIP it names. Pure: no network (the ZIP is unpacked into a temporary
/// folder for the package checks).
pub fn check_release(manifest: &[u8], zip: &[u8], repo: &str, id: Option<&str>) -> Vec<String> {
    let (release, mut problems) = check_release_manifest(manifest, repo, id);
    let Some(release) = release else {
        return problems;
    };
    if let Ok(expected) = release.sha256_hex() {
        use sha2::Digest;
        if crate::net::hex(&sha2::Sha256::digest(zip)) != expected {
            problems.push("The ZIP does not match the release mod.json's sha256.".into());
        }
    }
    let mut archive = match zip::ZipArchive::new(std::io::Cursor::new(zip)) {
        Ok(archive) => archive,
        Err(e) => {
            problems.push(format!("The ZIP can't be read: {e}"));
            return problems;
        }
    };
    for index in 0..archive.len() {
        // An entry that can't be read could hide anything: a problem, not skipped.
        let entry = match archive.by_index_raw(index) {
            Ok(entry) => entry,
            Err(e) => {
                problems.push(format!("The ZIP's entry {} can't be read: {e}", index + 1));
                continue;
            }
        };
        let name = entry.name().unwrap_or_default().into_owned();
        let lower = name.trim_end_matches('/').to_ascii_lowercase();
        let file = lower.rsplit('/').next().unwrap_or_default();
        // Versioned shared libraries too: libfoo.so.1.
        if NATIVE_EXTENSIONS.iter().any(|ext| lower.ends_with(ext)) || file.contains(".so.") {
            problems.push(format!("The ZIP holds a program or native library: {name}"));
        }
    }
    match staged_manifest(zip) {
        Ok(staged) if staged != release.manifest => {
            problems.push("The ZIP's mod.json does not match the release mod.json.".into())
        }
        Ok(_) => {}
        Err(e) => problems.push(format!("The ZIP fails the package checks: {e}")),
    }
    problems
}

/// The list entry's `platforms` against the release `mod.json`'s: each well
/// formed, and the same systems (order aside). `None` when they agree.
pub fn platforms_problem(listed: Option<&[String]>, release: Option<&[String]>) -> Option<String> {
    if let Some(problem) = listed.and_then(crate::platform::problem) {
        return Some(format!("The list entry's {problem}."));
    }
    let same = match (listed, release) {
        (None, None) => true,
        (Some(a), Some(b)) => a.len() == b.len() && a.iter().all(|p| b.contains(p)),
        _ => false,
    };
    let shown = |p: Option<&[String]>| match p {
        Some(list) => list.join(", "),
        None => "every system (no platforms field)".into(),
    };
    (!same).then(|| {
        format!(
            "The list entry says platforms {}, but the release mod.json says {}.",
            shown(listed),
            shown(release)
        )
    })
}

/// The checks that need only the release `mod.json`: it parses, names a
/// download in `repo`'s releases and a well-formed `sha256`, and has the
/// expected id. A ZIP should be fetched only when the release parsed and its
/// download passed (`check_download`).
pub fn check_release_manifest(
    manifest: &[u8],
    repo: &str,
    id: Option<&str>,
) -> (Option<Release>, Vec<String>) {
    let release: Release = match serde_json::from_slice(manifest) {
        Ok(release) => release,
        Err(e) => {
            return (
                None,
                vec![format!("The release mod.json is not valid: {e}")],
            )
        }
    };
    let mut problems = Vec::new();
    if let Some(id) = id {
        if release.manifest.id != id {
            problems.push(format!(
                "The release's id is {}, not {id}.",
                release.manifest.id
            ));
        }
    }
    if let Err(e) = check_download(repo, &release.download) {
        problems.push(e);
    }
    if let Err(e) = release.sha256_hex() {
        problems.push(e);
    }
    problems.extend(release.companion_problems.iter().cloned());
    for companion in &release.companions {
        if let Err(e) = check_companion(repo, companion) {
            problems.push(e);
        }
    }
    (Some(release), problems)
}

/// The manifest of `zip` after the install-time package checks (the rules
/// `cartouche validate` applies), staged into a throwaway state folder.
fn staged_manifest(zip: &[u8]) -> Result<Manifest, String> {
    let scratch = tempfile::tempdir().map_err(|e| e.to_string())?;
    let state = StateDir::at(scratch.path().join("state"));
    crate::package::stage(&state, std::io::Cursor::new(zip))
        .map(|staged| staged.manifest)
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIST: &str = r#"{
  "format": 1,
  "mods": [
    {
      "app": "wonderdraft",
      "id": "worldmap-mcp",
      "name": "Worldmap MCP bridge",
      "author": "thekannen",
      "description": "Lets an AI assistant draw maps in Wonderdraft through MCP.",
      "repo": "thekannen/worldmap-mcp",
      "listed": "2026-12-10"
    }
  ]
}"#;

    const BLOCKED: &str = r#"{
  "format": 1,
  "blocked": [
    {"app": "wonderdraft", "id": "some-mod", "repo": "someone/some-mod", "versions": "*",
     "reason": "Sent map files to a remote server.", "date": "2026-12-20"}
  ]
}"#;

    fn block(id: &str, repo: &str, versions: Versions) -> Blocklist {
        Blocklist {
            format: 1,
            blocked: vec![BlockEntry {
                app: APP.into(),
                id: id.into(),
                repo: repo.into(),
                versions,
                hashes: vec![],
                reason: "r".into(),
                date: "2026-12-20".into(),
            }],
        }
    }

    fn listed(repo: &str) -> ModSource {
        ModSource::Listed { repo: repo.into() }
    }

    #[test]
    fn parses_spec_examples() {
        let list = parse_list(LIST.as_bytes()).unwrap();
        assert_eq!(list.mods.len(), 1);
        assert_eq!(list.mods[0].id, "worldmap-mcp");
        assert_eq!(list.mods[0].listed, "2026-12-10");
        let blocked = parse_blocklist(BLOCKED.as_bytes()).unwrap();
        assert_eq!(blocked.blocked[0].versions, Versions::All);
        assert_eq!(
            blocked.blocked[0].reason,
            "Sent map files to a remote server."
        );
    }

    #[test]
    fn platforms_in_a_list_entry_are_optional() {
        let list = parse_list(LIST.as_bytes()).unwrap();
        assert_eq!(list.mods[0].platforms, None);
        // Written back without the field, as the list holds it.
        let back = serde_json::to_string(&list.mods[0]).unwrap();
        assert!(!back.contains("platforms"), "{back}");

        let with = LIST.replace(
            "\"app\": \"wonderdraft\",",
            "\"app\": \"wonderdraft\", \"platforms\": [\"windows\"],",
        );
        let list = parse_list(with.as_bytes()).unwrap();
        assert_eq!(list.mods[0].platforms, Some(vec!["windows".to_string()]));
    }

    #[test]
    fn list_and_release_platforms_must_agree() {
        let v = |names: &[&str]| names.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let (w, wl, lw) = (
            v(&["windows"]),
            v(&["windows", "linux"]),
            v(&["linux", "windows"]),
        );
        assert_eq!(platforms_problem(None, None), None);
        assert_eq!(platforms_problem(Some(&w), Some(&w)), None);
        assert_eq!(platforms_problem(Some(&wl), Some(&lw)), None);
        let said = platforms_problem(None, Some(&w)).unwrap();
        assert!(
            said.contains("every system") && said.contains("windows"),
            "{said}"
        );
        assert!(platforms_problem(Some(&w), None).is_some());
        assert!(platforms_problem(Some(&w), Some(&wl)).is_some());
        let said = platforms_problem(Some(&v(&[])), Some(&w)).unwrap();
        assert!(said.starts_with("The list entry's platforms"), "{said}");
    }

    #[test]
    fn other_apps_are_skipped() {
        let mut list = parse_list(LIST.as_bytes()).unwrap();
        let mut other = list.mods[0].clone();
        other.app = "dungeondraft".into();
        other.id = "other".into();
        list.mods.push(other);
        let kept = wonderdraft_entries(&list);
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].id, "worldmap-mcp");

        let mut bl = block("a", "*", Versions::All);
        bl.blocked[0].app = "dungeondraft".into();
        assert!(blocked_by(&bl, "a", Some(&listed("x/a")), "1", None).is_none());

        let no_app = LIST.replace("\"app\": \"wonderdraft\",", "");
        assert!(parse_list(no_app.as_bytes()).is_err());
        let no_app = BLOCKED.replace("\"app\": \"wonderdraft\",", "");
        assert!(parse_blocklist(no_app.as_bytes()).is_err());
    }

    #[test]
    fn refuses_other_format() {
        let err = parse_list(br#"{"format":2,"mods":[]}"#).unwrap_err();
        assert_eq!(
            err.to_string(),
            "Update Cartouche to read the community list"
        );
        let err = parse_blocklist(br#"{"format":2,"blocked":[]}"#).unwrap_err();
        assert_eq!(
            err.to_string(),
            "Update Cartouche to read the community list"
        );
    }

    const H1: &str = "sha256:1111111111111111111111111111111111111111111111111111111111111111";
    const H2: &str = "sha256:2222222222222222222222222222222222222222222222222222222222222222";

    fn hashed(id: &str, repo: &str, hashes: &[&str]) -> Blocklist {
        let mut bl = block(id, repo, Versions::All);
        bl.blocked[0].hashes = hashes.iter().map(|h| h.to_string()).collect();
        bl
    }

    #[test]
    fn blocked_by_rules() {
        let bl = block("a", "x/a", Versions::All);
        assert!(blocked_by(&bl, "a", Some(&listed("X/A")), "1", None).is_some());
        // No recorded source: the id alone never blocks.
        assert!(blocked_by(&bl, "a", None, "1", None).is_none());
        let link = ModSource::Link {
            url: "https://github.com/x/a/releases/download/v1/mod.zip".into(),
        };
        assert!(blocked_by(&bl, "a", Some(&link), "1", None).is_some());
        assert!(blocked_by(&bl, "a", Some(&listed("y/a")), "1", None).is_none());
        assert!(blocked_by(&bl, "b", Some(&listed("x/a")), "1", None).is_none());

        // A link on another host matches by files only.
        let elsewhere = ModSource::Link {
            url: "https://example.com/x/a/mod.zip".into(),
        };
        assert!(blocked_by(&bl, "a", Some(&elsewhere), "1", None).is_none());

        let any = block("a", "*", Versions::All);
        assert!(blocked_by(&any, "a", Some(&listed("y/a")), "1", None).is_some());
        assert!(blocked_by(&any, "a", None, "1", None).is_none());

        let one = block("a", "x/a", Versions::Exact(vec!["1.0".into()]));
        let src = Some(listed("x/a"));
        assert!(blocked_by(&one, "a", src.as_ref(), "1.0", None).is_some());
        assert!(blocked_by(&one, "a", src.as_ref(), "1.1", None).is_none());
        assert!(blocked_by(&one, "a", src.as_ref(), "1.0.0", None).is_some());
        assert!(blocked_by(&one, "a", src.as_ref(), " 1.0 ", None).is_some());
        assert!(blocked_by(&one, "a", src.as_ref(), "1.0.1", None).is_none());
        assert!(blocked_by(&one, "a", None, "1.0", None).is_none());
    }

    #[test]
    fn blocked_by_files() {
        let bl = hashed("a", "x/a", &[H1]);
        // A hand-installed copy: caught by its files, not by its id.
        assert!(blocked_by(&bl, "a", None, "1", Some(H1)).is_some());
        assert!(blocked_by(&bl, "a", None, "1", Some(H2)).is_none());
        assert!(blocked_by(&bl, "a", None, "1", None).is_none());
        // Id, repo and version are not consulted for a file match.
        assert!(blocked_by(&bl, "other", Some(&listed("y/b")), "9", Some(H1)).is_some());
        let mut one = hashed("a", "x/a", &[H1]);
        one.blocked[0].versions = Versions::Exact(vec!["1.0".into()]);
        assert!(blocked_by(&one, "a", None, "2.0", Some(H1)).is_some());
        // A link on another host: not by id, but by files.
        let elsewhere = ModSource::Link {
            url: "https://example.com/x/a/mod.zip".into(),
        };
        assert!(blocked_by(&bl, "a", Some(&elsewhere), "1", Some(H2)).is_none());
        assert!(blocked_by(&bl, "a", Some(&elsewhere), "1", Some(H1)).is_some());
        // A GitHub source still matches by id and repo, whatever its files.
        let link = ModSource::Link {
            url: "https://github.com/x/a/releases/download/v1/mod.zip".into(),
        };
        assert!(blocked_by(&bl, "a", Some(&link), "1", Some(H2)).is_some());
        // Exact hex text: trimmed and case-folded, prefix kept.
        let upper = hashed("a", "x/a", &[&format!(" {} ", H1.to_ascii_uppercase())]);
        assert!(blocked_by(&upper, "z", None, "1", Some(H1)).is_some());
        assert!(blocked_by(&bl, "z", None, "1", Some(&H1.to_ascii_uppercase())).is_some());
        let bare = hashed("a", "x/a", &[H1.strip_prefix("sha256:").unwrap()]);
        assert!(blocked_by(&bare, "z", None, "1", Some(H1)).is_none());
        // Other apps are skipped for file matches too.
        let mut other = hashed("a", "*", &[H1]);
        other.blocked[0].app = "dungeondraft".into();
        assert!(blocked_by(&other, "a", None, "1", Some(H1)).is_none());
    }

    #[test]
    fn hashes_parse_and_default_to_empty() {
        let old = parse_blocklist(BLOCKED.as_bytes()).unwrap();
        assert!(old.blocked[0].hashes.is_empty());
        let with = BLOCKED.replace(
            "\"versions\": \"*\",",
            &format!("\"versions\": \"*\", \"hashes\": [\"{H1}\"],"),
        );
        let bl = parse_blocklist(with.as_bytes()).unwrap();
        assert_eq!(bl.blocked[0].hashes, [H1]);
    }

    #[test]
    fn has_hashes_only_for_this_app() {
        assert!(!has_hashes(&block("a", "*", Versions::All)));
        let mut bl = hashed("a", "*", &[H1]);
        assert!(has_hashes(&bl));
        bl.blocked[0].app = "dungeondraft".into();
        assert!(!has_hashes(&bl));
    }

    #[test]
    fn link_repos_are_normalised() {
        let bl = block("a", "x/a", Versions::All);
        for url in [
            "https://github.com/x/a.git",
            "https://github.com/x/a?tab=1",
            "https://github.com/x/a#f",
            "https://github.com/x/a.git?x=1",
        ] {
            let link = ModSource::Link { url: url.into() };
            assert!(
                blocked_by(&bl, "a", Some(&link), "1", None).is_some(),
                "{url}"
            );
            let other = block("a", "y/a", Versions::All);
            assert!(
                blocked_by(&other, "a", Some(&link), "1", None).is_none(),
                "{url}"
            );
        }
    }

    #[test]
    fn mod_source_json_shape() {
        let l = listed("x/a");
        let text = serde_json::to_string(&l).unwrap();
        assert_eq!(text, r#"{"kind":"listed","repo":"x/a"}"#);
        assert_eq!(serde_json::from_str::<ModSource>(&text).unwrap(), l);
        let k = ModSource::Link {
            url: "https://example.com/m.zip".into(),
        };
        let text = serde_json::to_string(&k).unwrap();
        assert_eq!(text, r#"{"kind":"link","url":"https://example.com/m.zip"}"#);
        assert_eq!(serde_json::from_str::<ModSource>(&text).unwrap(), k);
    }

    #[test]
    fn zip_source_round_trips() {
        let z = ModSource::Zip {
            file: "alpha-1.2.zip".into(),
        };
        let text = serde_json::to_string(&z).unwrap();
        assert_eq!(text, r#"{"kind":"zip","file":"alpha-1.2.zip"}"#);
        assert_eq!(serde_json::from_str::<ModSource>(&text).unwrap(), z);
    }

    #[test]
    fn zip_source_is_not_ours_and_names_no_repo() {
        let z = ModSource::Zip {
            file: "example-hello.zip".into(),
        };
        assert_eq!(source_repo(Some(&z)), None);
        let mut s = Settings::default();
        s.sources.insert("example-hello".into(), z);
        assert!(!is_ours(&s, "example-hello"));
    }

    #[test]
    fn compare_versions_cases() {
        assert_eq!(compare_versions("1.9", "1.10"), Newer::Yes);
        assert_eq!(compare_versions("1.10", "1.9"), Newer::No);
        assert_eq!(compare_versions("1.0", "1.0"), Newer::No);
        assert_eq!(compare_versions("1.0", "1.0-beta"), Newer::Different);
        assert_eq!(compare_versions("rc1", "rc2"), Newer::Different);
        assert_eq!(compare_versions("1.2", "1.2.0"), Newer::No);
    }

    const REPO: &str = "x/hello";
    const DOWNLOAD: &str = "https://github.com/x/hello/releases/download/v1/hello.zip";
    const HELLO: &str = r#"{"id":"hello","name":"Hello","version":"1","entry":"main.gd","supported_wonderdraft":["1.1.8.2"]}"#;

    fn zip_of(entries: &[(&str, &str)]) -> Vec<u8> {
        use std::io::Write;
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (path, text) in entries {
            zip.start_file(*path, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(text.as_bytes()).unwrap();
        }
        zip.finish().unwrap().into_inner()
    }

    fn good_zip() -> Vec<u8> {
        zip_of(&[("hello/mod.json", HELLO), ("hello/main.gd", "extends Node")])
    }

    fn sha(bytes: &[u8]) -> String {
        use sha2::Digest;
        crate::net::hex(&sha2::Sha256::digest(bytes))
    }

    /// The release mod.json for `zip`, downloading from `download`.
    fn release_json(zip: &[u8], download: &str) -> Vec<u8> {
        let mut value: serde_json::Value = serde_json::from_str(HELLO).unwrap();
        value["download"] = download.into();
        value["sha256"] = sha(zip).into();
        serde_json::to_vec(&value).unwrap()
    }

    #[test]
    fn check_release_accepts_a_good_release() {
        let zip = good_zip();
        let problems = check_release(&release_json(&zip, DOWNLOAD), &zip, REPO, Some("hello"));
        assert!(problems.is_empty(), "{problems:?}");
        assert!(check_release(&release_json(&zip, DOWNLOAD), &zip, "X/Hello", None).is_empty());
    }

    #[test]
    fn check_release_refuses_native_code() {
        for name in [
            "hello/tool.exe",
            "hello/lib/native.DLL",
            "hello/bin/x.so",
            "hello/x.dylib",
            "hello/x.gdnlib",
            "hello/x.gdns",
            "hello/data.pck",
            "hello/deep/er/x.Jar",
            "hello/lib/libx.so.1",
            "hello/lib/libx.SO.1.2.3",
        ] {
            let zip = zip_of(&[
                ("hello/mod.json", HELLO),
                ("hello/main.gd", "extends Node"),
                (name, "fixture"),
            ]);
            let problems = check_release(&release_json(&zip, DOWNLOAD), &zip, REPO, None);
            assert!(
                problems.iter().any(|p| p.contains(name)),
                "{name}: {problems:?}"
            );
        }
    }

    /// An entry whose local header can't be read is a problem, not skipped
    /// (it could hide a native library).
    #[test]
    fn check_release_refuses_an_unreadable_entry() {
        let mut zip = zip_of(&[
            ("hello/mod.json", HELLO),
            ("hello/main.gd", "extends Node"),
            ("hello/x.gd", "fixture"),
        ]);
        // Break the third entry's local header; the central directory still lists it.
        let headers: Vec<usize> = zip
            .windows(4)
            .enumerate()
            .filter(|(_, w)| *w == b"PK\x03\x04")
            .map(|(at, _)| at)
            .collect();
        zip[headers[2]] = b'X';
        let problems = check_release(&release_json(&zip, DOWNLOAD), &zip, REPO, None);
        assert!(
            problems
                .iter()
                .any(|p| p.starts_with("The ZIP's entry 3 can't be read")),
            "{problems:?}"
        );
    }

    #[test]
    fn check_release_refuses_other_repo_download() {
        let zip = good_zip();
        for download in [
            "https://github.com/x/other/releases/download/v1/hello.zip",
            "https://example.com/x/hello/releases/download/v1/hello.zip",
        ] {
            let problems = check_release(&release_json(&zip, download), &zip, REPO, None);
            assert_eq!(problems.len(), 1, "{download}: {problems:?}");
            assert!(problems[0].contains("outside"), "{problems:?}");
        }
    }

    #[test]
    fn check_release_refuses_a_bad_or_mismatched_sha256() {
        let zip = good_zip();
        let mut value: serde_json::Value =
            serde_json::from_slice(&release_json(&zip, DOWNLOAD)).unwrap();
        value["sha256"] = "abc".into();
        let problems = check_release(&serde_json::to_vec(&value).unwrap(), &zip, REPO, None);
        assert!(
            problems.iter().any(|p| p.contains("64 hex")),
            "{problems:?}"
        );
        value.as_object_mut().unwrap().remove("sha256");
        let problems = check_release(&serde_json::to_vec(&value).unwrap(), &zip, REPO, None);
        assert!(
            problems.iter().any(|p| p.contains("sha256")),
            "{problems:?}"
        );
        value["sha256"] = "0".repeat(64).into();
        let problems = check_release(&serde_json::to_vec(&value).unwrap(), &zip, REPO, None);
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("does not match"), "{problems:?}");
    }

    #[test]
    fn check_release_refuses_another_id_and_a_bad_package() {
        let zip = good_zip();
        let problems = check_release(&release_json(&zip, DOWNLOAD), &zip, REPO, Some("other"));
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("other"), "{problems:?}");

        // No entry file: what `cartouche validate` refuses.
        let broken = zip_of(&[("hello/mod.json", HELLO)]);
        let problems = check_release(&release_json(&broken, DOWNLOAD), &broken, REPO, None);
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("entry file not found"), "{problems:?}");

        // The ZIP's mod.json must be the release's.
        let other = HELLO.replace("\"version\":\"1\"", "\"version\":\"2\"");
        let differs = zip_of(&[("hello/mod.json", &other), ("hello/main.gd", "x")]);
        let problems = check_release(&release_json(&differs, DOWNLOAD), &differs, REPO, None);
        assert!(
            problems
                .iter()
                .any(|p| p.contains("does not match the release")),
            "{problems:?}"
        );

        let problems = check_release(b"{ nope", &zip, REPO, None);
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("mod.json"), "{problems:?}");

        let problems = check_release(
            &release_json(b"not a zip", DOWNLOAD),
            b"not a zip",
            REPO,
            None,
        );
        assert!(problems.iter().any(|p| p.contains("ZIP")), "{problems:?}");
    }

    #[test]
    fn licences_must_be_on_the_osi_list() {
        let body = |spdx: &str| format!(r#"{{"license":{{"spdx_id":"{spdx}"}}}}"#);
        for ok in ["MIT", "Apache-2.0", "GPL-3.0", "Zlib", "EPL-2.0"] {
            assert_eq!(licence_problem(body(ok).as_bytes()), None, "{ok}");
        }
        for bad in ["NOASSERTION", "CC-BY-4.0", "mit"] {
            let problem = licence_problem(body(bad).as_bytes()).unwrap();
            assert!(problem.contains(bad), "{problem}");
        }
        assert!(licence_problem(b"{}").is_some());
        assert!(licence_problem(b"not json").is_some());
        assert_eq!(OSI_LICENCES.len(), 14);
    }

    #[test]
    fn ours_needs_our_repo_and_the_notice_is_asked_once() {
        let mut s = crate::settings::Settings::default();
        assert!(!is_ours(&s, "worldmap-mcp"), "no source");
        s.sources
            .insert("worldmap-mcp".into(), listed("thekannen/worldmap-mcp"));
        assert!(is_ours(&s, "worldmap-mcp"));
        s.sources.insert(
            "example-hello".into(),
            ModSource::Link {
                url: "https://github.com/TheKannen/x/releases/latest/download/mod.json".into(),
            },
        );
        assert!(is_ours(&s, "example-hello"));
        s.sources.insert("other".into(), listed("thekannen/other"));
        assert!(!is_ours(&s, "other"), "not one of our ids");
        s.sources
            .insert("worldmap-mcp".into(), listed("someone/worldmap-mcp"));
        assert!(!is_ours(&s, "worldmap-mcp"), "our id from another repo");

        assert!(needs_notice(&s, "community"));
        s.enabled.insert("community".into(), true);
        assert!(!needs_notice(&s, "community"), "already on");
        assert!(needs_notice(&s, "another"));
        s.notice_accepted = true;
        assert!(!needs_notice(&s, "another"));
        assert!(NOTICE.starts_with("Mods are made by other people"));
    }

    #[test]
    fn repos_and_listed_downloads() {
        assert!(valid_repo("x/a.b-c_d"));
        for bad in [
            "", "x", "x/", "/a", "x/a/b", "x/..", "../a", "x/a b", "x/a?y",
        ] {
            assert!(!valid_repo(bad), "{bad}");
        }
        assert_eq!(
            listed_manifest_url("x/a").as_str(),
            "https://github.com/x/a/releases/latest/download/mod.json"
        );
        let ok = "https://github.com/X/A/releases/download/v1/a.zip";
        assert!(check_download("x/a", ok).is_ok());
        for bad in [
            "https://github.com/x/other/releases/download/v1/a.zip",
            "https://github.com/x/a-evil/releases/download/v1/a.zip",
            "https://github.com/x/a/archive/main.zip",
            "https://example.com/x/a/releases/download/v1/a.zip",
            "https://github.com.evil.net/x/a/releases/download/v1/a.zip",
            "https://github.com:444/x/a/releases/download/v1/a.zip",
            "http://github.com/x/a/releases/download/v1/a.zip",
            "https://github.com/x/a/releases/download/../../../y/b/releases/download/v1/a.zip",
        ] {
            let error = check_download("x/a", bad).unwrap_err();
            assert!(error.contains("x/a"), "{bad}: {error}");
        }
    }

    #[test]
    fn cache_roundtrip_and_staleness() {
        let dir = tempfile::tempdir().unwrap();
        let state = StateDir::at(dir.path().join("state"));
        assert!(load_cache(&state).is_none());
        let cache = ListCache {
            fetched: 1_000,
            list: Some(parse_list(LIST.as_bytes()).unwrap()),
            blocklist: Some(parse_blocklist(BLOCKED.as_bytes()).unwrap()),
            companions: None,
        };
        save_cache(&state, &cache).unwrap();
        assert_eq!(load_cache(&state), Some(cache.clone()));
        let day = 24 * 60 * 60;
        assert!(!cache_is_stale(&cache, 1_000 + 6 * day));
        assert!(cache_is_stale(&cache, 1_000 + 8 * day));
    }

    const COMPANION_DOWNLOAD: &str =
        "https://github.com/x/hello/releases/download/v1/hello-companion.zip";

    fn companion(download: &str, sha256: &str, platform: &str) -> Companion {
        Companion {
            download: download.into(),
            sha256: sha256.into(),
            platform: platform.into(),
        }
    }

    fn good_companion() -> Companion {
        companion(COMPANION_DOWNLOAD, &"ab".repeat(32), "windows-x64")
    }

    /// A release mod.json for the good ZIP with `companion` set (or absent).
    fn release_with_companion(companion: Option<serde_json::Value>) -> Vec<u8> {
        let zip = good_zip();
        let mut value: serde_json::Value =
            serde_json::from_slice(&release_json(&zip, DOWNLOAD)).unwrap();
        if let Some(companion) = companion {
            value["companion"] = companion;
        }
        serde_json::to_vec(&value).unwrap()
    }

    #[test]
    fn release_without_companion_parses_as_none() {
        let release: Release = serde_json::from_slice(&release_with_companion(None)).unwrap();
        assert!(release.companion().is_none());
        assert!(release.companions.is_empty());
    }

    #[test]
    fn release_with_companion_parses() {
        let value = serde_json::to_value(good_companion()).unwrap();
        let release: Release =
            serde_json::from_slice(&release_with_companion(Some(value))).unwrap();
        let c = release.companion().unwrap();
        assert_eq!(c.download, COMPANION_DOWNLOAD);
        assert_eq!(c.sha256, "ab".repeat(32));
        assert_eq!(c.platform, "windows-x64");
        assert_eq!(c.sha256_hex().unwrap(), "ab".repeat(32));
    }

    #[test]
    fn companion_outside_repo_is_refused() {
        let c = companion(
            "https://github.com/x/other/releases/download/v1/c.zip",
            &"ab".repeat(32),
            "windows-x64",
        );
        let e = check_companion(REPO, &c).unwrap_err();
        assert!(e.contains("outside"), "{e}");
        assert!(check_companion(REPO, &good_companion()).is_ok());
    }

    #[test]
    fn companion_bad_hash_is_refused() {
        let c = companion(COMPANION_DOWNLOAD, &"a".repeat(63), "windows-x64");
        assert!(c.sha256_hex().is_err());
        assert!(check_companion(REPO, &c).is_err());
    }

    #[test]
    fn companion_platforms_are_checked() {
        for platform in COMPANION_PLATFORMS {
            let c = companion(COMPANION_DOWNLOAD, &"ab".repeat(32), platform);
            assert!(check_companion(REPO, &c).is_ok(), "{platform}");
        }
        for platform in ["win32", "macos", "linux-arm64", ""] {
            let c = companion(COMPANION_DOWNLOAD, &"ab".repeat(32), platform);
            let e = check_companion(REPO, &c).unwrap_err();
            assert!(e.contains("not one of"), "{e}");
        }
    }

    #[test]
    fn companion_platforms_per_system() {
        assert_eq!(companion_platforms_on("windows", "x86_64"), ["windows-x64"]);
        assert_eq!(
            companion_platforms_on("windows", "aarch64"),
            ["windows-x64"]
        );
        assert_eq!(companion_platforms_on("linux", "x86_64"), ["linux-x64"]);
        assert_eq!(
            companion_platforms_on("macos", "aarch64"),
            ["macos-arm64", "macos-universal"]
        );
        assert_eq!(
            companion_platforms_on("macos", "x86_64"),
            ["macos-x64", "macos-universal"]
        );
        for p in companion_platforms_here() {
            assert!(COMPANION_PLATFORMS.contains(p), "{p}");
        }
    }

    fn release_json_with(extra: serde_json::Value) -> Vec<u8> {
        let mut value: serde_json::Value =
            serde_json::from_slice(&release_with_companion(None)).unwrap();
        for (k, v) in extra.as_object().unwrap() {
            value[k] = v.clone();
        }
        serde_json::to_vec(&value).unwrap()
    }

    fn build(platform: &str, byte: &str) -> serde_json::Value {
        serde_json::to_value(companion(COMPANION_DOWNLOAD, &byte.repeat(32), platform)).unwrap()
    }

    #[test]
    fn a_release_offers_one_build_per_platform() {
        let here = companion_platforms_here()[0];
        let elsewhere = COMPANION_PLATFORMS
            .iter()
            .find(|p| !companion_platforms_here().contains(p))
            .unwrap();
        // The build for this computer is chosen wherever it is listed.
        let bytes = release_json_with(serde_json::json!({
            "companion": build(elsewhere, "aa"),
            "companions": [build(elsewhere, "aa"), build(here, "bb")],
        }));
        let release: Release = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(
            release.companions.len(),
            2,
            "the repeated build counts once"
        );
        assert!(
            release.companion_problems.is_empty(),
            "{:?}",
            release.companion_problems
        );
        assert_eq!(release.companion().unwrap().platform, here);
        assert!(companion_runs_here(here));
        assert!(!companion_runs_here(elsewhere));
        let (_, problems) = check_release_manifest(&bytes, REPO, None);
        assert!(problems.is_empty(), "{problems:?}");

        // No build for this computer: the first, which does not run here.
        let bytes =
            release_json_with(serde_json::json!({ "companions": [build(elsewhere, "aa")] }));
        let release: Release = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(release.companion().unwrap().platform, *elsewhere);
    }

    #[test]
    fn a_universal_mac_build_is_second_choice() {
        if crate::platform::current() != "macos" {
            return;
        }
        let own = companion_platforms_here()[0];
        let bytes = release_json_with(serde_json::json!({
            "companions": [build("macos-universal", "aa"), build(own, "bb")],
        }));
        let release: Release = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(release.companion().unwrap().platform, own);
        let bytes = release_json_with(serde_json::json!({
            "companions": [build("windows-x64", "aa"), build("macos-universal", "bb")],
        }));
        let release: Release = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(release.companion().unwrap().platform, "macos-universal");
    }

    #[test]
    fn two_builds_for_one_platform_keep_the_first() {
        let bytes = release_json_with(serde_json::json!({
            "companion": build("windows-x64", "aa"),
            "companions": [build("windows-x64", "bb")],
        }));
        let release: Release = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(release.companions.len(), 1);
        assert_eq!(release.companions[0].sha256, "aa".repeat(32));
        assert_eq!(release.companion_problems.len(), 1);
        assert!(release.companion_problems[0].contains("two different"));
        let (_, problems) = check_release_manifest(&bytes, REPO, None);
        assert_eq!(problems.len(), 1, "{problems:?}");
    }

    #[test]
    fn companions_must_be_a_list() {
        let bytes =
            release_json_with(serde_json::json!({ "companions": build("linux-x64", "aa") }));
        let release: Release = serde_json::from_slice(&bytes).unwrap();
        assert!(release.companions.is_empty());
        assert!(release.companion_problems[0].contains("must be a list"));
    }

    #[test]
    fn check_release_manifest_reports_companion_problems() {
        let good = serde_json::to_value(good_companion()).unwrap();
        let (_, problems) = check_release_manifest(&release_with_companion(Some(good)), REPO, None);
        assert!(problems.is_empty(), "{problems:?}");

        let mut bad = good_companion();
        bad.sha256 = "abc".into();
        let (release, problems) = check_release_manifest(
            &release_with_companion(Some(serde_json::to_value(bad).unwrap())),
            REPO,
            None,
        );
        assert!(release.is_some());
        assert_eq!(problems.len(), 1, "{problems:?}");
    }

    /// A companion missing a field, or of the wrong type, costs the mod
    /// nothing: the release parses without it, and says why.
    #[test]
    fn a_malformed_companion_parses_as_none_with_a_problem() {
        let mut no_platform = serde_json::to_value(good_companion()).unwrap();
        no_platform.as_object_mut().unwrap().remove("platform");
        let mut wrong_type = serde_json::to_value(good_companion()).unwrap();
        wrong_type["sha256"] = serde_json::json!(5);
        for bad in [no_platform, wrong_type, serde_json::json!("tool.zip")] {
            let bytes = release_with_companion(Some(bad.clone()));
            let release: Release = serde_json::from_slice(&bytes).unwrap();
            assert!(release.companion().is_none(), "{bad}");
            assert_eq!(release.companion_problems.len(), 1, "{bad}");
            // The listing check stays strict: it reports the companion.
            let (release, problems) = check_release_manifest(&bytes, REPO, None);
            assert!(release.is_some(), "{bad}");
            assert_eq!(problems.len(), 1, "{bad}: {problems:?}");
            assert!(problems[0].contains("companion"), "{problems:?}");
        }
        // A good one, or none, has no problem.
        let good = serde_json::to_value(good_companion()).unwrap();
        for bytes in [
            release_with_companion(Some(good)),
            release_with_companion(None),
        ] {
            let release: Release = serde_json::from_slice(&bytes).unwrap();
            assert!(release.companion_problems.is_empty());
        }
    }

    #[test]
    fn hash_key_normalises() {
        let want = format!("sha256:{}", "ab".repeat(32));
        assert_eq!(hash_key(&format!(" {} ", "AB".repeat(32))), want);
        assert_eq!(hash_key(&want), want);
        assert_eq!(hash_key(&format!("SHA256:{}", "AB".repeat(32))), want);
    }

    fn companions_json(entries: &str) -> String {
        format!(r#"{{"format":1,"approved":[{entries}]}}"#)
    }

    fn vt_entry(sha: &str) -> String {
        format!(
            r#"{{"app":"wonderdraft","repo":"x/Hello","sha256":"sha256:{sha}",
            "date":"2026-12-06","by":"virustotal"}}"#
        )
    }

    #[test]
    fn parse_companions_accepts_both_kinds() {
        let a = "ab".repeat(32);
        let b = "cd".repeat(32);
        let maintainer = format!(
            r#"{{"app":"wonderdraft","repo":"x/y","sha256":"sha256:{b}",
            "date":"2026-12-07","by":"maintainer","note":"Reviewed by hand."}}"#
        );
        let list =
            parse_companions(companions_json(&format!("{},{maintainer}", vt_entry(&a))).as_bytes())
                .unwrap();
        assert_eq!(list.approved.len(), 2);
        assert_eq!(list.approved[0].by, "virustotal");
        assert_eq!(list.approved[0].note, "");
        assert_eq!(list.approved[1].note, "Reviewed by hand.");
    }

    #[test]
    fn maintainer_approval_needs_a_note() {
        let b = "cd".repeat(32);
        for note in ["", r#","note":"""#, r#","note":"  ""#] {
            let entry = format!(
                r#"{{"app":"wonderdraft","repo":"x/y","sha256":"sha256:{b}",
                "date":"2026-12-07","by":"maintainer"{note}}}"#
            );
            assert!(
                parse_companions(companions_json(&entry).as_bytes()).is_err(),
                "{note}"
            );
        }
    }

    #[test]
    fn parse_companions_refuses_invalid_entries() {
        let a = "ab".repeat(32);
        let ok = vt_entry(&a);
        assert!(parse_companions(companions_json(&ok).as_bytes()).is_ok());
        let bad = [
            ok.replace("sha256:", ""),
            ok.replace(&a, &"AB".repeat(32)),
            ok.replace(&a, "abcd"),
            ok.replace("virustotal", "someone"),
            ok.replace("2026-12-06", "6 Dec 2026"),
            ok.replace(r#""app":"wonderdraft","#, ""),
        ];
        for entry in bad {
            assert!(
                parse_companions(companions_json(&entry).as_bytes()).is_err(),
                "{entry}"
            );
        }
        assert!(matches!(
            parse_companions(br#"{"format":2,"approved":[]}"#),
            Err(ListError::Format)
        ));
        assert!(parse_companions(b"{ nope").is_err());
    }

    #[test]
    fn is_approved_matches_any_hash_spelling() {
        let a = "ab".repeat(32);
        let list = parse_companions(companions_json(&vt_entry(&a)).as_bytes()).unwrap();
        assert!(is_approved(Some(&list), "x/hello", &a));
        assert!(is_approved(Some(&list), "x/hello", &a.to_uppercase()));
        assert!(is_approved(Some(&list), "x/hello", &format!("sha256:{a}")));
        assert!(is_approved(
            Some(&list),
            "x/hello",
            &format!(" SHA256:{} ", a.to_uppercase())
        ));
        assert!(!is_approved(Some(&list), "x/hello", &"cd".repeat(32)));
    }

    #[test]
    fn is_approved_needs_the_same_repo() {
        let a = "ab".repeat(32);
        let list = parse_companions(companions_json(&vt_entry(&a)).as_bytes()).unwrap();
        assert!(is_approved(Some(&list), "X/HELLO", &a));
        assert!(!is_approved(Some(&list), "x/other", &a));
    }

    #[test]
    fn is_approved_needs_this_app() {
        let a = "ab".repeat(32);
        let entry = vt_entry(&a).replace("wonderdraft", "dungeondraft");
        let list = parse_companions(companions_json(&entry).as_bytes()).unwrap();
        assert!(!is_approved(Some(&list), "x/hello", &a));
    }

    #[test]
    fn is_approved_without_a_list_is_false() {
        assert!(!is_approved(None, "x/hello", &"ab".repeat(32)));
    }

    #[test]
    fn companion_blocked_by_hash() {
        let a = "ab".repeat(32);
        let text = format!(
            r#"{{"format":1,"blocked":[
            {{"app":"wonderdraft","id":"hello","repo":"x/hello","versions":"*",
              "hashes":["sha256:{a}"],"reason":"r","date":"2026-12-06"}},
            {{"app":"dungeondraft","id":"o","repo":"*","versions":"*",
              "hashes":["sha256:{c}"],"reason":"r","date":"2026-12-06"}}]}}"#,
            c = "cd".repeat(32)
        );
        let list = parse_blocklist(text.as_bytes()).unwrap();
        assert_eq!(
            companion_blocked(&list, &a.to_uppercase()).unwrap().id,
            "hello"
        );
        assert!(companion_blocked(&list, &"ef".repeat(32)).is_none());
        assert!(companion_blocked(&list, &"cd".repeat(32)).is_none());
    }

    #[test]
    fn an_old_cache_without_companions_still_loads() {
        let dir = tempfile::tempdir().unwrap();
        let state = StateDir::at(dir.path().join("state"));
        std::fs::create_dir_all(dir.path().join("state")).unwrap();
        std::fs::write(
            state.list_cache(),
            r#"{"fetched":5,"list":null,"blocklist":null}"#,
        )
        .unwrap();
        let cache = load_cache(&state).unwrap();
        assert_eq!(cache.companions, None);
    }
}

pub(crate) use cartouche_core::listing::Release;
pub(crate) use cartouche_core::net::{
    copy_capped, http_client, https_url, response, TOTAL_DOWNLOAD_TIME,
};
use cartouche_core::{
    companion::MAX_COMPANION_BYTES,
    listing::{self as core_listing, Companion, ModSource},
    manifest::Manifest,
    net::check_digest,
    package::{self, StagedMod},
    settings::Settings,
    state::StateDir,
};
use reqwest::{blocking::Client, Url};
use serde::{Deserialize, Serialize};
use std::{fs::File, io::Seek, sync::Mutex, time::Instant};

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "lowercase")]
pub enum Source {
    Zip(String),
    Url(String),
    /// A community-list entry, by its GitHub `owner/name`.
    Listed(String),
}

#[derive(Serialize)]
pub struct Preview {
    id: String,
    name: String,
    version: String,
    supported_wonderdraft: Vec<String>,
    replacing: bool,
    /// What the user chose: a ZIP path, a ZIP URL or a release manifest URL.
    source: String,
    /// The ZIP a release manifest pointed at, when that differs from `source`.
    download: Option<String>,
    /// Where it comes from, for the dialog's From line: `Browse · owner/name`,
    /// `GitHub · owner/name`, a link's host, or a ZIP's file name.
    from: String,
    /// The download's file name and host, for the dialog's Download line.
    download_file: Option<String>,
    download_host: Option<String>,
    /// The mod came from the community list.
    listed: bool,
    /// Set when the id is already installed from a different source: the
    /// whole warning, "This replaces <name> from <old> with one from <new>."
    replaces_source: Option<String>,
    /// The program the release offers alongside the mod (listed mods only).
    companion: Option<CompanionOffer>,
}

/// Where a release's companion program stands for this owner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OfferState {
    /// Approved and not yet asked about: ask.
    Offer,
    /// Approved, and a different hash than the one installed or declined: ask.
    Changed,
    /// Not (yet) approved by the list: the mod installs alone.
    Waiting,
    /// The list blocks it (or its mod).
    Blocked,
    /// The release has no build for this computer's platform.
    OtherPlatform,
    /// The owner declined this hash: shown unticked, not asked again.
    Declined,
    /// This hash is already installed: nothing to ask.
    Current,
}

/// What the install dialog says about a release's companion program.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CompanionOffer {
    repo: String,
    version: String,
    /// Lowercase hex SHA-256 of the companion's ZIP.
    sha256: String,
    state: OfferState,
}

/// A staged package and where it came from (recorded on install).
pub struct Staged {
    pub package: StagedMod,
    /// `Zip` with the file name for a ZIP on disk.
    pub source: Option<ModSource>,
    /// A listed release's companion and where it stood when staged.
    pub companion: Option<(Companion, OfferState)>,
}

/// The companion a listed release offers, and where it stands: approved,
/// blocked, installed or declined. Only `Source::Listed` gets one; a release
/// whose companion is malformed or points outside its repo offers none.
pub(crate) fn companion_offer(
    state: &StateDir,
    source: &Source,
    release: &Release,
) -> Option<(Companion, CompanionOffer)> {
    let Source::Listed(repo) = source else {
        return None;
    };
    let companion = release.companion()?;
    let manifest = &release.manifest;
    let (hex, offer_state) =
        companion_state(state, repo, &manifest.id, &manifest.version, companion)?;
    let offer = CompanionOffer {
        repo: repo.clone(),
        version: release.manifest.version.clone(),
        sha256: hex,
        state: offer_state,
    };
    Some((companion.clone(), offer))
}

/// Where the companion of mod `id` at `version`, from `repo`, stands, with
/// its hash; `None` when it is malformed or points outside `repo`.
pub(crate) fn companion_state(
    state: &StateDir,
    repo: &str,
    id: &str,
    version: &str,
    companion: &Companion,
) -> Option<(String, OfferState)> {
    let hex = companion.sha256_hex().ok()?;
    let offer_state = if !core_listing::companion_runs_here(&companion.platform) {
        OfferState::OtherPlatform
    } else {
        core_listing::check_companion(repo, companion).ok()?;
        offer_state(state, repo, id, version, &hex)
    };
    Some((hex, offer_state))
}

/// What the cached list says of a companion: blocked (by its hash, or its
/// mod `id` at `version` by name), not approved, or approved. The offer and
/// the install-time check both ask this.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ListVerdict {
    /// The blocklist entry's reason.
    Blocked(String),
    NotApproved,
    Approved,
}

pub(crate) fn list_verdict(
    state: &StateDir,
    repo: &str,
    id: &str,
    version: &str,
    hex: &str,
) -> ListVerdict {
    let cache = core_listing::load_cache(state);
    let listed = ModSource::Listed {
        repo: repo.to_string(),
    };
    let blocked = cache
        .as_ref()
        .and_then(|c| c.blocklist.as_ref())
        .and_then(|list| {
            core_listing::companion_blocked(list, hex)
                .or_else(|| core_listing::blocked_by(list, id, Some(&listed), version, None))
        });
    if let Some(entry) = blocked {
        return ListVerdict::Blocked(entry.reason.clone());
    }
    let approvals = cache.as_ref().and_then(|c| c.companions.as_ref());
    if core_listing::is_approved(approvals, repo, hex) {
        ListVerdict::Approved
    } else {
        ListVerdict::NotApproved
    }
}

fn offer_state(state: &StateDir, repo: &str, id: &str, version: &str, hex: &str) -> OfferState {
    let key = core_listing::hash_key(hex);
    let verdict = list_verdict(state, repo, id, version, hex);
    if matches!(verdict, ListVerdict::Blocked(_)) {
        return OfferState::Blocked;
    }
    let settings = Settings::load(state).unwrap_or_default();
    let installed = settings
        .companions
        .get(id)
        .map(|c| core_listing::hash_key(&c.sha256));
    if installed.as_deref() == Some(key.as_str()) {
        return OfferState::Current;
    }
    if verdict == ListVerdict::NotApproved {
        return OfferState::Waiting;
    }
    let declined = settings
        .companion_declined
        .get(id)
        .map(|h| core_listing::hash_key(h));
    if declined.as_deref() == Some(key.as_str()) {
        OfferState::Declined
    } else if installed.is_some() || declined.is_some() {
        OfferState::Changed
    } else {
        OfferState::Offer
    }
}

/// A companion to download once its mod is installed.
#[derive(Debug, Clone)]
pub struct CompanionJob {
    /// The mod's id, which names the companion's folder.
    pub id: String,
    /// The mod's version, recorded with the companion.
    pub version: String,
    pub url: Url,
    /// Lowercase hex SHA-256 the download must match.
    pub sha256: String,
}

/// A companion download, capped and checked against `sha256`, in a temporary
/// file rewound for unpacking.
pub(crate) fn stage_companion(
    body: impl std::io::Read,
    sha256: &str,
    deadline: Instant,
) -> Result<File, String> {
    let mut file = tempfile::tempfile().map_err(text)?;
    let (_, digest) = copy_capped(body, &mut file, deadline, MAX_COMPANION_BYTES)?;
    check_digest(Some(sha256), &digest, "companion")?;
    file.rewind().map_err(text)?;
    Ok(file)
}

/// Downloads a companion on a plain thread of its own (as `prepare_detached`).
pub fn fetch_companion_detached(job: CompanionJob) -> Result<File, String> {
    std::thread::Builder::new()
        .name("cartouche-companion".into())
        .spawn(move || {
            let deadline = Instant::now() + TOTAL_DOWNLOAD_TIME;
            let body = response(&http_client()?, &job.url, deadline)?;
            stage_companion(body, &job.sha256, deadline)
        })
        .map_err(text)?
        .join()
        .unwrap_or_else(|_| Err("Downloading the program failed unexpectedly.".into()))
}

impl Source {
    /// What `settings.sources` records for this choice: the listed repo, the
    /// link as entered (normalised by URL parsing), or a ZIP's file name.
    fn recorded(&self, url: &Url) -> Option<ModSource> {
        match self {
            Source::Zip(path) => Some(ModSource::Zip {
                file: zip_file_name(path),
            }),
            Source::Listed(repo) => Some(ModSource::Listed { repo: repo.clone() }),
            Source::Url(_) => Some(ModSource::Link {
                url: url.to_string(),
            }),
        }
    }
}

/// How a source reads in the replace warning.
fn describe(source: Option<&ModSource>) -> String {
    match source {
        Some(ModSource::Listed { repo }) => format!("the community list ({repo})"),
        Some(ModSource::Link { url }) => url.clone(),
        Some(ModSource::Zip { file }) => format!("a ZIP file ({file})"),
        None => "a ZIP file or a copy made by hand".to_string(),
    }
}

fn same_source(a: Option<&ModSource>, b: Option<&ModSource>) -> bool {
    match (a, b) {
        (Some(ModSource::Listed { repo: a }), Some(ModSource::Listed { repo: b })) => {
            a.eq_ignore_ascii_case(b)
        }
        // A ZIP and a copy made by hand are both local: no warning between them.
        (None | Some(ModSource::Zip { .. }), None | Some(ModSource::Zip { .. })) => true,
        (a, b) => a == b,
    }
}

/// The warning shown when `staged` replaces an installed mod whose recorded
/// source differs, naming the installed mod. A ZIP replacing a ZIP or a
/// copy made by hand gets no warning.
pub(crate) fn replaces_source(state: &StateDir, staged: &Staged) -> Option<String> {
    let incoming = &staged.package.manifest;
    if !staged.package.replacing {
        return None;
    }
    let settings = Settings::load(state).ok()?;
    let old = settings.sources.get(&incoming.id);
    let new = staged.source.as_ref();
    if same_source(old, new) {
        return None;
    }
    let name = cartouche_core::manifest::load(&state.mods().join(&incoming.id))
        .map_or_else(|_| incoming.name.clone(), |installed| installed.name);
    Some(format!(
        "This replaces {name} from {} with one from {}.",
        describe(old),
        describe(new)
    ))
}

/// Where a package comes from, as the install dialog's From line says it.
fn from_label(source: &Source, url: Option<&Url>) -> String {
    match source {
        Source::Zip(path) => zip_file_name(path),
        Source::Listed(repo) => format!("Browse · {repo}"),
        Source::Url(_) => {
            let Some(url) = url else {
                return String::new();
            };
            let link = ModSource::Link {
                url: url.to_string(),
            };
            match cartouche_core::listing::source_repo(Some(&link)) {
                Some(repo) => format!("GitHub · {repo}"),
                None => url.host_str().unwrap_or_default().to_string(),
            }
        }
    }
}

/// A download link's file name (its last path segment) and host.
fn url_file_and_host(url: &Url) -> (Option<String>, Option<String>) {
    let file = url
        .path_segments()
        .and_then(|mut s| s.next_back())
        .filter(|f| !f.is_empty())
        .map(str::to_string);
    (file, url.host_str().map(str::to_string))
}

/// A chosen ZIP's file name, the only part of its path that is recorded.
fn zip_file_name(path: &str) -> String {
    std::path::Path::new(path)
        .file_name()
        .map_or_else(|| "ZIP".to_string(), |n| n.to_string_lossy().into_owned())
}

/// What to download, and what it must match.
#[derive(Debug)]
pub(crate) struct Target {
    url: Url,
    /// Lowercase hex SHA-256 of the ZIP (required for a release manifest).
    sha256: Option<String>,
    manifest: Option<Manifest>,
}

impl Target {
    #[cfg(test)]
    pub(crate) fn url(&self) -> &Url {
        &self.url
    }
}

/// The package waiting for the user's Install click. The lock is taken only
/// to start, store, take or discard, never across a download; `ticket`
/// makes a discard (or a newer fetch) win over a fetch still in flight.
pub struct Pending<T> {
    ticket: u64,
    staged: Option<T>,
}

impl<T> Default for Pending<T> {
    fn default() -> Self {
        Pending {
            ticket: 0,
            staged: None,
        }
    }
}

impl<T> Pending<T> {
    pub fn discard(&mut self) {
        self.ticket += 1;
        self.staged = None;
    }

    pub fn take(&mut self) -> Option<T> {
        self.staged.take()
    }
}

fn poisoned<E>(_: E) -> String {
    "The manager hit an internal error; restart it.".to_string()
}

/// Runs `fetch` without holding `pending`, then stores its result unless a
/// discard or a newer fetch came in meanwhile.
pub fn fetch_into<T, P>(
    pending: &Mutex<Pending<T>>,
    fetch: impl FnOnce() -> Result<(T, P), String>,
) -> Result<P, String> {
    let ticket = {
        let mut guard = pending.lock().map_err(poisoned)?;
        guard.discard();
        guard.ticket
    };
    let (staged, preview) = fetch()?;
    let mut guard = pending.lock().map_err(poisoned)?;
    if guard.ticket != ticket {
        return Err("The package was closed before it finished loading.".into());
    }
    guard.staged = Some(staged);
    Ok(preview)
}

/// `prepare` on a plain thread of its own: reqwest's blocking client must
/// never run on (or be dropped by) a tokio worker, where it panics.
pub fn prepare_detached(state: StateDir, source: Source) -> Result<(Staged, Preview), String> {
    std::thread::Builder::new()
        .name("cartouche-package".into())
        .spawn(move || prepare(&state, source))
        .map_err(text)?
        .join()
        .unwrap_or_else(|_| Err("Opening the package failed unexpectedly.".into()))
}

/// `prepare_update` on a plain thread of its own, as `prepare_detached`.
pub fn prepare_update_detached(
    state: StateDir,
    source: Source,
    id: String,
) -> Result<(Staged, Preview), String> {
    std::thread::Builder::new()
        .name("cartouche-package".into())
        .spawn(move || prepare_update(&state, source, &id))
        .map_err(text)?
        .join()
        .unwrap_or_else(|_| Err("Opening the package failed unexpectedly.".into()))
}

/// `prepare` for an update of mod `id`: refuses a package whose mod.json
/// names another id, so an update can never replace a different mod.
pub fn prepare_update(
    state: &StateDir,
    source: Source,
    id: &str,
) -> Result<(Staged, Preview), String> {
    let (staged, preview) = prepare(state, source)?;
    let found = &staged.package.manifest.id;
    if found != id {
        return Err(format!(
            "This release is for the mod \"{found}\", not \"{id}\", so it can't update \
             \"{id}\". Nothing was installed."
        ));
    }
    Ok((staged, preview))
}

pub fn prepare(state: &StateDir, source: Source) -> Result<(Staged, Preview), String> {
    let mut listed = false;
    let mut offer = None;
    let recorded;
    let (staged, shown, download) = match &source {
        Source::Zip(path) => {
            let file = File::open(path).map_err(text)?;
            recorded = Some(ModSource::Zip {
                file: zip_file_name(path),
            });
            (
                package::stage(state, file).map_err(text)?,
                path.clone(),
                None,
            )
        }
        Source::Listed(repo) => {
            // "Listed" means on the community list, not that the caller said so.
            let Some(id) = crate::listing::listed_id(state, repo) else {
                return Err(format!(
                    "{repo} isn't on the community list. Paste its release link instead."
                ));
            };
            listed = true;
            let deadline = Instant::now() + TOTAL_DOWNLOAD_TIME;
            let manifest_url = crate::listing::listed_manifest_url(repo);
            // The same-repo and same-id checks run on the parsed release,
            // before any download.
            let release = crate::listing::latest_manifest_by(repo, deadline)?;
            offer = companion_offer(state, &source, &release);
            let target = listed_target(repo, &id, release)?;
            let (staged, download) = from_target(state, target, deadline)?;
            recorded = source.recorded(&manifest_url);
            (staged, manifest_url.to_string(), Some(download.to_string()))
        }
        Source::Url(value) => {
            let url = https_url(value)?;
            let (staged, download) = from_url(state, &url)?;
            let download = (download != url).then(|| download.to_string());
            recorded = source.recorded(&url);
            (staged, url.to_string(), download)
        }
    };
    // Every source and updates too; the staged copy is dropped with it.
    if let Some(refusal) = cartouche_core::platform::refusal(
        &staged.manifest.name,
        staged.manifest.platforms.as_deref(),
    ) {
        return Err(refusal);
    }
    let (companion, offer) = match offer {
        Some((companion, offer)) => (Some((companion, offer.state)), Some(offer)),
        None => (None, None),
    };
    let staged = Staged {
        package: staged,
        source: recorded,
        companion,
    };
    let replaces_source = replaces_source(state, &staged);
    let shown_url = Url::parse(&shown).ok();
    let from = from_label(&source, shown_url.as_ref());
    let (download_file, download_host) = download
        .as_deref()
        .and_then(|d| Url::parse(d).ok())
        .map_or((None, None), |d| url_file_and_host(&d));
    let manifest = &staged.package.manifest;
    let preview = Preview {
        id: manifest.id.clone(),
        name: manifest.name.clone(),
        version: manifest.version.clone(),
        supported_wonderdraft: manifest.supported_wonderdraft.clone(),
        replacing: staged.package.replacing,
        source: shown,
        download,
        from,
        download_file,
        download_host,
        listed,
        replaces_source,
        companion: offer,
    };
    Ok((staged, preview))
}

/// A source's latest release, as Browse and the update check show it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReleaseInfo {
    pub version: String,
    pub supported_wonderdraft: Vec<String>,
    /// The release's `mod.json` `docs` page, if it names one.
    pub docs: Option<String>,
    /// The program the release offers, for the update check; the window
    /// never sees it.
    #[serde(skip)]
    pub companion: Option<Companion>,
}

impl From<Release> for ReleaseInfo {
    fn from(release: Release) -> Self {
        let companion = release.companion().cloned();
        ReleaseInfo {
            version: release.manifest.version,
            supported_wonderdraft: release.manifest.supported_wonderdraft,
            docs: release.manifest.docs,
            companion,
        }
    }
}

/// Reads a source's latest release manifest: a listed repo's (cached for an
/// hour), or a pasted release manifest link's, on a plain thread of its own.
pub fn latest_release(source: &ModSource) -> Result<ReleaseInfo, String> {
    match source {
        ModSource::Listed { repo } => crate::listing::latest_manifest(repo).map(ReleaseInfo::from),
        ModSource::Zip { file } => Err(format!("{file} is a ZIP file: it has no release to read.")),
        ModSource::Link { url } => {
            let url = https_url(url)?;
            std::thread::Builder::new()
                .name("cartouche-release".into())
                .spawn(move || {
                    let deadline = Instant::now() + TOTAL_DOWNLOAD_TIME;
                    fetch_release(&http_client()?, &url, deadline)
                })
                .map_err(text)?
                .join()
                .unwrap_or_else(|_| Err("Reading the release failed unexpectedly.".into()))
                .map(ReleaseInfo::from)
        }
    }
}

/// Whether a link points straight at a ZIP, so it has no manifest to read.
pub(crate) fn is_zip_link(url: &str) -> bool {
    Url::parse(url).is_ok_and(|url| url.path().to_ascii_lowercase().ends_with(".zip"))
}

/// A release manifest must name its ZIP and the ZIP's SHA-256, so what gets
/// installed is bound to what the author published.
pub(crate) fn release_target(release: Release) -> Result<Target, String> {
    let sha256 = release.sha256_hex()?;
    Ok(Target {
        url: https_url(&release.download)?,
        sha256: Some(sha256),
        manifest: Some(release.manifest),
    })
}

/// Fetches and parses a release manifest, within `deadline`.
pub(crate) fn fetch_release(
    client: &Client,
    url: &Url,
    deadline: Instant,
) -> Result<Release, String> {
    let mut bytes = Vec::new();
    copy_capped(
        response(client, url, deadline)?,
        &mut bytes,
        deadline,
        package::MAX_MANIFEST_BYTES,
    )
    .map_err(|error| error.replace("download", "release manifest"))?;
    serde_json::from_slice(&bytes)
        .map_err(|error| format!("Use a release mod.json or ZIP URL: {error}"))
}

/// A listed release's target: the same-repo and same-id checks come first,
/// so nothing is fetched for a release that points elsewhere or declares
/// another mod's id (`id` is the list entry's).
pub(crate) fn listed_target(repo: &str, id: &str, release: Release) -> Result<Target, String> {
    crate::listing::check_download(repo, &release.download)?;
    if release.manifest.id != id {
        return Err(format!(
            "The latest release in {repo} is for the mod \"{}\", but the community list \
             lists {repo} as \"{id}\". Nothing was installed.",
            release.manifest.id
        ));
    }
    release_target(release)
}

fn from_url(state: &StateDir, url: &Url) -> Result<(StagedMod, Url), String> {
    let deadline = Instant::now() + TOTAL_DOWNLOAD_TIME;
    let client = http_client()?;
    let target = if is_zip_link(url.as_str()) {
        Target {
            url: url.clone(),
            sha256: None,
            manifest: None,
        }
    } else {
        release_target(fetch_release(&client, url, deadline)?)?
    };
    download_target(state, &client, target, deadline)
}

/// Downloads a ready `Target` (a listed release) within the install's one deadline.
fn from_target(
    state: &StateDir,
    target: Target,
    deadline: Instant,
) -> Result<(StagedMod, Url), String> {
    download_target(state, &http_client()?, target, deadline)
}

fn download_target(
    state: &StateDir,
    client: &Client,
    target: Target,
    deadline: Instant,
) -> Result<(StagedMod, Url), String> {
    let body = response(client, &target.url, deadline)?;
    let staged = stage_download(state, body, &target, deadline)?;
    Ok((staged, target.url))
}

/// Stages a downloaded ZIP once it matches the release's sha256 and its
/// mod.json the release manifest (when the target has them).
fn stage_download(
    state: &StateDir,
    body: impl std::io::Read,
    target: &Target,
    deadline: Instant,
) -> Result<StagedMod, String> {
    let mut zip = tempfile::tempfile().map_err(text)?;
    let (_, digest) = copy_capped(body, &mut zip, deadline, package::MAX_ARCHIVE_BYTES)?;
    check_digest(target.sha256.as_deref(), &digest, "ZIP")?;
    zip.rewind().map_err(text)?;
    let staged = package::stage(state, zip).map_err(text)?;
    if target
        .manifest
        .as_ref()
        .is_some_and(|manifest| *manifest != staged.manifest)
    {
        return Err("The ZIP's mod.json does not match the release manifest.".into());
    }
    Ok(staged)
}

fn text(error: impl std::fmt::Display) -> String {
    error.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Cursor, Write};

    #[test]
    fn preview_says_where_from() {
        let url = |u: &str| Url::parse(u).unwrap();
        let listed_url = url("https://github.com/x/a/releases/latest/download/mod.json");
        assert_eq!(
            from_label(&Source::Listed("x/a".into()), Some(&listed_url)),
            "Browse · x/a"
        );
        let gh = url("https://github.com/x/a/releases/latest/download/mod.json");
        assert_eq!(
            from_label(&Source::Url(gh.to_string()), Some(&gh)),
            "GitHub · x/a"
        );
        let web = url("https://example.com/mods/m.zip");
        assert_eq!(
            from_label(&Source::Url(web.to_string()), Some(&web)),
            "example.com"
        );
        // `/` splits paths everywhere; this test also runs on Linux.
        let zip = Source::Zip("downloads/m-1.zip".into());
        assert_eq!(from_label(&zip, None), "m-1.zip");
    }

    #[test]
    fn download_is_named_by_file_and_host() {
        let d = url_file_and_host(
            &Url::parse("https://github.com/x/a/releases/download/1.0/a-1.0.zip").unwrap(),
        );
        assert_eq!(
            d,
            (
                Some("a-1.0.zip".to_string()),
                Some("github.com".to_string())
            )
        );
    }

    const HELLO_MOD: &str = r#"{"id":"hello","name":"Hello","version":"1","entry":"main.gd","supported_wonderdraft":["1.1.8.2"]}"#;

    fn hello_zip(manifest: &str) -> Vec<u8> {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default();
        zip.start_file("mod.json", options).unwrap();
        zip.write_all(manifest.as_bytes()).unwrap();
        zip.start_file("main.gd", options).unwrap();
        zip.write_all(b"extends Node").unwrap();
        zip.finish().unwrap().into_inner()
    }

    fn target(sha256: Option<String>, manifest: &str) -> Target {
        Target {
            url: Url::parse("https://example.com/hello.zip").unwrap(),
            sha256,
            manifest: Some(serde_json::from_str(manifest).unwrap()),
        }
    }

    fn sha256(bytes: &[u8]) -> String {
        let far = Instant::now() + std::time::Duration::from_secs(30);
        let (_, digest) =
            cartouche_core::net::copy_capped(bytes, &mut std::io::sink(), far, u64::MAX).unwrap();
        cartouche_core::net::hex(&digest)
    }

    /// The checks after a download, without the network: the ZIP must match
    /// the release's sha256, and its mod.json the release manifest.
    #[test]
    fn a_download_must_match_the_release_digest_and_manifest() {
        let temp = tempfile::tempdir().unwrap();
        let state = StateDir::at(temp.path().join("state"));
        let deadline = Instant::now() + std::time::Duration::from_secs(30);
        let zip = hello_zip(HELLO_MOD);

        let staged = stage_download(
            &state,
            &zip[..],
            &target(Some(sha256(&zip)), HELLO_MOD),
            deadline,
        );
        assert_eq!(staged.unwrap().manifest.id, "hello");

        let wrong = "0".repeat(64);
        let error = stage_download(&state, &zip[..], &target(Some(wrong), HELLO_MOD), deadline)
            .err()
            .unwrap();
        assert!(error.contains("sha256"), "{error}");

        let other = HELLO_MOD.replace("\"version\":\"1\"", "\"version\":\"2\"");
        let error = stage_download(
            &state,
            &zip[..],
            &target(Some(sha256(&zip)), &other),
            deadline,
        )
        .err()
        .unwrap();
        assert!(
            error.contains("does not match the release manifest"),
            "{error}"
        );
        assert!(!state.mods().join("hello").exists());
    }

    #[test]
    fn release_manifest_reuses_the_author_contract() {
        let value = r#"{
            "id":"hello","name":"Hello","version":"1","entry":"main.gd",
            "supported_wonderdraft":["1.1.8.2"],"download":"https://example.com/hello.zip"
        }"#;
        let release: Release = serde_json::from_str(value).unwrap();
        assert_eq!(release.manifest.id, "hello");
        assert_eq!(release.download, "https://example.com/hello.zip");
    }

    const HELLO: &str = r#""id":"hello","name":"Hello","version":"1","entry":"main.gd",
            "supported_wonderdraft":["1.1.8.2"],"download":"https://cdn.example.net/hello.zip""#;

    fn release(extra: &str) -> Release {
        serde_json::from_str(&format!("{{{HELLO}{extra}}}")).unwrap()
    }

    #[test]
    fn release_manifest_without_sha256_is_refused() {
        let error = release_target(release("")).unwrap_err();
        assert!(error.contains("sha256"), "{error}");
    }

    #[test]
    fn release_manifest_with_a_malformed_sha256_is_refused() {
        let error = release_target(release(r#","sha256":"abc123""#)).unwrap_err();
        assert!(error.contains("sha256"), "{error}");
    }

    #[test]
    fn release_manifest_binds_the_download_url_and_digest() {
        let digest = "AB".repeat(32);
        let target = release_target(release(&format!(r#","sha256":"{digest}""#))).unwrap();
        assert_eq!(target.url.as_str(), "https://cdn.example.net/hello.zip");
        assert_eq!(target.sha256, Some("ab".repeat(32)));
        assert_eq!(target.manifest.unwrap().id, "hello");
    }

    const COMPANION_REPO: &str = "x/hello";

    /// The best companion platform for this computer.
    fn here() -> &'static str {
        core_listing::companion_platforms_here()[0]
    }

    /// A companion platform that does not run on this computer.
    fn elsewhere() -> &'static str {
        core_listing::COMPANION_PLATFORMS
            .into_iter()
            .find(|p| !core_listing::companion_runs_here(p))
            .unwrap()
    }

    /// A listed release of `hello` in `x/hello` whose companion has hash
    /// `hex` and is built for `platform`.
    fn companion_release(hex: &str, platform: &str) -> Release {
        serde_json::from_str(&format!(
            r#"{{"id":"hello","name":"Hello","version":"1.2","entry":"main.gd",
            "supported_wonderdraft":["1.1.8.2"],
            "download":"https://github.com/x/hello/releases/download/v1.2/hello.zip",
            "sha256":"{}",
            "companion":{{"download":"https://github.com/x/hello/releases/download/v1.2/tool.zip",
                "sha256":"{hex}","platform":"{platform}"}}}}"#,
            "ab".repeat(32)
        ))
        .unwrap()
    }

    /// Writes the list cache: `approved` hashes for `x/hello` (or no
    /// companions file at all), and `blocked` companion hashes.
    fn cache(state: &StateDir, approved: Option<&[&str]>, blocked: &[&str]) {
        use cartouche_core::listing::{parse_blocklist, parse_companions, save_cache, ListCache};
        let approvals = approved.map(|hashes| {
            let entries: Vec<String> = hashes
                .iter()
                .map(|h| {
                    format!(
                        r#"{{"app":"wonderdraft","repo":"{COMPANION_REPO}","sha256":"sha256:{h}",
                        "date":"2026-12-06","by":"virustotal"}}"#
                    )
                })
                .collect();
            parse_companions(
                format!(r#"{{"format":1,"approved":[{}]}}"#, entries.join(",")).as_bytes(),
            )
            .unwrap()
        });
        let hashes: Vec<String> = blocked.iter().map(|h| format!("\"sha256:{h}\"")).collect();
        let blocklist = parse_blocklist(
            format!(
                r#"{{"format":1,"blocked":[{{"app":"wonderdraft","id":"x","repo":"*",
                "versions":"*","hashes":[{}],"reason":"Bad","date":"2026-12-20"}}]}}"#,
                hashes.join(",")
            )
            .as_bytes(),
        )
        .unwrap();
        save_cache(
            state,
            &ListCache {
                fetched: 1,
                list: None,
                blocklist: Some(blocklist),
                companions: approvals,
            },
        )
        .unwrap();
    }

    fn offer_state(state: &StateDir, release: &Release) -> Option<OfferState> {
        companion_offer(state, &Source::Listed(COMPANION_REPO.into()), release)
            .map(|(_, offer)| offer.state)
    }

    fn companion_state() -> (tempfile::TempDir, StateDir) {
        let temp = tempfile::tempdir().unwrap();
        let state = StateDir::at(temp.path().join("state"));
        std::fs::create_dir_all(state.root()).unwrap();
        (temp, state)
    }

    #[test]
    fn listed_release_with_approved_companion_offers_it() {
        let (_temp, state) = companion_state();
        let hex = "1".repeat(64);
        cache(&state, Some(&[&hex]), &[]);
        let release = companion_release(&hex.to_uppercase(), here());
        let (companion, offer) =
            companion_offer(&state, &Source::Listed(COMPANION_REPO.into()), &release).unwrap();
        assert_eq!(companion.sha256, hex.to_uppercase());
        assert_eq!(
            offer,
            CompanionOffer {
                repo: COMPANION_REPO.into(),
                version: "1.2".into(),
                sha256: hex.clone(),
                state: OfferState::Offer,
            }
        );
        assert_eq!(
            serde_json::to_value(&offer).unwrap()["state"],
            serde_json::json!("offer")
        );
        // No companion in the release: nothing to offer.
        let mut plain = release.clone();
        plain.companions.clear();
        assert_eq!(offer_state(&state, &plain), None);
    }

    /// A listed release whose companion is malformed still installs its mod:
    /// it parses (as `fetch_release` parses it), its target passes, and it
    /// offers no program.
    #[test]
    fn a_malformed_companion_still_installs_the_mod() {
        let (_temp, state) = companion_state();
        let hex = "1".repeat(64);
        cache(&state, Some(&[&hex]), &[]);
        let good =
            serde_json::to_string(&companion_release(&hex, here()).companion().unwrap()).unwrap();
        let no_platform = good.replace(&format!(r#","platform":"{}""#, here()), "");
        assert_ne!(no_platform, good);
        let wrong_type = good.replace(&format!(r#""{hex}""#), "5");
        assert_ne!(wrong_type, good);
        for companion in [no_platform, wrong_type] {
            let bytes = format!(
                r#"{{"id":"hello","name":"Hello","version":"1.2","entry":"main.gd",
                "supported_wonderdraft":["1.1.8.2"],
                "download":"https://github.com/x/hello/releases/download/v1.2/hello.zip",
                "sha256":"{}","companion":{companion}}}"#,
                "ab".repeat(32)
            );
            let release: Release = serde_json::from_slice(bytes.as_bytes()).unwrap();
            assert_eq!(offer_state(&state, &release), None, "{companion}");
            let target = listed_target(COMPANION_REPO, "hello", release).unwrap();
            assert_eq!(target.manifest.unwrap().id, "hello");
        }
    }

    #[test]
    fn unapproved_companion_is_waiting() {
        let (_temp, state) = companion_state();
        cache(&state, Some(&[&"2".repeat(64)]), &[]);
        let release = companion_release(&"1".repeat(64), here());
        assert_eq!(offer_state(&state, &release), Some(OfferState::Waiting));
    }

    #[test]
    fn missing_companions_list_is_waiting() {
        let (_temp, state) = companion_state();
        let release = companion_release(&"1".repeat(64), here());
        assert_eq!(
            offer_state(&state, &release),
            Some(OfferState::Waiting),
            "no cache"
        );
        cache(&state, None, &[]);
        assert_eq!(
            offer_state(&state, &release),
            Some(OfferState::Waiting),
            "no file"
        );
    }

    #[test]
    fn the_build_for_this_computer_is_offered() {
        let (_temp, state) = companion_state();
        let (mine, theirs) = ("1".repeat(64), "2".repeat(64));
        cache(&state, Some(&[&mine, &theirs]), &[]);
        let mut release = companion_release(&theirs, elsewhere());
        assert_eq!(
            offer_state(&state, &release),
            Some(OfferState::OtherPlatform)
        );
        let mut own = release.companions[0].clone();
        own.platform = here().into();
        own.sha256 = mine.clone();
        release.companions.push(own);
        let (companion, offer) =
            companion_offer(&state, &Source::Listed(COMPANION_REPO.into()), &release).unwrap();
        assert_eq!(companion.platform, here());
        assert_eq!(offer.sha256, mine);
        assert_eq!(offer.state, OfferState::Offer);
    }

    #[test]
    fn blocked_companion_is_blocked() {
        let (_temp, state) = companion_state();
        let hex = "1".repeat(64);
        cache(&state, Some(&[&hex]), &[&hex]);
        let release = companion_release(&hex, here());
        assert_eq!(offer_state(&state, &release), Some(OfferState::Blocked));
        let other = companion_release(&hex, elsewhere());
        assert_eq!(
            offer_state(&state, &other),
            Some(OfferState::OtherPlatform),
            "another platform is never offered"
        );
    }

    fn settings_with(state: &StateDir, installed: Option<&str>, declined: Option<&str>) {
        let mut settings = Settings::default();
        if let Some(hex) = installed {
            settings.companions.insert(
                "hello".into(),
                cartouche_core::settings::InstalledCompanion {
                    version: "1.1".into(),
                    sha256: format!("sha256:{hex}"),
                },
            );
        }
        if let Some(hex) = declined {
            settings
                .companion_declined
                .insert("hello".into(), format!("sha256:{hex}"));
        }
        settings.save(state).unwrap();
    }

    #[test]
    fn same_hash_is_current() {
        let (_temp, state) = companion_state();
        let hex = "1".repeat(64);
        cache(&state, Some(&[&hex]), &[]);
        settings_with(&state, Some(&hex), None);
        let release = companion_release(&hex, here());
        assert_eq!(offer_state(&state, &release), Some(OfferState::Current));
    }

    #[test]
    fn declined_hash_is_not_asked_again() {
        let (_temp, state) = companion_state();
        let hex = "1".repeat(64);
        cache(&state, Some(&[&hex]), &[]);
        settings_with(&state, None, Some(&hex));
        let release = companion_release(&hex, here());
        assert_eq!(offer_state(&state, &release), Some(OfferState::Declined));
    }

    #[test]
    fn new_hash_after_decline_is_changed() {
        let (_temp, state) = companion_state();
        let (old, new) = ("1".repeat(64), "2".repeat(64));
        cache(&state, Some(&[&old, &new]), &[]);
        let release = companion_release(&new, here());
        settings_with(&state, None, Some(&old));
        assert_eq!(offer_state(&state, &release), Some(OfferState::Changed));
        // A different hash than the one installed is asked again too.
        settings_with(&state, Some(&old), None);
        assert_eq!(offer_state(&state, &release), Some(OfferState::Changed));
    }

    #[test]
    fn link_install_ignores_companion() {
        let (_temp, state) = companion_state();
        let hex = "1".repeat(64);
        cache(&state, Some(&[&hex]), &[]);
        let release = companion_release(&hex, here());
        let link =
            Source::Url("https://github.com/x/hello/releases/latest/download/mod.json".into());
        assert!(companion_offer(&state, &link, &release).is_none());
        let zip = Source::Zip("hello.zip".into());
        assert!(companion_offer(&state, &zip, &release).is_none());
    }

    #[test]
    fn a_companion_download_must_match_its_hash() {
        let deadline = Instant::now() + std::time::Duration::from_secs(30);
        let bytes = b"companion bytes";
        let mut file = stage_companion(&bytes[..], &sha256(bytes), deadline).unwrap();
        let mut back = Vec::new();
        std::io::Read::read_to_end(&mut file, &mut back).unwrap();
        assert_eq!(back, bytes);
        let error = stage_companion(&bytes[..], &"0".repeat(64), deadline).unwrap_err();
        assert!(error.contains("companion"), "{error}");
    }

    #[test]
    fn a_url_install_inside_an_async_runtime_returns_an_error_not_a_panic() {
        let tmp = tempfile::tempdir().unwrap();
        let state = StateDir::at(tmp.path().join("state"));
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let result = runtime.block_on(async {
            prepare_detached(state, Source::Url("https://127.0.0.1:9/mod.zip".into()))
        });
        assert!(result.is_err());
    }

    #[test]
    fn the_pending_lock_is_free_during_a_fetch_and_a_discard_wins() {
        let pending = Mutex::new(Pending::<String>::default());
        let result = fetch_into(&pending, || {
            let mut guard = pending
                .try_lock()
                .expect("pending lock held during the fetch");
            guard.discard();
            drop(guard);
            Ok(("staged".to_string(), 1))
        });
        assert!(result.is_err());
        assert!(pending.lock().unwrap().take().is_none());
    }

    #[test]
    fn a_finished_fetch_is_stored_for_install() {
        let pending = Mutex::new(Pending::<String>::default());
        assert_eq!(
            fetch_into(&pending, || Ok(("staged".to_string(), 1))),
            Ok(1)
        );
        assert_eq!(pending.lock().unwrap().take(), Some("staged".to_string()));
        assert_eq!(pending.lock().unwrap().take(), None);
    }

    #[test]
    fn a_newer_fetch_replaces_an_older_one() {
        let pending = Mutex::new(Pending::<String>::default());
        let result = fetch_into(&pending, || {
            assert_eq!(fetch_into(&pending, || Ok(("newer".to_string(), 2))), Ok(2));
            Ok(("older".to_string(), 1))
        });
        assert!(result.is_err());
        assert_eq!(pending.lock().unwrap().take(), Some("newer".to_string()));
    }
}

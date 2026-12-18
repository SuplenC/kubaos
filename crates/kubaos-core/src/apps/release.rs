//! An app's release: where the newest release of the files its `deb` and `download` actions
//! install is found, and where the digest its vendor publishes for each file comes from, which the
//! download is held to.
//!
//! An app's downloads are of one release, so an app has one `[release]`, and each of its `deb` and
//! `download` actions names its file in that release for each architecture. The install reads the
//! release as it runs, and the journal records the version, URL and digest it installed.
//!
//! # Owns
//!
//! - [`Release`] (an app's `[release]`), its [`Source`], [`Feed`] and [`DigestFrom`], and what a
//!   valid one is.
//! - [`newest`]: the newest release's version, and each file's URL and [`Digest`] ([`Newest`]),
//!   read through a [`Web`], with [`ReleaseError`] for what went wrong.
//! - GitHub's release list, and each vendor feed: `release/feeds.rs`; Helm's checksums held to its
//!   pinned keys: `release/signed.rs`.
//!
//! # Not here
//!
//! - Fetching: a [`Web`] (`host/system.rs`'s with curl, and `kubaos-apps-verify`'s with its tries).
//!   Downloading a file and holding it to its digest: the host's `fetch`, from `action/perform.rs`.
//!   Which release an install takes, and the journal's when a feed is down: `engine.rs`.

mod feeds;
mod signed;

use std::collections::BTreeMap;

use serde::Deserialize;
use serde::Serialize;

use super::action::is_argv;
use super::version;

/// The word a file's name and an app's other actions take for the app's version.
pub const VERSION_WORD: &str = "@VERSION@";

/// Where an app's newest release is found, and where its digest comes from: `app.toml`'s
/// `[release]`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "ReleaseFile", into = "ReleaseFile")]
pub struct Release {
    pub source: Source,
    /// The app's version from its release's: `*` is the release's own, so `*-0` is a `.deb`'s
    /// version where its vendor adds a revision the tag doesn't carry.
    pub version: String,
    pub digest: DigestFrom,
    /// The app's own part that drives the release's files, run by `kubaos-apps-verify --feeds`
    /// against the newest release: an argv, `./<script>` in the app's folder, taking `@VERSION@`
    /// and `@DOWNLOADS@`, the folder holding the release's files by name. Empty for an app
    /// KubaOS only installs.
    pub check: Vec<String>,
}

/// Where the newest release is found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// A GitHub repository's releases, drafts and pre-releases left out, whose tag is `tag` with
    /// its `*` the release's version (`v*`, `desktop-v*`).
    GitHub { repo: String, tag: String },
    /// A vendor's own feed, which KubaOS knows how to read.
    Feed(Feed),
    /// An address whose files keep their names from release to release, each serving the newest:
    /// a folder, its files' names the actions'. The version is when the first file last changed,
    /// as the server says (`Last-Modified`), `YYYYMMDD.HHMMSS` in UTC.
    Url(String),
}

/// A vendor feed KubaOS reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Feed {
    /// `JetBrains`' release API, and the `.sha256` file it links for each download.
    JetbrainsToolbox,
    /// The list of Android Studio's releases `JetBrains` keeps, which Google's release notes
    /// link to, with each download's sha256.
    AndroidStudio,
    /// The `version.json` Proton Pass's own updater reads, with each file's sha512.
    ProtonPass,
    /// Blender's release folders, the newest series' newest version, and the `.sha256` file of
    /// that version beside its files.
    Blender,
    /// Helm's GitHub releases name the newest; its files are on `get.helm.sh`, each with a
    /// `.sha256sum` that the release's `.sha256sum.asc` signs with a key of Helm's.
    Helm,
}

impl Feed {
    /// Where its digests come from.
    pub fn digest(self) -> DigestFrom {
        match self {
            Self::JetbrainsToolbox | Self::AndroidStudio | Self::ProtonPass => DigestFrom::Feed,
            Self::Blender => DigestFrom::Sums,
            Self::Helm => DigestFrom::Signed,
        }
    }

    /// Its name in `app.toml`.
    pub fn word(self) -> &'static str {
        match self {
            Self::JetbrainsToolbox => "jetbrains-toolbox",
            Self::AndroidStudio => "android-studio",
            Self::ProtonPass => "proton-pass",
            Self::Blender => "blender",
            Self::Helm => "helm",
        }
    }
}

/// Where the digest each file is held to comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DigestFrom {
    /// GitHub's digest of the release asset, which GitHub works out as the asset is uploaded.
    Github,
    /// The vendor's feed names it.
    Feed,
    /// A checksum file the vendor publishes beside the files.
    Sums,
    /// A checksum file signed by a key of the vendor's that KubaOS pins.
    Signed,
    /// The vendor publishes none: the newest release over HTTPS is all there is, which the app's
    /// header says.
    None,
}

impl DigestFrom {
    /// Its name in `app.toml`.
    pub fn word(self) -> &'static str {
        match self {
            Self::Github => "github",
            Self::Feed => "feed",
            Self::Sums => "sums",
            Self::Signed => "signed",
            Self::None => "none",
        }
    }
}

/// A `[release]` that isn't one.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ReleaseFormError {
    #[error("a release is found on GitHub (`github`), in a vendor feed (`feed`) or at an address (`url`): one of them")]
    Source,
    #[error("{value:?} is not a GitHub repository: `owner/repo`")]
    Repo { value: String },
    #[error("a GitHub release names its tag, `tag`, as a pattern whose one `*` is the version: `v*`")]
    Tag,
    #[error("`tag` is a GitHub release's alone")]
    TagWithoutGitHub,
    #[error("{value:?} is not an address of a release's files: an https:// folder, ending in `/`")]
    Url { value: String },
    #[error("{value:?} is not the app's version from its release's: a pattern whose one `*` is the release's version")]
    Version { value: String },
    #[error("an address's release has no version but when it changed, so its version is `*`")]
    UrlVersion,
    #[error("its digest comes from {expected}, not {given}")]
    Digest {
        given: &'static str,
        expected: &'static str,
    },
    #[error("the check is an argv: ./<script> in the app's folder, or a program on PATH, then its arguments")]
    Check,
}

/// `[release]` as `app.toml` writes it.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ReleaseFile {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    github: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tag: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    feed: Option<Feed>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    version: Option<String>,
    digest: DigestFrom,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    check: Vec<String>,
}

impl TryFrom<ReleaseFile> for Release {
    type Error = ReleaseFormError;

    fn try_from(file: ReleaseFile) -> Result<Self, Self::Error> {
        if file.tag.is_some() && file.github.is_none() {
            return Err(ReleaseFormError::TagWithoutGitHub);
        }
        let source = match (file.github, file.feed, file.url) {
            (Some(repo), None, None) => {
                let parts: Vec<&str> = repo.split('/').collect();
                let named = |part: &str| {
                    !part.is_empty()
                        && part
                            .chars()
                            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
                };
                if !matches!(parts[..], [owner, name] if named(owner) && named(name)) {
                    return Err(ReleaseFormError::Repo { value: repo });
                }
                let tag = file.tag.ok_or(ReleaseFormError::Tag)?;
                if tag.matches('*').count() != 1 {
                    return Err(ReleaseFormError::Tag);
                }
                Source::GitHub { repo, tag }
            }
            (None, Some(feed), None) => Source::Feed(feed),
            (None, None, Some(url)) => {
                if !url.starts_with("https://") || !url.ends_with('/') || url.contains(char::is_whitespace) {
                    return Err(ReleaseFormError::Url { value: url });
                }
                Source::Url(url)
            }
            _ => return Err(ReleaseFormError::Source),
        };
        let version = file.version.unwrap_or_else(|| "*".to_owned());
        if version.matches('*').count() != 1 || version.contains(char::is_whitespace) {
            return Err(ReleaseFormError::Version { value: version });
        }
        if matches!(source, Source::Url(_)) && version != "*" {
            return Err(ReleaseFormError::UrlVersion);
        }
        let expected = match &source {
            Source::GitHub { .. } => DigestFrom::Github,
            Source::Feed(feed) => feed.digest(),
            Source::Url(_) => DigestFrom::None,
        };
        if file.digest != expected {
            return Err(ReleaseFormError::Digest {
                given: file.digest.word(),
                expected: expected.word(),
            });
        }
        if !file.check.is_empty() && !is_argv(&file.check) {
            return Err(ReleaseFormError::Check);
        }
        Ok(Self {
            source,
            version,
            digest: file.digest,
            check: file.check,
        })
    }
}

impl From<Release> for ReleaseFile {
    fn from(release: Release) -> Self {
        let (github, tag, feed, url) = match release.source {
            Source::GitHub { repo, tag } => (Some(repo), Some(tag), None, None),
            Source::Feed(feed) => (None, None, Some(feed), None),
            Source::Url(url) => (None, None, None, Some(url)),
        };
        Self {
            github,
            tag,
            feed,
            url,
            version: (release.version != "*").then_some(release.version),
            digest: release.digest,
            check: release.check,
        }
    }
}

impl Release {
    /// Where it is found, in a few words: `github:owner/repo`, `feed:helm`, `url:https://…/`.
    pub fn key(&self) -> String {
        match &self.source {
            Source::GitHub { repo, .. } => format!("github:{repo}"),
            Source::Feed(feed) => format!("feed:{}", feed.word()),
            Source::Url(url) => format!("url:{url}"),
        }
    }

    /// The app's version from the release's own.
    pub fn app_version(&self, release: &str) -> String {
        self.version.replacen('*', release, 1)
    }

    /// Whether a file an action names can be found in it. An address's files keep their names, so
    /// they name no version; only a release that lists its files can match a `*` in one.
    pub fn takes_file(&self, file: &str) -> bool {
        let listed = !matches!(self.source, Source::Url(_) | Source::Feed(Feed::Helm));
        let versioned = !matches!(self.source, Source::Url(_));
        is_file_name(file) && (listed || !file.contains('*')) && (versioned || !file.contains(VERSION_WORD))
    }
}

/// Whether `file` can be a release file's name as an action names it: no folder, no blanks, `*`
/// for any run of characters and `@VERSION@` for the app's version allowed.
pub fn is_file_name(file: &str) -> bool {
    !file.is_empty()
        && file != "."
        && file != ".."
        && !file.contains(['/', '\\'])
        && !file.contains(char::is_whitespace)
        && !file.contains(char::is_control)
}

/// A digest a vendor publishes for a file, lowercase hex.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Digest {
    Sha256(String),
    Sha512(String),
}

impl Digest {
    /// A sha256 from its hex, any case; none for another text.
    pub fn sha256(hex: &str) -> Option<Self> {
        is_hex(hex, 64).then(|| Self::Sha256(hex.to_ascii_lowercase()))
    }

    /// A sha512 from its hex, any case; none for another text.
    pub fn sha512(hex: &str) -> Option<Self> {
        is_hex(hex, 128).then(|| Self::Sha512(hex.to_ascii_lowercase()))
    }

    /// GitHub's spelling, `sha256:<hex>`.
    pub fn github(text: &str) -> Option<Self> {
        Self::sha256(text.strip_prefix("sha256:")?)
    }

    /// The program that prints it for a file: `sha256sum` or `sha512sum`.
    pub fn program(&self) -> &'static str {
        match self {
            Self::Sha256(_) => "sha256sum",
            Self::Sha512(_) => "sha512sum",
        }
    }

    /// Its hex.
    pub fn hex(&self) -> &str {
        match self {
            Self::Sha256(hex) | Self::Sha512(hex) => hex,
        }
    }
}

impl std::fmt::Display for Digest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Sha256(hex) => write!(f, "sha256 {hex}"),
            Self::Sha512(hex) => write!(f, "sha512 {hex}"),
        }
    }
}

fn is_hex(text: &str, len: usize) -> bool {
    text.len() == len && text.chars().all(|c| c.is_ascii_hexdigit())
}

/// One file of the newest release.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asset {
    pub url: String,
    /// None when the release's digests come from nowhere ([`DigestFrom::None`]).
    pub digest: Option<Digest>,
}

/// The newest release: the app's version, and each file asked for, by its name as the action
/// names it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Newest {
    pub version: String,
    pub assets: BTreeMap<String, Asset>,
}

/// Reading the web, as [`newest`] does.
pub trait Web {
    /// What `url` serves.
    ///
    /// # Errors
    ///
    /// [`WebError`] when it can't be read.
    fn get(&mut self, url: &str) -> Result<Vec<u8>, WebError>;

    /// GitHub's REST API at `path` (`repos/OWNER/REPO/releases?per_page=100`), as JSON.
    ///
    /// # Errors
    ///
    /// [`WebError`] when it can't be read or isn't JSON.
    fn github(&mut self, path: &str) -> Result<serde_json::Value, WebError>;

    /// The `Last-Modified` time `url` answers with, after its redirects, as the server writes it.
    ///
    /// # Errors
    ///
    /// [`WebError`] when it can't be asked, or names none.
    fn modified(&mut self, url: &str) -> Result<String, WebError>;
}

/// A fetch that failed.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{url}: {why}")]
pub struct WebError {
    pub url: String,
    pub why: String,
    /// The server was down or out of reach, rather than answering wrong.
    pub down: bool,
}

impl WebError {
    /// A server that answered, wrongly.
    #[must_use]
    pub fn answered(url: impl Into<String>, why: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            why: why.into(),
            down: false,
        }
    }

    /// A server that was down or out of reach.
    #[must_use]
    pub fn down(url: impl Into<String>, why: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            why: why.into(),
            down: true,
        }
    }
}

/// The newest release that couldn't be found, or whose digest couldn't be had.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ReleaseError {
    #[error("its release feed couldn't be read")]
    Fetch(#[source] WebError),
    #[error("its release feed {why}")]
    Feed { why: String },
    #[error("its newest release, {version}, has no {file}")]
    NoFile { version: String, file: String },
    #[error("{file} of its newest release, {version}, has no digest from its vendor")]
    NoDigest { version: String, file: String },
    #[error("{file}'s checksum isn't signed by a key of its vendor's: {why}")]
    Signature { file: String, why: String },
}

impl ReleaseError {
    /// Whether the feed, or the file holding a digest, was down: the release may well be fine.
    pub fn down(&self) -> bool {
        matches!(self, Self::Fetch(e) if e.down)
    }

    fn feed(why: impl Into<String>) -> Self {
        Self::Feed { why: why.into() }
    }
}

/// The newest release of `release`, with each of `files` (as an action names it, `@VERSION@` and
/// `*` in it) found in it, its URL and its digest.
///
/// # Errors
///
/// [`ReleaseError`] when the feed can't be read or names no release, the release has no file of
/// those, or a file's digest can't be had where `release` says it comes from.
pub fn newest(release: &Release, files: &[&str], web: &mut dyn Web) -> Result<Newest, ReleaseError> {
    match &release.source {
        Source::GitHub { repo, tag } => feeds::github(release, repo, tag, files, web),
        Source::Feed(Feed::JetbrainsToolbox) => feeds::jetbrains_toolbox(release, files, web),
        Source::Feed(Feed::AndroidStudio) => feeds::android_studio(release, files, web),
        Source::Feed(Feed::ProtonPass) => feeds::proton_pass(release, files, web),
        Source::Feed(Feed::Blender) => feeds::blender(release, files, web),
        Source::Feed(Feed::Helm) => feeds::helm(release, files, web),
        Source::Url(url) => feeds::url(url, files, web),
    }
}

/// `file` as the release names it, the app's version filled in.
pub fn file_name(file: &str, version: &str) -> String {
    file.replace(VERSION_WORD, version)
}

/// Whether `name` is the file `pattern` names in a release of the app's `version`, where `*`
/// stands for any run of characters.
pub fn names(pattern: &str, version: &str, name: &str) -> bool {
    super::action::version_matches(&file_name(pattern, version), name)
}

/// The version `pattern` (with its one `*`) matches in `text`, when it is one dpkg takes.
fn captured<'a>(pattern: &str, text: &'a str) -> Option<&'a str> {
    let (before, after) = pattern.split_once('*')?;
    let version = text.strip_prefix(before)?.strip_suffix(after)?;
    (version.starts_with(|c: char| c.is_ascii_digit()) && version::is_version(version)).then_some(version)
}

/// The sha256 a checksum file gives `file`: on the line naming it, or its only line.
pub fn digest_for(text: &str, file: &str) -> Option<String> {
    let lines: Vec<&str> = text.lines().filter(|line| !line.trim().is_empty()).collect();
    let line = lines
        .iter()
        .find(|line| line.split_whitespace().any(|word| word.trim_start_matches('*') == file))
        .or(if lines.len() == 1 { lines.first() } else { None })?;
    line.split_whitespace()
        .find(|word| is_hex(word, 64))
        .map(str::to_ascii_lowercase)
}

/// The newest stable release in GitHub's release list whose tag is `tag` (with its `*` the
/// version): the tag and its version, drafts and pre-releases left out.
pub fn newest_tag<'a>(releases: &'a serde_json::Value, tag: &str) -> Option<(&'a serde_json::Value, &'a str)> {
    releases
        .as_array()?
        .iter()
        .filter(|release| release["draft"] != true && release["prerelease"] != true)
        .filter_map(|release| Some((release, captured(tag, release["tag_name"].as_str()?)?)))
        .max_by(|(_, a), (_, b)| version::compare(a, b))
}

/// The version an HTTP `Last-Modified` time stands for, `YYYYMMDD.HHMMSS`: `Thu, 17 Dec 2026
/// 09:45:38 GMT` is `20261217.094538`.
pub fn modified_version(modified: &str) -> Option<String> {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let words: Vec<&str> = modified.split_whitespace().collect();
    let [_, day, month, year, time, "GMT"] = words[..] else {
        return None;
    };
    let month = MONTHS.iter().position(|m| *m == month)? + 1;
    let day: u32 = day.parse().ok()?;
    let year: u32 = year.parse().ok()?;
    let clock: Vec<u32> = time.split(':').map(str::parse).collect::<Result<_, _>>().ok()?;
    let [hour, minute, second] = clock[..] else {
        return None;
    };
    let valid = (1..=31).contains(&day) && year >= 1970 && hour < 24 && minute < 60 && second < 61;
    valid.then(|| format!("{year:04}{month:02}{day:02}.{hour:02}{minute:02}{second:02}"))
}

#[cfg(test)]
mod tests;

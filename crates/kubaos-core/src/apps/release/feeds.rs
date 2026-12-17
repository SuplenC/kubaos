//! Each place a newest release is read from: GitHub's release list, the vendor feeds KubaOS knows,
//! and an address whose files keep their names.
//!
//! # Owns
//!
//! - Reading each source's newest release, finding each file in it, and its digest where the
//!   source's [`DigestFrom`](super::DigestFrom) says it comes from.
//!
//! # Not here
//!
//! - What a release is, and fetching: `release.rs`. Helm's signature: `release/signed.rs`.

use std::collections::BTreeMap;

use super::Asset;
use super::Digest;
use super::Newest;
use super::Release;
use super::ReleaseError;
use super::VERSION_WORD;
use super::Web;
use super::digest_for;
use super::file_name;
use super::modified_version;
use super::names;
use super::newest_tag;
use super::signed;
use crate::apps::version;

/// `JetBrains`' release API for Toolbox, which names the newest.
pub const JETBRAINS_TOOLBOX: &str =
    "https://data.services.jetbrains.com/products/releases?code=TBA&latest=true&type=release";
/// The list of Android Studio's releases `JetBrains` keeps.
pub const ANDROID_STUDIO: &str = "https://jb.gg/android-studio-releases-list.json";
/// Where Android Studio downloads from, whatever host the list names.
const ANDROID_STUDIO_DOWNLOADS: &str = "https://dl.google.com/dl/android/studio/ide-zips/";
/// The channels of Android Studio's list that are stable: a release and its patches.
const ANDROID_STUDIO_CHANNELS: [&str; 2] = ["Release", "Patch"];
/// The feed Proton Pass's own updater reads.
pub const PROTON_PASS: &str = "https://proton.me/download/PassDesktop/linux/x64/version.json";
/// Blender's release folders, one a series (`Blender5.3/`), each listing its files and a
/// `blender-<version>.sha256` for each version.
pub const BLENDER: &str = "https://download.blender.org/release/";
/// Helm's releases on GitHub, which name the newest and carry each checksum's signature.
const HELM_RELEASES: &str = "repos/helm/helm/releases?per_page=100";
/// Where Helm's files download from, each with its `.sha256sum` beside it.
pub const HELM: &str = "https://get.helm.sh/";

/// A JSON feed.
fn json(url: &str, web: &mut dyn Web) -> Result<serde_json::Value, ReleaseError> {
    let body = web.get(url).map_err(ReleaseError::Fetch)?;
    serde_json::from_slice(&body).map_err(|e| ReleaseError::feed(format!("at {url} isn't JSON: {e}")))
}

/// The last part of a URL's path.
fn base(url: &str) -> &str {
    url.rsplit('/').next().unwrap_or(url)
}

/// The asset of `assets` (each a file's name and what the release says of it) that `file` names,
/// in a release of `version`.
fn find<'a, T>(assets: &'a [(String, T)], file: &str, version: &str) -> Result<&'a T, ReleaseError> {
    assets
        .iter()
        .find(|(name, _)| names(file, version, name))
        .map(|(_, asset)| asset)
        .ok_or_else(|| ReleaseError::NoFile {
            version: version.to_owned(),
            file: file_name(file, version),
        })
}

/// Each of `files` found in a release of `version` by `asset`, which gives a file's asset by its
/// name as the action names it.
fn collect(
    version: String,
    files: &[&str],
    mut asset: impl FnMut(&str) -> Result<Asset, ReleaseError>,
) -> Result<Newest, ReleaseError> {
    let mut assets = BTreeMap::new();
    for file in files {
        assets.insert((*file).to_owned(), asset(file)?);
    }
    Ok(Newest { version, assets })
}

fn no_digest(version: &str, file: &str) -> ReleaseError {
    ReleaseError::NoDigest {
        version: version.to_owned(),
        file: file_name(file, version),
    }
}

/// A GitHub repository's newest release whose tag is `tag`, each file an asset of it held to
/// GitHub's digest.
pub fn github(
    release: &Release,
    repo: &str,
    tag: &str,
    files: &[&str],
    web: &mut dyn Web,
) -> Result<Newest, ReleaseError> {
    let listed = web
        .github(&format!("repos/{repo}/releases?per_page=100"))
        .map_err(ReleaseError::Fetch)?;
    let (found, tagged) = newest_tag(&listed, tag)
        .ok_or_else(|| ReleaseError::feed(format!("names no release of {repo} tagged {tag}")))?;
    let version = release.app_version(tagged);
    let assets: Vec<(String, &serde_json::Value)> = found["assets"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|asset| Some((asset["name"].as_str()?.to_owned(), asset)))
        .collect();
    collect(version.clone(), files, |file| {
        let asset = find(&assets, file, &version)?;
        let url = asset["browser_download_url"]
            .as_str()
            .filter(|url| url.starts_with("https://"))
            .ok_or_else(|| {
                ReleaseError::feed(format!("names no https:// download for {}", file_name(file, &version)))
            })?;
        let digest = asset["digest"]
            .as_str()
            .and_then(Digest::github)
            .ok_or_else(|| no_digest(&version, file))?;
        Ok(Asset {
            url: url.to_owned(),
            digest: Some(digest),
        })
    })
}

/// Toolbox's newest build, each file a download of it held to the `.sha256` file `JetBrains` links.
pub fn jetbrains_toolbox(release: &Release, files: &[&str], web: &mut dyn Web) -> Result<Newest, ReleaseError> {
    let feed = json(JETBRAINS_TOOLBOX, web)?;
    let newest = &feed["TBA"][0];
    let build = newest["build"]
        .as_str()
        .filter(|build| version::is_version(build))
        .ok_or_else(|| ReleaseError::feed("names no Toolbox build"))?;
    let version = release.app_version(build);
    let downloads: Vec<(String, &serde_json::Value)> = newest["downloads"]
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(_, download)| Some((base(download["link"].as_str()?).to_owned(), download)))
        .collect();
    collect(version.clone(), files, |file| {
        let download = find(&downloads, file, &version)?;
        let url = download["link"].as_str().unwrap_or_default().to_owned();
        let sums = download["checksumLink"]
            .as_str()
            .ok_or_else(|| no_digest(&version, file))?;
        let text = web.get(sums).map_err(ReleaseError::Fetch)?;
        let digest = digest_for(&String::from_utf8_lossy(&text), base(&url))
            .and_then(|hex| Digest::sha256(&hex))
            .ok_or_else(|| no_digest(&version, file))?;
        Ok(Asset {
            url,
            digest: Some(digest),
        })
    })
}

/// Android Studio's newest stable release, each file a download of it held to the sha256 the list
/// gives.
pub fn android_studio(release: &Release, files: &[&str], web: &mut dyn Web) -> Result<Newest, ReleaseError> {
    let list = json(ANDROID_STUDIO, web)?;
    let newest = newest_android_studio(&list).ok_or_else(|| ReleaseError::feed("has no stable release"))?;
    let version = release.app_version(newest["version"].as_str().unwrap_or_default());
    let downloads: Vec<(String, &serde_json::Value)> = newest["download"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|download| Some((base(download["link"].as_str()?).to_owned(), download)))
        .collect();
    collect(version.clone(), files, |file| {
        let download = find(&downloads, file, &version)?;
        let link = download["link"].as_str().unwrap_or_default();
        let (_, path) = link
            .split_once("/android/studio/ide-zips/")
            .ok_or_else(|| ReleaseError::feed(format!("names {link}, which isn't under ide-zips/")))?;
        let digest = download["checksum"]
            .as_str()
            .and_then(Digest::sha256)
            .ok_or_else(|| no_digest(&version, file))?;
        Ok(Asset {
            url: format!("{ANDROID_STUDIO_DOWNLOADS}{path}"),
            digest: Some(digest),
        })
    })
}

/// The newest stable release in Android Studio's release list.
pub fn newest_android_studio(list: &serde_json::Value) -> Option<&serde_json::Value> {
    list["content"]["item"]
        .as_array()?
        .iter()
        .filter(|item| {
            item["channel"]
                .as_str()
                .is_some_and(|channel| ANDROID_STUDIO_CHANNELS.contains(&channel))
        })
        .filter(|item| item["version"].as_str().is_some_and(version::is_version))
        .max_by(|a, b| {
            version::compare(
                a["version"].as_str().unwrap_or_default(),
                b["version"].as_str().unwrap_or_default(),
            )
        })
}

/// Proton Pass's newest stable release out to everyone, each file of it held to the sha512 the
/// feed gives. A release Proton is still rolling out to a share of its users waits.
pub fn proton_pass(release: &Release, files: &[&str], web: &mut dyn Web) -> Result<Newest, ReleaseError> {
    let feed = json(PROTON_PASS, web)?;
    let newest =
        newest_proton_pass(&feed).ok_or_else(|| ReleaseError::feed("has no stable release out to everyone"))?;
    let version = release.app_version(newest["Version"].as_str().unwrap_or_default());
    let downloads: Vec<(String, &serde_json::Value)> = newest["File"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|file| Some((base(file["Url"].as_str()?).to_owned(), file)))
        .collect();
    collect(version.clone(), files, |file| {
        let download = find(&downloads, file, &version)?;
        let url = download["Url"]
            .as_str()
            .filter(|url| url.starts_with("https://"))
            .ok_or_else(|| {
                ReleaseError::feed(format!("names no https:// download for {}", file_name(file, &version)))
            })?;
        let digest = download["Sha512CheckSum"]
            .as_str()
            .and_then(Digest::sha512)
            .ok_or_else(|| no_digest(&version, file))?;
        Ok(Asset {
            url: url.to_owned(),
            digest: Some(digest),
        })
    })
}

/// The newest stable release in Proton Pass's feed that is out to everyone.
pub fn newest_proton_pass(feed: &serde_json::Value) -> Option<&serde_json::Value> {
    feed["Releases"]
        .as_array()?
        .iter()
        .filter(|release| release["CategoryName"] == "Stable")
        .filter(|release| release["RolloutPercentage"].as_f64().is_none_or(|share| share >= 1.0))
        .filter(|release| release["Version"].as_str().is_some_and(version::is_version))
        .max_by(|a, b| {
            version::compare(
                a["Version"].as_str().unwrap_or_default(),
                b["Version"].as_str().unwrap_or_default(),
            )
        })
}

/// Blender's newest version: the newest file named as the first of `files` in the newest series'
/// folder, each file of it held to that version's `.sha256` file beside them.
pub fn blender(release: &Release, files: &[&str], web: &mut dyn Web) -> Result<Newest, ReleaseError> {
    let index = web.get(BLENDER).map_err(ReleaseError::Fetch)?;
    let series = links(&String::from_utf8_lossy(&index))
        .filter_map(|link| link.strip_prefix("Blender")?.strip_suffix('/'))
        .filter(|series| version::is_version(series))
        .max_by(|a, b| version::compare(a, b))
        .map(str::to_owned)
        .ok_or_else(|| ReleaseError::feed("lists no Blender series"))?;
    let folder = format!("{BLENDER}Blender{series}/");
    let listing = web.get(&folder).map_err(ReleaseError::Fetch)?;
    let listing = String::from_utf8_lossy(&listing);
    let first = files.first().copied().unwrap_or_default();
    let (before, after) = first
        .split_once(VERSION_WORD)
        .ok_or_else(|| ReleaseError::feed(format!("can't tell a version from {first}, which names no @VERSION@")))?;
    let released = newest_file(&listing, before, after)
        .ok_or_else(|| ReleaseError::feed(format!("has no {first} in {folder}")))?;
    let version = release.app_version(&released);
    let listed: Vec<(String, ())> = links(&listing).map(|link| (link.to_owned(), ())).collect();
    let sums = web
        .get(&format!("{folder}blender-{released}.sha256"))
        .map_err(ReleaseError::Fetch)?;
    let sums = String::from_utf8_lossy(&sums);
    collect(version.clone(), files, |file| {
        find(&listed, file, &version)?;
        let name = file_name(file, &version);
        let digest = digest_for(&sums, &name)
            .and_then(|hex| Digest::sha256(&hex))
            .ok_or_else(|| no_digest(&version, file))?;
        Ok(Asset {
            url: format!("{folder}{name}"),
            digest: Some(digest),
        })
    })
}

/// The newest version among a folder listing's files named `<before><version><after>`.
pub fn newest_file(listing: &str, before: &str, after: &str) -> Option<String> {
    links(listing)
        .filter_map(|link| link.strip_prefix(before)?.strip_suffix(after))
        .filter(|version| version.starts_with(|c: char| c.is_ascii_digit()) && version::is_version(version))
        .max_by(|a, b| version::compare(a, b))
        .map(str::to_owned)
}

/// The `href="…"` targets of an HTML folder listing.
fn links(html: &str) -> impl Iterator<Item = &str> {
    html.split("href=\"")
        .skip(1)
        .filter_map(|rest| rest.split_once('"').map(|(link, _)| link))
}

/// Helm's newest release, as its GitHub releases name it, each file on `get.helm.sh` held to the
/// `.sha256sum` beside it once the release's `.sha256sum.asc` shows a key of Helm's signed it:
/// a host serving a tampered file could serve a checksum to match it, not a signature.
pub fn helm(release: &Release, files: &[&str], web: &mut dyn Web) -> Result<Newest, ReleaseError> {
    let listed = web.github(HELM_RELEASES).map_err(ReleaseError::Fetch)?;
    let (found, tagged) =
        newest_tag(&listed, "v*").ok_or_else(|| ReleaseError::feed("names no Helm release tagged v<version>"))?;
    let version = release.app_version(tagged);
    collect(version.clone(), files, |file| {
        let name = file_name(file, &version);
        let url = format!("{HELM}{name}");
        let sums = web.get(&format!("{url}.sha256sum")).map_err(ReleaseError::Fetch)?;
        let signature = helm_signature(found, &name)
            .ok_or_else(|| ReleaseError::Signature {
                file: name.clone(),
                why: format!("the release has no {name}.sha256sum.asc"),
            })
            .and_then(|asc| web.get(asc).map_err(ReleaseError::Fetch))?;
        let digest = signed::helm_sha256(&sums, &signature, &name)?;
        Ok(Asset {
            url,
            digest: Some(digest),
        })
    })
}

/// Where Helm's release `found` carries the signature of `name`'s `.sha256sum`.
pub fn helm_signature<'a>(found: &'a serde_json::Value, name: &str) -> Option<&'a str> {
    let asc = format!("{name}.sha256sum.asc");
    found["assets"]
        .as_array()?
        .iter()
        .find(|asset| asset["name"].as_str() == Some(&asc))?["browser_download_url"]
        .as_str()
}

/// An address's files, each the newest, with no digest; the version is when the first one last
/// changed.
pub fn url(folder: &str, files: &[&str], web: &mut dyn Web) -> Result<Newest, ReleaseError> {
    let first = files.first().copied().unwrap_or_default();
    let modified = web.modified(&format!("{folder}{first}")).map_err(ReleaseError::Fetch)?;
    let version = modified_version(&modified).ok_or_else(|| {
        ReleaseError::feed(format!(
            "says {first} last changed {modified:?}, which isn't an HTTP date"
        ))
    })?;
    collect(version, files, |file| {
        Ok(Asset {
            url: format!("{folder}{file}"),
            digest: None,
        })
    })
}

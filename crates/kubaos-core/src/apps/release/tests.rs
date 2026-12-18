use std::collections::BTreeMap;

use serde_json::json;

use super::Asset;
use super::Digest;
use super::DigestFrom;
use super::Feed;
use super::Newest;
use super::Release;
use super::ReleaseError;
use super::Source;
use super::Web;
use super::WebError;
use super::digest_for;
use super::feeds::newest_android_studio;
use super::feeds::newest_file;
use super::feeds::newest_proton_pass;
use super::modified_version;
use super::newest;
use super::newest_tag;
use super::signed::HELM_FINGERPRINTS;
use super::signed::HELM_KEYS;
use super::signed::fingerprints;
use super::signed::helm_sha256;

/// The web as a test serves it: each URL's body, GitHub's API by its path, each URL's
/// `Last-Modified`; anything else is down.
#[derive(Default)]
struct FakeWeb {
    bodies: BTreeMap<String, Vec<u8>>,
    github: BTreeMap<String, serde_json::Value>,
    modified: BTreeMap<String, String>,
    asked: Vec<String>,
}

impl FakeWeb {
    fn body(mut self, url: &str, body: impl Into<Vec<u8>>) -> Self {
        self.bodies.insert(url.to_owned(), body.into());
        self
    }

    fn github(mut self, path: &str, value: serde_json::Value) -> Self {
        self.github.insert(path.to_owned(), value);
        self
    }
}

impl Web for FakeWeb {
    fn get(&mut self, url: &str) -> Result<Vec<u8>, WebError> {
        self.asked.push(url.to_owned());
        self.bodies
            .get(url)
            .cloned()
            .ok_or_else(|| WebError::down(url, "HTTP 503"))
    }

    fn github(&mut self, path: &str) -> Result<serde_json::Value, WebError> {
        self.asked.push(path.to_owned());
        self.github
            .get(path)
            .cloned()
            .ok_or_else(|| WebError::down(path, "HTTP 503"))
    }

    fn modified(&mut self, url: &str) -> Result<String, WebError> {
        self.asked.push(url.to_owned());
        self.modified
            .get(url)
            .cloned()
            .ok_or_else(|| WebError::answered(url, "no Last-Modified"))
    }
}

fn release(text: &str) -> Result<Release, String> {
    #[derive(serde::Deserialize)]
    struct File {
        release: Release,
    }
    toml::from_str::<File>(text)
        .map(|f| f.release)
        .map_err(|e| e.to_string())
}

fn sha(c: char) -> String {
    c.to_string().repeat(64)
}

#[test]
fn a_github_release_reads_as_its_repository_tag_version_and_digest() {
    let parsed = release(
        r#"[release]
github = "kubernetes/minikube"
tag = "v*"
version = "*-0"
digest = "github"
"#,
    )
    .unwrap();

    assert_eq!(
        parsed.source,
        Source::GitHub {
            repo: "kubernetes/minikube".into(),
            tag: "v*".into()
        }
    );
    assert_eq!(parsed.app_version("1.39.0"), "1.39.0-0");
    assert_eq!(parsed.digest, DigestFrom::Github);
    assert_eq!(parsed.key(), "github:kubernetes/minikube");
}

#[test]
fn a_release_says_where_it_is_found_once() {
    let both = release("[release]\ngithub = \"a/b\"\ntag = \"v*\"\nfeed = \"helm\"\ndigest = \"github\"\n");
    let none = release("[release]\ndigest = \"none\"\n");

    assert!(both.unwrap_err().contains("one of them"));
    assert!(none.unwrap_err().contains("one of them"));
}

#[test]
fn a_release_whose_digest_isnt_where_its_source_has_it_is_refused() {
    let github = release("[release]\ngithub = \"a/b\"\ntag = \"v*\"\ndigest = \"none\"\n");
    let helm = release("[release]\nfeed = \"helm\"\ndigest = \"feed\"\n");
    let url = release("[release]\nurl = \"https://example.com/download/\"\ndigest = \"github\"\n");

    assert!(github.unwrap_err().contains("its digest comes from github, not none"));
    assert!(helm.unwrap_err().contains("its digest comes from signed, not feed"));
    assert!(url.unwrap_err().contains("its digest comes from none, not github"));
}

#[test]
fn a_github_release_needs_its_tag_with_one_star_and_a_repository() {
    let no_tag = release("[release]\ngithub = \"a/b\"\ndigest = \"github\"\n");
    let two = release("[release]\ngithub = \"a/b\"\ntag = \"v*.*\"\ndigest = \"github\"\n");
    let repo = release("[release]\ngithub = \"a\"\ntag = \"v*\"\ndigest = \"github\"\n");
    let tag_elsewhere = release("[release]\nfeed = \"blender\"\ntag = \"v*\"\ndigest = \"sums\"\n");

    assert!(no_tag.unwrap_err().contains("`tag`"));
    assert!(two.unwrap_err().contains("`tag`"));
    assert!(repo.unwrap_err().contains("owner/repo"));
    assert!(tag_elsewhere.unwrap_err().contains("GitHub release's alone"));
}

#[test]
fn an_address_is_an_https_folder_whose_version_is_its_own() {
    let plain = release("[release]\nurl = \"http://example.com/\"\ndigest = \"none\"\n");
    let not_folder = release("[release]\nurl = \"https://example.com/file\"\ndigest = \"none\"\n");
    let versioned = release("[release]\nurl = \"https://example.com/\"\nversion = \"*-1\"\ndigest = \"none\"\n");
    let fine = release("[release]\nurl = \"https://example.com/\"\ndigest = \"none\"\n").unwrap();

    assert!(plain.unwrap_err().contains("https:// folder"));
    assert!(not_folder.unwrap_err().contains("https:// folder"));
    assert!(versioned.unwrap_err().contains("its version is `*`"));
    assert!(fine.takes_file("tool.AppImage"));
    assert!(!fine.takes_file("tool-@VERSION@.AppImage"));
    assert!(!fine.takes_file("tool-*.AppImage"));
}

#[test]
fn a_release_writes_back_as_it_reads() {
    let text = "[release]\ngithub = \"Kong/insomnia\"\ntag = \"core@*\"\ndigest = \"github\"\ncheck = [\"./works\", \"@DOWNLOADS@\"]\n";
    let parsed = release(text).unwrap();

    let written = toml::to_string(&parsed).unwrap();

    assert_eq!(toml::from_str::<Release>(&written).unwrap(), parsed);
}

fn github_releases() -> serde_json::Value {
    json!([
        {"tag_name": "desktop-v2026.12.0", "draft": true, "assets": []},
        {"tag_name": "desktop-v2026.11.1", "prerelease": true, "assets": []},
        {"tag_name": "cli-v2026.12.0", "assets": []},
        {"tag_name": "desktop-v2026.11.0", "assets": [
            {"name": "oss-Bitwarden-2026.11.0-amd64.deb", "digest": format!("sha256:{}", "A".repeat(64)),
             "browser_download_url": "https://github.com/bitwarden/clients/releases/download/desktop-v2026.11.0/oss-Bitwarden-2026.11.0-amd64.deb"},
            {"name": "Bitwarden-2026.11.0-x86_64.AppImage",
             "browser_download_url": "https://github.com/bitwarden/clients/releases/download/desktop-v2026.11.0/Bitwarden-2026.11.0-x86_64.AppImage"}
        ]},
        {"tag_name": "desktop-v2026.9.10", "assets": []},
        {"tag_name": "desktop-vnext", "assets": []}
    ])
}

#[test]
fn the_newest_tag_skips_drafts_prereleases_and_other_tags() {
    let releases = github_releases();

    let (_, version) = newest_tag(&releases, "desktop-v*").unwrap();

    assert_eq!(version, "2026.11.0");
    assert!(newest_tag(&releases, "web-v*").is_none());
}

#[test]
fn versions_compare_as_dpkg_orders_them() {
    let releases = json!([{"tag_name": "1.24.10b"}, {"tag_name": "1.24.9b"}]);

    assert_eq!(newest_tag(&releases, "*").unwrap().1, "1.24.10b");
}

#[test]
fn a_github_release_gives_each_file_its_download_and_githubs_digest() {
    let bitwarden =
        release("[release]\ngithub = \"bitwarden/clients\"\ntag = \"desktop-v*\"\ndigest = \"github\"\n").unwrap();
    let mut web = FakeWeb::default().github("repos/bitwarden/clients/releases?per_page=100", github_releases());

    let found = newest(&bitwarden, &["oss-Bitwarden-@VERSION@-amd64.deb"], &mut web).unwrap();

    assert_eq!(found.version, "2026.11.0");
    assert_eq!(
        found.assets["oss-Bitwarden-@VERSION@-amd64.deb"],
        Asset {
            url: "https://github.com/bitwarden/clients/releases/download/desktop-v2026.11.0/oss-Bitwarden-2026.11.0-amd64.deb"
                .into(),
            digest: Some(Digest::Sha256("a".repeat(64))),
        }
    );
}

#[test]
fn a_github_asset_without_a_digest_or_missing_is_refused() {
    let bitwarden =
        release("[release]\ngithub = \"bitwarden/clients\"\ntag = \"desktop-v*\"\ndigest = \"github\"\n").unwrap();
    let mut web = FakeWeb::default().github("repos/bitwarden/clients/releases?per_page=100", github_releases());

    let undigested = newest(&bitwarden, &["Bitwarden-@VERSION@-x86_64.AppImage"], &mut web).unwrap_err();
    let missing = newest(&bitwarden, &["Bitwarden-@VERSION@-arm64.deb"], &mut web).unwrap_err();

    assert!(matches!(undigested, ReleaseError::NoDigest { .. }), "{undigested}");
    assert_eq!(
        missing.to_string(),
        "its newest release, 2026.11.0, has no Bitwarden-2026.11.0-arm64.deb"
    );
    assert!(!missing.down());
}

#[test]
fn a_feed_that_is_down_says_so() {
    let bitwarden =
        release("[release]\ngithub = \"bitwarden/clients\"\ntag = \"desktop-v*\"\ndigest = \"github\"\n").unwrap();

    let down = newest(&bitwarden, &["x"], &mut FakeWeb::default()).unwrap_err();

    assert!(down.down());
}

#[test]
fn a_star_in_a_file_matches_a_name_the_version_doesnt_give() {
    let studio = release("[release]\nfeed = \"android-studio\"\ndigest = \"feed\"\n").unwrap();
    let list = json!({"content": {"item": [
        {"version": "2026.3.1.1", "channel": "Canary", "download": []},
        {"version": "2026.2.2.10", "channel": "Patch", "download": [
            {"link": "https://redirector.gvt1.com/edgedl/android/studio/ide-zips/2026.2.2.10/android-studio-rabbit2-patch2-linux.tar.gz",
             "checksum": sha('b')},
            {"link": "https://redirector.gvt1.com/edgedl/android/studio/install/2026.2.2.10/android-studio-rabbit2-patch2-windows.exe",
             "checksum": sha('c')}
        ]},
        {"version": "2026.2.2.8", "channel": "Release", "download": []}
    ]}});
    let mut web = FakeWeb::default().body(super::feeds::ANDROID_STUDIO, list.to_string());

    let found = newest(&studio, &["android-studio-*-linux.tar.gz"], &mut web).unwrap();

    assert_eq!(found.version, "2026.2.2.10");
    assert_eq!(
        found.assets["android-studio-*-linux.tar.gz"].url,
        "https://dl.google.com/dl/android/studio/ide-zips/2026.2.2.10/android-studio-rabbit2-patch2-linux.tar.gz"
    );
    assert_eq!(
        found.assets["android-studio-*-linux.tar.gz"].digest,
        Some(Digest::Sha256(sha('b')))
    );
}

#[test]
fn android_studios_newest_is_its_newest_release_or_patch() {
    let list = json!({"content": {"item": [
        {"version": "2026.3.1.1", "channel": "Canary"},
        {"version": "2026.2.2.10", "channel": "Patch"},
        {"version": "2026.2.2.8", "channel": "Release"},
        {"version": "2026.2.2.7", "channel": "RC"}
    ]}});

    assert_eq!(newest_android_studio(&list).unwrap()["version"], "2026.2.2.10");
}

#[test]
fn proton_pass_waits_for_a_release_out_to_everyone_and_takes_its_sha512() {
    let feed = json!({"Releases": [
        {"CategoryName": "Stable", "Version": "1.44.1", "RolloutPercentage": 0.05,
         "File": [{"Url": "https://proton.me/download/pass/linux/proton-pass_1.44.1_amd64.deb", "Sha512CheckSum": "1".repeat(128)}]},
        {"CategoryName": "Beta", "Version": "1.45.0", "RolloutPercentage": 1,
         "File": [{"Url": "https://proton.me/download/pass/linux/proton-pass_1.45.0_amd64.deb", "Sha512CheckSum": "2".repeat(128)}]},
        {"CategoryName": "Stable", "Version": "1.44.0", "RolloutPercentage": 1,
         "File": [
           {"Url": "https://proton.me/download/pass/linux/proton-pass-1.44.0-1.x86_64.rpm", "Sha512CheckSum": "3".repeat(128)},
           {"Url": "https://proton.me/download/pass/linux/proton-pass_1.44.0_amd64.deb", "Sha512CheckSum": "4".repeat(128)}
         ]}
    ]});
    let pass = release("[release]\nfeed = \"proton-pass\"\ndigest = \"feed\"\n").unwrap();
    let mut web = FakeWeb::default().body(super::feeds::PROTON_PASS, feed.to_string());

    let found = newest(&pass, &["proton-pass_@VERSION@_amd64.deb"], &mut web).unwrap();

    assert_eq!(newest_proton_pass(&feed).unwrap()["Version"], "1.44.0");
    assert_eq!(
        found.assets["proton-pass_@VERSION@_amd64.deb"],
        Asset {
            url: "https://proton.me/download/pass/linux/proton-pass_1.44.0_amd64.deb".into(),
            digest: Some(Digest::Sha512("4".repeat(128))),
        }
    );
}

#[test]
fn jetbrains_toolbox_takes_its_digest_from_the_file_its_feed_links() {
    let feed = json!({"TBA": [{"build": "3.10.1.90348", "downloads": {
        "linux": {"link": "https://download.jetbrains.com/toolbox/jetbrains-toolbox-3.10.1.90348.tar.gz",
                  "checksumLink": "https://download.jetbrains.com/toolbox/jetbrains-toolbox-3.10.1.90348.tar.gz.sha256"},
        "linuxARM64": {"link": "https://download.jetbrains.com/toolbox/jetbrains-toolbox-3.10.1.90348-arm64.tar.gz",
                  "checksumLink": "https://download.jetbrains.com/toolbox/jetbrains-toolbox-3.10.1.90348-arm64.tar.gz.sha256"}
    }}]});
    let toolbox = release("[release]\nfeed = \"jetbrains-toolbox\"\ndigest = \"feed\"\n").unwrap();
    let mut web = FakeWeb::default()
        .body(super::feeds::JETBRAINS_TOOLBOX, feed.to_string())
        .body(
            "https://download.jetbrains.com/toolbox/jetbrains-toolbox-3.10.1.90348-arm64.tar.gz.sha256",
            format!("{} *jetbrains-toolbox-3.10.1.90348-arm64.tar.gz\n", sha('D')),
        );

    let found = newest(&toolbox, &["jetbrains-toolbox-@VERSION@-arm64.tar.gz"], &mut web).unwrap();

    assert_eq!(found.version, "3.10.1.90348");
    assert_eq!(
        found.assets["jetbrains-toolbox-@VERSION@-arm64.tar.gz"].digest,
        Some(Digest::Sha256(sha('d')))
    );
}

#[test]
fn blender_is_the_newest_series_newest_file_held_to_its_versions_checksums() {
    let blender = release("[release]\nfeed = \"blender\"\ndigest = \"sums\"\n").unwrap();
    let index = r#"<a href="Blender5.2/">Blender5.2/</a> <a href="Blender5.3/">Blender5.3/</a> <a href="Blender5.10/">Blender5.10/</a>"#;
    let listing = r#"<a href="../">../</a>
<a href="blender-5.10.0-linux-x64.tar.xz">blender-5.10.0-linux-x64.tar.xz</a>
<a href="blender-5.10.1-linux-x64.tar.xz">blender-5.10.1-linux-x64.tar.xz</a>
<a href="blender-5.10.1-macos-arm64.dmg">blender-5.10.1-macos-arm64.dmg</a>
<a href="blender-5.10.1.sha256">blender-5.10.1.sha256</a>"#;
    let sums = format!(
        "{}  blender-5.10.1-macos-arm64.dmg\n{}  blender-5.10.1-linux-x64.tar.xz\n",
        sha('1'),
        sha('2')
    );
    let mut web = FakeWeb::default()
        .body(super::feeds::BLENDER, index)
        .body("https://download.blender.org/release/Blender5.10/", listing)
        .body(
            "https://download.blender.org/release/Blender5.10/blender-5.10.1.sha256",
            sums,
        );

    let found = newest(&blender, &["blender-@VERSION@-linux-x64.tar.xz"], &mut web).unwrap();

    assert_eq!(
        found,
        Newest {
            version: "5.10.1".into(),
            assets: [(
                "blender-@VERSION@-linux-x64.tar.xz".to_owned(),
                Asset {
                    url: "https://download.blender.org/release/Blender5.10/blender-5.10.1-linux-x64.tar.xz".into(),
                    digest: Some(Digest::Sha256(sha('2'))),
                }
            )]
            .into(),
        }
    );
}

#[test]
fn a_folder_listings_newest_file_of_a_shape() {
    let listing = r#"<a href="../">../</a>
<a href="blender-5.3.0-linux-x64.tar.xz">blender-5.3.0-linux-x64.tar.xz</a>
<a href="blender-5.3.1-linux-x64.tar.xz">blender-5.3.1-linux-x64.tar.xz</a>
<a href="blender-5.3.1-macos-arm64.dmg">blender-5.3.1-macos-arm64.dmg</a>"#;

    assert_eq!(
        newest_file(listing, "blender-", "-linux-x64.tar.xz").as_deref(),
        Some("5.3.1")
    );
    assert_eq!(newest_file(listing, "blender-", "-windows-x64.zip"), None);
}

/// Helm 4.3.2's amd64 `.sha256sum` and its signature as the release carries it, made with one of
/// Helm's keys; the same file signed with a throwaway key of no one's.
const HELM_NAME: &str = "helm-v4.3.2-linux-amd64.tar.gz";
const HELM_SUMS: &[u8] = include_bytes!("fixtures/helm-v4.3.2-linux-amd64.tar.gz.sha256sum");
const HELM_SIGNATURE: &[u8] = include_bytes!("fixtures/helm-v4.3.2-linux-amd64.tar.gz.sha256sum.asc");
const OTHER_SIGNATURE: &[u8] = include_bytes!("fixtures/helm-v4.3.2-linux-amd64.tar.gz.sha256sum.other.asc");
const HELM_SHA256: &str = "d1c0278d46beab79582d7e50f5b3dc206944ba8e577cde618513fd07daa53983";

#[test]
fn helms_key_file_holds_exactly_the_pinned_keys() {
    let mut found = fingerprints(HELM_KEYS);
    let mut pinned = HELM_FINGERPRINTS.map(str::to_owned).to_vec();
    found.sort();
    pinned.sort();

    assert_eq!(found, pinned);
}

#[test]
fn a_helm_checksum_signed_by_helms_key_gives_its_sha256() {
    assert_eq!(
        helm_sha256(HELM_SUMS, HELM_SIGNATURE, HELM_NAME).unwrap(),
        Digest::Sha256(HELM_SHA256.into())
    );
}

#[test]
fn a_helm_checksum_changed_after_signing_is_refused() {
    let tampered = String::from_utf8_lossy(HELM_SUMS).replacen("d1c0", "d1c1", 1);

    let refused = helm_sha256(tampered.as_bytes(), HELM_SIGNATURE, HELM_NAME).unwrap_err();

    assert!(refused.to_string().contains("didn't verify"), "{refused}");
}

#[test]
fn a_helm_checksum_signed_by_a_key_helm_doesnt_publish_is_refused() {
    let refused = helm_sha256(HELM_SUMS, OTHER_SIGNATURE, HELM_NAME).unwrap_err();

    assert!(refused.to_string().contains("didn't verify"), "{refused}");
}

fn helm_web(signature: Option<&[u8]>) -> FakeWeb {
    let mut assets = vec![
        json!({"name": "helm-v4.3.2-linux-amd64.tar.gz.asc", "browser_download_url": "https://example.org/tarball.asc"}),
    ];
    if signature.is_some() {
        assets.push(json!({"name": "helm-v4.3.2-linux-amd64.tar.gz.sha256sum.asc", "browser_download_url": "https://example.org/sums.asc"}));
    }
    let web = FakeWeb::default()
        .github(
            "repos/helm/helm/releases?per_page=100",
            json!([{"tag_name": "v4.3.2", "assets": assets}, {"tag_name": "v3.22.0", "assets": []}]),
        )
        .body(
            "https://get.helm.sh/helm-v4.3.2-linux-amd64.tar.gz.sha256sum",
            HELM_SUMS,
        );
    match signature {
        Some(signature) => web.body("https://example.org/sums.asc", signature),
        None => web,
    }
}

#[test]
fn helms_newest_is_its_file_on_get_helm_sh_held_to_its_signed_checksum() {
    let helm = release("[release]\nfeed = \"helm\"\ndigest = \"signed\"\n").unwrap();

    let found = newest(
        &helm,
        &["helm-v@VERSION@-linux-amd64.tar.gz"],
        &mut helm_web(Some(HELM_SIGNATURE)),
    )
    .unwrap();

    assert_eq!(found.version, "4.3.2");
    assert_eq!(
        found.assets["helm-v@VERSION@-linux-amd64.tar.gz"],
        Asset {
            url: "https://get.helm.sh/helm-v4.3.2-linux-amd64.tar.gz".into(),
            digest: Some(Digest::Sha256(HELM_SHA256.into())),
        }
    );
}

#[test]
fn a_helm_release_without_the_checksums_signature_is_refused() {
    let helm = release("[release]\nfeed = \"helm\"\ndigest = \"signed\"\n").unwrap();

    let refused = newest(&helm, &["helm-v@VERSION@-linux-amd64.tar.gz"], &mut helm_web(None)).unwrap_err();

    assert!(refused.to_string().contains(".sha256sum.asc"), "{refused}");
    assert!(!refused.down());
}

#[test]
fn an_addresss_version_is_when_its_first_file_last_changed() {
    let navicat = release("[release]\nurl = \"https://dn.navicat.com/download/\"\ndigest = \"none\"\n").unwrap();
    let mut web = FakeWeb::default();
    web.modified.insert(
        "https://dn.navicat.com/download/navicat18-premium-lite-en-x86_64.AppImage".into(),
        "Thu, 17 Dec 2026 09:45:38 GMT".into(),
    );

    let found = newest(&navicat, &["navicat18-premium-lite-en-x86_64.AppImage"], &mut web).unwrap();

    assert_eq!(found.version, "20261217.094538");
    assert_eq!(
        found.assets["navicat18-premium-lite-en-x86_64.AppImage"],
        Asset {
            url: "https://dn.navicat.com/download/navicat18-premium-lite-en-x86_64.AppImage".into(),
            digest: None,
        }
    );
}

#[test]
fn an_http_date_reads_as_a_version_and_anything_else_doesnt() {
    assert_eq!(
        modified_version("Wed, 09 Oct 2024 21:12:36 GMT").as_deref(),
        Some("20241009.211236")
    );
    assert_eq!(modified_version("Wed, 09 Oct 2024 21:12:36 CET"), None);
    assert_eq!(modified_version("yesterday"), None);
    assert_eq!(modified_version("Wed, 32 Oct 2024 21:12:36 GMT"), None);
}

#[test]
fn a_checksum_file_gives_the_named_files_sum_or_its_only_one() {
    let many = format!("{}  a.tar.gz\n{} *b.tar.gz\n", sha('a'), sha('B'));
    let one = format!("{}\n", sha('c'));

    assert_eq!(digest_for(&many, "b.tar.gz"), Some(sha('b')));
    assert_eq!(digest_for(&many, "c.tar.gz"), None);
    assert_eq!(digest_for(&one, "anything"), Some(sha('c')));
}

#[test]
fn a_feed_names_its_digest_source() {
    assert_eq!(Feed::Helm.digest(), DigestFrom::Signed);
    assert_eq!(Feed::Blender.digest(), DigestFrom::Sums);
    assert_eq!(Feed::ProtonPass.digest(), DigestFrom::Feed);
}

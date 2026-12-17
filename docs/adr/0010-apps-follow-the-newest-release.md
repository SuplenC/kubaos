# 10. Catalog downloads follow the vendor's newest release, held to the vendor's digest

Status: accepted (2026-12-17). Kuba's decision in #590. Amends ADR 0008: a `deb` or a download comes from its vendor's newest release, not from a pin a KubaOS release bumps. Amends ADR 0009: a `deb`'s and a `download`'s version, URL and digest are found as the install runs and recorded in the journal, not written in the folder.

## Context

ADR 0008 pinned every `.deb` and download to a version and a sha256 in the repository, and ADR 0009 kept that pin in the folder's action: a new release of the vendor's reached a machine only once a KubaOS release moved the pin. The daily Apps bump moved the pins: a branch and a pull request an app, each needing a review, for a change no one reviews by reading it, since the sha256 is whatever the vendor serves. Between the vendor's release and the merge, every new install took an old release, often one with known bugs.

Two vendors break the model outright. Navicat and Mojang serve each release at the same address with no checksum, so the pinned sha256 fails every install the day they release, until someone pins the new file by hand (#583, Navicat's). And the pins were never the integrity they looked like: the bump took the vendor's digest, or hashed the file where there was none, so the pin held the file to what the vendor said that day, no more.

## Decision

**An install takes the vendor's newest release.** A `deb` or `download` app installs its vendor's newest release, at its first install and on each `kubaos update`. Integrity comes from the digest the vendor publishes, checked as the file is downloaded: GitHub's digest of a release asset, the sha256 or sha512 a vendor's own feed names, a `SHA256SUMS`-style file beside the files, or, for Helm, the `.sha256sum` beside each file once the release's signature of it verifies with Helm's keys, which KubaOS carries. No version, URL or hash of a vendor's file is stored in the repository.

**`[release]` says where the newest release is, and its digest.** An app with a `deb` or `download` has one `[release]` table: `github` and `tag` (a repository's releases, `tag` a pattern whose `*` is the version), `feed` (a vendor feed KubaOS reads: JetBrains Toolbox's, Android Studio's, Proton Pass's, Blender's, Helm's), or `url` (a folder whose files keep their names); and `digest`, which the source fixes (`github`, `feed`, `sums`, `signed`, `none`), written out so the manifest says it. `version` makes the app's version from the release's (`*-1` where a `.deb`'s vendor adds a revision its tag lacks). Each action names its file in the release (`file = "kind-linux-amd64"`, `@VERSION@` and `*` in it where the release lists its files). An app has one release: every `deb` and `download` of it, in every setup, takes its files from it, so `@VERSION@` means one version.

**A vendor that publishes no digest is taken over HTTPS.** Navicat and Mojang publish no checksum and no versioned address. Their `[release]` is a `url`, `digest = "none"`, and the version is when the first file last changed, as the server's `Last-Modified` says (`20261217.094538`, UTC), so a new file is a new version that an update moves to. The manifest's header says the app has no digest.

**The journal records what was installed.** Each side of an install, the user's process and the root helper, asks the vendor itself, once a run; root trusts no version, URL or digest from the user's side, as it trusts no package name. The resolved action carries the version and each file's URL and digest into the journal, so `@VERSION@`, a `min`, `self_updates`, a step's done check and its undo all work from what is installed. A download is done when its step recorded the release it has now (its version and digest, and how it unpacks), so a newer release downloads it again, as a new pin did.

**When a vendor is down.** A fresh install whose feed can't be read, whose release lacks a file an action names, or whose file has no digest where its source should give one, fails before any step, saying why, and changes nothing. An update whose feed is down keeps the release the journals record, says so in a note, and goes on: the update succeeds. A step no journal records, added while its vendor is down, fails its app's update, which keeps what it had. A configure stage never asks a vendor; it works from the recorded release.

**Apps KubaOS wraps or drives follow the newest release too.** Navicat's wrapper runs its unpacked program on the system's Qt; T3 Code's `service` setup runs the release's `t3`. They take the newest release like any app. `[release] check` names a script of the app's folder that the daily Apps check runs against each newest release (`newest-works`: Navicat's unpacks the AppImage and checks every Qt library it links is a module the app installs; T3's checks the CLI's version and subcommands), and a failure opens an issue.

**The daily Apps bump becomes the daily Apps check.** Once a day, `kubaos-apps-verify --feeds` finds each app's newest release, downloads each file and holds it to its digest, looks for the paths the app links to in the release's archives, and runs each `check`. An app that fails gets the issue "Apps check: <id> needs a hand", closed by the first run it passes; a feed down three runs in a row opens it too. There are no bump branches and no bump pull requests. The pull request check (`apps verify`) checks the same rows for the apps a branch changes.

**Pinning stays for KubaOS's own parts.** Hyprland, Quickshell, the curated Nix set, and the `dkms` kind (xpadneo's source, built into the kernel and signed with the machine's key) stay pinned, and move with a KubaOS release.

### Choices the decision left open

- **One `[release]` an app.** Every app with downloads has one release today, and `@VERSION@` already meant one version an app. A second release in one app (a plugin from another vendor) would need a name on each and on `@VERSION@`; nothing asks for it.
- **Each side asks the vendor itself.** Root could take the user side's answer; it doesn't, as the root helper's rule is to take nothing but app ids from the caller, and the digest root would check a file against comes in that same answer, so root can't check the answer without asking the vendor itself. A run asks each feed at most once a side: an update that finds nothing new asks once, on the user's side, since root isn't started for an app whose steps stand; one that moves an app asks root too, in its preflight, before any step of either side runs, so a vendor that answers the user and not root (GitHub's limit of 60 requests an hour) fails a new install before it changes anything. A root cache across runs would save little, as one run already asks once a side.
- **An app is taken in without asking a vendor it doesn't need.** Taking in an app the machine had before it had a journal checks first whatever needs no release; its vendor is asked only once a check needs the release, and a vendor that can't say leaves the app for a later run with a warning rather than failing the others.
- **A record keeps its release however it was written.** A journal written before steps named their release's files is read as the folder's steps now word it, so an update finds the release it holds done, and one whose vendor is down keeps it, as it keeps a file the folder has since renamed.
- **A `min` asks the vendor as the plan is made.** A required app's version is its newest release, the one its install would take, found before anything runs; a self-updating `.deb` that is installed still counts at its installed version.
- **An address's version is its `Last-Modified`.** It is the only thing that changes when Navicat or Mojang replace the file; it sorts as dpkg sorts, and a server that names none fails the feed, never installs an unnamed file.
- **A download's version counts as well as its digest.** With no digest, the bytes are told apart only by their release.
- **Bitwarden's phase moves it to the newest release, whatever the year.** It moved Bitwarden within its year's series, a new series waiting for a KubaOS release to pin it; with no pin, that wait has no reason, and the decision is that a `deb` app follows its newest release.
- **A `check` runs in the daily check alone.** It needs the vendor's tools (`unsquashfs`, `objdump`) and the full download, which a pull request check of every changed app needn't pay for; the pull request check looks for the app's paths in the archives' listings, which needs neither.
- **A merge base in the old form counts as changed.** A branch's base whose catalog no longer reads counts every action as changed, so an outage on it fails rather than passing unchecked.
- **The token stays, with less.** The workflow keeps `APPS_BUMP_TOKEN`, which now needs read and write access to issues alone.

## Alternatives

- **Keep the pins and bump them faster** (merge bump pull requests without a review). It keeps the stale window, a pull request an app a day, and fails Navicat's and Minecraft's installs on their release day all the same.
- **Pin the newest release on each machine at its first install, never move it.** The machine would keep a release the vendor has fixed, the way the pins did, without a place to see it.
- **Refuse vendors with no digest.** It drops Navicat and the Minecraft Launcher from the catalog; Kuba chose to keep them over HTTPS, their headers saying so.

## Consequences

- A vendor's release reaches every machine on its next `kubaos update`, and every new install the same day, with no change to the repository.
- What KubaOS checks a file against is what the vendor publishes, at install time; a vendor that serves a bad file and a matching digest isn't caught, as it wasn't with the bump. Helm's signature is the one source of the kind that a compromised host can't forge.
- A new release that breaks KubaOS's part of an app breaks installs until someone fixes the app's folder; the daily check finds it within a day and opens an issue, and an installed machine keeps what it has until its next update.
- An install needs the vendor's feed: one that is down fails a new install of that app, though not an update, which keeps the installed release.

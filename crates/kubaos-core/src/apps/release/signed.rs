//! Helm's checksums, held to the keys Helm signs its releases with, which KubaOS pins.
//!
//! # Owns
//!
//! - Helm's keys ([`HELM_KEYS`]), and checking a `.sha256sum`'s signature against them alone, in a
//!   gpg home of its own.
//!
//! # Not here
//!
//! - Where the checksum and its signature are: `release/feeds.rs`.

use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

use super::Digest;
use super::ReleaseError;

/// The keys Helm's releases are signed with: its `KEYS` file as helm/helm keeps it, a key for each
/// maintainer who cuts releases, since any of them may sign the next one.
pub const HELM_KEYS: &[u8] = include_bytes!("helm.asc");

/// The primary keys [`HELM_KEYS`] holds, which a test holds the file to, so a new key comes in
/// only by changing both: gpg verifies against that keyring alone, so a signature by any other key
/// is refused.
#[cfg(test)]
pub const HELM_FINGERPRINTS: [&str; 10] = [
    "672C657BE06B4B30969C4A57461449C25E36B98E",
    "F1261BDE929012C8FF2E501D6EA5D7598529A53E",
    "967F8AC5E2216F9F4FD270AD92AA783CBAAE8E3B",
    "76939899B137D575D3274E756DCCB9D752D35BA8",
    "49D09C86C3DC8DA3F0A076221EF612347F8A9958",
    "ABA2529598F6626C420D335B62F49E747D911B60",
    "4AB45F1CB0D292975C6371436E2A23D806B6E6DD",
    "208DD36ED5BB3745A16743A4C7C6FBB5B91C1155",
    "7FEC81FACC7FFB2A010ADD13C2D40F4D8196E874",
    "BF888333D96A1C18E2682AAED79D67C9EC016739",
];

/// The sha256 of Helm's `name` from its `.sha256sum`, `sums`, once `signature` shows one of
/// Helm's pinned keys signed it.
///
/// # Errors
///
/// [`ReleaseError::Signature`] when the signature doesn't verify with Helm's keys, or the signed
/// file names no sha256 for `name`.
pub fn helm_sha256(sums: &[u8], signature: &[u8], name: &str) -> Result<Digest, ReleaseError> {
    let refused = |why: String| ReleaseError::Signature {
        file: name.to_owned(),
        why,
    };
    verify(HELM_KEYS, sums, signature).map_err(refused)?;
    // Only a line that names the file counts: the signed text is Helm's word for that file alone.
    String::from_utf8_lossy(sums)
        .lines()
        .filter_map(|line| line.split_once(char::is_whitespace))
        .find(|(_, file)| file.trim().trim_start_matches('*') == name)
        .and_then(|(sum, _)| Digest::sha256(sum))
        .ok_or_else(|| refused(format!("{name}.sha256sum names no sha256 for {name}")))
}

/// Checks that `signature` is a good detached signature of `text` by a key of `keys` (an armoured
/// or binary key file) and nothing else.
fn verify(keys: &[u8], text: &[u8], signature: &[u8]) -> Result<(), String> {
    let home = tempfile::tempdir().map_err(|e| format!("making gpg's home: {e}"))?;
    let write = |name: &str, bytes: &[u8]| {
        let path = home.path().join(name);
        fs::write(&path, bytes).map(|()| path)
    };
    let failed = |e: io::Error| format!("running gpg: {e}");
    let key = write("keys", keys).map_err(failed)?;
    let file = write("sums", text).map_err(failed)?;
    let asc = write("sums.asc", signature).map_err(failed)?;
    let imported = gpg(home.path()).arg("--import").arg(&key).output().map_err(failed)?;
    if !imported.status.success() {
        return Err(format!(
            "gpg can't read the keys: {}",
            String::from_utf8_lossy(&imported.stderr).trim()
        ));
    }
    let output = gpg(home.path())
        .args(["--status-fd", "1", "--verify"])
        .arg(&asc)
        .arg(&file)
        .output()
        .map_err(failed)?;
    let status = String::from_utf8_lossy(&output.stdout);
    // An expired or revoked key's signature has a VALIDSIG too, but an EXPKEYSIG or REVKEYSIG
    // where a good one has GOODSIG; a signature by a key outside the keyring has neither.
    let good = status.lines().any(|line| line.starts_with("[GNUPG:] GOODSIG "));
    let valid = status.lines().any(|line| line.starts_with("[GNUPG:] VALIDSIG "));
    let bad = status.lines().any(|line| line.starts_with("[GNUPG:] BADSIG "));
    if good && valid && !bad {
        return Ok(());
    }
    let said = status
        .lines()
        .filter_map(|line| line.strip_prefix("[GNUPG:] "))
        .filter(|line| !line.starts_with("NEWSIG") && !line.starts_with("PLAINTEXT"))
        .collect::<Vec<_>>()
        .join("; ");
    Err(format!("the signature didn't verify: {said}"))
}

/// gpg in its own home, with no agent, no keyserver and no trust database to update.
fn gpg(home: &Path) -> Command {
    let mut command = crate::started::command("gpg");
    command.arg("--homedir").arg(home).args([
        "--batch",
        "--no-tty",
        "--quiet",
        "--no-autostart",
        "--trust-model",
        "always",
    ]);
    command
}

/// The primary fingerprints a key file holds, uppercase, for the test that holds [`HELM_KEYS`]
/// to [`HELM_FINGERPRINTS`].
#[cfg(test)]
pub fn fingerprints(keys: &[u8]) -> Vec<String> {
    let home = tempfile::tempdir().expect("a gpg home");
    let file = home.path().join("keys");
    fs::write(&file, keys).expect("write the keys");
    let output = gpg(home.path())
        .args(["--with-colons", "--show-keys"])
        .arg(&file)
        .output()
        .expect("run gpg");
    let mut found = Vec::new();
    let mut primary = false;
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let mut fields = line.split(':');
        match fields.next() {
            Some("pub") => primary = true,
            Some("sub") => primary = false,
            Some("fpr") if primary => {
                found.extend(fields.nth(8).map(str::to_ascii_uppercase));
                primary = false;
            }
            _ => {}
        }
    }
    found
}

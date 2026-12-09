//! The Selected text's Reading of KubaOS's own: highlighted text that names a file or folder that
//! exists offers "Show in Files", which opens Files with that entry selected in its folder.
//!
//! The Reading carries its path in its kind (`file` or `folder`), which the Daemon hands back when
//! the Action runs, so the Extension holds nothing of the text once it has answered.
//!
//! # Owns
//!
//! - What highlighted text is a path, the Reading of one, and running "Show in Files" on it.
//! - The thread that looks at the disk, one look at a time.
//!
//! # Not here
//!
//! - Which text the Daemon sends: the Manifest's `[selected_text] patterns`, which match the starts
//!   [`candidate`] takes.
//! - The program that shows an entry in Files: [`crate::files`].
//! - Sending the answer: `main.rs`.

use std::fmt;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;

use kotodama_extension::STACK_SIZE;
use kotodama_protocol::Action;
use kotodama_protocol::Item;
use kotodama_protocol::ItemKind;
use kotodama_protocol::Reading;

use crate::files;
use crate::run::RunError;
use crate::run::Runner;
use crate::toggles::Ran;

/// The Reading's id, apart from every Item, Live result and View Item of the Extension's.
pub const READING: &str = "reading:show-in-files";
/// The Reading's one Action.
pub const SHOW: &str = "show";
/// The Reading's sort, the one Kotodama's own path Reading has.
pub const SORT: &str = "path";

/// The longest path Linux takes, in bytes with the closing NUL (`PATH_MAX`); longer text names
/// nothing on disk.
const PATH_MAX: usize = 4096;

const ICON: &str = "system-file-manager";
const KEYWORDS: [&str; 5] = ["files", "show", "reveal", "folder", "nautilus"];

/// Highlighted text that may name a path, not yet looked at on disk.
pub struct Candidate {
    path: PathBuf,
    /// The Reading's subtitle: the path as the text spelled it.
    shown: String,
}

impl fmt::Debug for Candidate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Candidate(<redacted>)")
    }
}

/// The path `text` names, if it is one word, between any blanks, that starts with `/`, or is `~`
/// or `$HOME` (`${HOME}` too) or starts with one of them and `/`, when there is a `home`. A
/// relative path names nothing: the menu can't tell what it is relative to.
pub fn candidate(text: &str, home: Option<&Path>) -> Option<Candidate> {
    let word = text.trim();
    if word.is_empty() || word.len() >= PATH_MAX || word.contains(char::is_whitespace) {
        return None;
    }
    let path = if word.starts_with('/') {
        PathBuf::from(word)
    } else {
        let rest = ["~", "${HOME}", "$HOME"]
            .into_iter()
            .find_map(|start| word.strip_prefix(start))
            .filter(|rest| rest.is_empty() || rest.starts_with('/'))?;
        let home = home.filter(|home| home.is_absolute())?;
        home.join(rest.trim_start_matches('/'))
    };
    Some(Candidate {
        path,
        shown: word.to_owned(),
    })
}

impl Candidate {
    /// The Reading of the path, when something is there: a folder, or any other entry, as a
    /// file. A link is read as what it points to, under its own name.
    ///
    /// It costs a `stat`, which on a hung network mount may block for good, so it runs on
    /// [`Checks`]' thread.
    #[must_use]
    pub fn check(&self) -> Option<Reading> {
        let metadata = fs::metadata(&self.path).ok()?;
        let path = self.path.clone();
        let kind = if metadata.is_dir() {
            ItemKind::Folder { path }
        } else {
            ItemKind::File { path }
        };
        Some(Reading {
            sort: SORT.to_owned(),
            item: Item {
                id: READING.to_owned(),
                kind,
                identity: None,
                title: "Show in Files".to_owned(),
                subtitle: Some(self.shown.clone()),
                icon: Some(ICON.to_owned()),
                names: Vec::new(),
                keywords: KEYWORDS.map(str::to_owned).to_vec(),
                hidden: false,
                app_only: false,
                weak_keywords: Vec::new(),
                yields: false,
                actions: vec![Action::new(SHOW, "Show in Files")],
            },
        })
    }
}

/// Looks at one path at a time on a thread of its own, apart from the message loop, so a slow
/// disk never holds up the Extension's other Items. While a look hangs, the paths after it are
/// answered with nothing: a stuck mount costs one thread, never a growing number.
#[derive(Debug, Default)]
pub struct Checks {
    busy: Arc<AtomicBool>,
}

impl Checks {
    /// Looks at `candidate` and gives `answer` what was there, on a thread that ends with it.
    /// Returns `false`, and starts nothing, while a look before it hasn't returned, or when the
    /// thread can't start.
    pub fn check(&self, candidate: Candidate, answer: impl FnOnce(Option<Reading>) + Send + 'static) -> bool {
        if self.busy.swap(true, Ordering::AcqRel) {
            return false;
        }
        let busy = Arc::clone(&self.busy);
        let started = thread::Builder::new()
            .name("show-in-files".into())
            .stack_size(STACK_SIZE)
            .spawn(move || {
                let reading = candidate.check();
                drop(candidate);
                busy.store(false, Ordering::Release);
                answer(reading);
            });
        if started.is_err() {
            self.busy.store(false, Ordering::Release);
        }
        started.is_ok()
    }
}

/// Runs `action` on the Reading of the kind `kind`, as the Daemon hands it back: shows the entry
/// in Files. The error is what the user reads, and names neither the path nor the text.
///
/// # Errors
///
/// When there is no such Action, the kind holds no path, or Files can't be started.
pub fn run(action: &str, kind: &ItemKind, runner: &impl Runner) -> Result<Ran, String> {
    if action != SHOW {
        return Err(format!("\"Show in Files\" has no Action `{action}`"));
    }
    let (ItemKind::File { path } | ItemKind::Folder { path }) = kind else {
        return Err("\"Show in Files\" got no path to show".to_owned());
    };
    let path = path.to_str().ok_or("\"Show in Files\" got a path that isn't text")?;
    runner
        .launch(&files::show(path), Duration::ZERO)
        .map_err(|err| failed(&err))?;
    Ok(Ran::Close)
}

/// What the menu says when Files didn't start. Only the kind of the cause: the rest may quote the
/// command line, which holds the path read from the Selected text.
fn failed(err: &RunError) -> String {
    match err {
        RunError::Start { source, .. } | RunError::Launch(source) => {
            format!("Files couldn't be started: {}", source.kind())
        }
        RunError::Failed { .. } => "Files couldn't be started".to_owned(),
    }
}

#[cfg(test)]
mod tests;

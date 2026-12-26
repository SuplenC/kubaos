//! The Selected text's Reading of KubaOS's own: highlighted text that names a file that exists
//! offers "Show in Files", which opens Files with the file selected in its folder. A folder offers
//! it only when it is written in a form Kotodama's own path Reading, "Open", doesn't take, since
//! "Open" already opens a folder in Files.
//!
//! The Reading carries its path in its kind (`file` or `folder`), which the Daemon hands back when
//! the Action runs, so the Extension holds nothing of the text once it has answered.
//!
//! # Owns
//!
//! - What highlighted text is a path, the Reading of one, and running "Show in Files" on it.
//! - The thread that looks at the disk, one look at a time, and which path waits for it.
//!
//! # Not here
//!
//! - Which text the Daemon sends: the Manifest's `[selected_text] patterns`, which match the starts
//!   [`candidate`] takes.
//! - The program that shows an entry in Files: [`crate::files`].
//! - Sending the answer: `main.rs`.

use std::fmt;
use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::Condvar;
use std::sync::Mutex;
use std::sync::MutexGuard;
use std::thread;
use std::time::Duration;
use std::time::Instant;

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
    /// Whether Kotodama's "Open" reads the text too, which for a folder does what this would.
    open_reads: bool,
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
        open_reads: open_reads(word),
        shown: word.to_owned(),
    })
}

/// Whether Kotodama's web-search Extension reads `word`, trimmed, as a path for "Open": one
/// starting with `/` or `~/`, with no bidi control character in it. It reads no `~` alone, no
/// `$HOME` and no `${HOME}`, so a folder written so has only this Reading to show it.
fn open_reads(word: &str) -> bool {
    let bidi =
        |c| matches!(c, '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}');
    (word.starts_with('/') || word.starts_with("~/")) && !word.contains(bidi)
}

impl Candidate {
    /// The Reading of the path: of a file, always; of a folder, only when "Open" doesn't read the
    /// text, so the two never show rows that do the same. A link is read as what it points to,
    /// under its own name.
    ///
    /// It costs a `stat`, which on a hung network mount may block for good, so it runs on
    /// [`Checks`]' thread.
    #[must_use]
    pub fn check(&self) -> Option<Reading> {
        let metadata = fs::metadata(&self.path).ok()?;
        let path = self.path.clone();
        let kind = if !metadata.is_dir() {
            ItemKind::File { path }
        } else if self.open_reads {
            return None;
        } else {
            ItemKind::Folder { path }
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

/// How long a look at the disk may take before the next path that comes logs that the disk isn't
/// answering: far past the 30 ms the menu waits for a Reading, so only a stuck mount is logged.
const STUCK: Duration = Duration::from_secs(1);

/// A thread that looks at one path at a time, apart from the message loop, so a slow disk never
/// holds up the Extension's other Items.
///
/// While a look hangs, only the newest path waits for it, and is looked at once it returns: a
/// stuck mount costs one thread and two paths, never a blocked loop or a growing queue. The first
/// path that comes while a look has hung for [`STUCK`] logs it once, with neither the path nor the
/// text.
pub struct Checks {
    shared: Arc<Shared>,
}

impl fmt::Debug for Checks {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Checks").finish_non_exhaustive()
    }
}

#[derive(Default)]
struct Shared {
    waiting: Mutex<Waiting>,
    /// Wakes the thread when a path waits or the checks are dropped.
    wake: Condvar,
}

#[derive(Default)]
struct Waiting {
    /// The next path to look at, with the id of the Selected text it is.
    next: Option<(u64, Candidate)>,
    /// When the look underway began; `None` while none is.
    looking_since: Option<Instant>,
    /// Whether the look underway has been logged as stuck.
    told: bool,
    closed: bool,
}

impl Checks {
    /// Starts the thread, which runs `check` on each path in turn and gives `answer` the id of the
    /// Selected text it is and what `check` found.
    ///
    /// # Errors
    ///
    /// When the thread can't start.
    pub fn start(
        mut check: impl FnMut(&Candidate) -> Option<Reading> + Send + 'static,
        mut answer: impl FnMut(u64, Option<Reading>) + Send + 'static,
    ) -> io::Result<Self> {
        let shared = Arc::new(Shared::default());
        let worker = Arc::clone(&shared);
        thread::Builder::new()
            .name("show-in-files".into())
            .stack_size(STACK_SIZE)
            .spawn(move || {
                while let Some((id, candidate)) = worker.next() {
                    let reading = check(&candidate);
                    drop(candidate);
                    worker.done();
                    answer(id, reading);
                }
            })?;
        Ok(Checks { shared })
    }

    /// Hands the thread `candidate`, what the Selected text `id` may be, to look at after any look
    /// underway. Returns the id of the path it replaces in the wait, if any, which the caller
    /// answers with nothing.
    pub fn check(&self, id: u64, candidate: Candidate) -> Option<u64> {
        let mut waiting = self.shared.lock();
        let stuck = waiting
            .looking_since
            .map(|since| since.elapsed())
            .filter(|stuck| !waiting.told && *stuck >= STUCK);
        waiting.told |= stuck.is_some();
        let replaced = waiting.next.replace((id, candidate)).map(|(id, _)| id);
        drop(waiting);
        self.shared.wake.notify_one();
        // Logged after the lock is let go, so a slow log never holds up the thread's next look.
        if let Some(stuck) = stuck {
            kotodama_extension::log!(
                "a look at the disk for \"Show in Files\" hasn't returned for {} s: the disk isn't answering, and the newest path waits for it",
                stuck.as_secs()
            );
        }
        replaced
    }
}

impl Drop for Checks {
    /// Ends the thread once its look returns. It isn't joined, since that look may never return.
    fn drop(&mut self) {
        self.shared.lock().closed = true;
        self.shared.wake.notify_one();
    }
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Waiting> {
        self.waiting.lock().expect("path checks mutex poisoned")
    }

    /// The next path to look at, once one waits, or `None` once the checks are dropped.
    fn next(&self) -> Option<(u64, Candidate)> {
        let mut waiting = self.lock();
        loop {
            if waiting.closed {
                return None;
            }
            if let Some(next) = waiting.next.take() {
                waiting.looking_since = Some(Instant::now());
                return Some(next);
            }
            waiting = self.wake.wait(waiting).expect("path checks mutex poisoned");
        }
    }

    /// Notes that the look underway returned.
    fn done(&self) {
        let mut waiting = self.lock();
        waiting.looking_since = None;
        waiting.told = false;
    }
}

/// Runs `action` on the Reading of the kind `kind`, as the Daemon hands it back: shows the file
/// in Files. The error is what the user reads, and names neither the path nor the text.
///
/// # Errors
///
/// When there is no such Action, the kind is no file, or Files can't be started.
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
        RunError::Failed { .. } | RunError::Late { .. } => "Files couldn't be started".to_owned(),
    }
}

#[cfg(test)]
mod tests;
